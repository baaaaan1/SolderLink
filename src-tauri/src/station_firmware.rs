use ring::{digest, signature};
use serde::Serialize;
#[cfg(windows)]
use tauri::Manager;
use tauri::{async_runtime, ipc::Channel, AppHandle};

use crate::usb_telemetry::UsbIdentity;
#[cfg(windows)]
use crate::{station_serial_history::StationSerialHistory, usb_telemetry::UsbTelemetry};

const MAGIC: &[u8] = b"T210UP3\0";
const LEGACY_MAGIC: [&[u8]; 2] = [b"T210UP1\0", b"T210UP2\0"];
const PROTOCOL: u32 = 3;
const MODEL: u32 = 0x30313254;
const HW_REV: u32 = 1;
const APP_BASE: u32 = 0x0800_5800;
const CAPACITY: usize = 0x1_A000;
const MANIFEST_SIZE: usize = 88;
const SIGNED_MANIFEST_SIZE: usize = MANIFEST_SIZE + 64;
const RELEASE_PUBLIC_KEY: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/t210-public.key"));

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "code", content = "detail", rename_all = "camelCase")]
pub(crate) enum UpdateError {
    KeyMissing,
    PackageLegacy,
    PackageFormat,
    PackageLength,
    PackageTarget,
    PackageVersion,
    PackageSignature,
    PackageDigest,
    PackageLayout,
    MigrationRequired,
    ProtocolUnsupported,
    Rollback,
    JournalUnavailable,
    ConsentCancelled,
    ConsentExpired,
    Device(String),
}

impl From<String> for UpdateError {
    fn from(message: String) -> Self {
        Self::Device(message)
    }
}

fn word(bytes: &[u8], index: usize) -> u32 {
    u32::from_le_bytes(bytes[index..index + 4].try_into().unwrap())
}

struct Package<'a> {
    signed_manifest: &'a [u8],
    image: &'a [u8],
    version: u32,
}

impl<'a> Package<'a> {
    fn parse(
        bytes: &'a [u8],
        trusted_key: impl FnOnce() -> Result<[u8; 32], UpdateError>,
    ) -> Result<Self, UpdateError> {
        if LEGACY_MAGIC.iter().any(|magic| bytes.starts_with(magic)) {
            return Err(UpdateError::PackageLegacy);
        }
        if !bytes.starts_with(MAGIC) {
            return Err(UpdateError::PackageFormat);
        }
        if !(SIGNED_MANIFEST_SIZE + 8..=SIGNED_MANIFEST_SIZE + CAPACITY).contains(&bytes.len()) {
            return Err(UpdateError::PackageLength);
        }
        let (signed_manifest, image) = bytes.split_at(SIGNED_MANIFEST_SIZE);
        let (manifest, signature) = signed_manifest.split_at(MANIFEST_SIZE);
        if word(manifest, 8) != MODEL || word(manifest, 12) != HW_REV {
            return Err(UpdateError::PackageTarget);
        }
        if word(manifest, 20) as usize != image.len() {
            return Err(UpdateError::PackageLength);
        }
        signature::UnparsedPublicKey::new(&signature::ED25519, trusted_key()?)
            .verify(manifest, signature)
            .map_err(|_| UpdateError::PackageSignature)?;
        let version = word(manifest, 16);
        if version == 0 {
            return Err(UpdateError::PackageVersion);
        }
        if digest::digest(&digest::SHA512, image).as_ref() != &manifest[24..] {
            return Err(UpdateError::PackageDigest);
        }
        let stack = word(image, 0);
        let reset = word(image, 4);
        if stack & 7 != 0
            || !(0x2000_0001..=0x2000_5000).contains(&stack)
            || reset & 1 == 0
            || !(APP_BASE + 8..APP_BASE + image.len() as u32).contains(&(reset & !1))
        {
            return Err(UpdateError::PackageLayout);
        }
        Ok(Self {
            signed_manifest,
            image,
            version,
        })
    }
}

fn load_package(bytes: &[u8]) -> Result<Package<'_>, UpdateError> {
    Package::parse(bytes, || {
        RELEASE_PUBLIC_KEY
            .try_into()
            .map_err(|_| UpdateError::KeyMissing)
    })
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Progress {
    phase: Phase,
    written: usize,
    total: usize,
    uid: Option<String>,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
enum Phase {
    Checking,
    Switching,
    WaitingForHid,
    SendingManifest,
    Writing,
    Verifying,
    Reconnecting,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Installed {
    uid: String,
    version: u32,
    cal: Option<String>,
    ver: Option<String>,
    port_name: String,
    identity: UsbIdentity,
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub(crate) enum UpdateOutcome {
    Installed { station: Installed },
    SerialBackupRequired { uid: String },
}

#[tauri::command]
pub(crate) async fn validate_station_firmware(firmware: Vec<u8>) -> Result<(), UpdateError> {
    async_runtime::spawn_blocking(move || load_package(&firmware).map(|_| ()))
        .await
        .map_err(|error| UpdateError::Device(error.to_string()))?
}

#[tauri::command]
pub(crate) async fn update_station_firmware(
    app: AppHandle,
    port_name: Option<String>,
    recovery_uid: Option<String>,
    firmware: Vec<u8>,
    on_progress: Channel<Progress>,
    backed_up_uid: Option<String>,
) -> Result<UpdateOutcome, UpdateError> {
    async_runtime::spawn_blocking(move || {
        let package = load_package(&firmware)?;
        #[cfg(windows)]
        return app.state::<UsbTelemetry>().with_firmware_update(|| {
            Ok(windows::install(
                package,
                port_name,
                recovery_uid,
                on_progress,
                &app.state::<StationSerialHistory>(),
                backed_up_uid.as_deref(),
            ))
        })?;
        #[cfg(not(windows))]
        {
            let _ = (
                app,
                package,
                port_name,
                recovery_uid,
                on_progress,
                backed_up_uid,
            );
            Err(UpdateError::Device(
                "Station firmware update is available on Windows".into(),
            ))
        }
    })
    .await
    .map_err(|error| UpdateError::Device(error.to_string()))?
}

#[cfg(windows)]
mod windows {
    use std::io::{self, BufRead, BufReader, ErrorKind, Read, Write};
    use std::thread;
    use std::time::{Duration, Instant};

    use hidapi::{HidApi, HidDevice};
    use serialport::{SerialPort, SerialPortType};

    use super::*;

    const HID_VID: u16 = 0x1209;
    const HID_PID: u16 = 0x0001;
    const PAYLOAD: usize = 52;
    const INFO: u8 = 1;
    const BEGIN: u8 = 2;
    const WRITE: u8 = 3;
    const STATUS: u8 = 4;
    const END: u8 = 5;
    const ABORT: u8 = 6;
    const REBOOT: u8 = 7;
    const MANIFEST_DATA: u8 = 8;

    struct CdcInfo {
        uid: String,
        fw: u32,
        cal: Option<String>,
        ver: Option<String>,
        rearm: bool,
    }

    impl CdcInfo {
        fn check_package_version(&self, version: u32) -> Result<(), UpdateError> {
            if version < self.fw {
                return Err(UpdateError::Rollback);
            }
            Ok(())
        }
    }

    fn valid_uid(uid: &str) -> bool {
        uid.len() == 12 && uid.bytes().all(|byte| byte.is_ascii_hexdigit())
    }

    fn serial(name: &str) -> Result<BufReader<Box<dyn SerialPort>>, String> {
        let mut port = serialport::new(name, 115_200)
            .timeout(Duration::from_millis(100))
            .open()
            .map_err(|error| format!("Could not open {name}: {error}"))?;
        port.write_data_terminal_ready(true)
            .map_err(|error| format!("Could not assert DTR on {name}: {error}"))?;
        Ok(BufReader::new(port))
    }

    fn cdc_line(port: &mut impl BufRead, prefix: &str, deadline: Instant) -> io::Result<String> {
        let mut bytes = Vec::with_capacity(256);
        let mut discard = false;
        while Instant::now() < deadline {
            let input = match port.fill_buf() {
                Ok([]) => return Err(io::Error::new(ErrorKind::UnexpectedEof, "CDC disconnected")),
                Ok(input) => input,
                Err(error)
                    if matches!(error.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock) =>
                {
                    continue
                }
                Err(error) => return Err(error),
            };
            let newline = input.iter().position(|byte| *byte == b'\n');
            let length = newline.map_or(input.len(), |position| position + 1);
            if !discard {
                if bytes.len() + length <= 2048 {
                    bytes.extend_from_slice(&input[..length]);
                } else {
                    discard = true;
                }
            }
            port.consume(length);
            if newline.is_some() {
                if !discard && bytes.starts_with(prefix.as_bytes()) {
                    return String::from_utf8(bytes)
                        .map_err(|error| io::Error::new(ErrorKind::InvalidData, error));
                }
                bytes.clear();
                discard = false;
            }
        }
        Err(ErrorKind::TimedOut.into())
    }

    fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
        line.split_ascii_whitespace()
            .filter_map(|item| item.split_once('='))
            .find_map(|(name, value)| (name == key).then_some(value))
    }

    fn parse_cdc_info(info: &str) -> Result<CdcInfo, UpdateError> {
        let device_error = |message: &str| UpdateError::Device(message.into());
        let model = field(info, "model").and_then(|value| u32::from_str_radix(value, 16).ok());
        let hw = field(info, "hw_rev").and_then(|value| value.parse().ok());
        if model != Some(MODEL) || hw != Some(HW_REV) {
            return Err(device_error(
                "Station model or hardware revision does not match the package",
            ));
        }
        match field(info, "protocol") {
            Some(value) if value.parse() == Ok(PROTOCOL) => {}
            Some("1" | "2") | None => return Err(UpdateError::MigrationRequired),
            _ => return Err(UpdateError::ProtocolUnsupported),
        }
        let uid = field(info, "uid")
            .filter(|uid| valid_uid(uid))
            .ok_or_else(|| device_error("Station serial number is invalid"))?
            .to_ascii_uppercase();
        let fw = field(info, "fw")
            .and_then(|value| value.parse().ok())
            .ok_or_else(|| device_error("Station version is invalid"))?;
        let rearm = match field(info, "rearm") {
            Some("1") => true,
            Some("0") => false,
            _ => return Err(device_error("Station heater rearm state is invalid")),
        };
        Ok(CdcInfo {
            uid,
            fw,
            cal: field(info, "cal")
                .filter(|value| !value.is_empty())
                .map(str::to_owned),
            ver: field(info, "ver")
                .filter(|value| !value.is_empty())
                .map(str::to_owned),
            rearm,
        })
    }

    fn identify(port: &mut BufReader<Box<dyn SerialPort>>) -> Result<CdcInfo, UpdateError> {
        for _ in 0..3 {
            port.get_mut()
                .write_all(b"\nGET_INFO\n")
                .map_err(|error| error.to_string())?;
            let deadline = Instant::now() + Duration::from_millis(750);
            let Ok(info) = cdc_line(port, "t210_update info ", deadline) else {
                continue;
            };
            return parse_cdc_info(&info);
        }
        Err(UpdateError::Device(
            "Station did not reply to GET_INFO. Check the COM port and firmware update support."
                .into(),
        ))
    }

    fn wait_for<T, E: From<String>>(
        description: &str,
        mut find: impl FnMut() -> Result<Option<T>, E>,
    ) -> Result<T, E> {
        let deadline = Instant::now() + Duration::from_secs(15);
        while Instant::now() < deadline {
            if let Some(value) = find()? {
                return Ok(value);
            }
            thread::sleep(Duration::from_millis(150));
        }
        Err(format!("Timed out waiting for {description}").into())
    }

    fn bootloader(uid: &str) -> Result<HidDevice, String> {
        let mut api = HidApi::new().map_err(|error| error.to_string())?;
        wait_for("the station bootloader", || {
            api.refresh_devices().map_err(|error| error.to_string())?;
            let mut matches = api.device_list().filter(|device| {
                device.vendor_id() == HID_VID
                    && device.product_id() == HID_PID
                    && device.usage_page() == 0xFF00
                    && device.usage() == 1
                    && device
                        .serial_number()
                        .is_some_and(|serial| serial.eq_ignore_ascii_case(uid))
            });
            let Some(device) = matches.next() else {
                return Ok(None);
            };
            if matches.next().is_some() {
                return Err("More than one bootloader has this serial number".into());
            }
            Ok(device.open_device(&api).ok())
        })
    }

    struct Transfer {
        device: HidDevice,
        sequence: u16,
    }

    enum TransferError {
        Timeout,
        Failed(String),
    }

    impl From<TransferError> for String {
        fn from(error: TransferError) -> Self {
            match error {
                TransferError::Timeout => "Timed out waiting for a bootloader response".into(),
                TransferError::Failed(message) => message,
            }
        }
    }

    impl Transfer {
        fn exchange(
            &mut self,
            opcode: u8,
            offset: usize,
            data: &[u8],
        ) -> Result<(usize, Vec<u8>), TransferError> {
            self.sequence = self.sequence.wrapping_add(1);
            // HIDAPI adds the host-side report ID byte. The device sees exactly 64 bytes.
            let mut request = [0; 65];
            request[1] = opcode;
            request[3..5].copy_from_slice(&self.sequence.to_le_bytes());
            request[5..9].copy_from_slice(&(offset as u32).to_le_bytes());
            request[9..11].copy_from_slice(&(data.len() as u16).to_le_bytes());
            request[13..13 + data.len()].copy_from_slice(data);
            if self
                .device
                .write(&request)
                .map_err(|error| TransferError::Failed(error.to_string()))?
                != request.len()
            {
                return Err(TransferError::Failed(
                    "Incomplete bootloader request".into(),
                ));
            }
            let deadline = Instant::now() + Duration::from_secs(5);
            while Instant::now() < deadline {
                let mut reply = [0; 64];
                let timeout = deadline
                    .saturating_duration_since(Instant::now())
                    .as_millis()
                    .max(1) as i32;
                let count = self
                    .device
                    .read_timeout(&mut reply, timeout)
                    .map_err(|error| TransferError::Failed(error.to_string()))?;
                if count != 64 || reply[0] != opcode || reply[2..4] != self.sequence.to_le_bytes() {
                    continue;
                }
                let length = u16::from_le_bytes([reply[8], reply[9]]) as usize;
                if length > PAYLOAD || reply[10..12] != [0, 0] {
                    return Err(TransferError::Failed("Malformed bootloader reply".into()));
                }
                if reply[1] != 0 {
                    let reason = match reply[1] {
                        1 => "invalid argument",
                        2 => "invalid state",
                        3 => "unexpected offset",
                        4 => "verification failed",
                        5 => "Flash operation failed",
                        6 => "rollback rejected",
                        7 => "version journal invalid or full; service via SWD",
                        _ => "unknown status",
                    };
                    return Err(TransferError::Failed(format!(
                        "Bootloader command {opcode}: {reason}"
                    )));
                }
                return Ok((word(&reply, 4) as usize, reply[12..12 + length].to_vec()));
            }
            Err(TransferError::Timeout)
        }
    }

    fn write_chunk(
        offset: usize,
        data: &[u8],
        mut exchange: impl FnMut(u8, usize, &[u8]) -> Result<(usize, Vec<u8>), TransferError>,
    ) -> Result<(), String> {
        let next = match exchange(WRITE, offset, data) {
            Ok((next, _)) => next,
            Err(TransferError::Timeout) => {
                let (_, state) = exchange(STATUS, 0, &[])?;
                if state.len() != 8 || word(&state, 4) > word(&state, 0) {
                    return Err("Bootloader returned inconsistent Flash offsets".into());
                }
                let accepted = word(&state, 0) as usize;
                if accepted == offset {
                    exchange(WRITE, offset, data)?.0
                } else {
                    accepted
                }
            }
            Err(error) => return Err(error.into()),
        };
        if next != offset + data.len() {
            return Err("Bootloader acknowledged the wrong image offset".into());
        }
        Ok(())
    }

    fn validate_bootloader(info: &[u8], version: u32) -> Result<(), UpdateError> {
        let bad_layout = || {
            UpdateError::Device(
                "Bootloader target or Flash layout does not match the package".into(),
            )
        };
        if info.len() < 4 {
            return Err(bad_layout());
        }
        match word(info, 0) {
            PROTOCOL => {}
            1 | 2 => return Err(UpdateError::MigrationRequired),
            _ => return Err(UpdateError::ProtocolUnsupported),
        }
        if info.len() != 32
            || [word(info, 4), word(info, 8), word(info, 12), word(info, 16)]
                != [MODEL, HW_REV, APP_BASE, CAPACITY as u32]
        {
            return Err(bad_layout());
        }
        let minimum = word(info, 20);
        let free_slots = word(info, 24);
        if minimum == 0 || (version > minimum && free_slots == 0) {
            return Err(UpdateError::JournalUnavailable);
        }
        if version < minimum {
            return Err(UpdateError::Rollback);
        }
        Ok(())
    }

    fn transfer_image(
        package: &Package<'_>,
        mut exchange: impl FnMut(u8, usize, &[u8]) -> Result<(usize, Vec<u8>), TransferError>,
        mut progress: impl FnMut(Phase, usize),
    ) -> Result<(), String> {
        progress(Phase::SendingManifest, 0);
        exchange(ABORT, 0, &[])?;
        for (index, data) in package.signed_manifest.chunks(PAYLOAD).enumerate() {
            let offset = index * PAYLOAD;
            let (next, _) = exchange(MANIFEST_DATA, offset, data)?;
            if next != offset + data.len() {
                return Err("Bootloader acknowledged the wrong manifest offset".into());
            }
        }
        exchange(BEGIN, 0, &[])?;
        progress(Phase::Writing, 0);
        for (index, data) in package.image.chunks(PAYLOAD).enumerate() {
            let offset = index * PAYLOAD;
            write_chunk(offset, data, &mut exchange)?;
            if index % 16 == 0 {
                progress(Phase::Writing, offset + data.len());
            }
        }
        progress(Phase::Verifying, package.image.len());
        exchange(END, 0, &[])?;
        progress(Phase::Reconnecting, package.image.len());
        exchange(REBOOT, 0, &[])?;
        Ok(())
    }

    fn acknowledge_consent(
        port: &mut BufReader<impl Read + Write>,
        uid: &str,
        deadline: Instant,
    ) -> Result<(), UpdateError> {
        loop {
            let line = cdc_line(port, "t210_update ", deadline).map_err(|error| {
                if error.kind() == ErrorKind::TimedOut {
                    UpdateError::ConsentExpired
                } else {
                    UpdateError::Device(format!("Could not read station approval: {error}"))
                }
            })?;
            let state = line.split_ascii_whitespace().nth(1);
            let matching_uid =
                field(&line, "uid").is_some_and(|serial| serial.eq_ignore_ascii_case(uid));
            match state {
                Some("ready") => {
                    if !matching_uid || field(&line, "heater") != Some("off") {
                        return Err(UpdateError::Device(
                            "Station did not confirm heater OFF for the selected serial number"
                                .into(),
                        ));
                    }
                    return writeln!(port.get_mut(), "ACK_BOOTLOADER {uid}")
                        .map_err(|error| error.to_string().into());
                }
                Some("cancelled") if matching_uid => return Err(UpdateError::ConsentCancelled),
                Some("expired") if matching_uid => return Err(UpdateError::ConsentExpired),
                _ => {}
            }
        }
    }

    fn verify_reconnected(info: &CdcInfo, version: u32) -> Result<(), UpdateError> {
        if info.fw != version || !info.rearm {
            return Err(UpdateError::Device(
                "Station returned an unexpected firmware version or heater rearm state".into(),
            ));
        }
        Ok(())
    }

    pub(super) fn install(
        package: Package<'_>,
        port_name: Option<String>,
        recovery_uid: Option<String>,
        on_progress: Channel<Progress>,
        history: &StationSerialHistory,
        backed_up_uid: Option<&str>,
    ) -> Result<UpdateOutcome, UpdateError> {
        let progress = |phase, written, uid: Option<&str>| {
            let _ = on_progress.send(Progress {
                phase,
                written,
                total: package.image.len(),
                uid: uid.map(str::to_owned),
            });
        };
        progress(Phase::Checking, 0, None);
        let recovering = recovery_uid.is_some();
        let uid = match (port_name, recovery_uid) {
            (Some(name), None) => {
                if !name
                    .strip_prefix("COM")
                    .and_then(|number| number.parse::<u32>().ok())
                    .is_some_and(|number| number > 0)
                {
                    return Err(UpdateError::Device("Select the station's COM port".into()));
                }
                let mut cdc = serial(&name)?;
                let info = identify(&mut cdc)?;
                info.check_package_version(package.version)?;
                if requires_serial_backup(history, &info.uid, backed_up_uid) {
                    return Ok(UpdateOutcome::SerialBackupRequired { uid: info.uid });
                }
                writeln!(cdc.get_mut(), "ENTER_BOOTLOADER {}", info.uid)
                    .map_err(|error| error.to_string())?;
                progress(Phase::Switching, 0, Some(&info.uid));
                acknowledge_consent(
                    &mut cdc,
                    &info.uid,
                    Instant::now() + Duration::from_secs(32),
                )?;
                // Keep DTR asserted until the station can process the ACK and reset.
                thread::sleep(Duration::from_millis(500));
                info.uid
            }
            (None, Some(uid)) if valid_uid(&uid) => uid.to_ascii_uppercase(),
            _ => {
                return Err(UpdateError::Device(
                    "Select a COM port or enter the serial number of a station in recovery".into(),
                ));
            }
        };
        progress(Phase::WaitingForHid, 0, Some(&uid));
        let mut transfer = Transfer {
            device: bootloader(&uid)?,
            sequence: 0,
        };
        let (_, info) = transfer.exchange(INFO, 0, &[]).map_err(String::from)?;
        validate_bootloader(&info, package.version)?;
        if recovering && requires_serial_backup(history, &uid, backed_up_uid) {
            return Ok(UpdateOutcome::SerialBackupRequired { uid });
        }
        transfer_image(
            &package,
            |opcode, offset, data| transfer.exchange(opcode, offset, data),
            |phase, written| progress(phase, written, Some(&uid)),
        )?;
        drop(transfer);
        let (port_name, identity, info) =
            wait_for::<_, UpdateError>("the updated station on CDC", || {
                for port in serialport::available_ports().map_err(|error| error.to_string())? {
                    let SerialPortType::UsbPort(identity) = &port.port_type else {
                        continue;
                    };
                    if !identity
                        .serial_number
                        .as_ref()
                        .is_some_and(|serial| serial.eq_ignore_ascii_case(&uid))
                    {
                        continue;
                    }
                    let Some(identity) = UsbIdentity::from_port(identity) else {
                        continue;
                    };
                    let Ok(mut cdc) = serial(&port.port_name) else {
                        continue;
                    };
                    match identify(&mut cdc) {
                        Ok(info) if info.uid == uid => {
                            return Ok(Some((port.port_name, identity, info)))
                        }
                        Err(
                            error @ (UpdateError::MigrationRequired
                            | UpdateError::ProtocolUnsupported),
                        ) => {
                            return Err(error);
                        }
                        _ => {}
                    }
                }
                Ok(None)
            })?;
        verify_reconnected(&info, package.version)?;
        Ok(UpdateOutcome::Installed {
            station: Installed {
                uid,
                version: info.fw,
                cal: info.cal,
                ver: info.ver,
                port_name,
                identity,
            },
        })
    }

    fn requires_serial_backup(
        history: &StationSerialHistory,
        uid: &str,
        backed_up_uid: Option<&str>,
    ) -> bool {
        !history.record(uid) && backed_up_uid != Some(uid)
    }

    #[test]
    fn a_failed_save_requires_acknowledging_the_same_verified_serial() -> std::io::Result<()> {
        let history = StationSerialHistory::new(&std::env::current_exe()?);
        let uid = "012345ABCDEF";
        assert!(requires_serial_backup(&history, uid, None));
        assert!(requires_serial_backup(&history, uid, Some("FEDCBA987654")));
        assert!(!requires_serial_backup(&history, uid, Some(uid)));
        Ok(())
    }

    #[test]
    fn queries_the_bootloader_before_repeating_a_timed_out_write() {
        for accepted in [52u32, 104] {
            let mut opcodes = Vec::new();
            write_chunk(52, &[0; 52], |opcode, offset, data| {
                opcodes.push(opcode);
                match opcodes.len() {
                    1 => Err(TransferError::Timeout),
                    2 => Ok((0, [accepted.to_le_bytes(), 0u32.to_le_bytes()].concat())),
                    _ => Ok((offset + data.len(), Vec::new())),
                }
            })
            .unwrap();
            if accepted == 52 {
                assert_eq!(opcodes, [WRITE, STATUS, WRITE]);
            } else {
                assert_eq!(opcodes, [WRITE, STATUS]);
            }
        }
    }

    #[test]
    fn recognizes_v3_cdc_and_checks_the_reconnected_station() {
        let info = "t210_update info uid=012345ABCDEF model=30313254 hw_rev=1 fw=42 rearm=1";
        for suffix in ["", " protocol=1", " protocol=2"] {
            assert!(matches!(
                parse_cdc_info(&format!("{info}{suffix}")),
                Err(UpdateError::MigrationRequired)
            ));
        }
        assert!(matches!(
            parse_cdc_info(&format!("{info} protocol=4")),
            Err(UpdateError::ProtocolUnsupported)
        ));
        let mut cdc = parse_cdc_info(&format!("{info} protocol=3 error=0")).unwrap();
        assert_eq!(cdc.cal, None);
        assert_eq!(cdc.ver, None);
        assert!(verify_reconnected(&cdc, 42).is_ok());
        assert!(verify_reconnected(&cdc, 43).is_err());
        cdc.rearm = false;
        assert!(verify_reconnected(&cdc, 42).is_err());
    }

    #[test]
    fn cdc_display_version_does_not_change_usb_update_order_or_verification() {
        let info = "t210_update info uid=012345ABCDEF model=30313254 hw_rev=1 protocol=3 fw=11 cal=Nepto ver=1 rearm=1";
        let cdc = parse_cdc_info(info).unwrap();
        assert_eq!(cdc.cal.as_deref(), Some("Nepto"));
        assert_eq!(cdc.ver.as_deref(), Some("1"));
        assert_eq!(cdc.check_package_version(10), Err(UpdateError::Rollback));
        assert!(cdc.check_package_version(11).is_ok());
        assert!(cdc.check_package_version(12).is_ok());
        assert!(verify_reconnected(&cdc, 11).is_ok());
        assert!(verify_reconnected(&cdc, 1).is_err());
        assert!(parse_cdc_info(&info.replace("fw=11 ", "")).is_err());
    }

    #[test]
    fn acknowledges_only_consent_with_the_matching_uid_and_heater_off() {
        struct MockCdc<'a> {
            replies: &'a [u8],
            commands: Vec<u8>,
        }

        impl Read for MockCdc<'_> {
            fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
                self.replies.read(buffer)
            }
        }

        impl Write for MockCdc<'_> {
            fn write(&mut self, data: &[u8]) -> io::Result<usize> {
                self.commands.write(data)
            }

            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        let before_response = "telemetry\nt210_update waiting uid=012345ABCDEF heater=off\n";
        for (response, expected) in [
            ("ready uid=012345ABCDEF heater=off", Ok(())),
            (
                "cancelled uid=012345ABCDEF heater=off",
                Err(UpdateError::ConsentCancelled),
            ),
            (
                "expired uid=012345ABCDEF heater=off",
                Err(UpdateError::ConsentExpired),
            ),
            (
                "ready uid=999999999999 heater=off",
                Err(UpdateError::Device(
                    "Station did not confirm heater OFF for the selected serial number".into(),
                )),
            ),
            (
                "ready uid=012345ABCDEF heater=on",
                Err(UpdateError::Device(
                    "Station did not confirm heater OFF for the selected serial number".into(),
                )),
            ),
        ] {
            let replies = format!("{before_response}t210_update {response}\n");
            let mut port = BufReader::new(MockCdc {
                replies: replies.as_bytes(),
                commands: Vec::new(),
            });
            let result = acknowledge_consent(
                &mut port,
                "012345ABCDEF",
                Instant::now() + Duration::from_secs(1),
            );
            if result.is_ok() {
                assert_eq!(port.get_ref().commands, b"ACK_BOOTLOADER 012345ABCDEF\n");
            } else {
                assert!(port.get_ref().commands.is_empty());
            }
            assert_eq!(result, expected);
        }
    }

    #[test]
    fn validates_v3_bootloader_layout_and_version_journal() {
        let hid_info = |base, minimum, slots| {
            [3, MODEL, HW_REV, base, CAPACITY as u32, minimum, slots, 11]
                .map(u32::to_le_bytes)
                .concat()
        };
        for protocol in [1, 2] {
            let legacy = [protocol, MODEL, HW_REV, 0x0800_5000, 0x1_AC00]
                .map(u32::to_le_bytes)
                .concat();
            assert_eq!(
                validate_bootloader(&legacy, 42),
                Err(UpdateError::MigrationRequired)
            );
        }
        assert!(validate_bootloader(&hid_info(APP_BASE, 42, 1)[..20], 42).is_err());
        assert!(validate_bootloader(&hid_info(0x0800_5000, 42, 1), 42).is_err());
        assert_eq!(
            validate_bootloader(&hid_info(APP_BASE, 0, 85), 42),
            Err(UpdateError::JournalUnavailable)
        );
        assert_eq!(
            validate_bootloader(&hid_info(APP_BASE, 43, 1), 42),
            Err(UpdateError::Rollback)
        );
        assert_eq!(
            validate_bootloader(&hid_info(APP_BASE, 41, 0), 42),
            Err(UpdateError::JournalUnavailable)
        );
        assert!(validate_bootloader(&hid_info(APP_BASE, 42, 0), 42).is_ok());
        assert!(validate_bootloader(&hid_info(APP_BASE, 41, 1), 42).is_ok());
    }

    #[test]
    fn interrupted_transfer_restarts_with_abort_and_resends_the_signed_manifest() {
        use super::tests::{signed_package, TEST_IMAGE_LENGTH};

        let (bytes, key) = signed_package(APP_BASE + 9, 42);
        let package = Package::parse(&bytes, || Ok(key)).unwrap();
        let mut interrupted_at = None;
        let failed = transfer_image(
            &package,
            |opcode, offset, data| {
                interrupted_at = Some((opcode, offset));
                if opcode == WRITE && offset == PAYLOAD {
                    return Err(TransferError::Failed("USB disconnected".into()));
                }
                Ok((offset + data.len(), Vec::new()))
            },
            |_, _| {},
        );
        assert_eq!(failed, Err("USB disconnected".into()));
        assert_eq!(interrupted_at, Some((WRITE, 52)));

        let mut requests = Vec::new();
        transfer_image(
            &package,
            |opcode, offset, data| {
                requests.push((opcode, offset, data.to_vec()));
                Ok((offset + data.len(), Vec::new()))
            },
            |_, _| {},
        )
        .unwrap();
        assert_eq!(
            requests,
            [
                (ABORT, 0, vec![]),
                (MANIFEST_DATA, 0, bytes[..52].to_vec()),
                (MANIFEST_DATA, 52, bytes[52..104].to_vec()),
                (
                    MANIFEST_DATA,
                    104,
                    bytes[104..SIGNED_MANIFEST_SIZE].to_vec()
                ),
                (BEGIN, 0, vec![]),
                (WRITE, 0, package.image[..52].to_vec()),
                (WRITE, 52, package.image[52..TEST_IMAGE_LENGTH].to_vec()),
                (END, 0, vec![]),
                (REBOOT, 0, vec![]),
            ]
        );
    }

    #[test]
    fn unexpected_manifest_offset_prevents_begin() {
        let (bytes, key) = super::tests::signed_package(APP_BASE + 9, 42);
        let package = Package::parse(&bytes, || Ok(key)).unwrap();
        let mut commands = Vec::new();
        let result = transfer_image(
            &package,
            |opcode, _, _| {
                commands.push(opcode);
                Ok((0, Vec::new()))
            },
            |_, _| {},
        );
        assert!(result.is_err());
        assert_eq!(commands, [ABORT, MANIFEST_DATA]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::signature::{Ed25519KeyPair, KeyPair};

    pub(super) const TEST_IMAGE_LENGTH: usize = 60;

    pub(super) fn signed_package(reset: u32, version: u32) -> (Vec<u8>, [u8; 32]) {
        let key_pair = Ed25519KeyPair::from_seed_unchecked(&[0x42; 32]).unwrap();
        let mut image = [0; TEST_IMAGE_LENGTH];
        image[..4].copy_from_slice(&0x2000_5000_u32.to_le_bytes());
        image[4..8].copy_from_slice(&reset.to_le_bytes());
        let mut bytes = MAGIC.to_vec();
        for word in [MODEL, HW_REV, version, image.len() as u32] {
            bytes.extend(word.to_le_bytes());
        }
        bytes.extend(digest::digest(&digest::SHA512, &image).as_ref());
        bytes.extend(key_pair.sign(&bytes).as_ref());
        bytes.extend(image);
        (bytes, key_pair.public_key().as_ref().try_into().unwrap())
    }

    #[test]
    fn validates_the_signed_manifest_and_image() {
        let (bytes, key) = signed_package(APP_BASE + 9, 42);
        let package = Package::parse(&bytes, || Ok(key)).unwrap();
        assert_eq!(package.version, 42);
        assert_eq!(package.signed_manifest, &bytes[..SIGNED_MANIFEST_SIZE]);
        assert_eq!(package.image.len(), TEST_IMAGE_LENGTH);
        // Generated by usb_update.py with the same synthetic image and test-only seed.
        assert_eq!(
            &bytes[MANIFEST_SIZE..SIGNED_MANIFEST_SIZE],
            &[
                0xd1, 0xe5, 0xb5, 0x06, 0x10, 0xae, 0x92, 0xf0, 0x3c, 0xd5, 0xd8, 0x2d, 0x9b, 0xf6,
                0x55, 0x31, 0xa1, 0x90, 0x01, 0x69, 0x28, 0x15, 0x77, 0x51, 0xc4, 0xb5, 0x2a, 0x0e,
                0x28, 0xae, 0xe1, 0xfb, 0x6a, 0xb2, 0x99, 0x5c, 0xef, 0xa6, 0x31, 0xf2, 0xcd, 0x00,
                0xe4, 0xa2, 0xc1, 0x85, 0x2b, 0x96, 0x1e, 0x46, 0xb5, 0xf5, 0xe6, 0x01, 0x42, 0xf4,
                0x80, 0x18, 0xc6, 0xc5, 0x21, 0xeb, 0x0f, 0x04,
            ],
        );

        for (offset, expected) in [
            (16, UpdateError::PackageSignature),
            (MANIFEST_SIZE, UpdateError::PackageSignature),
            (SIGNED_MANIFEST_SIZE + 9, UpdateError::PackageDigest),
            (8, UpdateError::PackageTarget),
            (20, UpdateError::PackageLength),
        ] {
            let mut modified = bytes.clone();
            modified[offset] ^= 1;
            assert_eq!(Package::parse(&modified, || Ok(key)).err(), Some(expected));
        }
        let wrong_key = Ed25519KeyPair::from_seed_unchecked(&[0x43; 32]).unwrap();
        assert_eq!(
            Package::parse(&bytes, || Ok(wrong_key
                .public_key()
                .as_ref()
                .try_into()
                .unwrap()))
            .err(),
            Some(UpdateError::PackageSignature)
        );
    }

    #[test]
    fn package_validation_uses_the_embedded_key() {
        let embedded_hex: String = RELEASE_PUBLIC_KEY
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        assert_eq!(
            embedded_hex,
            option_env!("SOLDERLINK_T210_FIRMWARE_PUBLIC_KEY_HEX")
                .unwrap_or_default()
                .to_ascii_lowercase()
        );
        let (bytes, test_key) = signed_package(APP_BASE + 9, 42);
        let expected = match RELEASE_PUBLIC_KEY {
            [] => Err(UpdateError::KeyMissing),
            key if key == test_key => Ok(42),
            _ => Err(UpdateError::PackageSignature),
        };
        assert_eq!(
            load_package(&bytes).map(|package| package.version),
            expected
        );
    }

    #[test]
    fn rejects_legacy_packages_and_invalid_signed_vectors_or_versions() {
        for magic in LEGACY_MAGIC {
            assert_eq!(
                Package::parse(magic, || panic!(
                    "legacy packages must fail before loading a key"
                ))
                .err(),
                Some(UpdateError::PackageLegacy)
            );
        }
        let (bytes, key) = signed_package(0x0800_5009, 42);
        assert_eq!(
            Package::parse(&bytes, || Ok(key)).err(),
            Some(UpdateError::PackageLayout)
        );
        let (bytes, key) = signed_package(APP_BASE + 9, 0);
        assert_eq!(
            Package::parse(&bytes, || Ok(key)).err(),
            Some(UpdateError::PackageVersion)
        );
    }
}

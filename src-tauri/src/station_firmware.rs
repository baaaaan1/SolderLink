use serde::Serialize;
use tauri::{async_runtime, ipc::Channel, AppHandle, Manager};

use crate::usb_telemetry::UsbTelemetry;

const MAGIC: &[u8] = b"T210UP1\0";
const MODEL: u32 = 0x30313254;
const HW_REV: u32 = 1;
const APP_BASE: u32 = 0x0800_2000;
const CAPACITY: usize = 119 * 1024;

fn word(bytes: &[u8], index: usize) -> u32 {
    u32::from_le_bytes(bytes[index..index + 4].try_into().unwrap())
}

struct Package<'a> {
    header: &'a [u8],
    image: &'a [u8],
    version: u32,
}

impl<'a> Package<'a> {
    fn parse(bytes: &'a [u8]) -> Result<Self, String> {
        let Some(rest) = bytes.strip_prefix(MAGIC) else {
            return Err("Choose a T210 .t210 firmware package".into());
        };
        if !(20 + 8..=20 + CAPACITY).contains(&rest.len()) {
            return Err("Firmware package is outside the T210 image size limit".into());
        }
        let (header, image) = rest.split_at(20);
        let version = word(header, 8);
        if word(header, 0) != MODEL || word(header, 4) != HW_REV || version == 0 {
            return Err("Firmware package target or version is invalid".into());
        }
        if word(header, 12) as usize != image.len() || word(header, 16) != crc32fast::hash(image) {
            return Err("Firmware package length or CRC is invalid".into());
        }
        let stack = word(image, 0);
        let reset = word(image, 4);
        if stack & 7 != 0
            || !(0x2000_0001..=0x2000_5000).contains(&stack)
            || reset & 1 == 0
            || !(APP_BASE + 8..APP_BASE + image.len() as u32).contains(&(reset & !1))
        {
            return Err("Firmware package was linked for a different Flash layout".into());
        }
        Ok(Self {
            header,
            image,
            version,
        })
    }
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
    Writing,
    Verifying,
    Reconnecting,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Installed {
    uid: String,
    version: u32,
    port_name: String,
}

#[tauri::command]
pub(crate) async fn update_station_firmware(
    app: AppHandle,
    port_name: Option<String>,
    recovery_uid: Option<String>,
    firmware: Vec<u8>,
    on_progress: Channel<Progress>,
) -> Result<Installed, String> {
    async_runtime::spawn_blocking(move || {
        app.state::<UsbTelemetry>().with_firmware_update(|| {
            let package = Package::parse(&firmware)?;
            #[cfg(windows)]
            return windows::install(package, port_name, recovery_uid, on_progress);
            #[cfg(not(windows))]
            {
                let _ = (package, port_name, recovery_uid, on_progress);
                Err("Station firmware update is available on Windows".into())
            }
        })
    })
    .await
    .map_err(|error| error.to_string())?
}

#[cfg(windows)]
mod windows {
    use std::io::{BufRead, BufReader, ErrorKind, Write};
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
    const REBOOT: u8 = 7;

    struct CdcInfo {
        uid: String,
        version: u32,
        rearm: bool,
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

    fn cdc_line(
        port: &mut BufReader<Box<dyn SerialPort>>,
        prefix: &str,
        timeout: Duration,
    ) -> Result<String, String> {
        let deadline = Instant::now() + timeout;
        let mut bytes = Vec::with_capacity(256);
        let mut discard = false;
        while Instant::now() < deadline {
            let input = match port.fill_buf() {
                Ok([]) => return Err("CDC disconnected".into()),
                Ok(input) => input,
                Err(error)
                    if matches!(error.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock) =>
                {
                    continue
                }
                Err(error) => return Err(format!("CDC read failed: {error}")),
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
                        .map_err(|_| "Invalid update response from CDC".into());
                }
                bytes.clear();
                discard = false;
            }
        }
        Err(format!("CDC did not return {prefix}"))
    }

    fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
        line.split_ascii_whitespace()
            .filter_map(|item| item.split_once('='))
            .find_map(|(name, value)| (name == key).then_some(value))
    }

    fn identify(port: &mut BufReader<Box<dyn SerialPort>>) -> Result<CdcInfo, String> {
        for _ in 0..3 {
            port.get_mut()
                .write_all(b"\nGET_INFO\n")
                .map_err(|error| error.to_string())?;
            let Ok(info) = cdc_line(port, "t210_update info ", Duration::from_millis(750)) else {
                continue;
            };
            let model = field(&info, "model").and_then(|value| u32::from_str_radix(value, 16).ok());
            let hw = field(&info, "hw_rev").and_then(|value| value.parse().ok());
            if model != Some(MODEL) || hw != Some(HW_REV) {
                return Err("Station model or hardware revision does not match the package".into());
            }
            let uid = field(&info, "uid")
                .filter(|uid| valid_uid(uid))
                .ok_or("Station serial number is invalid")?;
            let version = field(&info, "fw")
                .and_then(|value| value.parse().ok())
                .ok_or("Station version is invalid")?;
            let rearm = match field(&info, "rearm") {
                Some("1") => true,
                Some("0") => false,
                _ => return Err("Station heater rearm state is invalid".into()),
            };
            return Ok(CdcInfo {
                uid: uid.to_ascii_uppercase(),
                version,
                rearm,
            });
        }
        Err(
            "Station did not reply to GET_INFO. Check the COM port and firmware update support."
                .into(),
        )
    }

    fn wait_for<T>(
        description: &str,
        mut find: impl FnMut() -> Result<Option<T>, String>,
    ) -> Result<T, String> {
        let deadline = Instant::now() + Duration::from_secs(15);
        while Instant::now() < deadline {
            if let Some(value) = find()? {
                return Ok(value);
            }
            thread::sleep(Duration::from_millis(150));
        }
        Err(format!("Timed out waiting for {description}"))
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

    pub(super) fn install(
        package: Package<'_>,
        port_name: Option<String>,
        recovery_uid: Option<String>,
        on_progress: Channel<Progress>,
    ) -> Result<Installed, String> {
        let progress = |phase, written, uid: Option<&str>| {
            let _ = on_progress.send(Progress {
                phase,
                written,
                total: package.image.len(),
                uid: uid.map(str::to_owned),
            });
        };
        progress(Phase::Checking, 0, None);
        let uid = match (port_name, recovery_uid) {
            (Some(name), None) => {
                if !name
                    .strip_prefix("COM")
                    .and_then(|number| number.parse::<u32>().ok())
                    .is_some_and(|number| number > 0)
                {
                    return Err("Select the station's COM port".into());
                }
                let mut cdc = serial(&name)?;
                let info = identify(&mut cdc)?;
                progress(Phase::Switching, 0, Some(&info.uid));
                cdc.get_mut()
                    .write_all(format!("ENTER_BOOTLOADER {}\n", info.uid).as_bytes())
                    .map_err(|error| error.to_string())?;
                let ready = cdc_line(&mut cdc, "t210_update ready ", Duration::from_secs(2))?;
                if field(&ready, "uid") != Some(info.uid.as_str())
                    || field(&ready, "heater") != Some("off")
                {
                    return Err(
                        "Station did not confirm heater OFF before entering firmware update".into(),
                    );
                }
                info.uid
            }
            (None, Some(uid)) if valid_uid(&uid) => uid.to_ascii_uppercase(),
            _ => {
                return Err(
                    "Select a COM port or enter the serial number of a station in recovery".into(),
                )
            }
        };
        progress(Phase::WaitingForHid, 0, Some(&uid));
        let mut transfer = Transfer {
            device: bootloader(&uid)?,
            sequence: 0,
        };
        let (_, info) = transfer.exchange(INFO, 0, &[])?;
        if info.len() != 20
            || [
                word(&info, 0),
                word(&info, 4),
                word(&info, 8),
                word(&info, 12),
                word(&info, 16),
            ] != [1, MODEL, HW_REV, APP_BASE, CAPACITY as u32]
        {
            return Err(
                "Bootloader protocol, target, or Flash layout does not match the package".into(),
            );
        }
        progress(Phase::Writing, 0, Some(&uid));
        transfer.exchange(BEGIN, 0, package.header)?;
        for (index, data) in package.image.chunks(PAYLOAD).enumerate() {
            let offset = index * PAYLOAD;
            write_chunk(offset, data, |opcode, offset, data| {
                transfer.exchange(opcode, offset, data)
            })?;
            if index % 16 == 0 {
                progress(Phase::Writing, offset + data.len(), Some(&uid));
            }
        }
        progress(Phase::Verifying, package.image.len(), Some(&uid));
        transfer.exchange(END, 0, &[])?;
        progress(Phase::Reconnecting, package.image.len(), Some(&uid));
        transfer.exchange(REBOOT, 0, &[])?;
        drop(transfer);
        let (port_name, info) = wait_for("the updated station on CDC", || {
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
                if let Ok(info) = serial(&port.port_name).and_then(|mut port| identify(&mut port)) {
                    if info.uid == uid {
                        return Ok(Some((port.port_name, info)));
                    }
                }
            }
            Ok(None)
        })?;
        if info.version != package.version || !info.rearm {
            return Err(
                "Station returned an unexpected firmware version or heater rearm state".into(),
            );
        }
        Ok(Installed {
            uid,
            version: info.version,
            port_name,
        })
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
}

#[cfg(test)]
mod tests {
    use super::*;

    fn package(reset: u32) -> Vec<u8> {
        let image: Vec<_> = [0x2000_5000, reset, 0xBEEF]
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect();
        let mut bytes = MAGIC.to_vec();
        for word in [
            MODEL,
            HW_REV,
            42,
            image.len() as u32,
            crc32fast::hash(&image),
        ] {
            bytes.extend(word.to_le_bytes());
        }
        bytes.extend(image);
        bytes
    }

    #[test]
    fn validates_the_crc_and_relocated_vectors() {
        let mut bytes = package(APP_BASE + 9);
        assert_eq!(Package::parse(&bytes).unwrap().version, 42);
        *bytes.last_mut().unwrap() ^= 1;
        assert!(Package::parse(&bytes).is_err());
        assert!(Package::parse(&package(0x0800_0009)).is_err());
    }
}

use serde::Serialize;

// Older firmware reports use a 640-byte buffer.
const MAX_LINE_BYTES: usize = 640;

#[cfg(debug_assertions)]
static TRACE_USB_FRAMES: std::sync::LazyLock<bool> =
    std::sync::LazyLock::new(|| std::env::var("T210_USB_DEBUG").as_deref() == Ok("1"));

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum UsbOperatingMode {
    BootSafe,
    SelfTest,
    Disabled,
    Run,
    Sleep,
    Fault,
}

#[derive(Debug, PartialEq)]
pub(crate) enum UsbFrame {
    DeviceInfo(UsbDeviceInfo),
    Diagnostic(UsbDiagnosticFrame),
    Ui {
        id: UsbFrameId,
        telemetry: UsbUiTelemetry,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct UsbFrameId {
    pub(crate) frame: u32,
    pub(crate) snapshot_us: u32,
    pub(crate) sample_us: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum UsbProfile {
    Off,
    Bench,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum UsbSession {
    Off,
    Idle,
    Run,
    Sleep,
    Fault,
    Locked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UsbRuntimeStatus {
    pub(crate) profile: UsbProfile,
    pub(crate) session: UsbSession,
    heat_allowed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub(crate) enum StationModel {
    T210,
    T115,
    T245,
    T12,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct UsbDeviceInfo {
    model: StationModel,
    protocol: u8,
    firmware: Option<String>,
    cal: Option<String>,
    ver: Option<String>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct UsbDiagnosticFrame {
    pub(crate) id: UsbFrameId,
    pub(crate) mode: Option<UsbOperatingMode>,
    pub(crate) runtime: Option<UsbRuntimeStatus>,
    pub(crate) readings: Option<UsbReadings>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct UsbReadings {
    pub(crate) pa0_mean: Option<f64>,
    pub(crate) supply_estimate_volts: Option<f64>,
    pub(crate) ntc_estimate_c: Option<f64>,
    pub(crate) tip_temperature_c: Option<f64>,
    pub(crate) heater_duty_percent: Option<f64>,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UsbUiTelemetry {
    pub(crate) setpoint_c: i32,
    pub(crate) actual_temp_c: Option<i32>,
    pub(crate) standby_state: Option<bool>,
    pub(crate) standby_time_sec: u32,
    pub(crate) standby_temp_c: i32,
    pub(crate) buzzer_state: bool,
    pub(crate) power_mode: bool,
    pub(crate) tip_condition: Option<u32>,
    pub(crate) memory: [i32; 5],
    pub(crate) condition: u32,
    pub(crate) state_text: String,
    pub(crate) duty_percent: Option<f64>,
}

#[derive(Default)]
pub(crate) struct FrameDecoder {
    line: Vec<u8>,
    discarding: bool,
}

impl FrameDecoder {
    pub(crate) fn push(&mut self, byte: u8) -> Option<UsbFrame> {
        if byte == b'\n' {
            let frame = if self.discarding {
                None
            } else {
                std::str::from_utf8(&self.line).ok().and_then(parse_line)
            };
            #[cfg(debug_assertions)]
            if *TRACE_USB_FRAMES {
                if self.discarding {
                    eprintln!("[usb-frame] discarded line longer than {MAX_LINE_BYTES} bytes");
                } else {
                    eprintln!(
                        "[usb-frame] {:?} => {frame:?}",
                        String::from_utf8_lossy(&self.line)
                    );
                }
            }
            self.line.clear();
            self.discarding = false;
            return frame;
        }
        if !self.discarding {
            if self.line.len() == MAX_LINE_BYTES {
                self.line.clear();
                self.discarding = true;
            } else {
                self.line.push(byte);
            }
        }
        None
    }
}

fn parse_line(line: &str) -> Option<UsbFrame> {
    let line = line.strip_suffix('\r').unwrap_or(line);
    if let Some(fields) = line.strip_prefix("device_info ") {
        return parse_device_info(fields).map(UsbFrame::DeviceInfo);
    }
    let mut fields = line.split_ascii_whitespace().peekable();
    match fields.next()? {
        "main_off_only" => parse_diagnostic(fields).map(UsbFrame::Diagnostic),
        "t210_status" if fields.next()? == "v=2" => {
            parse_status_v2(fields).map(UsbFrame::Diagnostic)
        }
        "t210_ui" => {
            let v2 = fields.next_if_eq(&"v=2").is_some();
            parse_ui(fields, v2)
        }
        _ => None,
    }
}

fn parse_device_info(fields: &str) -> Option<UsbDeviceInfo> {
    let (mut model, mut protocol, mut firmware) = (None, None, None);
    let (mut cal, mut ver) = (None, None);
    for token in fields.split_ascii_whitespace() {
        let (key, value) = token.split_once('=')?;
        if key.is_empty() || value.is_empty() || !token.bytes().all(|byte| byte.is_ascii_graphic())
        {
            return None;
        }
        let slot = match key {
            "model" => &mut model,
            "protocol" => &mut protocol,
            "fw" => &mut firmware,
            "cal" => &mut cal,
            "ver" => &mut ver,
            _ => continue,
        };
        if slot.replace(value).is_some() {
            return None;
        }
    }
    let model = match model? {
        "T210" => StationModel::T210,
        "T115" => StationModel::T115,
        "T245" => StationModel::T245,
        "T12" => StationModel::T12,
        _ => return None,
    };
    let protocol = match protocol? {
        "1" => 1,
        _ => return None,
    };
    Some(UsbDeviceInfo {
        model,
        protocol,
        firmware: firmware.map(str::to_owned),
        cal: cal.map(str::to_owned),
        ver: ver.map(str::to_owned),
    })
}

fn parse_status_v2<'a>(mut fields: impl Iterator<Item = &'a str>) -> Option<UsbDiagnosticFrame> {
    let profile = match field(&mut fields, "profile=")? {
        "OFF" => UsbProfile::Off,
        "BENCH" => UsbProfile::Bench,
        _ => return None,
    };
    let init = field(&mut fields, "init=")?;
    let frame = field(&mut fields, "frame=")?.parse().ok()?;
    let fresh = flag(&mut fields, "fresh=")?;
    let supply = field(&mut fields, "hc_est_uV=")?;
    if fields.next()? != "ref=RAIL_EST" {
        return None;
    }
    flag(&mut fields, "sleep_raw=")?;
    flag(&mut fields, "sleep_active=")?;
    flag(&mut fields, "sleep_valid=")?;
    let id = UsbFrameId {
        frame,
        snapshot_us: field(&mut fields, "snapshot_us=")?.parse().ok()?,
        sample_us: Some(field(&mut fields, "sample_us=")?.parse().ok()?),
    };
    let clock_valid = flag(&mut fields, "clock_valid=")?;
    let heat_allowed = flag(&mut fields, "heat_allowed=")?;
    flag(&mut fields, "update_lock=")?;
    let (session, mode) = match field(&mut fields, "session=")? {
        "OFF" => (UsbSession::Off, Some(UsbOperatingMode::Disabled)),
        "IDLE" => (UsbSession::Idle, None),
        "RUN" => (UsbSession::Run, Some(UsbOperatingMode::Run)),
        "SLEEP" => (UsbSession::Sleep, Some(UsbOperatingMode::Sleep)),
        "FAULT" => (UsbSession::Fault, Some(UsbOperatingMode::Fault)),
        "LOCKED" => (UsbSession::Locked, None),
        _ => return None,
    };
    let output = field(&mut fields, "sample_output=")?;
    if !matches!(output, "LOW" | "NA") {
        return None;
    }
    let duty_ppm = field(&mut fields, "last_duty_cmd_ppm=")?
        .parse::<u32>()
        .ok()?;
    flag(&mut fields, "service_write=")?;
    if fields.next()? != "COMMISSIONING=0" {
        return None;
    }
    field(&mut fields, "NTC=")?;
    field(&mut fields, "VIN=")?;
    u32::from_str_radix(field(&mut fields, "F=")?, 16).ok()?;
    u32::from_str_radix(field(&mut fields, "I=")?, 16).ok()?;
    let mut extra = fields.peekable();

    if extra
        .peek()
        .is_some_and(|token| token.starts_with("report_skipped="))
    {
        field(&mut extra, "report_skipped=")?.parse::<u32>().ok()?;
    }

    if extra
        .peek()
        .is_some_and(|token| token.starts_with("nextion_overflow="))
    {
        field(&mut extra, "nextion_overflow=")?
            .parse::<u16>()
            .ok()?;
    }

    if extra.next().is_some() {
        return None;
    }

    let readings = if fresh && clock_valid && init == "OK" && output == "LOW" {
        Some(UsbReadings {
            pa0_mean: None,
            supply_estimate_volts: parse_supply(supply)?,
            ntc_estimate_c: None,
            tip_temperature_c: None,
            heater_duty_percent: (profile == UsbProfile::Bench && duty_ppm <= 1_000_000)
                .then_some(f64::from(duty_ppm) / 10_000.0),
        })
    } else {
        None
    };
    Some(UsbDiagnosticFrame {
        id,
        mode,
        runtime: Some(UsbRuntimeStatus {
            profile,
            session,
            heat_allowed,
        }),
        readings,
    })
}

fn parse_diagnostic<'a>(fields: impl Iterator<Item = &'a str>) -> Option<UsbDiagnosticFrame> {
    let mut fields = fields.peekable();
    let init = field(&mut fields, "init=")?;
    let frame = field(&mut fields, "frame=")?.parse().ok()?;
    let fresh = flag(&mut fields, "fresh=")?;
    let pa0 = if fields
        .peek()
        .is_some_and(|field| field.starts_with("pa0_mean="))
    {
        let pa0 = field(&mut fields, "pa0_mean=")?;
        field(&mut fields, "pa2_mean=")?;
        field(&mut fields, "pb1_mean=")?;
        Some(pa0)
    } else {
        None
    };
    let supply = field(&mut fields, "hc_est_uV=")?;
    if fields.next()? != "ref=RAIL_EST" {
        return None;
    }
    let ntc = if pa0.is_some() {
        let ntc = field(&mut fields, "ntc_ref_est_C=")?;
        if fields.next()? != "ntc_ref=RATIOMETRIC_ASSUMED" {
            return None;
        }
        Some(ntc)
    } else {
        None
    };
    flag(&mut fields, "sleep_raw=")?;
    flag(&mut fields, "sleep_active=")?;
    flag(&mut fields, "sleep_valid=")?;
    if fields.next()? != "heater_cmd=LOW" || fields.next()? != "scheduler=UNBOUND" {
        return None;
    }
    let snapshot_us = field(&mut fields, "snapshot_us=")?.parse().ok()?;
    let id = UsbFrameId {
        frame,
        snapshot_us,
        sample_us: None,
    };
    field(&mut fields, "sample_us=")?.parse::<u32>().ok()?;
    let clock_valid = flag(&mut fields, "clock_valid=")?;

    // Require the complete diagnostics suffix so a truncated or ABORTED line
    // cannot publish readings even when all of the numeric fields arrived.
    let mode = match field(&mut fields, "MODE=")? {
        "BOOT" if fields.next_if_eq(&"SAFE").is_some() => Some(UsbOperatingMode::BootSafe),
        "SELF" if fields.next_if_eq(&"TEST").is_some() => Some(UsbOperatingMode::SelfTest),
        "DISABLED" => Some(UsbOperatingMode::Disabled),
        "RUN" => Some(UsbOperatingMode::Run),
        "SLEEP" => Some(UsbOperatingMode::Sleep),
        "FAULT" => Some(UsbOperatingMode::Fault),
        _ => None,
    };
    field(&mut fields, "COMMISSIONING=")?;
    let calibration = field(&mut fields, "CAL=")?;
    let temperature = field(&mut fields, "TEMP_C=")?;
    if fields.next()? != "DUTY" {
        return None;
    }
    let duty = field(&mut fields, "%=")?;
    for key in [
        "NTC_REQUIRED=",
        "NTC=",
        "NTC_C=",
        "VIN_REQUIRED=",
        "VIN=",
        "VIN_V=",
        "CJC_C=",
        "AUX_PROTECTION=",
    ] {
        field(&mut fields, key)?;
    }
    u32::from_str_radix(field(&mut fields, "F=")?, 16).ok()?;
    u32::from_str_radix(field(&mut fields, "I=")?, 16).ok()?;
    if fields.next().is_some() {
        return None;
    }
    if !fresh || !clock_valid || init != "OK" {
        return Some(UsbDiagnosticFrame {
            id,
            mode,
            runtime: None,
            readings: None,
        });
    }

    let pa0_mean = pa0.map(str::parse::<f64>).transpose().ok()?;
    if pa0_mean.is_some_and(|value| !(0.0..=4095.0).contains(&value)) {
        return None;
    }
    let supply_estimate_volts = parse_supply(supply)?;
    let ntc_estimate_c = match ntc {
        None | Some("N/A") => None,
        Some(value) => Some(
            value
                .parse::<f64>()
                .ok()
                .filter(|value| value.is_finite())?,
        ),
    };

    let tip_temperature_c = if calibration == "VALID" {
        temperature
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite())
    } else {
        None
    };
    let heater_duty_percent = duty
        .parse::<f64>()
        .ok()
        .filter(|value| (0.0..=100.0).contains(value));

    Some(UsbDiagnosticFrame {
        id,
        mode,
        runtime: None,
        readings: Some(UsbReadings {
            pa0_mean,
            supply_estimate_volts,
            ntc_estimate_c,
            tip_temperature_c,
            heater_duty_percent,
        }),
    })
}

fn parse_supply(value: &str) -> Option<Option<f64>> {
    if value == "NA" {
        return Some(None);
    }
    Some(Some(f64::from(value.parse::<u32>().ok()?) / 1_000_000.0))
}

fn parse_ui<'a>(fields: impl Iterator<Item = &'a str>, v2: bool) -> Option<UsbFrame> {
    let mut fields = fields.peekable();
    let id = UsbFrameId {
        frame: field(&mut fields, "frame=")?.parse().ok()?,
        snapshot_us: field(&mut fields, "snapshot_us=")?.parse().ok()?,
        sample_us: if v2 {
            Some(field(&mut fields, "sample_us=")?.parse().ok()?)
        } else {
            None
        },
    };
    let setpoint_c = field(&mut fields, "setpoint=")?.parse().ok()?;
    let actual_temp_c = match field(&mut fields, "actual_temp=")? {
        "N/A" | "OVR" => None,
        value => Some(value.parse().ok()?),
    };
    let standby_state = if fields
        .peek()
        .is_some_and(|field| field.starts_with("standby_state="))
    {
        Some(flag(&mut fields, "standby_state=")?)
    } else {
        None
    };
    let standby_time_sec = field(&mut fields, "standby_time=")?.parse().ok()?;
    let standby_temp_c = field(&mut fields, "standby_temp=")?.parse().ok()?;
    let buzzer_state = flag(&mut fields, "buzzer_state=")?;
    let power_mode = flag(&mut fields, "power_mode=")?;
    let tip_condition = if fields
        .peek()
        .is_some_and(|field| field.starts_with("tip_condition="))
    {
        Some(field(&mut fields, "tip_condition=")?.parse().ok()?)
    } else {
        None
    };
    let mut memory = [0; 5];
    let mut slots = field(&mut fields, "memory=")?.split(',');
    for slot in &mut memory {
        *slot = slots.next()?.parse().ok()?;
    }
    if slots.next().is_some() {
        return None;
    }
    let condition = field(&mut fields, "condition=")?.parse().ok()?;
    let state_text = field(&mut fields, "stateText=")?;
    let duty_percent = match field(&mut fields, "duty=")? {
        "N/A" => None,
        value => Some(
            value
                .parse()
                .ok()
                .filter(|duty| (0.0..=100.0).contains(duty))?,
        ),
    };
    if fields.next().is_some() {
        return None;
    }

    Some(UsbFrame::Ui {
        id,
        telemetry: UsbUiTelemetry {
            setpoint_c,
            actual_temp_c,
            standby_state,
            standby_time_sec,
            standby_temp_c,
            buzzer_state,
            power_mode,
            tip_condition,
            memory,
            condition,
            state_text: state_text.to_owned(),
            duty_percent,
        },
    })
}

fn field<'a>(fields: &mut impl Iterator<Item = &'a str>, key: &str) -> Option<&'a str> {
    let value = fields.next()?.strip_prefix(key)?;
    (!value.is_empty()).then_some(value)
}

fn flag<'a>(fields: &mut impl Iterator<Item = &'a str>, key: &str) -> Option<bool> {
    match field(fields, key)? {
        "0" => Some(false),
        "1" => Some(true),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOST_REPORTS: &str = include_str!("../tests/fixtures/main_off_only.host.txt");
    const LEGACY_CAPTURE: &str = include_str!("../tests/fixtures/legacy_usb_com4.txt");

    fn decode(decoder: &mut FrameDecoder, bytes: &[u8]) -> Vec<UsbFrame> {
        bytes
            .iter()
            .filter_map(|&byte| decoder.push(byte))
            .collect()
    }

    fn fresh_report() -> &'static str {
        HOST_REPORTS.lines().next().unwrap()
    }

    #[test]
    fn accepts_status_v2_with_or_without_report_counters() {
        let report = include_str!("../tests/fixtures/t210_usb_v2.com4.txt")
            .lines()
            .find(|line| line.starts_with("t210_status v=2 "))
            .unwrap();
        assert!(report.ends_with(" I=0"));
        let original = parse_line(report);
        assert!(matches!(original, Some(UsbFrame::Diagnostic(_))));

        let with_counters = format!("{report} report_skipped=3 nextion_overflow=1");
        assert_eq!(parse_line(&with_counters), original);

        for invalid in [
            " report_skipped=invalid nextion_overflow=1",
            " report_skipped=3 nextion_overflow=65536",
        ] {
            assert_eq!(parse_line(&format!("{report}{invalid}")), None);
        }
    }

    fn expected_sample() -> UsbDiagnosticFrame {
        UsbDiagnosticFrame {
            id: UsbFrameId {
                frame: 1,
                snapshot_us: 201000,
                sample_us: None,
            },
            mode: Some(UsbOperatingMode::Disabled),
            runtime: None,
            readings: Some(UsbReadings {
                pa0_mean: Some(54.0),
                supply_estimate_volts: Some(24.316715),
                ntc_estimate_c: Some(35.0),
                tip_temperature_c: None,
                heater_duty_percent: None,
            }),
        }
    }

    #[test]
    fn decodes_device_info_and_telemetry_across_serial_reads() {
        let wire = format!(
            "device_info model=T210 protocol=1 fw=11 cal=Nepto ver=1\r\n{}\r\n",
            fresh_report()
        );
        let mut decoder = FrameDecoder::default();
        let frames: Vec<_> = wire
            .as_bytes()
            .chunks(17)
            .flat_map(|chunk| decode(&mut decoder, chunk))
            .collect();
        assert_eq!(
            frames,
            [
                UsbFrame::DeviceInfo(UsbDeviceInfo {
                    model: StationModel::T210,
                    protocol: 1,
                    firmware: Some("11".into()),
                    cal: Some("Nepto".into()),
                    ver: Some("1".into()),
                }),
                UsbFrame::Diagnostic(expected_sample()),
            ]
        );
    }

    #[test]
    fn checks_device_info_model_protocol_and_frame_completeness() {
        for (code, model) in [
            ("T210", StationModel::T210),
            ("T115", StationModel::T115),
            ("T245", StationModel::T245),
            ("T12", StationModel::T12),
        ] {
            assert_eq!(
                parse_line(&format!("device_info model={code} protocol=1")),
                Some(UsbFrame::DeviceInfo(UsbDeviceInfo {
                    model,
                    protocol: 1,
                    firmware: None,
                    cal: None,
                    ver: None,
                }))
            );
        }
        for firmware in ["1000", "bench", "bench_service", "diagnostic_off"] {
            assert_eq!(
                parse_line(&format!(
                    "device_info fw={firmware} protocol=1 extra=value model=T210"
                )),
                Some(UsbFrame::DeviceInfo(UsbDeviceInfo {
                    model: StationModel::T210,
                    protocol: 1,
                    firmware: Some(firmware.into()),
                    cal: None,
                    ver: None,
                }))
            );
        }
        for invalid in [
            " device_info model=T210 protocol=1 fw=9",
            "device_info model=T999 protocol=1",
            "device_info model=T210",
            "device_info model=T210 protocol=2",
            "device_info model=T210 protocol=1 fw=",
            "device_info model=T210 protocol=1 fw=9 fw=1000",
            "device_info model=T210 protocol=1 cal=Nepto cal=Other",
            "device_info model=T210 protocol=1 ver=1 ver=2",
            "device_info model=T210 protocol=1 fw=versié",
            "device_info model=T210 protocol=1 fw=t210_full_tuning_ref109 ABORTED",
        ] {
            assert_eq!(parse_line(invalid), None, "{invalid}");
        }
    }

    #[test]
    fn decodes_firmware_reports_split_across_reads() {
        let wire = HOST_REPORTS.lines().collect::<Vec<_>>().join("\r\n") + "\r\n";
        let mut decoder = FrameDecoder::default();
        let frames: Vec<_> = wire
            .as_bytes()
            .chunks(17)
            .flat_map(|chunk| decode(&mut decoder, chunk))
            .collect();
        assert_eq!(
            frames,
            [
                UsbFrame::Diagnostic(expected_sample()),
                UsbFrame::Diagnostic(UsbDiagnosticFrame {
                    id: UsbFrameId {
                        frame: 2,
                        snapshot_us: 202100,
                        sample_us: None,
                    },
                    mode: Some(UsbOperatingMode::Fault),
                    runtime: None,
                    readings: None,
                }),
            ]
        );
    }

    #[test]
    fn truncated_line_does_not_publish_partial_values() {
        let report = fresh_report();
        let mut decoder = FrameDecoder::default();
        assert!(decode(&mut decoder, report.as_bytes()).is_empty());
        assert_eq!(
            decoder.push(b'\n'),
            Some(UsbFrame::Diagnostic(expected_sample()))
        );

        let truncated = report.split_once(" MODE=").unwrap().0;
        assert!(decode(&mut decoder, format!("{truncated}\r\n").as_bytes()).is_empty());
        assert_eq!(
            parse_line(report),
            Some(UsbFrame::Diagnostic(expected_sample()))
        );
    }

    #[test]
    fn decodes_boot_and_self_test_modes() {
        let mut decoder = FrameDecoder::default();
        for (label, mode) in [
            ("BOOT SAFE", UsbOperatingMode::BootSafe),
            ("SELF TEST", UsbOperatingMode::SelfTest),
        ] {
            let report = fresh_report().replace("MODE=DISABLED", &format!("MODE={label}"));
            let stale = report.replace("fresh=1", "fresh=0");
            let wire = format!("{report}\r\n{stale}\r\n");
            assert_eq!(
                decode(&mut decoder, wire.as_bytes()),
                [
                    UsbFrame::Diagnostic(UsbDiagnosticFrame {
                        mode: Some(mode),
                        ..expected_sample()
                    }),
                    UsbFrame::Diagnostic(UsbDiagnosticFrame {
                        id: expected_sample().id,
                        mode: Some(mode),
                        runtime: None,
                        readings: None,
                    }),
                ]
            );
            assert!(parse_line(&format!("{report} ABORTED")).is_none());
        }
    }

    #[test]
    fn aborted_lines_are_discarded_even_with_all_values_present() {
        let mut decoder = FrameDecoder::default();
        let aborted = HOST_REPORTS.lines().nth(1).unwrap();
        assert!(decode(&mut decoder, format!("{aborted}\r\n").as_bytes()).is_empty());
        assert!(parse_line(&format!("{} ABORTED", fresh_report())).is_none());
    }

    #[test]
    fn stale_frames_cannot_publish_values_and_zero_is_valid() {
        let report = fresh_report();
        for status in ["fresh=1", "clock_valid=1"] {
            assert_eq!(
                parse_line(&report.replace(status, &status.replace('1', "0"))),
                Some(UsbFrame::Diagnostic(UsbDiagnosticFrame {
                    id: expected_sample().id,
                    mode: Some(UsbOperatingMode::Disabled),
                    runtime: None,
                    readings: None,
                }))
            );
        }
        let zero = report
            .replace("pa0_mean=54.000", "pa0_mean=0.000")
            .replace("hc_est_uV=24316715", "hc_est_uV=NA")
            .replace("ntc_ref_est_C=35.0", "ntc_ref_est_C=N/A");
        assert_eq!(
            parse_line(&zero),
            Some(UsbFrame::Diagnostic(UsbDiagnosticFrame {
                id: expected_sample().id,
                mode: Some(UsbOperatingMode::Disabled),
                runtime: None,
                readings: Some(UsbReadings {
                    pa0_mean: Some(0.0),
                    supply_estimate_volts: None,
                    ntc_estimate_c: None,
                    tip_temperature_c: None,
                    heater_duty_percent: None,
                }),
            }))
        );
    }

    #[test]
    fn publishes_valid_thermal_readings_including_zero_duty() {
        let report = fresh_report()
            .replace("MODE=DISABLED", "MODE=RUN")
            .replace("CAL=UNKNOWN", "CAL=VALID")
            .replace("TEMP_C=N/A", "TEMP_C=321.5")
            .replace("%=N/A", "%=0.0");
        let UsbFrame::Diagnostic(frame) = parse_line(&report).unwrap() else {
            panic!("expected a diagnostic frame");
        };
        assert_eq!(frame.mode, Some(UsbOperatingMode::Run));
        let readings = frame.readings.unwrap();
        assert_eq!(readings.tip_temperature_c, Some(321.5));
        assert_eq!(readings.heater_duty_percent, Some(0.0));

        for invalid_temperature in [
            report.replace("CAL=VALID", "CAL=INVALID"),
            report.replace("TEMP_C=321.5", "TEMP_C=NaN"),
        ] {
            let invalid = invalid_temperature.replace("%=0.0", "%=101.0");
            let UsbFrame::Diagnostic(frame) = parse_line(&invalid).unwrap() else {
                panic!("expected a diagnostic frame");
            };
            let readings = frame.readings.unwrap();
            assert_eq!(readings.pa0_mean, Some(54.0));
            assert_eq!(readings.tip_temperature_c, None);
            assert_eq!(readings.heater_duty_percent, None);
        }
    }

    #[test]
    fn decoder_recovers_from_legacy_csv_and_overlong_lines() {
        let mut decoder = FrameDecoder::default();
        assert!(decode(&mut decoder, LEGACY_CAPTURE.as_bytes()).is_empty());
        assert!(decode(&mut decoder, &vec![b'x'; MAX_LINE_BYTES + 1]).is_empty());
        let report = format!("{}\n", fresh_report());
        assert!(decode(&mut decoder, report.as_bytes()).is_empty());
        assert_eq!(
            decode(&mut decoder, report.as_bytes()),
            [UsbFrame::Diagnostic(expected_sample())]
        );
    }

    #[test]
    fn parses_optional_standby_setting_from_device_ui_frame() {
        let captured = concat!(
            "t210_ui frame=324 snapshot_us=37927472 setpoint=100 actual_temp=38 ",
            "standby_state=1 standby_time=30 standby_temp=100 buzzer_state=1 power_mode=1 ",
            "memory=100,200,300,400,450 condition=8 stateText=SLP duty=0",
        );

        for (field, expected) in [
            ("standby_state=1 ", Some(true)),
            ("standby_state=0 ", Some(false)),
            ("", None),
        ] {
            let report = captured.replace("standby_state=1 ", field);
            let UsbFrame::Ui { telemetry, .. } = parse_line(&report).unwrap() else {
                panic!("expected a UI frame");
            };
            assert_eq!(telemetry.standby_state, expected);
            assert_eq!(telemetry.condition, 8);
            assert_eq!(telemetry.standby_time_sec, 30);
            assert_eq!(
                serde_json::to_value(telemetry).unwrap()["standbyState"],
                serde_json::json!(expected),
            );
        }

        assert!(parse_line(&captured.replace("standby_state=1", "standby_state=2")).is_none());
    }

    #[test]
    fn rejects_incomplete_or_malformed_ui_lines_and_recovers() {
        let ui = include_str!("../tests/fixtures/t210_ui.com4.txt")
            .lines()
            .nth(1)
            .unwrap();
        let mut decoder = FrameDecoder::default();
        let truncated = ui.split_once(" duty=").unwrap().0;
        for malformed in [
            truncated.to_owned(),
            format!("{truncated} ABORTED"),
            format!("{ui} ABORTED"),
            ui.replace("100,200,300,400,450", "100,200,300,400"),
            ui.replace("100,200,300,400,450", "100,200,300,400,450,0"),
            ui.replace("duty=52", "duty=101"),
            ui.replace("duty=52", "duty=NaN"),
        ] {
            assert!(decode(&mut decoder, format!("{malformed}\n").as_bytes()).is_empty());
        }

        for line_ending in ["\n", "\r\n"] {
            let padding = MAX_LINE_BYTES - ui.len() + 1 - line_ending.len();
            let at_limit = format!("{ui}{}{line_ending}", " ".repeat(padding));
            let over_limit = format!(" {at_limit}");
            assert!(decode(&mut decoder, over_limit.as_bytes()).is_empty());
            assert!(matches!(
                decode(&mut decoder, at_limit.as_bytes()).as_slice(),
                [UsbFrame::Ui { .. }]
            ));
        }
    }
}

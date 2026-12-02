// app_measurements.cpp only transmits reports that fit its 640-byte buffer.
const MAX_LINE_BYTES: usize = 640;

#[derive(Debug, PartialEq)]
pub(crate) enum UsbFrame {
    Fresh {
        pa0_mean: f64,
        supply_estimate_volts: Option<f64>,
        ntc_estimate_c: Option<f64>,
    },
    Stale,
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
    let mut fields = line.split_ascii_whitespace();
    if fields.next()? != "main_off_only" {
        return None;
    }
    let init = field(&mut fields, "init=")?;
    field(&mut fields, "frame=")?.parse::<u32>().ok()?;
    let fresh = flag(&mut fields, "fresh=")?;
    let pa0 = field(&mut fields, "pa0_mean=")?;
    field(&mut fields, "pa2_mean=")?;
    field(&mut fields, "pb1_mean=")?;
    let supply = field(&mut fields, "hc_est_uV=")?;
    if fields.next()? != "ref=RAIL_EST" {
        return None;
    }
    let ntc = field(&mut fields, "ntc_ref_est_C=")?;
    if fields.next()? != "ntc_ref=RATIOMETRIC_ASSUMED" {
        return None;
    }
    flag(&mut fields, "sleep_raw=")?;
    flag(&mut fields, "sleep_active=")?;
    flag(&mut fields, "sleep_valid=")?;
    if fields.next()? != "heater_cmd=LOW" || fields.next()? != "scheduler=UNBOUND" {
        return None;
    }
    field(&mut fields, "snapshot_us=")?.parse::<u32>().ok()?;
    field(&mut fields, "sample_us=")?.parse::<u32>().ok()?;
    let clock_valid = flag(&mut fields, "clock_valid=")?;

    // Require the complete diagnostics suffix so a truncated or ABORTED line
    // cannot publish readings even when all of the numeric fields arrived.
    for key in ["MODE=", "COMMISSIONING=", "CAL=", "TEMP_C="] {
        field(&mut fields, key)?;
    }
    if fields.next()? != "DUTY" {
        return None;
    }
    for key in [
        "%=",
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
        return Some(UsbFrame::Stale);
    }

    let pa0_mean = pa0.parse::<f64>().ok()?;
    if !(0.0..=4095.0).contains(&pa0_mean) {
        return None;
    }
    let supply_estimate_volts = if supply == "NA" {
        None
    } else {
        Some(f64::from(supply.parse::<u32>().ok()?) / 1_000_000.0)
    };
    let ntc_estimate_c = if ntc == "N/A" {
        None
    } else {
        Some(ntc.parse::<f64>().ok().filter(|value| value.is_finite())?)
    };

    Some(UsbFrame::Fresh {
        pa0_mean,
        supply_estimate_volts,
        ntc_estimate_c,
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

    fn expected_sample() -> UsbFrame {
        UsbFrame::Fresh {
            pa0_mean: 54.0,
            supply_estimate_volts: Some(24.316715),
            ntc_estimate_c: Some(35.0),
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
        assert_eq!(frames, [expected_sample(), UsbFrame::Stale]);
    }

    #[test]
    fn truncated_line_does_not_publish_partial_values() {
        let report = fresh_report();
        let mut decoder = FrameDecoder::default();
        assert!(decode(&mut decoder, report.as_bytes()).is_empty());
        assert_eq!(decoder.push(b'\n'), Some(expected_sample()));

        let truncated = report.split_once(" MODE=").unwrap().0;
        assert!(decode(&mut decoder, format!("{truncated}\r\n").as_bytes()).is_empty());
        assert_eq!(parse_line(report), Some(expected_sample()));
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
                Some(UsbFrame::Stale)
            );
        }
        let zero = report
            .replace("pa0_mean=54.000", "pa0_mean=0.000")
            .replace("hc_est_uV=24316715", "hc_est_uV=NA")
            .replace("ntc_ref_est_C=35.0", "ntc_ref_est_C=N/A");
        assert_eq!(
            parse_line(&zero),
            Some(UsbFrame::Fresh {
                pa0_mean: 0.0,
                supply_estimate_volts: None,
                ntc_estimate_c: None,
            })
        );
    }

    #[test]
    fn decoder_recovers_from_legacy_csv_and_overlong_lines() {
        let mut decoder = FrameDecoder::default();
        assert!(decode(&mut decoder, LEGACY_CAPTURE.as_bytes()).is_empty());
        assert!(decode(&mut decoder, &vec![b'x'; MAX_LINE_BYTES + 1]).is_empty());
        let report = format!("{}\n", fresh_report());
        assert!(decode(&mut decoder, report.as_bytes()).is_empty());
        assert_eq!(decode(&mut decoder, report.as_bytes()), [expected_sample()]);
    }
}

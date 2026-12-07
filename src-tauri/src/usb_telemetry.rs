use std::{
    io,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc, Mutex,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use serde::Serialize;
use serialport::{SerialPort, SerialPortInfo, SerialPortType, UsbPortInfo};
use tauri::{async_runtime, ipc::Channel, AppHandle, Manager};

use crate::usb_frame::{
    FrameDecoder, UsbDiagnosticFrame, UsbFrame, UsbFrameId, UsbOperatingMode, UsbUiTelemetry,
};

const BAUD_RATE: u32 = 115_200;
const READ_TIMEOUT: Duration = Duration::from_millis(100);
const UI_PAIR_WAIT: Duration = Duration::from_millis(100);
const STALE_AFTER: Duration = Duration::from_secs(1);
const RETRY_INTERVAL: Duration = Duration::from_secs(1);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UsbPort {
    port_name: String,
    device_name: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
enum UsbState {
    Waiting,
    Live,
    Stale,
    Reconnecting,
    Disconnected,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UsbTelemetryEvent {
    timestamp_ms: u64,
    state: UsbState,
    mode: Option<UsbOperatingMode>,
    pa0_mean: Option<f64>,
    supply_estimate_volts: Option<f64>,
    ntc_estimate_c: Option<f64>,
    tip_temperature_c: Option<f64>,
    heater_duty_percent: Option<f64>,
    ui: Option<UsbUiTelemetry>,
    error: Option<String>,
}

impl UsbTelemetryEvent {
    fn status(elapsed: Duration, state: UsbState) -> Self {
        Self {
            timestamp_ms: elapsed.as_millis() as u64,
            state,
            mode: None,
            pa0_mean: None,
            supply_estimate_volts: None,
            ntc_estimate_c: None,
            tip_temperature_c: None,
            heater_duty_percent: None,
            ui: None,
            error: None,
        }
    }
}

// Each serial worker owns its decoder and pending pair for one connection.
struct UsbReports {
    diagnostic: Option<(Duration, UsbDiagnosticFrame)>,
    ui: Option<(Duration, UsbFrameId, UsbUiTelemetry)>,
    last_id: Option<UsbFrameId>,
    stale_at: Option<Duration>,
}

impl Default for UsbReports {
    fn default() -> Self {
        Self {
            diagnostic: None,
            ui: None,
            last_id: None,
            stale_at: Some(STALE_AFTER),
        }
    }
}

impl UsbReports {
    fn push(&mut self, frame: UsbFrame, now: Duration) -> impl Iterator<Item = UsbTelemetryEvent> {
        if self.last_id == Some(frame.id()) {
            return [None, None].into_iter().flatten();
        }

        let previous = match frame {
            UsbFrame::Diagnostic(frame) => {
                if self
                    .diagnostic
                    .as_ref()
                    .is_some_and(|(_, pending)| pending.id == frame.id)
                {
                    return [None, None].into_iter().flatten();
                }
                self.diagnostic
                    .replace((now, frame))
                    .map(|(received, frame)| self.report(frame, None, received))
            }
            UsbFrame::Ui { id, telemetry } => {
                if self.ui.as_ref().map(|(_, pending, _)| *pending) != Some(id) {
                    self.ui = Some((now, id, telemetry));
                }
                None
            }
        };
        [previous, self.take_pair()].into_iter().flatten()
    }

    fn take_pair(&mut self) -> Option<UsbTelemetryEvent> {
        let (_, diagnostic) = self.diagnostic.as_ref()?;
        let (_, id, _) = self.ui.as_ref()?;
        if diagnostic.id != *id {
            return None;
        }
        let (received, diagnostic) = self.diagnostic.take()?;
        let (_, _, ui) = self.ui.take()?;
        Some(self.report(diagnostic, Some(ui), received))
    }

    fn tick(&mut self, now: Duration) -> Option<UsbTelemetryEvent> {
        if self
            .ui
            .as_ref()
            .is_some_and(|(received, _, _)| now - *received >= UI_PAIR_WAIT)
        {
            self.ui = None;
        }
        if self
            .diagnostic
            .as_ref()
            .is_some_and(|(received, _)| now - *received >= UI_PAIR_WAIT)
        {
            let (received, diagnostic) = self.diagnostic.take()?;
            if now - received >= STALE_AFTER {
                self.last_id = Some(diagnostic.id);
                self.stale_at = None;
                return Some(UsbTelemetryEvent::status(now, UsbState::Stale));
            }
            return Some(self.report(diagnostic, None, received));
        }
        if self.stale_at.is_some_and(|deadline| now >= deadline) {
            self.stale_at = None;
            return Some(UsbTelemetryEvent::status(now, UsbState::Stale));
        }
        None
    }

    fn report(
        &mut self,
        frame: UsbDiagnosticFrame,
        mut ui: Option<UsbUiTelemetry>,
        received: Duration,
    ) -> UsbTelemetryEvent {
        self.last_id = Some(frame.id);
        self.stale_at = Some(received + STALE_AFTER);
        if let Some(readings) = frame.readings {
            return UsbTelemetryEvent {
                mode: frame.mode,
                pa0_mean: readings.pa0_mean,
                supply_estimate_volts: readings.supply_estimate_volts,
                ntc_estimate_c: readings.ntc_estimate_c,
                tip_temperature_c: readings.tip_temperature_c,
                heater_duty_percent: readings.heater_duty_percent,
                ui,
                ..UsbTelemetryEvent::status(received, UsbState::Live)
            };
        }
        if let Some(ui) = ui.as_mut() {
            ui.actual_temp_c = None;
            ui.duty_percent = None;
        }
        UsbTelemetryEvent {
            mode: frame.mode,
            ui,
            ..UsbTelemetryEvent::status(received, UsbState::Stale)
        }
    }
}

#[derive(Default)]
pub(crate) struct UsbTelemetry(Mutex<Option<Worker>>);

struct Worker {
    subscription_id: String,
    control: Arc<WorkerControl>,
    thread: Option<JoinHandle<()>>,
    on_event: Channel<UsbTelemetryEvent>,
}

struct WorkerControl {
    stop: AtomicBool,
    auto_reconnect: AtomicBool,
}

impl WorkerControl {
    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    fn retry_enabled(&self) -> bool {
        !self.stopped() && self.auto_reconnect.load(Ordering::Relaxed)
    }

    fn wait_for_retry(&self) -> bool {
        let deadline = Instant::now() + RETRY_INTERVAL;
        while self.retry_enabled() {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return true;
            }
            thread::park_timeout(remaining);
        }
        false
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.control.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            thread.thread().unpark();
            let _ = thread.join();
        }
    }
}

impl UsbTelemetry {
    pub(crate) fn with_firmware_update<T>(
        &self,
        update: impl FnOnce() -> Result<T, String>,
    ) -> Result<T, String> {
        let worker = self.0.try_lock().map_err(|_| "USB is busy")?;
        if worker.is_some() {
            return Err("Disconnect Live USB before updating the station".into());
        }
        update()
    }

    pub(crate) fn stop_all(&self) {
        if let Ok(mut worker) = self.0.lock() {
            if let Some(active) = worker.take() {
                let on_event = active.on_event.clone();
                drop(active);
                let _ = on_event.send(UsbTelemetryEvent::status(
                    Duration::ZERO,
                    UsbState::Disconnected,
                ));
            }
        }
    }

    fn connect(
        &self,
        subscription_id: String,
        port_name: String,
        auto_reconnect: bool,
        on_event: Channel<UsbTelemetryEvent>,
    ) -> Result<(), String> {
        let mut worker = self.0.lock().map_err(|_| "USB telemetry is unavailable")?;
        // Holding the lock through the join prevents two workers from opening
        // a serial handle at the same time.
        worker.take();

        let (ready_tx, ready_rx) = mpsc::sync_channel(1);
        let control = Arc::new(WorkerControl {
            stop: AtomicBool::new(false),
            auto_reconnect: AtomicBool::new(auto_reconnect),
        });
        let worker_control = Arc::clone(&control);
        let worker_events = on_event.clone();
        let thread = thread::Builder::new()
            .name("t210-usb-telemetry".into())
            .spawn(move || run_usb(&port_name, &worker_control, ready_tx, worker_events))
            .map_err(|err| format!("Could not start USB monitoring: {err}"))?;
        let new_worker = Worker {
            subscription_id,
            control,
            thread: Some(thread),
            on_event,
        };
        ready_rx
            .recv()
            .map_err(|_| "USB monitoring stopped while opening the port")??;
        *worker = Some(new_worker);
        Ok(())
    }

    fn disconnect(&self, subscription_id: &str) -> Result<(), String> {
        let mut worker = self.0.lock().map_err(|_| "USB telemetry is unavailable")?;
        if worker
            .as_ref()
            .is_some_and(|active| active.subscription_id == subscription_id)
        {
            worker.take();
        }
        Ok(())
    }

    fn set_auto_reconnect(&self, subscription_id: &str, enabled: bool) -> Result<(), String> {
        let worker = self.0.lock().map_err(|_| "USB telemetry is unavailable")?;
        if let Some(active) = worker
            .as_ref()
            .filter(|w| w.subscription_id == subscription_id)
        {
            active
                .control
                .auto_reconnect
                .store(enabled, Ordering::Relaxed);
            if let Some(thread) = &active.thread {
                thread.thread().unpark();
            }
        }
        Ok(())
    }
}

#[tauri::command]
pub(crate) async fn list_usb_ports() -> Result<Vec<UsbPort>, String> {
    async_runtime::spawn_blocking(|| {
        let ports = serialport::available_ports()
            .map_err(|err| format!("Could not list serial ports: {err}"))?;
        let mut ports: Vec<_> = ports
            .into_iter()
            .map(|port| {
                let device_name = match port.port_type {
                    SerialPortType::UsbPort(info) => info
                        .product
                        .as_deref()
                        .and_then(|product| short_usb_device_name(&port.port_name, product)),
                    _ => None,
                };
                UsbPort {
                    port_name: port.port_name,
                    device_name,
                }
            })
            .collect();
        ports.sort_unstable_by(|a, b| {
            a.port_name
                .cmp(&b.port_name)
                .then_with(|| b.device_name.is_some().cmp(&a.device_name.is_some()))
        });
        ports.dedup_by(|a, b| a.port_name == b.port_name);
        Ok(ports)
    })
    .await
    .map_err(|err| err.to_string())?
}

fn short_usb_device_name(port_name: &str, product: &str) -> Option<String> {
    let product = product.trim();
    // Windows friendly names can already end with the COM port in parentheses.
    let suffix = format!("({port_name})");
    let name = product.strip_suffix(&suffix).unwrap_or(product).trim_end();
    (!name.is_empty() && !name.eq_ignore_ascii_case(port_name)).then(|| name.to_owned())
}

#[tauri::command]
pub(crate) async fn connect_usb_telemetry(
    app: AppHandle,
    subscription_id: String,
    port_name: String,
    auto_reconnect: bool,
    on_event: Channel<UsbTelemetryEvent>,
) -> Result<(), String> {
    if cfg!(windows)
        && !port_name
            .strip_prefix("COM")
            .and_then(|number| number.parse::<u32>().ok())
            .is_some_and(|number| number > 0)
    {
        return Err("Select a valid COM port".into());
    }
    async_runtime::spawn_blocking(move || {
        app.state::<UsbTelemetry>()
            .connect(subscription_id, port_name, auto_reconnect, on_event)
    })
    .await
    .map_err(|err| err.to_string())?
}

#[tauri::command]
pub(crate) async fn disconnect_usb_telemetry(
    app: AppHandle,
    subscription_id: String,
) -> Result<(), String> {
    async_runtime::spawn_blocking(move || app.state::<UsbTelemetry>().disconnect(&subscription_id))
        .await
        .map_err(|err| err.to_string())?
}

#[tauri::command]
pub(crate) async fn set_usb_auto_reconnect(
    app: AppHandle,
    subscription_id: String,
    enabled: bool,
) -> Result<(), String> {
    async_runtime::spawn_blocking(move || {
        app.state::<UsbTelemetry>()
            .set_auto_reconnect(&subscription_id, enabled)
    })
    .await
    .map_err(|err| err.to_string())?
}

fn open_usb(port_name: &str) -> serialport::Result<Box<dyn SerialPort>> {
    let mut port = serialport::new(port_name, BAUD_RATE)
        .timeout(READ_TIMEOUT)
        .open()?;
    port.write_data_terminal_ready(true)?;
    Ok(port)
}

fn usb_identity(ports: &[SerialPortInfo], port_name: &str) -> Option<UsbPortInfo> {
    ports.iter().find_map(|port| match &port.port_type {
        SerialPortType::UsbPort(info) if port.port_name == port_name => Some(info.clone()),
        _ => None,
    })
}

fn can_reopen(ports: &[SerialPortInfo], port_name: &str, identity: Option<&UsbPortInfo>) -> bool {
    ports.iter().any(|port| {
        port.port_name == port_name
            && identity.is_none_or(|expected| match &port.port_type {
                SerialPortType::UsbPort(info) => {
                    info.vid == expected.vid
                        && info.pid == expected.pid
                        && expected
                            .serial_number
                            .as_ref()
                            .is_none_or(|serial| info.serial_number.as_ref() == Some(serial))
                }
                _ => false,
            })
    })
}

fn run_usb(
    port_name: &str,
    control: &WorkerControl,
    ready: mpsc::SyncSender<Result<(), String>>,
    on_event: Channel<UsbTelemetryEvent>,
) {
    let mut port = match open_usb(port_name) {
        Ok(port) => port,
        Err(err) => {
            let _ = ready.send(Err(format!("Could not open {port_name}: {err}")));
            return;
        }
    };
    let started = Instant::now();
    if ready.send(Ok(())).is_err() {
        return;
    }
    let identity = serialport::available_ports()
        .ok()
        .and_then(|ports| usb_identity(&ports, port_name));

    loop {
        let result = read_usb(port_name, &mut *port, control, started, &on_event);
        drop(port);
        let Err(error) = result else {
            return;
        };
        if control.stopped() {
            return;
        }
        if control.retry_enabled() {
            let mut event = UsbTelemetryEvent::status(started.elapsed(), UsbState::Reconnecting);
            event.error = Some(error.clone());
            if on_event.send(event).is_err() {
                return;
            }
            if let Some(reopened) = retry_open(control, || {
                let ports = serialport::available_ports().ok()?;
                if can_reopen(&ports, port_name, identity.as_ref()) && control.retry_enabled() {
                    open_usb(port_name).ok()
                } else {
                    None
                }
            }) {
                port = reopened;
                continue;
            }
        }
        if !control.stopped() {
            let mut event = UsbTelemetryEvent::status(started.elapsed(), UsbState::Disconnected);
            event.error = Some(error);
            let _ = on_event.send(event);
        }
        return;
    }
}

fn retry_open<T>(control: &WorkerControl, mut try_open: impl FnMut() -> Option<T>) -> Option<T> {
    while control.wait_for_retry() {
        if let Some(port) = try_open() {
            return control.retry_enabled().then_some(port);
        }
    }
    None
}

fn read_usb(
    port_name: &str,
    port: &mut dyn SerialPort,
    control: &WorkerControl,
    started: Instant,
    on_event: &Channel<UsbTelemetryEvent>,
) -> Result<(), String> {
    if control.stopped() {
        return Ok(());
    }
    let connected_at = started.elapsed();
    if on_event
        .send(UsbTelemetryEvent::status(connected_at, UsbState::Waiting))
        .is_err()
    {
        return Ok(());
    }
    let mut decoder = FrameDecoder::default();
    let mut reports = UsbReports {
        stale_at: Some(connected_at + STALE_AFTER),
        ..UsbReports::default()
    };
    let mut check_port_at = connected_at + STALE_AFTER;
    let mut buffer = [0; 1024];

    while !control.stopped() {
        let read = port.read(&mut buffer);
        if control.stopped() {
            break;
        }
        let length = match read {
            Ok(length) => length,
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) if err.kind() == io::ErrorKind::TimedOut => 0,
            Err(err) => {
                return Err(format!("{port_name} disconnected: {err}"));
            }
        };

        let now = started.elapsed();
        if length > 0 {
            check_port_at = now + STALE_AFTER;
        } else if now >= check_port_at {
            // Some drivers keep returning timeouts after the cable is removed.
            check_port_at = now + RETRY_INTERVAL;
            if serialport::available_ports()
                .is_ok_and(|ports| !ports.iter().any(|port| port.port_name == port_name))
            {
                return Err(format!("{port_name} disconnected"));
            }
        }
        if let Some(event) = reports.tick(now) {
            if on_event.send(event).is_err() {
                break;
            }
        }
        for frame in buffer[..length]
            .iter()
            .filter_map(|&byte| decoder.push(byte))
        {
            for event in reports.push(frame, now) {
                if on_event.send(event).is_err() {
                    return Ok(());
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const COM4_CAPTURE: &str = include_str!("../tests/fixtures/t210_ui.com4.txt");

    #[test]
    fn retries_the_original_port_when_it_returns_and_can_be_opened() {
        let control = WorkerControl {
            stop: AtomicBool::new(false),
            auto_reconnect: AtomicBool::new(true),
        };
        let station = UsbPortInfo {
            vid: 0x1234,
            pid: 0x5678,
            serial_number: Some("station".into()),
            manufacturer: None,
            product: None,
        };
        let other_device = UsbPortInfo {
            serial_number: Some("other".into()),
            ..station.clone()
        };
        let mut scans = [
            vec![],
            vec![SerialPortInfo {
                port_name: "COM4".into(),
                port_type: SerialPortType::UsbPort(other_device),
            }],
            vec![SerialPortInfo {
                port_name: "COM7".into(),
                port_type: SerialPortType::UsbPort(station.clone()),
            }],
            vec![SerialPortInfo {
                port_name: "COM4".into(),
                port_type: SerialPortType::UsbPort(station.clone()),
            }],
        ]
        .into_iter();
        let opened = retry_open(&control, || {
            let ports = scans
                .next()
                .expect("should open when the same port returns");
            can_reopen(&ports, "COM4", Some(&station)).then_some("COM4")
        });
        assert_eq!(opened, Some("COM4"));
        assert!(scans.next().is_none());
    }

    #[test]
    fn never_reopens_with_the_option_disabled_or_after_manual_disconnect() {
        let control = WorkerControl {
            stop: AtomicBool::new(false),
            auto_reconnect: AtomicBool::new(false),
        };
        let unexpected_open = || -> Option<()> { panic!("port must stay closed") };
        assert!(retry_open(&control, unexpected_open).is_none());

        control.auto_reconnect.store(true, Ordering::Relaxed);
        control.stop.store(true, Ordering::Relaxed);
        assert!(retry_open(&control, unexpected_open).is_none());
    }

    #[test]
    fn disabling_reconnect_during_open_discards_the_result() {
        let control = WorkerControl {
            stop: AtomicBool::new(false),
            auto_reconnect: AtomicBool::new(true),
        };
        let opened = retry_open(&control, || {
            control.auto_reconnect.store(false, Ordering::Relaxed);
            Some(())
        });
        assert!(opened.is_none());
    }

    fn captured_pair() -> (&'static str, &'static str) {
        let mut lines = COM4_CAPTURE.lines();
        (lines.next().unwrap(), lines.next().unwrap())
    }

    fn receive(
        decoder: &mut FrameDecoder,
        reports: &mut UsbReports,
        bytes: &[u8],
        now: Duration,
    ) -> Vec<UsbTelemetryEvent> {
        let mut events: Vec<_> = reports.tick(now).into_iter().collect();
        for frame in bytes.iter().filter_map(|&byte| decoder.push(byte)) {
            events.extend(reports.push(frame, now));
        }
        events
    }

    #[test]
    fn publishes_one_paired_com4_event_across_serial_reads() {
        let (diagnostic, ui) = captured_pair();
        let wire = format!("{diagnostic}\r\n{ui}\n");
        let mut decoder = FrameDecoder::default();
        let mut reports = UsbReports::default();
        let events: Vec<_> = wire
            .as_bytes()
            .chunks(17)
            .enumerate()
            .flat_map(|(read, bytes)| {
                receive(
                    &mut decoder,
                    &mut reports,
                    bytes,
                    Duration::from_millis(read as u64),
                )
            })
            .collect();

        assert_eq!(events.len(), 1);
        let event = &events[0];
        assert_eq!(event.state, UsbState::Live);
        assert_eq!(event.mode, Some(UsbOperatingMode::Run));
        assert_eq!(event.pa0_mean, Some(184.312));
        assert_eq!(event.supply_estimate_volts, Some(24.388104));
        assert_eq!(event.ntc_estimate_c, Some(34.1));
        assert_eq!(event.tip_temperature_c, None);
        assert_eq!(event.heater_duty_percent, None);
        assert_eq!(
            serde_json::to_value(event).unwrap()["ui"],
            serde_json::json!({
                "setpointC": 100,
                "actualTempC": 88,
                "standbyState": null,
                "standbyTimeSec": 30,
                "standbyTempC": 100,
                "buzzerState": true,
                "powerMode": true,
                "tipCondition": 0,
                "memory": [100, 200, 300, 400, 450],
                "condition": 9,
                "stateText": "REF",
                "dutyPercent": 52.0,
            }),
        );
        assert!(receive(&mut decoder, &mut reports, wire.as_bytes(), UI_PAIR_WAIT).is_empty());
        assert!(reports.tick(UI_PAIR_WAIT * 2).is_none());
    }

    #[test]
    fn publishes_current_firmware_pairs_from_com4() {
        let wire = include_bytes!("../tests/fixtures/t210_ui.compact.com4.txt");
        let mut decoder = FrameDecoder::default();
        let mut reports = UsbReports::default();
        let events = receive(&mut decoder, &mut reports, wire, Duration::ZERO);
        assert_eq!(events.len(), 2);
        for (event, supply_volts) in events.into_iter().zip([24.405951, 24.343486]) {
            assert_eq!(event.state, UsbState::Live);
            assert_eq!(event.mode, Some(UsbOperatingMode::Sleep));
            assert_eq!(event.pa0_mean, None);
            assert_eq!(event.ntc_estimate_c, None);
            assert_eq!(event.supply_estimate_volts, Some(supply_volts));
            let ui = event.ui.unwrap();
            assert_eq!(ui.actual_temp_c, Some(34));
            assert_eq!(ui.setpoint_c, 200);
            assert_eq!(ui.condition, 8);
            assert_eq!(ui.state_text, "REF");
            assert_eq!(ui.duty_percent, Some(0.0));
            assert_eq!(ui.tip_condition, None);
        }
    }

    #[test]
    fn an_open_port_without_reports_goes_stale_and_can_recover() {
        let mut decoder = FrameDecoder::default();
        let mut reports = UsbReports::default();
        let unsupported = b"mode=REFERENCE_TUNING\r\n";
        assert!(receive(&mut decoder, &mut reports, unsupported, Duration::ZERO).is_empty());
        assert!(reports
            .tick(STALE_AFTER - Duration::from_millis(1))
            .is_none());
        let events = receive(&mut decoder, &mut reports, unsupported, STALE_AFTER);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].state, UsbState::Stale);
        assert!(reports.tick(STALE_AFTER * 2).is_none());

        let events = receive(
            &mut decoder,
            &mut reports,
            COM4_CAPTURE.as_bytes(),
            STALE_AFTER * 2,
        );
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].state, UsbState::Live);
    }

    #[test]
    fn publishes_legacy_firmware_after_a_bounded_wait() {
        let mut decoder = FrameDecoder::default();
        let mut reports = UsbReports::default();
        let wire = include_str!("../tests/fixtures/main_off_only.host.txt");
        let diagnostic = format!("{}\n", wire.lines().next().unwrap());
        assert!(receive(
            &mut decoder,
            &mut reports,
            diagnostic.as_bytes(),
            Duration::ZERO
        )
        .is_empty());
        assert!(reports
            .tick(UI_PAIR_WAIT - Duration::from_millis(1))
            .is_none());

        let event = reports.tick(UI_PAIR_WAIT).unwrap();
        assert_eq!(event.timestamp_ms, 0);
        assert_eq!(event.state, UsbState::Live);
        assert_eq!(event.pa0_mean, Some(54.0));
        assert!(event.ui.is_none());
        assert!(reports.tick(UI_PAIR_WAIT * 2).is_none());
    }

    #[test]
    fn requires_both_ids_and_discards_expired_and_aborted_pairs() {
        let (diagnostic, ui) = captured_pair();
        let diagnostic = format!("{diagnostic}\n");
        let ui = format!("{ui}\n");
        let mut decoder = FrameDecoder::default();
        let mut reports = UsbReports::default();

        assert!(receive(
            &mut decoder,
            &mut reports,
            diagnostic.as_bytes(),
            Duration::ZERO
        )
        .is_empty());
        for mismatched in [
            ui.replace("frame=114", "frame=115"),
            ui.replace("snapshot_us=13998944", "snapshot_us=13998945"),
            ui.replace('\n', " ABORTED\n"),
        ] {
            assert!(receive(
                &mut decoder,
                &mut reports,
                mismatched.as_bytes(),
                Duration::ZERO
            )
            .is_empty());
        }
        let events = receive(&mut decoder, &mut reports, ui.as_bytes(), UI_PAIR_WAIT);
        assert_eq!(events.len(), 1);
        assert!(events[0].ui.is_none());
        assert!(reports.tick(UI_PAIR_WAIT * 2).is_none());

        // A new connection cannot pair an orphan UI line with the prior connection's diagnostic.
        let mut next_decoder = FrameDecoder::default();
        let mut next_connection = UsbReports::default();
        assert!(receive(
            &mut next_decoder,
            &mut next_connection,
            ui.as_bytes(),
            Duration::ZERO
        )
        .is_empty());
        assert!(next_connection.tick(UI_PAIR_WAIT).is_none());
    }

    #[test]
    fn stale_measurements_keep_paired_settings_until_usb_times_out() {
        let (diagnostic, ui) = captured_pair();
        for (valid, invalid) in [
            ("fresh=1", "fresh=0"),
            ("clock_valid=1", "clock_valid=0"),
            ("init=OK", "init=CLOCK"),
        ] {
            let mut decoder = FrameDecoder::default();
            let mut reports = UsbReports::default();
            let diagnostic = diagnostic.replace(valid, invalid);
            let wire = format!("{diagnostic}\n{ui}\n");
            let events = receive(&mut decoder, &mut reports, wire.as_bytes(), Duration::ZERO);
            assert_eq!(events.len(), 1);
            let event = &events[0];
            assert_eq!(event.state, UsbState::Stale);
            assert_eq!(event.mode, Some(UsbOperatingMode::Run));
            assert_eq!(event.pa0_mean, None);
            let ui = event.ui.as_ref().unwrap();
            assert_eq!(ui.actual_temp_c, None);
            assert_eq!(ui.duty_percent, None);
            assert_eq!(ui.setpoint_c, 100);
            assert_eq!(ui.state_text, "REF");

            let timeout = reports.tick(STALE_AFTER).unwrap();
            assert_eq!(timeout.state, UsbState::Stale);
            assert!(timeout.mode.is_none());
            assert!(timeout.ui.is_none());
            assert!(reports.tick(STALE_AFTER * 2).is_none());
        }
    }

    #[test]
    fn does_not_publish_an_expired_pending_measurement_after_a_read_stall() {
        let (diagnostic, ui) = captured_pair();
        let diagnostic = format!("{diagnostic}\n");
        let ui = format!("{ui}\n");
        let mut decoder = FrameDecoder::default();
        let mut reports = UsbReports::default();

        assert!(receive(
            &mut decoder,
            &mut reports,
            diagnostic.as_bytes(),
            Duration::ZERO
        )
        .is_empty());
        let events = receive(&mut decoder, &mut reports, ui.as_bytes(), STALE_AFTER);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].state, UsbState::Stale);
        assert!(events[0].pa0_mean.is_none());
        assert!(events[0].ui.is_none());
    }

    #[test]
    fn distinguishes_zero_from_unavailable_nextion_readings() {
        let (diagnostic, ui) = captured_pair();
        for (value, expected_temp, expected_duty) in [
            ("0", Some(0), Some(0.0)),
            ("N/A", None, None),
            ("OVR", None, None),
        ] {
            let mut decoder = FrameDecoder::default();
            let mut reports = UsbReports::default();
            let duty = if expected_duty.is_some() { "0" } else { "N/A" };
            let ui = ui
                .replace("actual_temp=88", &format!("actual_temp={value}"))
                .replace("duty=52", &format!("duty={duty}"));
            // A complete pair can also arrive with the UI line first.
            let wire = format!("{ui}\r\n{diagnostic}\n");
            let events = receive(&mut decoder, &mut reports, wire.as_bytes(), Duration::ZERO);
            assert_eq!(events.len(), 1);
            assert_eq!(events[0].state, UsbState::Live);
            let ui = events[0].ui.as_ref().unwrap();
            assert_eq!(ui.actual_temp_c, expected_temp);
            assert_eq!(ui.duty_percent, expected_duty);
        }
    }

    #[test]
    fn short_name_omits_the_repeated_com_port() {
        assert_eq!(
            short_usb_device_name("COM4", " USB-SERIAL CH340 (COM4) ").as_deref(),
            Some("USB-SERIAL CH340")
        );
        assert_eq!(
            short_usb_device_name("COM4", "USB Serial Device").as_deref(),
            Some("USB Serial Device")
        );
    }

    #[test]
    fn short_name_omits_empty_or_port_only_metadata() {
        for product in ["  ", "COM4", "(COM4)"] {
            assert_eq!(short_usb_device_name("COM4", product), None);
        }
    }
}

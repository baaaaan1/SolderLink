use std::{
    io,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc, Mutex,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use serialport::{SerialPort, SerialPortInfo, SerialPortType, UsbPortInfo};
use tauri::{async_runtime, ipc::Channel, AppHandle, Manager};

use crate::station_serial_history::StationSerialHistory;
use crate::usb_frame::{
    FrameDecoder, UsbDeviceInfo, UsbDiagnosticFrame, UsbFrame, UsbFrameId, UsbOperatingMode,
    UsbProfile, UsbRuntimeStatus, UsbUiTelemetry,
};

const BAUD_RATE: u32 = 115_200;
const READ_TIMEOUT: Duration = Duration::from_millis(100);
const UI_PAIR_WAIT: Duration = Duration::from_millis(100);
// v2 status and UI arrive in separate CDC chunks. Allow the firmware's
// 400 ms freshness window for USB/host delays before falling back to status.
const V2_UI_PAIR_WAIT: Duration = Duration::from_millis(400);
const STALE_AFTER: Duration = Duration::from_secs(1);
const RETRY_INTERVAL: Duration = Duration::from_secs(1);
const REOPEN_AFTER_SILENCE: Duration = Duration::from_secs(3);
const STATION_OPEN_GRACE: Duration = Duration::from_secs(5);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UsbPort {
    port_name: String,
    device_name: Option<String>,
    identity: Option<UsbIdentity>,
    station_candidate: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UsbIdentity {
    vid: u16,
    pid: u16,
    serial_number: String,
}

impl UsbIdentity {
    pub(crate) fn from_port(info: &UsbPortInfo) -> Option<Self> {
        let serial = info.serial_number.as_deref()?.trim();
        if serial.is_empty() {
            return None;
        }
        Some(Self {
            vid: info.vid,
            pid: info.pid,
            serial_number: serial.to_ascii_uppercase(),
        })
    }

    fn matches(&self, info: &UsbPortInfo) -> bool {
        info.vid == self.vid
            && info.pid == self.pid
            && info
                .serial_number
                .as_deref()
                .is_some_and(|serial| serial.trim().eq_ignore_ascii_case(&self.serial_number))
    }
}

#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub(crate) enum UsbTarget {
    Port { port_name: String },
    Station { identity: UsbIdentity },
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
#[serde(untagged, rename_all_fields = "camelCase")]
pub(crate) enum UsbMonitorEvent {
    Telemetry(UsbTelemetryEvent),
    DeviceInfo { device_info: UsbDeviceInfo },
}

impl From<UsbTelemetryEvent> for UsbMonitorEvent {
    fn from(event: UsbTelemetryEvent) -> Self {
        Self::Telemetry(event)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UsbTelemetryEvent {
    timestamp_ms: u64,
    state: UsbState,
    mode: Option<UsbOperatingMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    runtime: Option<UsbRuntimeStatus>,
    pa0_mean: Option<f64>,
    supply_estimate_volts: Option<f64>,
    ntc_estimate_c: Option<f64>,
    tip_temperature_c: Option<f64>,
    heater_duty_percent: Option<f64>,
    ui: Option<UsbUiTelemetry>,
    error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    port_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    station: Option<UsbIdentity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    station_serial_saved: Option<bool>,
}

impl UsbTelemetryEvent {
    fn status(elapsed: Duration, state: UsbState) -> Self {
        Self {
            timestamp_ms: elapsed.as_millis() as u64,
            state,
            mode: None,
            runtime: None,
            pa0_mean: None,
            supply_estimate_volts: None,
            ntc_estimate_c: None,
            tip_temperature_c: None,
            heater_duty_percent: None,
            ui: None,
            error: None,
            port_name: None,
            station: None,
            station_serial_saved: None,
        }
    }
}

// Each serial worker owns its decoder and pending pair for one connection.
struct UsbReports {
    diagnostic: Option<(Duration, UsbDiagnosticFrame)>,
    ui: Option<(Duration, UsbFrameId, UsbUiTelemetry)>,
    last_id: Option<UsbFrameId>,
    stale_at: Option<Duration>,
    station: Option<UsbIdentity>,
}

impl Default for UsbReports {
    fn default() -> Self {
        Self {
            diagnostic: None,
            ui: None,
            last_id: None,
            stale_at: Some(STALE_AFTER),
            station: None,
        }
    }
}

fn ui_pair_wait(id: UsbFrameId) -> Duration {
    if id.sample_us.is_some() {
        V2_UI_PAIR_WAIT
    } else {
        UI_PAIR_WAIT
    }
}

impl UsbReports {
    fn push(&mut self, frame: UsbFrame, now: Duration) -> impl Iterator<Item = UsbTelemetryEvent> {
        let previous = match frame {
            UsbFrame::Diagnostic(frame)
                if self.last_id != Some(frame.id)
                    && self
                        .diagnostic
                        .as_ref()
                        .is_none_or(|(_, pending)| pending.id != frame.id) =>
            {
                self.diagnostic
                    .replace((now, frame))
                    .map(|(received, frame)| self.report(frame, None, received))
            }
            UsbFrame::Ui { id, telemetry } if self.last_id != Some(id) => {
                if self.ui.as_ref().map(|(_, pending, _)| *pending) != Some(id) {
                    self.ui = Some((now, id, telemetry));
                }
                None
            }
            _ => return [None, None].into_iter().flatten(),
        };
        [previous, self.take_pair()].into_iter().flatten()
    }

    fn take_pair(&mut self) -> Option<UsbTelemetryEvent> {
        let (_, diagnostic) = self.diagnostic.as_ref()?;
        if diagnostic
            .runtime
            .is_some_and(|runtime| runtime.profile == UsbProfile::Off)
        {
            let (received, diagnostic) = self.diagnostic.take()?;
            return Some(self.report(diagnostic, None, received));
        }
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
            .is_some_and(|(received, id, _)| now - *received >= ui_pair_wait(*id))
        {
            self.ui = None;
        }
        if self
            .diagnostic
            .as_ref()
            .is_some_and(|(received, frame)| now - *received >= ui_pair_wait(frame.id))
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
        let station = self.station.take();
        if let Some(readings) = frame.readings {
            return UsbTelemetryEvent {
                mode: frame.mode,
                runtime: frame.runtime,
                pa0_mean: readings.pa0_mean,
                supply_estimate_volts: readings.supply_estimate_volts,
                ntc_estimate_c: readings.ntc_estimate_c,
                tip_temperature_c: readings.tip_temperature_c,
                heater_duty_percent: readings.heater_duty_percent,
                ui,
                station,
                ..UsbTelemetryEvent::status(received, UsbState::Live)
            };
        }
        if let Some(ui) = ui.as_mut() {
            ui.actual_temp_c = None;
            ui.duty_percent = None;
        }
        UsbTelemetryEvent {
            mode: frame.mode,
            runtime: frame.runtime,
            ui,
            station,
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
    on_event: Channel<UsbMonitorEvent>,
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

    fn can_retry(&self, until: Option<Instant>) -> bool {
        !self.stopped()
            && (self.retry_enabled() || until.is_some_and(|deadline| Instant::now() < deadline))
    }

    fn wait_for_retry(&self, until: Option<Instant>) -> bool {
        let deadline = Instant::now() + RETRY_INTERVAL;
        while self.can_retry(until) {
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
        let mut worker = self.0.try_lock().map_err(|_| "USB is busy")?;
        if worker.as_ref().is_some_and(|active| {
            active.control.stopped() || active.thread.as_ref().is_some_and(JoinHandle::is_finished)
        }) {
            worker.take();
        }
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
                let event = UsbTelemetryEvent::status(Duration::ZERO, UsbState::Disconnected);
                let _ = on_event.send(event.into());
            }
        }
    }

    fn connect(
        &self,
        subscription_id: String,
        target: UsbTarget,
        auto_reconnect: bool,
        on_event: Channel<UsbMonitorEvent>,
        history: StationSerialHistory,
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
            .spawn(move || run_usb(target, &worker_control, ready_tx, worker_events, &history))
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
                let (device_name, identity, station_candidate) = match port.port_type {
                    SerialPortType::UsbPort(info) => (
                        info.product
                            .as_deref()
                            .and_then(|product| short_usb_device_name(&port.port_name, product)),
                        UsbIdentity::from_port(&info),
                        // STM32 CDC is shared by other devices. Use it only to suggest a port.
                        (info.vid, info.pid) == (0x0483, 0x5740),
                    ),
                    _ => (None, None, false),
                };
                UsbPort {
                    port_name: port.port_name,
                    device_name,
                    identity,
                    station_candidate,
                }
            })
            .collect();
        ports.sort_unstable_by(|a, b| {
            a.port_name
                .cmp(&b.port_name)
                .then_with(|| b.station_candidate.cmp(&a.station_candidate))
                .then_with(|| b.identity.is_some().cmp(&a.identity.is_some()))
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
    target: UsbTarget,
    auto_reconnect: bool,
    on_event: Channel<UsbMonitorEvent>,
) -> Result<(), String> {
    match &target {
        UsbTarget::Port { port_name }
            if cfg!(windows)
                && !port_name
                    .strip_prefix("COM")
                    .and_then(|number| number.parse::<u32>().ok())
                    .is_some_and(|number| number > 0) =>
        {
            return Err("Select a valid COM port".into());
        }
        UsbTarget::Station { identity } if identity.serial_number.trim().is_empty() => {
            return Err("Select a valid station serial number".into());
        }
        _ => {}
    }
    async_runtime::spawn_blocking(move || {
        app.state::<UsbTelemetry>().connect(
            subscription_id,
            target,
            auto_reconnect,
            on_event,
            app.state::<StationSerialHistory>().inner().clone(),
        )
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

fn station_port<'a>(ports: &'a [SerialPortInfo], identity: &UsbIdentity) -> Option<&'a str> {
    let mut matches = ports.iter().filter_map(|port| match &port.port_type {
        SerialPortType::UsbPort(info) if identity.matches(info) => Some(port.port_name.as_str()),
        _ => None,
    });
    let name = matches.next()?;
    matches.all(|other| other == name).then_some(name)
}

fn reconnect_port<'a>(
    ports: &'a [SerialPortInfo],
    port_name: &'a str,
    info: Option<&UsbPortInfo>,
) -> Option<&'a str> {
    if let Some(identity) = info.and_then(UsbIdentity::from_port) {
        return station_port(ports, &identity);
    }
    port_is_present(ports, port_name, info).then_some(port_name)
}

fn port_is_present(ports: &[SerialPortInfo], port_name: &str, info: Option<&UsbPortInfo>) -> bool {
    let identity = info.and_then(UsbIdentity::from_port);
    ports.iter().any(|port| {
        port.port_name == port_name
            && info.is_none_or(|expected| {
                matches!(&port.port_type, SerialPortType::UsbPort(actual)
                    if actual.vid == expected.vid && actual.pid == expected.pid
                        && identity.as_ref().is_none_or(|identity| identity.matches(actual)))
            })
    })
}

fn run_usb(
    target: UsbTarget,
    control: &WorkerControl,
    ready: mpsc::SyncSender<Result<(), String>>,
    on_event: Channel<UsbMonitorEvent>,
    history: &StationSerialHistory,
) {
    let started = Instant::now();
    let (mut port_name, mut port, info) = match target {
        UsbTarget::Port { port_name } => {
            let info = serialport::available_ports()
                .ok()
                .and_then(|ports| usb_identity(&ports, &port_name));
            match open_usb(&port_name) {
                Ok(port) if ready.send(Ok(())).is_ok() => (port_name, port, info),
                Ok(_) => return,
                Err(err) => {
                    let _ = ready.send(Err(format!("Could not open {port_name}: {err}")));
                    return;
                }
            }
        }
        UsbTarget::Station { identity } => {
            // Give the CDC driver time to release the updater's port even when
            // ongoing automatic reconnect is disabled.
            let until = (!control.retry_enabled()).then(|| started + STATION_OPEN_GRACE);
            if ready.send(Ok(())).is_err() || control.stopped() {
                return;
            }
            let mut open_station = || {
                let ports = serialport::available_ports().ok()?;
                let name = station_port(&ports, &identity)?;
                Some((
                    name.to_owned(),
                    open_usb(name).ok()?,
                    usb_identity(&ports, name),
                ))
            };
            if let Some(opened) = open_station() {
                opened
            } else {
                let event = UsbTelemetryEvent::status(started.elapsed(), UsbState::Reconnecting);
                if on_event.send(event.into()).is_err() {
                    return;
                }
                let Some(opened) = retry_open(control, until, &mut open_station) else {
                    send_disconnected(
                        control,
                        started,
                        &on_event,
                        "Could not open the station's USB port".into(),
                    );
                    return;
                };
                opened
            }
        }
    };

    loop {
        let result = read_usb(
            &port_name,
            &mut *port,
            info.as_ref(),
            control,
            started,
            &on_event,
            history,
        );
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
            if on_event.send(event.into()).is_err() {
                return;
            }
            if let Some((name, reopened)) = retry_open(control, None, || {
                let ports = serialport::available_ports().ok()?;
                let name = reconnect_port(&ports, &port_name, info.as_ref())?;
                control.retry_enabled().then_some(())?;
                Some((name.to_owned(), open_usb(name).ok()?))
            }) {
                port_name = name;
                port = reopened;
                continue;
            }
        }
        send_disconnected(control, started, &on_event, error);
        return;
    }
}

fn send_disconnected(
    control: &WorkerControl,
    started: Instant,
    on_event: &Channel<UsbMonitorEvent>,
    error: String,
) {
    // The worker has released the port. Mark it before the UI can start an update.
    if !control.stop.swap(true, Ordering::Relaxed) {
        let mut event = UsbTelemetryEvent::status(started.elapsed(), UsbState::Disconnected);
        event.error = Some(error);
        let _ = on_event.send(event.into());
    }
}

fn retry_open<T>(
    control: &WorkerControl,
    until: Option<Instant>,
    mut try_open: impl FnMut() -> Option<T>,
) -> Option<T> {
    while control.wait_for_retry(until) {
        if let Some(port) = try_open() {
            return control.can_retry(until).then_some(port);
        }
    }
    None
}

fn read_usb(
    port_name: &str,
    port: &mut dyn SerialPort,
    info: Option<&UsbPortInfo>,
    control: &WorkerControl,
    started: Instant,
    on_event: &Channel<UsbMonitorEvent>,
    history: &StationSerialHistory,
) -> Result<(), String> {
    if control.stopped() {
        return Ok(());
    }
    let connected_at = started.elapsed();
    let mut waiting = UsbTelemetryEvent::status(connected_at, UsbState::Waiting);
    waiting.port_name = Some(port_name.to_owned());
    if on_event.send(waiting.into()).is_err() {
        return Ok(());
    }
    let mut decoder = FrameDecoder::default();
    let mut reports = UsbReports {
        stale_at: Some(connected_at + STALE_AFTER),
        station: info.and_then(UsbIdentity::from_port),
        ..UsbReports::default()
    };
    let send_report = |mut event: UsbTelemetryEvent| {
        if let Some(station) = event.station.as_ref() {
            event.station_serial_saved = Some(history.record(&station.serial_number));
        }
        on_event.send(event.into())
    };
    let mut check_port_at = connected_at + STALE_AFTER;
    let mut last_station_report_at = None;
    let mut last_device_info = None;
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
                .is_ok_and(|ports| !port_is_present(&ports, port_name, info))
            {
                return Err(format!("{port_name} disconnected"));
            }
        }
        if let Some(event) = reports.tick(now) {
            if send_report(event).is_err() {
                break;
            }
        }
        for frame in buffer[..length]
            .iter()
            .filter_map(|&byte| decoder.push(byte))
        {
            match frame {
                UsbFrame::DeviceInfo(device_info) => {
                    last_station_report_at = Some(now);
                    if last_device_info.as_ref() != Some(&device_info) {
                        last_device_info = Some(device_info.clone());
                        if on_event
                            .send(UsbMonitorEvent::DeviceInfo { device_info })
                            .is_err()
                        {
                            return Ok(());
                        }
                    }
                    continue;
                }
                UsbFrame::Diagnostic(_) => last_station_report_at = Some(now),
                UsbFrame::Ui { .. } => {}
            }
            for event in reports.push(frame, now) {
                if send_report(event).is_err() {
                    return Ok(());
                }
            }
        }
        // A quick reboot can leave the same COM number visible while the old
        // handle times out. Only recycle a handle that already received data.
        if control.retry_enabled()
            && last_station_report_at.is_some_and(|last| now - last >= REOPEN_AFTER_SILENCE)
        {
            return Err(format!("{port_name} stopped receiving station reports"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const COM4_CAPTURE: &str = include_str!("../tests/fixtures/t210_ui.com4.txt");
    const COM4_V2_CAPTURE: &str = include_str!("../tests/fixtures/t210_usb_v2.com4.txt");

    fn v2_pair() -> (&'static str, &'static str) {
        let mut lines = COM4_V2_CAPTURE.lines().skip(1);
        (lines.next().unwrap(), lines.next().unwrap())
    }

    #[test]
    fn retries_the_same_station_at_a_new_port_and_skips_the_old_port() {
        let control = WorkerControl {
            stop: AtomicBool::new(false),
            auto_reconnect: AtomicBool::new(true),
        };
        let station = UsbPortInfo {
            vid: 0x1234,
            pid: 0x5678,
            serial_number: Some("STATION".into()),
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
                port_type: SerialPortType::UsbPort(UsbPortInfo {
                    serial_number: Some("station".into()),
                    ..station.clone()
                }),
            }],
        ]
        .into_iter();
        let opened = retry_open(&control, None, || {
            let ports = scans.next().expect("should open when the station returns");
            reconnect_port(&ports, "COM4", Some(&station)).map(str::to_owned)
        });
        assert_eq!(opened.as_deref(), Some("COM7"));
        assert!(scans.next().is_none());
    }

    #[test]
    fn matches_a_serialless_device_only_at_the_original_port() {
        let station = UsbPortInfo {
            vid: 0x1234,
            pid: 0x5678,
            serial_number: None,
            manufacturer: None,
            product: None,
        };
        let mut port = SerialPortInfo {
            port_name: "COM7".into(),
            port_type: SerialPortType::UsbPort(station.clone()),
        };
        assert!(reconnect_port(std::slice::from_ref(&port), "COM4", Some(&station)).is_none());
        port.port_name = "COM4".into();
        assert_eq!(
            reconnect_port(&[port], "COM4", Some(&station)),
            Some("COM4")
        );
    }

    #[test]
    fn requires_a_unique_com_port_for_a_remembered_station() {
        let station = UsbPortInfo {
            vid: 0x1234,
            pid: 0x5678,
            serial_number: Some("STATION".into()),
            manufacturer: None,
            product: None,
        };
        let identity = UsbIdentity::from_port(&station).unwrap();
        let first = SerialPortInfo {
            port_name: "COM4".into(),
            port_type: SerialPortType::UsbPort(station.clone()),
        };
        let second = SerialPortInfo {
            port_name: "COM7".into(),
            port_type: SerialPortType::UsbPort(station),
        };
        assert_eq!(
            station_port(&[first.clone(), first.clone()], &identity),
            Some("COM4")
        );
        assert!(station_port(&[first, second], &identity).is_none());
    }

    #[test]
    fn never_reopens_with_the_option_disabled_or_after_manual_disconnect() {
        let control = WorkerControl {
            stop: AtomicBool::new(false),
            auto_reconnect: AtomicBool::new(false),
        };
        let unexpected_open = || -> Option<()> { panic!("port must stay closed") };
        assert!(retry_open(&control, None, unexpected_open).is_none());

        control.auto_reconnect.store(true, Ordering::Relaxed);
        control.stop.store(true, Ordering::Relaxed);
        assert!(retry_open(
            &control,
            Some(Instant::now() + STATION_OPEN_GRACE),
            unexpected_open
        )
        .is_none());
    }

    #[test]
    fn a_verified_station_gets_an_initial_retry_even_when_auto_reconnect_is_off() {
        let control = WorkerControl {
            stop: AtomicBool::new(false),
            auto_reconnect: AtomicBool::new(false),
        };
        let deadline = Instant::now() + STATION_OPEN_GRACE;
        assert_eq!(
            retry_open(&control, Some(deadline), || Some("COM7")),
            Some("COM7")
        );
        assert!(!control.can_retry(None));
    }

    #[test]
    fn disabling_reconnect_during_open_discards_the_result() {
        let control = WorkerControl {
            stop: AtomicBool::new(false),
            auto_reconnect: AtomicBool::new(true),
        };
        let opened = retry_open(&control, None, || {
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
    fn device_info_is_separate_from_measurements_and_does_not_keep_them_fresh() {
        let identity = "device_info model=T210 protocol=1 fw=9\r\n";
        let mut decoder = FrameDecoder::default();
        let mut reports = UsbReports::default();

        let Some(UsbFrame::DeviceInfo(device_info)) =
            identity.bytes().find_map(|byte| decoder.push(byte))
        else {
            panic!("expected a device_info message");
        };
        let event = UsbMonitorEvent::DeviceInfo { device_info };
        assert_eq!(
            serde_json::to_value(event).unwrap(),
            serde_json::json!({
                "deviceInfo": { "model": "T210", "protocol": 1, "firmware": "9", "cal": null, "ver": null }
            })
        );

        let (diagnostic, ui) = captured_pair();
        let wire = format!("{diagnostic}\r\n{identity}{ui}\r\n");
        let events = receive(&mut decoder, &mut reports, wire.as_bytes(), Duration::ZERO);
        let [event] = events.as_slice() else {
            panic!("expected one paired telemetry report");
        };
        assert_eq!(event.state, UsbState::Live);
        assert!(event.ui.is_some());

        let events = receive(&mut decoder, &mut reports, identity.as_bytes(), STALE_AFTER);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].state, UsbState::Stale);
    }

    #[test]
    fn publishes_one_paired_com4_event_across_serial_reads() {
        let (diagnostic, ui) = captured_pair();
        let wire = format!("{diagnostic}\r\n{ui}\n");
        let mut decoder = FrameDecoder::default();
        let station = UsbIdentity {
            vid: 0x0483,
            pid: 0x5740,
            serial_number: "STATION".into(),
        };
        let mut reports = UsbReports {
            station: Some(station.clone()),
            ..UsbReports::default()
        };
        assert!(receive(
            &mut decoder,
            &mut reports,
            b"unrecognized data\n",
            Duration::ZERO
        )
        .is_empty());
        assert_eq!(reports.station.as_ref(), Some(&station));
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
        assert_eq!(event.station.as_ref(), Some(&station));
        assert!(reports.station.is_none());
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
    fn publishes_v2_bench_data_from_com4_and_accepts_low_samples_during_run() {
        let mut decoder = FrameDecoder::default();
        let mut reports = UsbReports::default();
        let events: Vec<_> = COM4_V2_CAPTURE
            .as_bytes()
            .chunks(19)
            .flat_map(|bytes| receive(&mut decoder, &mut reports, bytes, Duration::ZERO))
            .collect();
        assert_eq!(events.len(), 1);
        let event = &events[0];
        assert_eq!(event.state, UsbState::Live);
        assert_eq!(event.mode, Some(UsbOperatingMode::Sleep));
        assert_eq!(event.supply_estimate_volts, Some(24.388104));
        assert_eq!(event.heater_duty_percent, Some(1.5462));
        let ui = event.ui.as_ref().unwrap();
        assert_eq!(ui.setpoint_c, 300);
        assert_eq!(ui.actual_temp_c, Some(33));
        assert_eq!(ui.duty_percent, Some(0.0));
        assert_eq!(
            serde_json::to_value(event).unwrap()["runtime"],
            serde_json::json!({"profile": "BENCH", "session": "SLEEP", "heatAllowed": false})
        );

        let (status, ui) = v2_pair();
        let status = status
            .replace("frame=49326", "frame=49327")
            .replace("session=SLEEP", "session=RUN")
            .replace("heat_allowed=0", "heat_allowed=1")
            .replace("sleep_raw=0 sleep_active=1", "sleep_raw=1 sleep_active=0")
            .replace("last_duty_cmd_ppm=15462", "last_duty_cmd_ppm=0");
        let ui = ui.replace("frame=49326", "frame=49327");
        let wire = format!("{status}\r\n{ui}\r\n");
        let events = receive(&mut decoder, &mut reports, wire.as_bytes(), UI_PAIR_WAIT);
        assert_eq!(events.len(), 1);
        let event = &events[0];
        assert_eq!(event.mode, Some(UsbOperatingMode::Run));
        assert_eq!(event.heater_duty_percent, Some(0.0));
        assert_eq!(
            serde_json::to_value(event).unwrap()["runtime"],
            serde_json::json!({"profile": "BENCH", "session": "RUN", "heatAllowed": true})
        );
    }

    #[test]
    fn publishes_v2_off_diagnostics_without_waiting_for_a_panel() {
        let (status, _) = v2_pair();
        let status = status
            .replace("profile=BENCH", "profile=OFF")
            .replace("session=SLEEP", "session=OFF")
            .replace("sleep_raw=0 sleep_active=1", "sleep_raw=1 sleep_active=0")
            .replace("last_duty_cmd_ppm=15462", "last_duty_cmd_ppm=0");
        let mut decoder = FrameDecoder::default();
        let mut reports = UsbReports::default();
        let events = receive(
            &mut decoder,
            &mut reports,
            format!("{status}\n").as_bytes(),
            Duration::ZERO,
        );
        assert_eq!(events.len(), 1);
        let event = &events[0];
        assert_eq!(event.state, UsbState::Live);
        assert_eq!(event.mode, Some(UsbOperatingMode::Disabled));
        assert_eq!(event.supply_estimate_volts, Some(24.388104));
        assert!(event.ui.is_none());
        assert!(event.heater_duty_percent.is_none());
        assert_eq!(
            serde_json::to_value(event).unwrap()["runtime"],
            serde_json::json!({"profile": "OFF", "session": "OFF", "heatAllowed": false})
        );
    }

    #[test]
    fn v2_stale_samples_keep_runtime_and_settings_without_measurements() {
        let (status, ui) = v2_pair();
        let status = status
            .replace("fresh=1", "fresh=0")
            .replace("sample_output=LOW", "sample_output=NA");
        let wire = format!("{status}\n{ui}\n");
        let mut decoder = FrameDecoder::default();
        let mut reports = UsbReports::default();
        let events = receive(&mut decoder, &mut reports, wire.as_bytes(), Duration::ZERO);
        assert_eq!(events.len(), 1);
        let event = &events[0];
        assert_eq!(event.state, UsbState::Stale);
        assert_eq!(event.mode, Some(UsbOperatingMode::Sleep));
        assert!(event.runtime.is_some());
        assert!(event.supply_estimate_volts.is_none());
        assert!(event.heater_duty_percent.is_none());
        let ui = event.ui.as_ref().unwrap();
        assert_eq!(ui.setpoint_c, 300);
        assert!(ui.actual_temp_c.is_none());
        assert!(ui.duty_percent.is_none());
    }

    #[test]
    fn v2_requires_matching_timestamps_and_rejects_invalid_lines() {
        let (status, ui) = v2_pair();
        let mut decoder = FrameDecoder::default();
        let mut reports = UsbReports::default();
        for invalid in [
            status.replace("v=2", "v=3"),
            format!("{status} ABORTED"),
            "t210_status v=2 error=FORMAT".to_owned(),
        ] {
            assert!(receive(
                &mut decoder,
                &mut reports,
                format!("{invalid}\n").as_bytes(),
                Duration::ZERO,
            )
            .is_empty());
            assert!(reports.diagnostic.is_none());
        }
        assert!(receive(
            &mut decoder,
            &mut reports,
            format!("{status}\n").as_bytes(),
            Duration::ZERO,
        )
        .is_empty());
        for invalid in [
            ui.replace("frame=49326", "frame=49325"),
            ui.replace("snapshot_us=662318198", "snapshot_us=662318199"),
            ui.replace("sample_us=662241948", "sample_us=662241949"),
            ui.replace(" v=2", " v=3"),
            ui.replace(" v=2", "").replace(" sample_us=662241948", ""),
            format!("{ui} ABORTED"),
        ] {
            assert!(receive(
                &mut decoder,
                &mut reports,
                format!("{invalid}\n").as_bytes(),
                Duration::ZERO,
            )
            .is_empty());
        }
        assert!(reports.tick(UI_PAIR_WAIT).is_none());
        let event = reports.tick(V2_UI_PAIR_WAIT).unwrap();
        assert!(event.ui.is_none());
        assert_eq!(event.heater_duty_percent, Some(1.5462));
    }

    #[test]
    fn v2_pairs_com4_frames_across_a_delayed_usb_read() {
        let (status, ui) = v2_pair();
        let mut decoder = FrameDecoder::default();
        let mut reports = UsbReports::default();
        assert!(receive(
            &mut decoder,
            &mut reports,
            format!("{status}\r\n").as_bytes(),
            Duration::ZERO
        )
        .is_empty());

        let events = receive(
            &mut decoder,
            &mut reports,
            format!("{ui}\r\n").as_bytes(),
            Duration::from_millis(175),
        );
        let [event] = events.as_slice() else {
            panic!("expected one complete telemetry event");
        };
        assert_eq!(event.state, UsbState::Live);
        let ui = event.ui.as_ref().unwrap();
        assert_eq!(ui.actual_temp_c, Some(33));
        assert_eq!(ui.setpoint_c, 300);
        assert!(reports.tick(V2_UI_PAIR_WAIT).is_none());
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

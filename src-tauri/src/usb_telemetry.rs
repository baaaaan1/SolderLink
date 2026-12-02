use std::{
    io::{self, Read},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc, Mutex,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use serde::Serialize;
use serialport::SerialPortType;
use tauri::{async_runtime, ipc::Channel, AppHandle, Manager};

use crate::usb_frame::{FrameDecoder, UsbFrame};

const BAUD_RATE: u32 = 115_200;
const READ_TIMEOUT: Duration = Duration::from_millis(100);
const STALE_AFTER: Duration = Duration::from_secs(1);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UsbPort {
    port_name: String,
    device_name: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
enum UsbState {
    Waiting,
    Live,
    Stale,
    Disconnected,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UsbTelemetryEvent {
    timestamp_ms: u64,
    state: UsbState,
    pa0_mean: Option<f64>,
    supply_estimate_volts: Option<f64>,
    ntc_estimate_c: Option<f64>,
    error: Option<String>,
}

impl UsbTelemetryEvent {
    fn status(started: Instant, state: UsbState) -> Self {
        Self {
            timestamp_ms: started.elapsed().as_millis() as u64,
            state,
            pa0_mean: None,
            supply_estimate_volts: None,
            ntc_estimate_c: None,
            error: None,
        }
    }
}

#[derive(Default)]
pub(crate) struct UsbTelemetry(Mutex<Option<Worker>>);

struct Worker {
    subscription_id: String,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl UsbTelemetry {
    pub(crate) fn stop_all(&self) {
        if let Ok(mut worker) = self.0.lock() {
            worker.take();
        }
    }

    fn connect(
        &self,
        subscription_id: String,
        port_name: String,
        on_event: Channel<UsbTelemetryEvent>,
    ) -> Result<(), String> {
        let mut worker = self.0.lock().map_err(|_| "USB telemetry is unavailable")?;
        // Holding the lock through the join prevents two workers from opening
        // a serial handle at the same time.
        worker.take();

        let (ready_tx, ready_rx) = mpsc::sync_channel(1);
        let stop = Arc::new(AtomicBool::new(false));
        let worker_stop = Arc::clone(&stop);
        let thread = thread::Builder::new()
            .name("t210-usb-telemetry".into())
            .spawn(move || run_usb(&port_name, &worker_stop, ready_tx, on_event))
            .map_err(|err| format!("Could not start USB monitoring: {err}"))?;
        let new_worker = Worker {
            subscription_id,
            stop,
            thread: Some(thread),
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
            .connect(subscription_id, port_name, on_event)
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

fn run_usb(
    port_name: &str,
    stop: &AtomicBool,
    ready: mpsc::SyncSender<Result<(), String>>,
    on_event: Channel<UsbTelemetryEvent>,
) {
    let mut port = match serialport::new(port_name, BAUD_RATE)
        .timeout(READ_TIMEOUT)
        .open()
        .and_then(|mut port| {
            port.write_data_terminal_ready(true)?;
            Ok(port)
        }) {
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
    if on_event
        .send(UsbTelemetryEvent::status(started, UsbState::Waiting))
        .is_err()
    {
        return;
    }
    let mut decoder = FrameDecoder::default();
    let mut buffer = [0; 1024];
    let mut state = UsbState::Waiting;
    let mut last_fresh = started;

    while !stop.load(Ordering::Relaxed) {
        let read = port.read(&mut buffer);
        if stop.load(Ordering::Relaxed) {
            return;
        }
        let length = match read {
            Ok(length) => length,
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) if err.kind() == io::ErrorKind::TimedOut => 0,
            Err(err) => {
                drop(port);
                let mut event = UsbTelemetryEvent::status(started, UsbState::Disconnected);
                event.error = Some(format!("{port_name} disconnected: {err}"));
                let _ = on_event.send(event);
                return;
            }
        };

        if state == UsbState::Live && last_fresh.elapsed() >= STALE_AFTER {
            state = UsbState::Stale;
            if on_event
                .send(UsbTelemetryEvent::status(started, state))
                .is_err()
            {
                return;
            }
        }
        for frame in buffer[..length]
            .iter()
            .filter_map(|&byte| decoder.push(byte))
        {
            let event = match frame {
                UsbFrame::Fresh {
                    pa0_mean,
                    supply_estimate_volts,
                    ntc_estimate_c,
                } => {
                    state = UsbState::Live;
                    last_fresh = Instant::now();
                    UsbTelemetryEvent {
                        pa0_mean: Some(pa0_mean),
                        supply_estimate_volts,
                        ntc_estimate_c,
                        ..UsbTelemetryEvent::status(started, state)
                    }
                }
                UsbFrame::Stale if state == UsbState::Stale => continue,
                UsbFrame::Stale => {
                    state = UsbState::Stale;
                    UsbTelemetryEvent::status(started, state)
                }
            };
            if on_event.send(event).is_err() {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::short_usb_device_name;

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

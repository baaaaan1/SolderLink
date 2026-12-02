use std::{
    sync::Mutex,
    time::{Duration, Instant},
};

use serde::Serialize;
use tauri::{async_runtime, ipc::Channel, State};
use tokio::time::{self, MissedTickBehavior};

const SAMPLE_PERIOD: Duration = Duration::from_millis(200);
const CYCLE_MS: u64 = 72_000;
const WORKING_SETPOINT_C: f64 = 330.0;
const SLEEP_SETPOINT_C: f64 = 150.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
enum DeviceState {
    Startup,
    Active,
    Sleep,
    Fault,
    Stale,
    Disconnected,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TelemetrySample {
    timestamp_ms: u64,
    state: DeviceState,
    tip_temperature_c: Option<f64>,
    setpoint_c: Option<f64>,
    heater_duty_percent: Option<f64>,
}

impl TelemetrySample {
    fn mock(timestamp_ms: u64) -> Self {
        let phase_ms = timestamp_ms % CYCLE_MS;
        let seconds = phase_ms as f64 / 1_000.0;
        let target = Some(WORKING_SETPOINT_C);

        let (state, tip_temperature_c, setpoint_c, heater_duty_percent) = match phase_ms {
            0..12_000 => (
                DeviceState::Startup,
                Some(WORKING_SETPOINT_C - 305.0 * (-seconds / 2.4).exp()),
                target,
                Some(24.0 + 76.0 * (-seconds / 3.0).exp()),
            ),
            12_000..36_000 => (
                DeviceState::Active,
                Some(WORKING_SETPOINT_C + 3.0 * (seconds * 0.9).sin()),
                target,
                Some(24.0 + 10.0 * (seconds * 1.4).sin()),
            ),
            36_000..48_000 => {
                let cooling = seconds - 36.0;
                (
                    DeviceState::Sleep,
                    Some(SLEEP_SETPOINT_C + 180.0 * (-cooling / 2.8).exp()),
                    Some(SLEEP_SETPOINT_C),
                    Some(0.0),
                )
            }
            48_000..58_000 => {
                let heating = seconds - 48.0;
                (
                    DeviceState::Startup,
                    Some(WORKING_SETPOINT_C - 177.5 * (-heating / 2.1).exp()),
                    target,
                    Some(24.0 + 68.0 * (-heating / 2.6).exp()),
                )
            }
            58_000..62_000 => (DeviceState::Fault, None, None, Some(0.0)),
            62_000..66_000 => (DeviceState::Stale, None, None, None),
            _ => (DeviceState::Disconnected, None, None, None),
        };

        Self {
            timestamp_ms,
            state,
            tip_temperature_c,
            setpoint_c,
            heater_duty_percent,
        }
    }
}

#[derive(Default)]
pub(crate) struct MockTelemetry(Mutex<Option<Subscription>>);

struct Subscription {
    id: String,
    task: async_runtime::JoinHandle<()>,
}

impl Drop for Subscription {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl MockTelemetry {
    pub(crate) fn stop_all(&self) {
        if let Ok(mut subscription) = self.0.lock() {
            subscription.take();
        }
    }
}

#[tauri::command]
pub(crate) fn start_mock_telemetry(
    subscription_id: String,
    on_event: Channel<TelemetrySample>,
    telemetry: State<'_, MockTelemetry>,
) -> Result<(), &'static str> {
    let mut subscription = telemetry.0.lock().map_err(|_| "Telemetry is unavailable")?;
    if subscription
        .as_ref()
        .is_some_and(|sub| sub.id == subscription_id)
    {
        return Ok(());
    }

    // A remount can replace an old channel before its cleanup reaches Rust.
    subscription.take();
    let task = async_runtime::spawn(async move {
        let started = Instant::now();
        let mut interval = time::interval(SAMPLE_PERIOD);
        interval.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            interval.tick().await;
            let sample = TelemetrySample::mock(started.elapsed().as_millis() as u64);
            if on_event.send(sample).is_err() {
                break;
            }
        }
    });
    *subscription = Some(Subscription {
        id: subscription_id,
        task,
    });
    Ok(())
}

#[tauri::command]
pub(crate) fn stop_mock_telemetry(
    subscription_id: String,
    telemetry: State<'_, MockTelemetry>,
) -> Result<(), &'static str> {
    let mut subscription = telemetry.0.lock().map_err(|_| "Telemetry is unavailable")?;
    if subscription
        .as_ref()
        .is_some_and(|sub| sub.id == subscription_id)
    {
        subscription.take();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_cycle_exercises_device_states_without_resetting_time() {
        for (timestamp_ms, state) in [
            (0, DeviceState::Startup),
            (12_000, DeviceState::Active),
            (36_000, DeviceState::Sleep),
            (48_000, DeviceState::Startup),
            (58_000, DeviceState::Fault),
            (62_000, DeviceState::Stale),
            (66_000, DeviceState::Disconnected),
            (CYCLE_MS, DeviceState::Startup),
        ] {
            let sample = TelemetrySample::mock(timestamp_ms);
            assert_eq!(sample.state, state);
            assert_eq!(sample.timestamp_ms, timestamp_ms);
        }
    }

    #[test]
    fn heater_off_is_distinct_from_unavailable_data() {
        let sleeping = TelemetrySample::mock(36_000);
        assert_eq!(sleeping.heater_duty_percent, Some(0.0));

        let fault = TelemetrySample::mock(58_000);
        assert_eq!(fault.tip_temperature_c, None);
        assert_eq!(fault.heater_duty_percent, Some(0.0));

        for timestamp_ms in [62_000, 66_000] {
            let sample = TelemetrySample::mock(timestamp_ms);
            assert_eq!(sample.tip_temperature_c, None);
            assert_eq!(sample.setpoint_c, None);
            assert_eq!(sample.heater_duty_percent, None);
        }
    }
}

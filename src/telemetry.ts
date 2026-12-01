import { Channel, invoke } from '@tauri-apps/api/core';

export const SAMPLE_RATE_HZ = 5;
export const HISTORY_SECONDS = 120;
export const HISTORY_MS = HISTORY_SECONDS * 1_000;
export const MAX_SAMPLES = HISTORY_SECONDS * SAMPLE_RATE_HZ;
export const STALE_AFTER_MS = 1_000;
export const MAX_SAMPLE_GAP_MS = (1_000 / SAMPLE_RATE_HZ) * 1.5;

export type DeviceState = 'startup' | 'active' | 'sleep' | 'fault' | 'stale' | 'disconnected';

export interface TelemetrySample {
  timestampMs: number;
  state: DeviceState;
  tipTemperatureC: number | null;
  setpointC: number | null;
  heaterDutyPercent: number | null;
}

export type PlotSample = TelemetrySample & { gapBefore: boolean };

export function hasReading(value: number | null): value is number {
  return value !== null && Number.isFinite(value);
}

export function subscribeToMockTelemetry(
  onSample: (sample: TelemetrySample) => void,
  onError: (error: unknown) => void,
): () => void {
  const subscriptionId = crypto.randomUUID();
  let disposed = false;
  const start = async () => {
    const onEvent = new Channel<TelemetrySample>((sample) => {
      if (!disposed) onSample(sample);
    });
    await invoke<void>('start_mock_telemetry', { subscriptionId, onEvent });
  };
  const started = start();

  void started.catch((error: unknown) => {
    if (!disposed) onError(error);
  });

  return () => {
    disposed = true;
    void started.then(
      () => invoke<void>('stop_mock_telemetry', { subscriptionId }).catch(console.error),
      () => undefined,
    );
  };
}

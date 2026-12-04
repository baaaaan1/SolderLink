import { Channel, invoke } from '@tauri-apps/api/core';

export const SAMPLE_RATE_HZ = 5;
export const HISTORY_SECONDS = 120;
export const HISTORY_MS = HISTORY_SECONDS * 1_000;
export const MAX_SAMPLES = HISTORY_SECONDS * SAMPLE_RATE_HZ + 1;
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

export type TelemetrySource = 'mock' | 'usb';

export interface UsbPort {
  portName: string;
  deviceName: string | null;
}

export type UsbOperatingMode = 'bootSafe' | 'selfTest' | 'disabled' | 'run' | 'sleep' | 'fault';

export interface UsbUiTelemetry {
  setpointC: number;
  actualTempC: number | null;
  standbyState: boolean | null;
  standbyTimeSec: number;
  standbyTempC: number;
  buzzerState: boolean;
  powerMode: boolean;
  tipCondition: number | null;
  memory: [number, number, number, number, number];
  condition: number;
  stateText: string;
  dutyPercent: number | null;
}

export interface UsbTelemetryEvent {
  timestampMs: number;
  state: 'waiting' | 'live' | 'stale' | 'reconnecting' | 'disconnected';
  mode: UsbOperatingMode | null;
  tipTemperatureC: number | null;
  heaterDutyPercent: number | null;
  pa0Mean: number | null;
  supplyEstimateVolts: number | null;
  ntcEstimateC: number | null;
  ui: UsbUiTelemetry | null;
  error: string | null;
}

export type PlotSample = Omit<TelemetrySample, 'state'> & {
  state: DeviceState | null;
  gapBefore: boolean;
  supplyEstimateVolts?: number | null;
};

export interface UsbTelemetrySubscription {
  opened: Promise<void>;
  disconnect: () => Promise<void>;
  setAutoReconnect: (enabled: boolean) => Promise<void>;
}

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

export function listUsbPorts(): Promise<UsbPort[]> {
  return invoke<UsbPort[]>('list_usb_ports');
}

export function formatUsbPort(port: UsbPort): string {
  return port.deviceName ? `${port.portName} · ${port.deviceName}` : port.portName;
}

export function connectUsbTelemetry(
  portName: string,
  autoReconnect: boolean,
  onSample: (event: UsbTelemetryEvent) => void,
): UsbTelemetrySubscription {
  const subscriptionId = crypto.randomUUID();
  const onEvent = new Channel<UsbTelemetryEvent>(onSample);
  const opened = invoke<void>('connect_usb_telemetry', { subscriptionId, portName, autoReconnect, onEvent });

  return {
    opened,
    async disconnect() {
      // Preserve command order if the view is destroyed while native open is pending.
      await opened.catch(() => undefined);
      await invoke<void>('disconnect_usb_telemetry', { subscriptionId });
    },
    async setAutoReconnect(enabled) {
      await opened;
      await invoke<void>('set_usb_auto_reconnect', { subscriptionId, enabled });
    },
  };
}

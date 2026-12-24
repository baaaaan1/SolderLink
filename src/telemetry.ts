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

export interface UsbIdentity {
  vid: number;
  pid: number;
  serialNumber: string;
}

export interface UsbPort {
  portName: string;
  deviceName: string | null;
  identity: UsbIdentity | null;
  stationCandidate: boolean;
}

export type UsbTarget = { kind: 'port'; portName: string } | { kind: 'station'; identity: UsbIdentity };

export type UsbOperatingMode = 'bootSafe' | 'selfTest' | 'disabled' | 'run' | 'sleep' | 'fault';

export interface UsbRuntimeStatus {
  profile?: 'OFF' | 'BENCH' | null;
  session?: 'OFF' | 'IDLE' | 'RUN' | 'SLEEP' | 'FAULT' | 'LOCKED' | null;
  heatAllowed?: boolean | null;
}

export interface UsbUiTelemetry {
  setpointC?: number | null;
  actualTempC?: number | null;
  standbyState?: boolean | null;
  standbyTimeSec?: number | null;
  standbyTempC?: number | null;
  buzzerState?: boolean | null;
  powerMode?: boolean | null;
  tipCondition?: number | null;
  memory?: ReadonlyArray<number | null> | null;
  condition?: number | null;
  stateText?: string | null;
  dutyPercent?: number | null;
}

export interface UsbTelemetryEvent {
  timestampMs: number;
  state: 'waiting' | 'live' | 'stale' | 'reconnecting' | 'disconnected';
  mode: UsbOperatingMode | null;
  runtime?: UsbRuntimeStatus;
  tipTemperatureC: number | null;
  heaterDutyPercent: number | null;
  pa0Mean: number | null;
  supplyEstimateVolts?: number | null;
  ntcEstimateC: number | null;
  ui?: UsbUiTelemetry | null;
  error: string | null;
  portName?: string;
  station?: UsbIdentity;
  stationSerialSaved?: boolean;
}

export interface FirmwareIdentity {
  cal: string | null;
  ver: string | null;
}

export interface UsbDeviceInfo extends FirmwareIdentity {
  model: 'T210' | 'T115' | 'T245' | 'T12';
  protocol: 1;
  firmware: string | null;
}

export type UsbMonitorEvent = UsbTelemetryEvent | { deviceInfo: UsbDeviceInfo };

export function formatFirmwareIdentity({ cal, ver }: FirmwareIdentity, fw: string | number | null): string | null {
  const version = ver ?? fw?.toString();
  if (!version) return cal;
  const label = /^[0-9]+$/.test(version) ? `v${version}` : version;
  return cal ? `${cal} ${label}` : label;
}

export function deviceInfoForEvent(current: UsbDeviceInfo | undefined, event: UsbMonitorEvent): UsbDeviceInfo | undefined {
  if ('deviceInfo' in event) return event.deviceInfo;
  if (event.state === 'waiting' || event.state === 'reconnecting' || event.state === 'disconnected') return undefined;
  return current;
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

export function hasReading(value: number | null | undefined): value is number {
  return typeof value === 'number' && Number.isFinite(value);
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

export function sameUsbIdentity(first: UsbIdentity | null | undefined, second: UsbIdentity | undefined): boolean {
  return !!first && !!second && first.vid === second.vid && first.pid === second.pid &&
    first.serialNumber === second.serialNumber;
}

export function preferredUsbPort(
  ports: UsbPort[],
  previous: UsbPort | undefined,
  remembered: UsbIdentity | undefined,
): string {
  const current = ports.find((port) => port.portName === previous?.portName);
  if (current && previous && !sameUsbIdentity(previous.identity, remembered) &&
      (!previous.identity || sameUsbIdentity(current.identity, previous.identity))) return current.portName;

  const matches = ports.filter((port) => sameUsbIdentity(port.identity, remembered));
  if (matches.length > 0) return matches.length === 1 ? matches[0].portName : '';

  const candidates = ports.filter((port) => port.stationCandidate);
  if (candidates.length === 1) return candidates[0].portName;
  return ports.length === 1 ? ports[0].portName : '';
}

export function connectUsbTelemetry(
  target: UsbTarget,
  autoReconnect: boolean,
  onMessage: (event: UsbMonitorEvent) => void,
): UsbTelemetrySubscription {
  const subscriptionId = crypto.randomUUID();
  const onEvent = new Channel<UsbMonitorEvent>(onMessage);
  const opened = invoke<void>('connect_usb_telemetry', { subscriptionId, target, autoReconnect, onEvent });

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

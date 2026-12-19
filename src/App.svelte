<script lang="ts">
  import { onMount } from 'svelte';
  import { getVersion } from '@tauri-apps/api/app';
  import { invoke, isTauri } from '@tauri-apps/api/core';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import tauriConfig from '../src-tauri/tauri.conf.json';
  import Icon from './Icon.svelte';
  import type { IconName } from './icons';
  import { messagesByLocale, type Locale } from './i18n';
  import AboutDialog from './AboutDialog.svelte';
  import AppUpdateDialog from './AppUpdateDialog.svelte';
  import FirmwareUpdatePanel from './FirmwareUpdatePanel.svelte';
  import { formatShortcut, shortcuts } from './shortcuts';
  import {
    describeFirmwareError, getFirmwarePackageSelectionError, isFirmwareUid, listStationUsbSerials,
    readFirmwarePackage, updateStationFirmware, validateStationFirmware,
    type FirmwareError, type FirmwarePackageSelectionError, type FirmwareProgress, type FirmwareResult, type FirmwareTarget,
  } from './stationFirmware';
  import TelemetryChart from './TelemetryChart.svelte';
  import TitleBar from './TitleBar.svelte';
  import {
    connectUsbTelemetry,
    formatUsbPort,
    hasReading,
    HISTORY_MS,
    HISTORY_SECONDS,
    listUsbPorts,
    MAX_SAMPLE_GAP_MS,
    MAX_SAMPLES,
    preferredUsbPort,
    SAMPLE_RATE_HZ,
    sameUsbIdentity,
    STALE_AFTER_MS,
    subscribeToMockTelemetry,
    type DeviceState,
    type PlotSample,
    type TelemetrySample,
    type TelemetrySource,
    type UsbDeviceInfo,
    type UsbIdentity,
    type UsbMonitorEvent,
    type UsbPort,
    type UsbTarget,
    type UsbTelemetryEvent,
    type UsbTelemetrySubscription,
  } from './telemetry';

  type View = 'monitor' | 'firmware';
  type Theme = 'system' | 'light' | 'dark';
  type Connection = UsbTelemetryEvent['state'] | 'connected' | 'error';
  type DiagnosticReading = { label: string; value: string | number | null | undefined; unit?: string };
  type DiagnosticGroup = {
    id: string;
    title: string;
    icon: IconName;
    readings: DiagnosticReading[];
  };
  const defaultWindow = tauriConfig.app.windows[0];
  const windowSizes = [
    { id: 'mini', width: defaultWindow.minWidth, height: defaultWindow.minHeight },
    { id: 'compact', width: 640, height: 480 },
    { id: 'default', width: defaultWindow.width, height: defaultWindow.height },
    { id: 'large', width: 1440, height: 900 },
  ] as const;
  const unavailable = '—';
  const modeText: Record<DeviceState, string> = {
    startup: 'Heating',
    active: 'Standby',
    sleep: 'Sleep',
    fault: 'Fault',
    stale: unavailable,
    disconnected: unavailable,
  };
  const usbConditions: Partial<Record<number, { label: string; icon: IconName }>> = {
    8: { label: 'Sleep', icon: 'moon' },
    9: { label: 'Standby', icon: 'timer' },
    10: { label: 'Locked', icon: 'lock' },
    11: { label: 'Heatup', icon: 'flame' },
    12: { label: 'Cooling', icon: 'snowflake' },
    13: { label: 'Stable', icon: 'wave-sine' },
  };
  const history: PlotSample[] = [];
  let lastSample: PlotSample | undefined;
  let lastReceipt = 0;
  let unsubscribeMock: (() => void) | undefined;
  let mounted = false;
  let usbEpoch: number | undefined;
  let usbGap = true;
  let lastUsbReport: UsbTelemetryEvent | undefined;

  const appWindow = isTauri() ? getCurrentWindow() : undefined;
  const systemThemeQuery = window.matchMedia('(prefers-color-scheme: light)');
  const themePreference = 't210-link-theme';
  const languagePreference = 't210-link-language';
  const diagnosticGroupPreference = 't210-link-diagnostics-group';
  const storedTheme = localStorage.getItem(themePreference);
  const autoReconnectPreference = 't210-link-usb-auto-reconnect';
  const rememberedStationPreference = 't210-link-usb-station';
  let view = $state<View>('monitor');
  let maximized = $state(false);
  let windowError = $state<'windowActionFailed' | 'resizeFailed'>();
  let version = $state(tauriConfig.version);
  let aboutDialog: AboutDialog;
  let appUpdateDialog: AppUpdateDialog;
  let theme = $state<Theme>(storedTheme === 'light' || storedTheme === 'system' ? storedTheme : 'dark');
  let locale = $state<Locale>(localStorage.getItem(languagePreference) === 'id' ? 'id' : 'en');
  const messages = $derived(messagesByLocale[locale]);
  const monitor = $derived(messages.monitor);
  const number = $derived(new Intl.NumberFormat(locale, { maximumFractionDigits: 0 }));
  let systemTheme = $state<'light' | 'dark'>(systemThemeQuery.matches ? 'light' : 'dark');
  const activeTheme = $derived(theme === 'system' ? systemTheme : theme);
  let source = $state<TelemetrySource>('usb');
  let paused = $state(false);
  let diagnosticsOpen = $state(false);
  let preferredDiagnosticGroup = $state(localStorage.getItem(diagnosticGroupPreference));
  let diagnosticsBody = $state<HTMLDivElement>();
  let workspace = $state<HTMLElement>();
  let connection = $state<Connection>('disconnected');
  let usbDeviceInfo = $state.raw<UsbDeviceInfo>();
  let usbSession = $state.raw<UsbTelemetrySubscription>();
  let usbOperation = $state<'connecting' | 'disconnecting' | 'setting-reconnect'>();
  let usbAutoReconnect = $state(localStorage.getItem(autoReconnectPreference) === 'true');
  let rememberedStation = $state.raw(readRememberedStation());
  let usbError = $state<string>();
  let portListError = $state<string>();
  let refreshing = $state(false);
  let ports = $state<UsbPort[]>([]);
  let selectedPort = $state('');
  let manuallySelectedPort = false;
  let firmwareFile = $state.raw<File>();
  let firmwarePackageSelectionError = $state<FirmwarePackageSelectionError>();
  let firmwareOperation = $state<'validating' | 'installing'>();
  const firmwareBusy = $derived(!!firmwareOperation);
  let firmwareProgress = $state<FirmwareProgress>();
  let firmwareResult = $state<FirmwareResult>();
  let firmwareError = $state<FirmwareError>();
  let firmwareRecovery = $state(false);
  let firmwareRecoveryUid = $state('');
  let serialHistory = $state.raw<string[]>([]);
  let serialHistoryError = $state(false);
  let unsavedSerial = $state<string>();
  let firmwareSerialBackup = $state.raw<{ target: FirmwareTarget; uid: string }>();
  let serialHistoryRequest = 0;
  let plot = $state.raw<{ samples: PlotSample[]; endMs: number; latest?: PlotSample; usb?: UsbTelemetryEvent }>({
    samples: [],
    endMs: 0,
  });

  const selectedUsbPort = $derived(ports.find((port) => port.portName === selectedPort));
  const selectedPortLabel = $derived(selectedUsbPort ? formatUsbPort(selectedUsbPort) : selectedPort);
  const canRefreshPorts = $derived(!firmwareBusy && !refreshing && !usbOperation &&
    (!usbSession || (!usbAutoReconnect && connection === 'stale')));
  const canSelectPort = $derived(!firmwareBusy && !refreshing && !usbOperation && !usbSession);
  const firmwareTarget = $derived<FirmwareTarget>(firmwareRecovery
    ? { portName: null, recoveryUid: firmwareRecoveryUid.trim().toUpperCase() }
    : { portName: selectedPort, recoveryUid: null });
  const activeSerialBackup = $derived(firmwareSerialBackup?.target.portName === firmwareTarget.portName &&
    firmwareSerialBackup.target.recoveryUid === firmwareTarget.recoveryUid ? firmwareSerialBackup : undefined);
  const connectionStatus = $derived(
    usbOperation === 'connecting' && connection === 'disconnected' ? monitor.waiting :
    usbOperation === 'disconnecting' ? monitor.disconnecting :
    monitor[connection === 'live' ? 'connected' : connection === 'error' ? 'disconnected' : connection]
  );
  const pauseLabel = $derived(paused ? monitor.resume : monitor.pause);
  const canTogglePause = $derived(paused ||
    (connection !== 'waiting' && connection !== 'error' && (source !== 'usb' || plot.samples.length > 0)));
  const diagnosticsError = $derived(source === 'usb' ? portListError ?? usbError : undefined);
  const hasChartReadings = $derived(plot.samples.some((sample) =>
    hasReading(sample.tipTemperatureC) || hasReading(sample.setpointC) || hasReading(sample.heaterDutyPercent)
  ));
  const chartMessage = $derived.by(() => {
    if (source === 'mock') {
      if (plot.samples.length > 0) return;
      if (connection === 'waiting') return monitor.waitingForSamples;
      if (connection === 'error') return monitor.mockFailed;
      return;
    }

    switch (connection) {
      case 'disconnected': return hasChartReadings ? monitor.reconnectUsb : monitor.selectPort;
      case 'reconnecting': return monitor.waitingForReconnect;
      case 'stale': return plot.usb?.runtime || plot.usb?.mode || plot.usb?.ui
        ? monitor.staleReadings
        : monitor.noValidReports;
      case 'live': return hasChartReadings ? undefined : monitor.unavailableChart;
      default: return monitor.waitingForUsb;
    }
  });
  const usbUi = $derived(plot.usb?.ui);
  const usbRuntime = $derived(plot.usb?.runtime);
  const usbConditionId = $derived(usbUi?.condition);
  const usbCondition = $derived(hasReading(usbConditionId) ? usbConditions[usbConditionId] : undefined);
  const faultReported = $derived(plot.usb?.mode === 'fault' || plot.latest?.state === 'fault');
  const statusLabel = $derived.by(() => {
    if (faultReported) return monitor.fault;
    if (hasReading(usbConditionId)) return usbCondition?.label ?? String(usbConditionId);
    if (usbRuntime?.session) return usbRuntime.session;
    return plot.latest?.state ? modeText[plot.latest.state] : unavailable;
  });
  const thermalReadings = $derived([
    {
      label: monitor.actual,
      value: plot.latest?.tipTemperatureC ?? null,
      unit: '°C',
      series: 'tip',
      icon: 'thermometer',
    },
    {
      label: monitor.setpoint,
      value: usbUi?.setpointC ?? plot.latest?.setpointC ?? null,
      unit: '°C',
      series: 'setpoint',
      icon: 'target',
    },
    {
      label: monitor.power,
      value: plot.latest?.heaterDutyPercent ?? null,
      unit: '%',
      series: 'heater',
      icon: 'zap',
    },
  ] as const);
  const diagnosticGroups = $derived.by<DiagnosticGroup[]>(() => {
    const capture: DiagnosticGroup = {
      id: 'capture',
      title: monitor.capture,
      icon: 'chart-line',
      readings: [{ label: monitor.historyWindow, value: HISTORY_SECONDS, unit: 's' }],
    };
    if (source === 'mock') {
      capture.readings.unshift({ label: monitor.mockSampleRate, value: SAMPLE_RATE_HZ, unit: 'Hz' });
      return [capture];
    }

    const firmware = usbDeviceInfo?.firmware;
    const firmwareLabel = firmware && /^[0-9]+$/.test(firmware) ? `v${firmware}` : firmware;
    const showNextionPower = usbRuntime || hasReading(plot.usb?.heaterDutyPercent);
    const groups: DiagnosticGroup[] = [
      {
        id: 'power',
        title: monitor.power,
        icon: 'zap',
        readings: [
          { label: monitor.supplyVoltageEstimate, value: plot.latest?.supplyEstimateVolts, unit: 'V' },
          { label: monitor.nextionPower, value: showNextionPower ? usbUi?.dutyPercent : undefined, unit: '%' },
          { label: monitor.powerMode, value: diagnosticToggle(usbUi?.powerMode, 'Normal', 'Smooth') },
        ],
      },
      {
        id: 'station',
        title: monitor.station,
        icon: 'microchip',
        readings: [
          { label: monitor.stationModel, value: usbDeviceInfo?.model },
          { label: messages.firmware.version, value: firmwareLabel },
          { label: monitor.usbSession, value: usbRuntime?.session },
          { label: monitor.heatAllowed, value: diagnosticToggle(usbRuntime?.heatAllowed, monitor.allowed, monitor.blocked) },
          { label: monitor.systemCondition, value: usbUi?.stateText },
          { label: monitor.buzzerSound, value: diagnosticToggle(usbUi?.buzzerState) },
        ],
      },
      {
        id: 'standby',
        title: monitor.timer,
        icon: 'timer',
        readings: [
          { label: monitor.standbyState, value: diagnosticToggle(usbUi?.standbyState) },
          { label: monitor.standbyTime, value: usbUi?.standbyTimeSec, unit: 's' },
          { label: monitor.standbyTemp, value: usbUi?.standbyTempC, unit: '°C' },
        ],
      },
      {
        id: 'presets',
        title: monitor.memory,
        icon: 'bookmark',
        readings: usbUi?.memory?.map((value, index) => ({ label: `M${index + 1}`, value, unit: '°C' })) ?? [],
      },
      capture,
    ];
    return groups.map((group) => ({
      ...group,
      readings: group.readings.filter(({ value }) =>
        typeof value === 'string' ? value.trim() !== '' : hasReading(value)
      ),
    })).filter((group) => group.readings.length > 0);
  });
  const activeDiagnosticGroup = $derived(
    preferredDiagnosticGroup === 'all' || diagnosticGroups.some((group) => group.id === preferredDiagnosticGroup)
      ? preferredDiagnosticGroup
      : diagnosticGroups[0]?.id
  );

  function diagnosticToggle(value: boolean | null | undefined, on = 'On', off = 'Off'): string | undefined {
    return typeof value === 'boolean' ? (value ? on : off) : undefined;
  }

  function publish(endMs: number, latest?: PlotSample) {
    const cutoff = endMs - HISTORY_MS;
    while ((history[0]?.timestampMs ?? Infinity) < cutoff) history.shift();
    if (!paused) plot = { endMs, latest, samples: history.slice(), usb: lastUsbReport };
  }

  function record(entry: PlotSample) {
    lastSample = entry;
    history.push(entry);
    if (history.length > MAX_SAMPLES) history.shift();
    publish(entry.timestampMs, entry);
  }

  function onMockSample(sample: TelemetrySample) {
    const receivedAt = performance.now();
    if (!Number.isFinite(sample.timestampMs) || sample.timestampMs < 0) return;
    if (lastSample && sample.timestampMs <= lastSample.timestampMs) return;

    const nextConnection = sample.state === 'stale' || sample.state === 'disconnected'
      ? sample.state
      : 'connected';
    const available = nextConnection === 'connected';
    const entry = {
      ...sample,
      tipTemperatureC: available ? sample.tipTemperatureC : null,
      setpointC: available ? sample.setpointC : null,
      heaterDutyPercent: available ? sample.heaterDutyPercent : null,
      gapBefore: lastSample !== undefined && (
        sample.timestampMs - lastSample.timestampMs > MAX_SAMPLE_GAP_MS ||
        receivedAt - lastReceipt >= STALE_AFTER_MS
      ),
    };
    lastReceipt = receivedAt;
    connection = nextConnection;
    record(entry);
  }

  function startMock() {
    connection = 'waiting';
    unsubscribeMock = subscribeToMockTelemetry(onMockSample, (error) => {
      console.error('Could not start mock telemetry.', error);
      connection = 'error';
    });
  }

  function showMockLatest() {
    if (!lastSample) return;
    const age = performance.now() - lastReceipt;
    if (age >= STALE_AFTER_MS) {
      if (connection !== 'disconnected') connection = 'stale';
      publish(lastSample.timestampMs + age);
    } else {
      publish(lastSample.timestampMs, lastSample);
    }
  }

  function clearUsbReading() {
    usbGap = true;
    if (lastSample || plot.usb !== lastUsbReport) {
      publish(Math.max(performance.now(), lastSample?.timestampMs ?? 0));
    }
  }

  function readRememberedStation(): UsbIdentity | undefined {
    try {
      const identity: Partial<UsbIdentity> | null = JSON.parse(localStorage.getItem(rememberedStationPreference) ?? 'null');
      if (identity && typeof identity.vid === 'number' && typeof identity.pid === 'number' &&
          typeof identity.serialNumber === 'string' && identity.serialNumber.trim()) {
        return { vid: identity.vid, pid: identity.pid, serialNumber: identity.serialNumber };
      }
    } catch {
      // A missing or unreadable preference leaves manual selection available.
    }
  }

  function rememberStation(identity: UsbIdentity) {
    if (sameUsbIdentity(identity, rememberedStation)) return;
    rememberedStation = identity;
    try {
      localStorage.setItem(rememberedStationPreference, JSON.stringify(identity));
    } catch (error) {
      console.error('Could not save the USB station.', error);
    }
  }

  function onUsbEvent(event: UsbMonitorEvent) {
    if ('deviceInfo' in event) {
      usbDeviceInfo = event.deviceInfo;
      return;
    }
    if (event.state === 'waiting' || event.state === 'reconnecting' || event.state === 'disconnected') {
      usbDeviceInfo = undefined;
    }
    const portName = event.portName;
    if (portName && (portName !== selectedPort || !selectedUsbPort)) {
      if (portName !== selectedPort) manuallySelectedPort = false;
      selectedPort = portName;
      const session = usbSession;
      void listUsbPorts().then((next) => {
        if (mounted && usbSession === session && selectedPort === portName && !firmwareBusy) ports = next;
      }).catch(console.error);
    }
    if (event.station) {
      rememberStation(event.station);
      if (event.stationSerialSaved === false) unsavedSerial = event.station.serialNumber;
      if (event.stationSerialSaved) {
        if (unsavedSerial === event.station.serialNumber) unsavedSerial = undefined;
        if (view === 'firmware') void refreshSerialHistory();
      }
    }
    usbEpoch ??= performance.now() - event.timestampMs;
    connection = event.state;
    lastUsbReport = event;

    if (event.state !== 'live') {
      clearUsbReading();
      if (event.state === 'disconnected') usbSession = undefined;
      if (event.state !== 'stale') {
        usbError = event.error ?? undefined;
      }
      return;
    }

    const timestampMs = Math.max(usbEpoch + event.timestampMs, (lastSample?.timestampMs ?? -1) + 1);
    record({
      timestampMs,
      state: null,
      tipTemperatureC: event.ui?.actualTempC ?? event.tipTemperatureC ?? null,
      setpointC: event.ui?.setpointC ?? null,
      heaterDutyPercent: event.runtime ? event.heaterDutyPercent : event.heaterDutyPercent ?? event.ui?.dutyPercent ?? null,
      supplyEstimateVolts: event.supplyEstimateVolts,
      gapBefore: lastSample !== undefined && (usbGap || timestampMs - lastSample.timestampMs > MAX_SAMPLE_GAP_MS),
    });
    usbGap = false;
  }

  async function refreshPorts() {
    if (!canRefreshPorts) return;
    refreshing = true;
    portListError = undefined;
    try {
      // An unplug can leave the old COM handle open if reads only time out.
      if (usbSession && !(await disconnectUsb())) return;
      const previous = manuallySelectedPort ? selectedUsbPort : undefined;
      ports = await listUsbPorts();
      selectedPort = preferredUsbPort(ports, previous, rememberedStation);
      manuallySelectedPort = previous?.portName === selectedPort;
    } catch (error) {
      ports = [];
      selectedPort = '';
      manuallySelectedPort = false;
      portListError = String(error);
    } finally {
      refreshing = false;
    }
  }

  async function connectUsb() {
    if (!selectedPort) return;
    await openUsb({ kind: 'port', portName: selectedPort });
  }

  async function initializeUsb() {
    await refreshPorts();
    await reconnectRememberedStation();
  }

  async function reconnectRememberedStation() {
    if (usbAutoReconnect && rememberedStation &&
        (!selectedPort || sameUsbIdentity(selectedUsbPort?.identity, rememberedStation))) {
      await openUsb({ kind: 'station', identity: rememberedStation });
    }
  }

  async function openUsb(target: UsbTarget) {
    if (!mounted || firmwareBusy || source !== 'usb' || usbSession || usbOperation || refreshing) return;
    usbOperation = 'connecting';
    usbError = undefined;
    usbEpoch = undefined;
    try {
      const session = connectUsbTelemetry(target, usbAutoReconnect, (event) => {
        if (mounted && usbSession === session && usbOperation !== 'disconnecting') onUsbEvent(event);
      });
      usbSession = session;
      await session.opened;
      if (usbSession === session && connection === 'disconnected') connection = 'waiting';
    } catch (error) {
      usbSession = undefined;
      connection = 'disconnected';
      usbDeviceInfo = undefined;
      usbError = String(error);
      lastUsbReport = undefined;
      clearUsbReading();
    } finally {
      usbOperation = undefined;
    }
  }

  async function disconnectUsb(): Promise<boolean> {
    if (!usbSession) return true;
    usbOperation = 'disconnecting';
    try {
      await usbSession.disconnect();
      usbSession = undefined;
      usbError = undefined;
      connection = 'disconnected';
      usbDeviceInfo = undefined;
      lastUsbReport = undefined;
      clearUsbReading();
      return true;
    } catch (error) {
      usbError = String(error);
      return false;
    } finally {
      usbOperation = undefined;
    }
  }

  function selectFirmwarePackage(file?: File) {
    if (firmwareBusy) return;
    firmwareProgress = undefined;
    firmwareResult = undefined;
    firmwareError = undefined;
    firmwarePackageSelectionError = file ? getFirmwarePackageSelectionError(file) : undefined;
    firmwareFile = firmwarePackageSelectionError ? undefined : file;
  }

  function selectUsbPort(portName: string) {
    if (!canSelectPort) return;
    selectedPort = portName;
    manuallySelectedPort = true;
  }

  async function refreshSerialHistory() {
    if (!appWindow) return;
    const request = ++serialHistoryRequest;
    try {
      const serials = await listStationUsbSerials();
      if (!mounted || request !== serialHistoryRequest) return;
      serialHistory = serials.filter(isFirmwareUid);
      serialHistoryError = false;
      if (unsavedSerial && serials.includes(unsavedSerial)) unsavedSerial = undefined;
      if (firmwareSerialBackup && serials.includes(firmwareSerialBackup.uid)) firmwareSerialBackup = undefined;
    } catch (error) {
      if (!mounted || request !== serialHistoryRequest) return;
      serialHistoryError = true;
      console.error('Could not read saved station USB serial numbers.', error);
    }
  }

  async function installFirmware(backedUpUid?: string) {
    const file = firmwareFile;
    if (!appWindow || !file || firmwareBusy || usbOperation || refreshing) return;
    const target = firmwareTarget;
    if (target.recoveryUid !== null ? !isFirmwareUid(target.recoveryUid) : !target.portName) return;
    firmwareOperation = 'validating';
    firmwareProgress = undefined;
    firmwareResult = undefined;
    firmwareError = undefined;
    let updatedStation: UsbIdentity | undefined;
    try {
      const firmware = await readFirmwarePackage(file);
      await validateStationFirmware(firmware);
      if (!mounted) return;
      firmwareOperation = 'installing';
      if (!(await disconnectUsb())) throw new Error(usbError ?? messages.firmware.releaseFailed);
      const outcome = await updateStationFirmware(firmware, target, (progress) => {
        if (!mounted || !firmwareBusy) return;
        firmwareProgress = progress;
        if (progress.uid) firmwareRecoveryUid = progress.uid;
      }, backedUpUid);
      if (outcome.status === 'serialBackupRequired') {
        firmwareSerialBackup = { target, uid: outcome.uid };
        unsavedSerial = outcome.uid;
        return;
      }
      const result = outcome.station;
      firmwareSerialBackup = undefined;
      firmwareResult = result;
      firmwareRecovery = false;
      updatedStation = result.identity;
      rememberStation(result.identity);
      selectedPort = result.portName;
      manuallySelectedPort = false;
      try {
        ports = await listUsbPorts();
        portListError = undefined;
      } catch (error) {
        portListError = String(error);
      }
    } catch (error) {
      firmwareError = describeFirmwareError(error);
    } finally {
      firmwareOperation = undefined;
      void refreshSerialHistory();
    }
    if (updatedStation) await openUsb({ kind: 'station', identity: updatedStation });
  }

  async function toggleUsbAutoReconnect(enabled: boolean) {
    if (firmwareBusy || usbOperation) return;
    usbOperation = 'setting-reconnect';
    try {
      if (usbSession) await usbSession.setAutoReconnect(enabled);
      usbAutoReconnect = enabled;
      localStorage.setItem(autoReconnectPreference, String(enabled));
    } catch (error) {
      usbError = String(error);
    } finally {
      usbOperation = undefined;
    }
    await reconnectRememberedStation();
  }

  async function changeSource(next: TelemetrySource) {
    if (firmwareBusy || source === next || usbOperation) return;
    if (usbSession && !(await disconnectUsb())) return;
    unsubscribeMock?.();
    unsubscribeMock = undefined;
    history.length = 0;
    lastSample = undefined;
    lastReceipt = 0;
    paused = false;
    usbGap = true;
    usbError = undefined;
    lastUsbReport = undefined;
    plot = { samples: [], endMs: 0 };
    source = next;
    if (source === 'mock') {
      startMock();
    } else {
      connection = 'disconnected';
      void initializeUsb();
    }
  }

  function togglePause() {
    paused = !paused;
    if (paused) return;
    if (source === 'mock') {
      showMockLatest();
    } else if (lastSample && connection === 'live') {
      publish(lastSample.timestampMs, lastSample);
    } else {
      clearUsbReading();
    }
  }

  function readView() {
    setView(window.location.hash === '#firmware' ? 'firmware' : 'monitor');
  }

  function openView(next: View) {
    setView(next);
    window.history.replaceState(null, '', `#${next}`);
  }

  function setView(next: View) {
    if (next !== view) workspace?.scrollTo(0, 0);
    view = next;
    if (next === 'firmware') void refreshSerialHistory();
  }

  function changeTheme(next: Theme) {
    theme = next;
    localStorage.setItem(themePreference, next);
  }

  function changeLanguage(next: Locale) {
    locale = next;
    localStorage.setItem(languagePreference, next);
  }

  function chooseDiagnosticGroup(group: string) {
    preferredDiagnosticGroup = group;
    diagnosticsBody?.scrollTo(0, 0);
    try {
      localStorage.setItem(diagnosticGroupPreference, group);
    } catch {
      // Keep the current selection usable when persistent storage is unavailable.
    }
  }

  function onSystemThemeChange(event: MediaQueryListEvent) {
    systemTheme = event.matches ? 'light' : 'dark';
  }

  $effect.pre(() => {
    document.documentElement.dataset.theme = activeTheme;
    document.documentElement.lang = locale;
  });

  function runWindowAction(action: 'minimize' | 'toggleMaximize' | 'close' | { width: number; height: number }) {
    if (!appWindow) return;
    windowError = undefined;
    const request = typeof action === 'string' ? appWindow[action]() : invoke<void>('resize_window', action);
    void request.catch((error) => {
      console.error(error);
      windowError = typeof action === 'string' ? 'windowActionFailed' : 'resizeFailed';
    });
  }

  function toggleDiagnostics() {
    if (diagnosticsOpen && document.getElementById('diagnostics-panel')?.contains(document.activeElement)) {
      closeDiagnostics();
      return;
    }
    diagnosticsOpen = !diagnosticsOpen;
  }

  function closeDiagnostics() {
    diagnosticsOpen = false;
    document.getElementById('diagnostics-toggle')?.focus({ preventScroll: true });
  }

  onMount(() => {
    mounted = true;
    readView();
    systemThemeQuery.addEventListener('change', onSystemThemeChange);

    let unlistenResize: (() => void) | undefined;
    const nativeWindow = appWindow;
    if (nativeWindow) {
      void initializeUsb();
      let resizeRevision = 0;
      const syncMaximized = () => {
        const revision = ++resizeRevision;
        void nativeWindow.isMaximized().then((next) => {
          if (mounted && revision === resizeRevision) maximized = next;
        }).catch(console.error);
      };
      void nativeWindow.onResized(syncMaximized).then((unlisten) => {
        if (mounted) {
          unlistenResize = unlisten;
          syncMaximized();
        } else {
          unlisten();
        }
      }).catch(console.error);
      void getVersion().then((next) => {
        if (mounted) version = next;
      }).catch(console.error);
    }

    const watchdog = window.setInterval(() => {
      if (!lastSample) return;
      if (source === 'usb' && connection !== 'live') clearUsbReading();
      if (source === 'mock' && performance.now() - lastReceipt >= STALE_AFTER_MS) showMockLatest();
    }, 250);
    return () => {
      mounted = false;
      window.clearInterval(watchdog);
      systemThemeQuery.removeEventListener('change', onSystemThemeChange);
      unlistenResize?.();
      unsubscribeMock?.();
      void usbSession?.disconnect().catch(console.error);
    };
  });
</script>

<svelte:window onhashchange={readView} />

<TitleBar
  {locale}
  {messages}
  {ports}
  {selectedPort}
  {selectedPortLabel}
  {source}
  {refreshing}
  {canRefreshPorts}
  usbConnected={!!usbSession}
  usbBusy={firmwareBusy || !!usbOperation}
  {usbAutoReconnect}
  {view}
  {paused}
  {canTogglePause}
  {diagnosticsOpen}
  {theme}
  {version}
  nativeWindow={!!appWindow}
  {maximized}
  {windowSizes}
  onSelectPort={selectUsbPort}
  onRefresh={refreshPorts}
  onConnect={connectUsb}
  onDisconnect={disconnectUsb}
  onToggleAutoReconnect={toggleUsbAutoReconnect}
  onSource={changeSource}
  onViewChange={openView}
  onTogglePause={togglePause}
  onToggleDiagnostics={toggleDiagnostics}
  onTheme={changeTheme}
  onLanguage={changeLanguage}
  onCheckForUpdates={() => appUpdateDialog.open()}
  onAbout={() => aboutDialog.open()}
  onResizeWindow={(width, height) => runWindowAction({ width, height })}
  onMinimize={() => runWindowAction('minimize')}
  onToggleMaximize={() => runWindowAction('toggleMaximize')}
  onClose={() => runWindowAction('close')}
/>

<main class={['shell workspace', view === 'monitor' ? 'monitor-workspace' : 'firmware-workspace']} bind:this={workspace}>
  {#if windowError}
    <p class="workspace-error" role="alert">{messages.titleBar[windowError]}</p>
  {/if}
  {#if view === 'monitor'}
    <section class="instrument monitor-instrument" aria-labelledby="history-heading">
      <div class="connection-meta">
        <div class="monitor-source">
          <span class="source-label" data-source={source}>
            <Icon name={source === 'mock' ? 'flask-conical' : 'usb'} size={14} />
            {messages.sources[source]}
          </span>
          <span class="connection" data-state={connection} role="status" title={usbSession ? selectedPortLabel : undefined}>
            {connectionStatus}{usbSession && usbDeviceInfo ? ` · ${usbDeviceInfo.model}` : ''}{usbSession && selectedPort ? ` · ${selectedPort}` : ''}
          </span>
        </div>
        <span class="visually-hidden" role="status">{paused ? monitor.captureContinues : ''}</span>
        <span class="visually-hidden" role="status">{diagnosticsError ? monitor.usbError : ''}</span>
        <span class="visually-hidden" role="status">{faultReported ? monitor.fault : ''}</span>
        <div class="monitor-actions">
          <button
            id="diagnostics-toggle"
            class="diagnostics-toggle"
            type="button"
            aria-expanded={diagnosticsOpen}
            aria-controls="diagnostics-panel"
            aria-keyshortcuts={shortcuts.diagnostics}
            title={`${diagnosticsOpen ? monitor.hideDiagnostics : monitor.showDiagnostics} (${formatShortcut(shortcuts.diagnostics)})`}
            onclick={toggleDiagnostics}
          >
            <Icon name="list-tree" size={16} />
            {monitor.diagnostics}
            {#if diagnosticsError}
              <span class="diagnostics-indicator" aria-hidden="true"></span>
            {/if}
          </button>
          <button
            class="pause-button"
            data-paused={paused}
            type="button"
            aria-keyshortcuts={shortcuts.pause}
            aria-label={paused ? messages.titleBar.resumeView : messages.titleBar.pauseView}
            title={`${paused ? messages.titleBar.resumeView : messages.titleBar.pauseView} (${formatShortcut(shortcuts.pause)})`}
            disabled={!canTogglePause}
            onclick={togglePause}
          >
            <Icon name={paused ? 'play' : 'pause'} size={15} />
            {pauseLabel}
          </button>
        </div>
      </div>

      <div class="monitor-content">
        <dl class="readings" aria-label={monitor.readouts}>
          {#each thermalReadings as reading (reading.series)}
            <div class={['reading', { 'tip-reading': reading.series === 'tip' }]} data-series={reading.series}>
              <dt title={reading.series === 'heater' && usbRuntime?.profile === 'BENCH' ? monitor.lastCommandedDuty : undefined}>
                <Icon name={reading.icon} size={14} />{reading.label}
              </dt>
              <dd class={['reading-value', { unavailable: !hasReading(reading.value) }]}>
                {#if hasReading(reading.value)}
                  {number.format(reading.value)} <span class="unit">{reading.unit}</span>
                {:else}
                  {unavailable}
                {/if}
              </dd>
            </div>
          {/each}
          <div class={['reading mode-reading', { fault: faultReported }]}>
            <dt><Icon name={faultReported ? 'triangle-exclamation-point' : 'activity'} size={14} />{monitor.status}</dt>
            <dd data-condition={usbConditionId} class={{ unavailable: statusLabel === unavailable }}>
              {#if usbCondition && !faultReported}
                <Icon name={usbCondition.icon} size={16} />
              {/if}
              {statusLabel}
            </dd>
          </div>
        </dl>

        <div class="chart" data-empty={!hasChartReadings}>
          <TelemetryChart
            samples={plot.samples}
            endMs={plot.endMs}
            {source}
            {paused}
            theme={activeTheme}
            messages={monitor}
            emptyMessage={hasChartReadings ? undefined : chartMessage}
            notice={hasChartReadings ? chartMessage : undefined}
          />
        </div>

        <aside class="diagnostics" id="diagnostics-panel" aria-labelledby="diagnostics-heading" hidden={!diagnosticsOpen}>
          <header class="diagnostics-header">
            <h2 class="diagnostics-heading" id="diagnostics-heading">
              <Icon name="list-tree" size={16} />
              {monitor.diagnostics}
            </h2>
            {#if diagnosticGroups.length > 1}
              <div class="diagnostics-group-picker">
                <select aria-label={monitor.diagnosticGroup} value={activeDiagnosticGroup}
                  onchange={(event) => chooseDiagnosticGroup(event.currentTarget.value)}>
                  <option value="all">{monitor.allDiagnosticGroups}</option>
                  {#each diagnosticGroups as group (group.id)}
                    <option value={group.id}>{group.title}</option>
                  {/each}
                </select>
                <span class="diagnostics-picker-chevron"><Icon name="chevron-right" size={14} /></span>
              </div>
            {/if}
            <button class="diagnostics-close" type="button" aria-label={monitor.hideDiagnostics} title={monitor.hideDiagnostics}
              onclick={closeDiagnostics}>
              <Icon name="x" size={16} />
            </button>
          </header>
          <!-- svelte-ignore a11y_no_noninteractive_tabindex (Make the scroll area keyboard accessible.) -->
          <div class="diagnostics-body" class:filtered={diagnosticGroups.length > 1 && activeDiagnosticGroup !== 'all'}
            role="group" aria-labelledby="diagnostics-heading" tabindex="0" bind:this={diagnosticsBody}>
            {#if diagnosticsError}
              <p class="diagnostics-error">
                <strong>{portListError ? monitor.portListFailed : monitor.usbConnectionIssue}</strong>
                {diagnosticsError}
              </p>
            {/if}
            {#each diagnosticGroups as group (group.id)}
              <section class="diagnostics-group" aria-labelledby={`diagnostics-${group.id}`}
                data-group={group.id}
                data-selected={activeDiagnosticGroup === 'all' || activeDiagnosticGroup === group.id}>
                <h3 class="diagnostics-group-title" id={`diagnostics-${group.id}`}>
                  <Icon name={group.icon} size={14} />
                  {group.title}
                </h3>
                <dl class="diagnostics-readings">
                  {#each group.readings as reading (reading.label)}
                    <div>
                      <dt>{reading.label}</dt>
                      <dd class:measurement={typeof reading.value === 'number'}>
                        {typeof reading.value === 'number' ? number.format(reading.value) : reading.value}{#if reading.unit}<span class="unit">&nbsp;{reading.unit}</span>{/if}
                      </dd>
                    </div>
                  {/each}
                </dl>
              </section>
            {/each}
          </div>
        </aside>
      </div>
    </section>
  {:else}
    <FirmwareUpdatePanel
      messages={messages.firmware}
      {locale}
      nativeWindow={!!appWindow}
      {ports}
      {selectedPort}
      {selectedPortLabel}
      {portListError}
      {refreshing}
      {canSelectPort}
      {canRefreshPorts}
      monitorConnected={!!usbSession}
      busy={firmwareBusy}
      validating={firmwareOperation === 'validating'}
      usbBusy={refreshing || !!usbOperation}
      packageName={firmwareFile?.name}
      packageSelectionError={firmwarePackageSelectionError}
      progress={firmwareProgress}
      result={firmwareResult}
      error={firmwareError}
      {serialHistory}
      {serialHistoryError}
      unsavedSerial={activeSerialBackup?.uid ?? unsavedSerial}
      serialBackupRequired={!!activeSerialBackup}
      bind:recovery={firmwareRecovery}
      bind:recoveryUid={firmwareRecoveryUid}
      onSelectPackage={selectFirmwarePackage}
      onSelectPort={selectUsbPort}
      onRefreshPorts={refreshPorts}
      onStart={() => installFirmware()}
      onContinueWithoutSaving={() => {
        if (activeSerialBackup) void installFirmware(activeSerialBackup.uid);
      }}
      onRefreshSerialHistory={refreshSerialHistory}
    />
  {/if}
</main>

<AboutDialog bind:this={aboutDialog} {version} messages={messages.about} onCheckForUpdates={() => appUpdateDialog.open()} />
<AppUpdateDialog bind:this={appUpdateDialog} {version} {locale} messages={messages.update} nativeWindow={!!appWindow} />

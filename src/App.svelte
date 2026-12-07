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
  import { isFirmwarePackage, isFirmwareUid, updateStationFirmware, type FirmwareProgress, type FirmwareResult, type FirmwareTarget } from './stationFirmware';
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
    SAMPLE_RATE_HZ,
    STALE_AFTER_MS,
    subscribeToMockTelemetry,
    type DeviceState,
    type PlotSample,
    type TelemetrySample,
    type TelemetrySource,
    type UsbPort,
    type UsbTelemetryEvent,
    type UsbTelemetrySubscription,
  } from './telemetry';

  type View = 'monitor' | 'firmware';
  type Theme = 'system' | 'light' | 'dark';
  type Connection = UsbTelemetryEvent['state'] | 'connected' | 'error';
  type WindowWidthChange = { previousWidth: number; width: number };
  type DiagnosticReading = { label: string; value: string; unit?: string };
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
  const storedTheme = localStorage.getItem(themePreference);
  const autoReconnectPreference = 't210-link-usb-auto-reconnect';
  const diagnosticsLayoutWidth = 700;
  const diagnosticsExtraWidth = 252;
  let diagnosticsWidthChange: WindowWidthChange | null = null;
  let diagnosticsResize = Promise.resolve();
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
  let connection = $state<Connection>('disconnected');
  let usbSession = $state.raw<UsbTelemetrySubscription>();
  let usbOperation = $state<'connecting' | 'disconnecting' | 'setting-reconnect'>();
  let usbAutoReconnect = $state(localStorage.getItem(autoReconnectPreference) === 'true');
  let usbError = $state<string>();
  let portListError = $state<string>();
  let refreshing = $state(false);
  let ports = $state<UsbPort[]>([]);
  let selectedPort = $state('');
  let firmwareFile = $state.raw<File>();
  let firmwarePackageInvalid = $state(false);
  let firmwareBusy = $state(false);
  let firmwareProgress = $state<FirmwareProgress>();
  let firmwareResult = $state<FirmwareResult>();
  let firmwareError = $state<string>();
  let firmwareRecovery = $state(false);
  let firmwareRecoveryUid = $state('');
  let plot = $state.raw<{ samples: PlotSample[]; endMs: number; latest?: PlotSample; usb?: UsbTelemetryEvent }>({
    samples: [],
    endMs: 0,
  });

  const selectedUsbPort = $derived(ports.find((port) => port.portName === selectedPort));
  const selectedPortLabel = $derived(selectedUsbPort ? formatUsbPort(selectedUsbPort) : selectedPort);
  const canRefreshPorts = $derived(!firmwareBusy && !refreshing && !usbOperation &&
    (!usbSession || (!usbAutoReconnect && connection === 'stale')));
  const canSelectPort = $derived(!firmwareBusy && !refreshing && !usbOperation && !usbSession);
  const connectionStatus = $derived(
    usbOperation === 'connecting' && connection === 'disconnected' ? monitor.waiting :
    usbOperation === 'disconnecting' ? monitor.disconnecting :
    monitor[connection === 'live' ? 'connected' : connection === 'error' ? 'disconnected' : connection]
  );
  const pauseLabel = $derived(paused ? monitor.resume : monitor.pause);
  const diagnosticsError = $derived(source === 'usb' ? portListError ?? usbError : undefined);
  const usbChartMessage = $derived.by(() => {
    if (source !== 'usb' || plot.samples.some((sample) =>
      hasReading(sample.tipTemperatureC) || hasReading(sample.setpointC) || hasReading(sample.heaterDutyPercent)
    )) return;

    switch (connection) {
      case 'disconnected': return monitor.selectPort;
      case 'reconnecting': return monitor.waitingForReconnect;
      case 'stale': return plot.usb?.mode || plot.usb?.ui
        ? monitor.staleReadings
        : monitor.noValidReports;
      case 'live': return monitor.unavailableChart;
      default: return monitor.waitingForUsb;
    }
  });
  const usbUi = $derived(plot.usb?.ui);
  const usbCondition = $derived(usbUi ? usbConditions[usbUi.condition] : undefined);
  const statusLabel = $derived(
    usbUi
      ? usbCondition?.label ?? String(usbUi.condition)
      : plot.latest?.state ? modeText[plot.latest.state] : unavailable,
  );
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
      icon: 'chart-no-axes-combined',
      readings: [{ label: monitor.historyWindow, value: number.format(HISTORY_SECONDS), unit: 's' }],
    };
    if (source === 'mock') {
      capture.readings.unshift({ label: monitor.mockSampleRate, value: number.format(SAMPLE_RATE_HZ), unit: 'Hz' });
      return [capture];
    }

    const supplyVoltage = plot.latest?.supplyEstimateVolts ?? null;
    const power: DiagnosticGroup = {
      id: 'power',
      title: monitor.power,
      icon: 'zap',
      readings: [diagnosticNumber(monitor.supplyVoltageEstimate, supplyVoltage, 'V')],
    };
    if (!usbUi) return [power, capture];

    if (hasReading(plot.usb?.heaterDutyPercent ?? null)) {
      power.readings.push(diagnosticNumber(monitor.nextionPower, usbUi.dutyPercent, '%'));
    }
    power.readings.push({ label: monitor.powerMode, value: usbUi.powerMode ? 'Normal' : 'Smooth' });

    return [
      power,
      {
        id: 'station',
        title: monitor.station,
        icon: 'activity',
        readings: [
          { label: monitor.systemCondition, value: usbUi.stateText },
          { label: monitor.buzzerSound, value: usbUi.buzzerState ? 'On' : 'Off' },
        ],
      },
      {
        id: 'standby',
        title: monitor.timer,
        icon: 'timer',
        readings: [
          {
            label: monitor.standbyState,
            value: usbUi.standbyState === null ? unavailable : usbUi.standbyState ? 'On' : 'Off',
          },
          diagnosticNumber(monitor.standbyTime, usbUi.standbyTimeSec, 's'),
          diagnosticNumber(monitor.standbyTemp, usbUi.standbyTempC, '°C'),
        ],
      },
      {
        id: 'presets',
        title: monitor.memory,
        icon: 'bookmark',
        readings: usbUi.memory.map((value, index) => diagnosticNumber(`M${index + 1}`, value, '°C')),
      },
      capture,
    ];
  });

  function diagnosticNumber(label: string, value: number | null, unit: string): DiagnosticReading {
    return hasReading(value) ? { label, value: number.format(value), unit } : { label, value: unavailable };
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

  function onUsbEvent(event: UsbTelemetryEvent) {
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
      heaterDutyPercent: event.heaterDutyPercent ?? event.ui?.dutyPercent ?? null,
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
      ports = await listUsbPorts();
      if (!ports.some((port) => port.portName === selectedPort)) {
        selectedPort = ports.length === 1 ? ports[0].portName : '';
      }
    } catch (error) {
      ports = [];
      selectedPort = '';
      portListError = String(error);
    } finally {
      refreshing = false;
    }
  }

  async function connectUsb() {
    if (firmwareBusy || source !== 'usb' || !selectedPort || usbSession || usbOperation || refreshing) return;
    usbOperation = 'connecting';
    usbError = undefined;
    usbEpoch = undefined;
    try {
      const session = connectUsbTelemetry(selectedPort, usbAutoReconnect, (event) => {
        if (mounted && usbSession === session && usbOperation !== 'disconnecting') onUsbEvent(event);
      });
      usbSession = session;
      await session.opened;
      if (usbSession === session && connection === 'disconnected') connection = 'waiting';
    } catch (error) {
      usbSession = undefined;
      connection = 'disconnected';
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
    firmwarePackageInvalid = !!file && !isFirmwarePackage(file);
    firmwareFile = firmwarePackageInvalid ? undefined : file;
  }

  function selectUsbPort(portName: string) {
    if (canSelectPort) selectedPort = portName;
  }

  async function installFirmware() {
    if (!appWindow || !firmwareFile || firmwareBusy || usbOperation || refreshing) return;
    const recoveryUid = firmwareRecoveryUid.trim().toUpperCase();
    if (firmwareRecovery ? !isFirmwareUid(recoveryUid) : !selectedPort) return;
    const target: FirmwareTarget = firmwareRecovery
      ? { portName: null, recoveryUid }
      : { portName: selectedPort, recoveryUid: null };
    firmwareBusy = true;
    firmwareProgress = undefined;
    firmwareResult = undefined;
    firmwareError = undefined;
    try {
      if (!(await disconnectUsb())) throw new Error(usbError ?? messages.firmware.releaseFailed);
      const result = await updateStationFirmware(firmwareFile, target, (progress) => {
        if (!mounted || !firmwareBusy) return;
        firmwareProgress = progress;
        if (progress.uid) firmwareRecoveryUid = progress.uid;
      });
      firmwareResult = result;
      firmwareRecovery = false;
      selectedPort = result.portName;
      try {
        ports = await listUsbPorts();
        portListError = undefined;
      } catch (error) {
        portListError = String(error);
      }
    } catch (error) {
      firmwareError = error instanceof Error ? error.message : String(error);
    } finally {
      firmwareBusy = false;
    }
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
      void refreshPorts();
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
    view = window.location.hash === '#firmware' ? 'firmware' : 'monitor';
  }

  function openView(next: View) {
    view = next;
    window.history.replaceState(null, '', `#${next}`);
  }

  function changeTheme(next: Theme) {
    theme = next;
    localStorage.setItem(themePreference, next);
  }

  function changeLanguage(next: Locale) {
    locale = next;
    localStorage.setItem(languagePreference, next);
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
    diagnosticsOpen = !diagnosticsOpen;
    if (!appWindow) return;

    diagnosticsResize = diagnosticsResize.then(async () => {
      if (diagnosticsOpen) {
        if (diagnosticsWidthChange || window.innerWidth >= diagnosticsLayoutWidth) return;
        diagnosticsWidthChange = await invoke<WindowWidthChange | null>('resize_window_width', {
          width: Math.max(diagnosticsLayoutWidth, window.innerWidth + diagnosticsExtraWidth),
        });
      } else if (diagnosticsWidthChange) {
        const { previousWidth, width } = diagnosticsWidthChange;
        diagnosticsWidthChange = null;
        await invoke<WindowWidthChange | null>('resize_window_width', { width: previousWidth, expectedWidth: width });
      }
    }).catch(console.error);
  }

  onMount(() => {
    mounted = true;
    readView();
    systemThemeQuery.addEventListener('change', onSystemThemeChange);

    let unlistenResize: (() => void) | undefined;
    const nativeWindow = appWindow;
    if (nativeWindow) {
      void refreshPorts();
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
  usbConnected={!!usbSession}
  usbStale={connection === 'stale'}
  usbBusy={firmwareBusy || !!usbOperation}
  {usbAutoReconnect}
  {view}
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
  onTheme={changeTheme}
  onLanguage={changeLanguage}
  onCheckForUpdates={() => appUpdateDialog.open()}
  onAbout={() => aboutDialog.open()}
  onResizeWindow={(width, height) => runWindowAction({ width, height })}
  onMinimize={() => runWindowAction('minimize')}
  onToggleMaximize={() => runWindowAction('toggleMaximize')}
  onClose={() => runWindowAction('close')}
/>

<main class={['shell workspace', view === 'monitor' ? 'monitor-workspace' : 'firmware-workspace']}>
  {#if windowError}
    <p class="workspace-error" role="alert">{messages.titleBar[windowError]}</p>
  {/if}
  {#if view === 'monitor'}
    <section class="instrument" aria-labelledby="history-heading">
      <h1 id="history-heading" class="visually-hidden">{monitor.history}</h1>
      <div class="connection-meta">
        <span class="source-label">
          <Icon name={source === 'mock' ? 'flask-conical' : 'usb'} size={14} />
          {messages.sources[source]}
        </span>
        <span class="connection" data-state={connection} role="status" title={usbSession ? selectedPortLabel : undefined}>
          {connectionStatus}{usbSession && selectedPort ? ` · ${selectedPort}` : ''}
        </span>
        <span class="visually-hidden" role="status">{paused ? monitor.captureContinues : ''}</span>
        <span class="visually-hidden" role="status">{diagnosticsError ? monitor.usbError : ''}</span>
        <button
          class="diagnostics-toggle"
          type="button"
          aria-label={monitor.diagnostics}
          aria-expanded={diagnosticsOpen}
          aria-controls="diagnostics-panel"
          title={diagnosticsOpen ? monitor.hideDiagnostics : monitor.showDiagnostics}
          onclick={toggleDiagnostics}
        >
          <Icon name="clipboard-list" size={16} />
          <span class="diagnostics-toggle-label">{monitor.diagnostics}</span>
          {#if diagnosticsError}
            <span class="diagnostics-indicator" aria-hidden="true"></span>
          {/if}
        </button>
        <button
          class="pause-button"
          data-paused={paused}
          type="button"
          disabled={!paused && (connection === 'waiting' || connection === 'error' || (source === 'usb' && plot.samples.length === 0))}
          onclick={togglePause}
        >
          <Icon name={paused ? 'play' : 'circle-pause'} size={12} />
          {pauseLabel}
        </button>
      </div>

      <div class="monitor-content">
        <dl class="readings" aria-label={monitor.readouts}>
          {#each thermalReadings as reading (reading.series)}
            <div class={['reading', { 'tip-reading': reading.series === 'tip' }]} data-series={reading.series}>
              <dt><Icon name={reading.icon} size={14} />{reading.label}</dt>
              <dd class={['reading-value', { unavailable: !hasReading(reading.value) }]}>
                {#if hasReading(reading.value)}
                  {number.format(reading.value)} <span class="unit">{reading.unit}</span>
                {:else}
                  {unavailable}
                {/if}
              </dd>
            </div>
          {/each}
          <div class={['reading mode-reading', { fault: plot.usb?.mode === 'fault' || plot.latest?.state === 'fault' }]}>
            <dt><Icon name="activity" size={14} />{monitor.status}</dt>
            <dd data-condition={usbUi?.condition}>
              {#if usbCondition}
                <Icon name={usbCondition.icon} size={16} />
              {/if}
              {statusLabel}
            </dd>
          </div>
        </dl>

        <div class="chart">
          <TelemetryChart samples={plot.samples} endMs={plot.endMs} {source} theme={activeTheme} messages={monitor} />
          {#if usbChartMessage}
            <div class="chart-empty" role="status">{usbChartMessage}</div>
          {:else if plot.samples.length === 0 && (connection === 'waiting' || connection === 'error')}
            <div class="chart-empty">
              {connection === 'error' ? monitor.mockFailed : monitor.waitingForSamples}
            </div>
          {/if}
        </div>

        <aside class="diagnostics" id="diagnostics-panel" aria-labelledby="diagnostics-heading" hidden={!diagnosticsOpen}>
          <h2 class="diagnostics-heading" id="diagnostics-heading">
            <Icon name="clipboard-list" size={16} />
            <span>{monitor.diagnostics}</span>
          </h2>
          <div class="diagnostics-body">
            {#if diagnosticsError}
              <p class="diagnostics-error">
                {portListError ? monitor.portListFailed : monitor.usbConnectionIssue}<br />
                {diagnosticsError}
              </p>
            {/if}
            {#each diagnosticGroups as group (group.id)}
              <section class="diagnostics-group" aria-labelledby={`diagnostics-${group.id}`}>
                <h3 class="diagnostics-group-title" id={`diagnostics-${group.id}`}>
                  <Icon name={group.icon} size={14} />
                  {group.title}
                </h3>
                <dl class="diagnostics-readings">
                  {#each group.readings as reading (reading.label)}
                    <div>
                      <dt>{reading.label}</dt>
                      <dd>
                        {reading.value}{#if reading.unit}<span class="unit">&nbsp;{reading.unit}</span>{/if}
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
      usbBusy={refreshing || !!usbOperation}
      packageName={firmwareFile?.name}
      packageInvalid={firmwarePackageInvalid}
      progress={firmwareProgress}
      result={firmwareResult}
      error={firmwareError}
      bind:recovery={firmwareRecovery}
      bind:recoveryUid={firmwareRecoveryUid}
      onSelectPackage={selectFirmwarePackage}
      onSelectPort={selectUsbPort}
      onRefreshPorts={refreshPorts}
      onStart={installFirmware}
    />
  {/if}
</main>

<AboutDialog bind:this={aboutDialog} {version} messages={messages.about} onCheckForUpdates={() => appUpdateDialog.open()} />
<AppUpdateDialog bind:this={appUpdateDialog} {version} {locale} messages={messages.update} nativeWindow={!!appWindow} />

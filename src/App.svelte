<script lang="ts">
  import { onMount } from 'svelte';
  import { getVersion } from '@tauri-apps/api/app';
  import { invoke, isTauri } from '@tauri-apps/api/core';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import tauriConfig from '../src-tauri/tauri.conf.json';
  import Icon from './Icon.svelte';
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
  const defaultWindow = tauriConfig.app.windows[0];
  const windowSizes = [
    { label: 'Mini', width: defaultWindow.minWidth, height: defaultWindow.minHeight },
    { label: 'Compact', width: 640, height: 480 },
    { label: 'Default', width: defaultWindow.width, height: defaultWindow.height },
    { label: 'Large', width: 1440, height: 900 },
  ];
  const unavailable = '—';
  const connectionText: Record<Connection, string> = {
    waiting: 'Waiting for Data',
    connected: 'Connected',
    live: 'Connected',
    stale: 'Stale',
    disconnected: 'Disconnected',
    error: 'Disconnected',
  };
  const modeText: Record<DeviceState, string> = {
    startup: 'Heating',
    active: 'Standby',
    sleep: 'Sleep',
    fault: 'Fault',
    stale: unavailable,
    disconnected: unavailable,
  };
  const number = new Intl.NumberFormat('en', { maximumFractionDigits: 0 });
  const history: PlotSample[] = [];
  let lastSample: PlotSample | undefined;
  let lastReceipt = 0;
  let unsubscribeMock: (() => void) | undefined;
  let mounted = false;
  let usbEpoch: number | undefined;
  let usbGap = true;

  const appWindow = isTauri() ? getCurrentWindow() : undefined;
  const systemThemeQuery = window.matchMedia('(prefers-color-scheme: light)');
  const themePreference = 't210-link-theme';
  const storedTheme = localStorage.getItem(themePreference);
  let view = $state<View>('monitor');
  let maximized = $state(false);
  let windowError = $state<string>();
  let version = $state(tauriConfig.version);
  let aboutDialog: HTMLDialogElement;
  let theme = $state<Theme>(storedTheme === 'light' || storedTheme === 'system' ? storedTheme : 'dark');
  let systemTheme = $state<'light' | 'dark'>(systemThemeQuery.matches ? 'light' : 'dark');
  const activeTheme = $derived(theme === 'system' ? systemTheme : theme);
  let source = $state<TelemetrySource>('mock');
  let paused = $state(false);
  let diagnosticsOpen = $state(window.matchMedia('(min-width: 1100px)').matches);
  let connection = $state<Connection>('waiting');
  let usbSession = $state.raw<UsbTelemetrySubscription>();
  let usbOperation = $state<'connecting' | 'disconnecting'>();
  let usbError = $state<string>();
  let portListError = $state<string>();
  let refreshing = $state(false);
  let ports = $state<UsbPort[]>([]);
  let selectedPort = $state('');
  let plot = $state.raw<{ samples: PlotSample[]; endMs: number; latest?: PlotSample }>({
    samples: [],
    endMs: 0,
  });

  const selectedUsbPort = $derived(ports.find((port) => port.portName === selectedPort));
  const selectedPortLabel = $derived(selectedUsbPort ? formatUsbPort(selectedUsbPort) : selectedPort);
  const connectionStatus = $derived(
    usbOperation === 'connecting' && connection === 'disconnected' ? 'Waiting for Data' :
    usbOperation === 'disconnecting' ? 'Disconnecting…' :
    connectionText[connection]
  );
  const pauseLabel = $derived(paused ? 'Resume View' : 'Pause View');
  const thermalReadings = $derived([
    { label: 'Tip Temp', value: plot.latest?.tipTemperatureC ?? null, unit: '°C', series: 'tip' },
    { label: 'Setpoint', value: plot.latest?.setpointC ?? null, unit: '°C', series: 'setpoint' },
    { label: 'Heater Duty', value: plot.latest?.heaterDutyPercent ?? null, unit: '%', series: 'heater' },
  ]);
  const usbDiagnostics = $derived([
    { label: 'Tip ADC', value: plot.latest?.pa0Mean ?? null, unit: 'ADC counts' },
    { label: 'Supply Voltage', estimate: true, value: plot.latest?.supplyEstimateVolts ?? null, unit: 'V' },
    { label: 'NTC Temperature', estimate: true, value: plot.latest?.ntcEstimateC ?? null, unit: '°C' },
  ]);

  function publish(endMs: number, latest?: PlotSample) {
    const cutoff = endMs - HISTORY_MS;
    while ((history[0]?.timestampMs ?? Infinity) < cutoff) history.shift();
    if (!paused) plot = { endMs, latest, samples: history.slice() };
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
    if (lastSample) publish(Math.max(performance.now(), lastSample.timestampMs));
  }

  function onUsbEvent(event: UsbTelemetryEvent) {
    usbEpoch ??= performance.now() - event.timestampMs;
    connection = event.state;

    if (event.state !== 'live') {
      clearUsbReading();
      if (event.state === 'disconnected') {
        usbSession = undefined;
        usbError = event.error ?? undefined;
      }
      return;
    }

    const timestampMs = Math.max(usbEpoch + event.timestampMs, (lastSample?.timestampMs ?? -1) + 1);
    record({
      timestampMs,
      state: null,
      tipTemperatureC: null,
      setpointC: null,
      heaterDutyPercent: null,
      pa0Mean: event.pa0Mean,
      supplyEstimateVolts: event.supplyEstimateVolts,
      ntcEstimateC: event.ntcEstimateC,
      gapBefore: lastSample !== undefined && (usbGap || timestampMs - lastSample.timestampMs > MAX_SAMPLE_GAP_MS),
    });
    usbGap = false;
  }

  async function refreshPorts() {
    if (refreshing) return;
    refreshing = true;
    portListError = undefined;
    try {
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
    if (source !== 'usb' || !selectedPort || usbSession || usbOperation || refreshing) return;
    usbOperation = 'connecting';
    usbError = undefined;
    usbEpoch = undefined;
    try {
      const session = connectUsbTelemetry(selectedPort, (event) => {
        if (mounted && usbSession === session && usbOperation !== 'disconnecting') onUsbEvent(event);
      });
      usbSession = session;
      await session.opened;
      if (usbSession === session && connection === 'disconnected') connection = 'waiting';
    } catch (error) {
      usbSession = undefined;
      connection = 'disconnected';
      usbError = String(error);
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
      clearUsbReading();
      return true;
    } catch (error) {
      usbError = String(error);
      return false;
    } finally {
      usbOperation = undefined;
    }
  }

  async function changeSource(next: TelemetrySource) {
    if (source === next || usbOperation) return;
    if (usbSession && !(await disconnectUsb())) return;
    unsubscribeMock?.();
    unsubscribeMock = undefined;
    history.length = 0;
    lastSample = undefined;
    lastReceipt = 0;
    paused = false;
    usbGap = true;
    usbError = undefined;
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

  function onSystemThemeChange(event: MediaQueryListEvent) {
    systemTheme = event.matches ? 'light' : 'dark';
  }

  $effect.pre(() => {
    document.documentElement.dataset.theme = activeTheme;
  });

  function runWindowAction(action: 'minimize' | 'toggleMaximize' | 'close' | { width: number; height: number }) {
    if (!appWindow) return;
    windowError = undefined;
    const request = typeof action === 'string' ? appWindow[action]() : invoke<void>('resize_window', action);
    void request.catch((error) => {
      console.error(error);
      windowError = typeof action === 'string' ? 'Could not run the window action.' : 'Could not resize the window.';
    });
  }

  onMount(() => {
    mounted = true;
    readView();
    systemThemeQuery.addEventListener('change', onSystemThemeChange);

    let unlistenResize: (() => void) | undefined;
    const nativeWindow = appWindow;
    if (nativeWindow) {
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

    startMock();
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
  {ports}
  {selectedPort}
  {selectedPortLabel}
  {source}
  {refreshing}
  usbConnected={!!usbSession}
  usbBusy={!!usbOperation}
  {view}
  {theme}
  {version}
  nativeWindow={!!appWindow}
  {maximized}
  {windowSizes}
  onSelectPort={(port) => selectedPort = port}
  onRefresh={refreshPorts}
  onConnect={connectUsb}
  onDisconnect={disconnectUsb}
  onSource={changeSource}
  onViewChange={openView}
  onTheme={changeTheme}
  onAbout={() => aboutDialog.showModal()}
  onResizeWindow={(width, height) => runWindowAction({ width, height })}
  onMinimize={() => runWindowAction('minimize')}
  onToggleMaximize={() => runWindowAction('toggleMaximize')}
  onClose={() => runWindowAction('close')}
/>

<main class={['shell workspace', { 'monitor-workspace': view === 'monitor' }]}>
  {#if windowError}
    <p class="workspace-error" role="alert">{windowError}</p>
  {/if}
  {#if view === 'monitor'}
    <section class="instrument" aria-labelledby="history-heading">
      <div class="connection-meta">
        <span class="source-label">{source === 'mock' ? 'Mock' : 'Live USB'}</span>
        <span class="connection" data-state={connection} role="status" title={usbSession ? selectedPortLabel : undefined}>
          {connectionStatus}{usbSession && selectedPort ? ` · ${selectedPort}` : ''}
        </span>
        <span class="visually-hidden" role="status">{paused ? 'Capture continues.' : ''}</span>
        <button
          class="pause-button"
          data-paused={paused}
          type="button"
          disabled={!paused && (connection === 'waiting' || connection === 'error' || (source === 'usb' && plot.samples.length === 0))}
          onclick={togglePause}
        >
          <Icon name={paused ? 'play' : 'pause'} size={12} />
          {pauseLabel}
        </button>
      </div>

      <dl class="readings" aria-label="Monitor Readouts">
        {#each thermalReadings as reading (reading.label)}
          <div class={['reading', { 'tip-reading': reading.series === 'tip' }]}>
            <dt>{reading.label}</dt>
            <dd class={['reading-value', { unavailable: !hasReading(reading.value) }]}>
              {#if hasReading(reading.value)}
                {number.format(reading.value)} <span class="unit">{reading.unit}</span>
              {:else}
                {unavailable}
              {/if}
            </dd>
          </div>
        {/each}
        <div class={['reading mode-reading', { fault: plot.latest?.state === 'fault' }]}>
          <dt>Status</dt>
          <dd>{plot.latest?.state ? modeText[plot.latest.state] : unavailable}</dd>
        </div>
      </dl>

      <div class="monitor-content">
        <div class="history-heading">
          <h1 id="history-heading" class={{ 'visually-hidden': source === 'usb' }}>Telemetry History</h1>
          {#if source === 'mock'}
            <ul class="legend" aria-label="Graph Legend">
              {#each thermalReadings as reading (reading.label)}
                <li><span class={['swatch', reading.series]} aria-hidden="true"></span>{reading.label}</li>
              {/each}
            </ul>
          {/if}
        </div>
        <div class="chart">
          <TelemetryChart samples={plot.samples} endMs={plot.endMs} {source} theme={activeTheme} />
          {#if plot.samples.length === 0 && source === 'usb' && connection !== 'live'}
            <div class="chart-empty">
              {connection === 'disconnected' ? 'Select a COM port and connect from the Connection menu.' : 'Waiting for valid USB samples…'}
            </div>
          {:else if plot.samples.length === 0 && (connection === 'waiting' || connection === 'error')}
            <div class="chart-empty">
              {connection === 'error' ? 'Could not start mock telemetry.' : 'Waiting for telemetry samples…'}
            </div>
          {/if}
        </div>

        <details class="diagnostics" bind:open={diagnosticsOpen}>
          <summary>
            <span>Diagnostics</span>
            {#if source === 'usb' && (portListError || usbError)}
              <span class="diagnostics-error" role="status">USB Error</span>
            {/if}
          </summary>
          <dl class="diagnostics-readings">
            {#if source === 'usb'}
              {#each usbDiagnostics as reading (reading.label)}
                <div>
                  <dt>{reading.label}{reading.estimate ? ' (estimated)' : ''}</dt>
                  <dd>
                    {#if hasReading(reading.value)}
                      {number.format(reading.value)} <span class="unit">{reading.unit}</span>
                    {:else}
                      {unavailable}
                    {/if}
                  </dd>
                </div>
              {/each}
            {:else}
              <div>
                <dt>Mock Sample Rate</dt>
                <dd>{SAMPLE_RATE_HZ} <span class="unit">Hz</span></dd>
              </div>
            {/if}
            <div>
              <dt>History Window</dt>
              <dd>{HISTORY_SECONDS} <span class="unit">s</span></dd>
            </div>
          </dl>
          {#if source === 'usb' && (portListError || usbError)}
            <p class="diagnostics-error">{portListError ?? usbError}</p>
          {/if}
        </details>
      </div>
    </section>
  {:else}
    <p class="firmware-message">USB firmware update not yet available.</p>
  {/if}
</main>

<dialog class="about-dialog" aria-labelledby="about-title" bind:this={aboutDialog}>
  <h2 id="about-title">T210 Link</h2>
  <p>Desktop companion for the ABToolkit T210 High-End soldering station.</p>
  <p class="about-version">Version {version}</p>
  <form method="dialog">
    <button type="submit">Close</button>
  </form>
</dialog>

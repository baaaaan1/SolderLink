<script lang="ts">
  import { onMount } from 'svelte';
  import TelemetryChart from './TelemetryChart.svelte';
  import {
    hasReading,
    HISTORY_MS,
    HISTORY_SECONDS,
    MAX_SAMPLE_GAP_MS,
    MAX_SAMPLES,
    SAMPLE_RATE_HZ,
    STALE_AFTER_MS,
    subscribeToMockTelemetry,
    type DeviceState,
    type PlotSample,
    type TelemetrySample,
  } from './telemetry';

  const tabs = [
    { id: 'monitor', name: 'Monitor' },
    { id: 'firmware', name: 'Firmware' },
  ] as const;
  type Tab = (typeof tabs)[number]['id'];
  type Connection = 'waiting' | 'connected' | 'stale' | 'disconnected' | 'error';
  const unavailable = '—';
  const connectionText: Record<Connection, string> = {
    waiting: 'Menunggu data',
    connected: 'Terhubung',
    stale: 'Data kedaluwarsa',
    disconnected: 'Terputus',
    error: 'Gagal terhubung',
  };
  const modeText: Record<DeviceState, string> = {
    startup: 'Pemanasan awal',
    active: 'Aktif',
    sleep: 'Tidur',
    fault: 'Gangguan',
    stale: unavailable,
    disconnected: unavailable,
  };
  const number = new Intl.NumberFormat('id-ID', { maximumFractionDigits: 1 });
  const history: PlotSample[] = [];
  let lastSample: PlotSample | undefined;
  let lastReceipt = 0;

  let tab = $state<Tab>('monitor');
  let paused = $state(false);
  let connection = $state<Connection>('waiting');
  let plot = $state.raw<{ samples: PlotSample[]; endMs: number; latest?: PlotSample }>({
    samples: [],
    endMs: 0,
  });

  function publish(endMs: number, latest?: PlotSample) {
    const cutoff = endMs - HISTORY_MS;
    while ((history[0]?.timestampMs ?? Infinity) < cutoff) history.shift();
    if (!paused) plot = { endMs, latest, samples: history.slice() };
  }

  function onSample(sample: TelemetrySample) {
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
    lastSample = entry;
    lastReceipt = receivedAt;
    history.push(entry);
    if (history.length > MAX_SAMPLES) history.shift();
    connection = nextConnection;
    publish(sample.timestampMs, entry);
  }

  function showLatest() {
    if (!lastSample) return;
    const age = performance.now() - lastReceipt;
    if (age >= STALE_AFTER_MS) {
      if (connection !== 'disconnected') connection = 'stale';
      publish(lastSample.timestampMs + age);
    } else {
      publish(lastSample.timestampMs, lastSample);
    }
  }

  function togglePause() {
    paused = !paused;
    if (!paused) showLatest();
  }

  function readTab() {
    tab = window.location.hash === '#firmware' ? 'firmware' : 'monitor';
  }

  function openTab(next: Tab) {
    tab = next;
    window.history.replaceState(null, '', `#${next}`);
  }

  function onTabsKeydown(event: KeyboardEvent) {
    let next: Tab;

    switch (event.key) {
      case 'ArrowRight':
      case 'ArrowLeft':
        next = tab === 'monitor' ? 'firmware' : 'monitor';
        break;
      case 'Home':
        next = tabs[0].id;
        break;
      case 'End':
        next = tabs[1].id;
        break;
      default:
        return;
    }

    event.preventDefault();
    openTab(next);
    document.getElementById(`tab-${next}`)?.focus();
  }

  onMount(() => {
    readTab();
    const unsubscribe = subscribeToMockTelemetry(onSample, (error) => {
      console.error('Aliran telemetri mock gagal dimulai.', error);
      connection = 'error';
    });
    const watchdog = window.setInterval(() => {
      if (lastSample && performance.now() - lastReceipt >= STALE_AFTER_MS) showLatest();
    }, 250);
    return () => {
      window.clearInterval(watchdog);
      unsubscribe();
    };
  });
</script>

<svelte:window onhashchange={readTab} />

<header class="topbar">
  <div class="shell topbar-content">
    <div class="product">
      <span class="product-name">T210 Link</span>
      <span class="product-device">ABToolkit T210 High-End</span>
    </div>
    <div class="tabs" role="tablist" aria-label="Tampilan T210 Link">
      {#each tabs as item (item.id)}
        <button
          type="button"
          role="tab"
          id={`tab-${item.id}`}
          aria-selected={tab === item.id}
          aria-controls={`panel-${item.id}`}
          tabindex={tab === item.id ? 0 : -1}
          onclick={() => openTab(item.id)}
          onkeydown={onTabsKeydown}
        >{item.name}</button>
      {/each}
    </div>
  </div>
</header>

<main class="shell workspace">
  <div role="tabpanel" id="panel-monitor" aria-labelledby="tab-monitor" hidden={tab !== 'monitor'}>
    {#if tab === 'monitor'}
      <div class="monitor-heading">
        <div>
          <h1>Telemetri stasiun</h1>
          <div class="connection-row">
            <span class="mock" lang="en">Mock</span>
            <span class="connection" data-state={connection} role="status">{connectionText[connection]}</span>
          </div>
        </div>
        <button
          class="pause-button"
          type="button"
          lang="en"
          disabled={connection === 'waiting' || connection === 'error'}
          onclick={togglePause}
        >
          <span class={['transport-icon', { play: paused }]} aria-hidden="true"></span>
          {paused ? 'Resume View' : 'Pause View'}
        </button>
      </div>

      <section class="instrument" aria-labelledby="history-heading">
        <dl class="readings" aria-label="Pembacaan terakhir">
          {#each [
            { label: 'Suhu ujung', value: plot.latest?.tipTemperatureC ?? null, unit: '°C' },
            { label: 'Suhu target', value: plot.latest?.setpointC ?? null, unit: '°C' },
            { label: 'Daya pemanas', value: plot.latest?.heaterDutyPercent ?? null, unit: '%' },
          ] as reading (reading.label)}
            <div class="reading">
              <dt>{reading.label}</dt>
              <dd class="reading-value">
                {#if hasReading(reading.value)}
                  {number.format(reading.value)} <span class="unit">{reading.unit}</span>
                {:else}
                  {unavailable}
                {/if}
              </dd>
            </div>
          {/each}
          <div class={['reading mode-reading', { fault: plot.latest?.state === 'fault' }]}>
            <dt>Mode stasiun</dt>
            <dd>{plot.latest ? modeText[plot.latest.state] : unavailable}</dd>
          </div>
        </dl>

        <div class="history-heading">
          <div>
            <h2 id="history-heading">Riwayat telemetri</h2>
            <p>{HISTORY_SECONDS} detik terakhir</p>
          </div>
          <ul class="legend" aria-label="Legenda grafik">
            <li><span class="swatch tip" aria-hidden="true"></span>Suhu ujung</li>
            <li><span class="swatch setpoint" aria-hidden="true"></span>Suhu target</li>
            <li><span class="swatch heater" aria-hidden="true"></span>Daya pemanas</li>
          </ul>
        </div>

        <div class="chart">
          <TelemetryChart samples={plot.samples} endMs={plot.endMs} />
          {#if plot.samples.length === 0 && (connection === 'waiting' || connection === 'error')}
            <div class="chart-empty">
              {connection === 'error' ? 'Aliran telemetri mock tidak dapat dimulai.' : 'Menunggu sampel telemetri…'}
            </div>
          {/if}
        </div>

        <div class="instrument-footer">
          <span class="frequency">{SAMPLE_RATE_HZ} Hz</span>
          <span>{paused ? 'Tampilan dijeda. Perekaman berlanjut.' : 'Tampilan langsung'}</span>
        </div>
      </section>
    {/if}
  </div>

  <div role="tabpanel" id="panel-firmware" aria-labelledby="tab-firmware" hidden={tab !== 'firmware'} tabindex="0">
    <p class="firmware-message" lang="en">USB firmware update not yet available.</p>
  </div>
</main>

<script lang="ts">
  import { onMount } from 'svelte';
  import Icon from './Icon.svelte';
  import type { Messages } from './i18n';
  import { hasReading, HISTORY_MS, HISTORY_SECONDS, type PlotSample, type TelemetrySource } from './telemetry';

  let { samples, endMs, source, paused, theme, messages, emptyMessage, notice }: {
    samples: PlotSample[];
    endMs: number;
    source: TelemetrySource;
    paused: boolean;
    theme: string;
    messages: Messages['monitor'];
    emptyMessage?: string | null;
    notice?: string;
  } = $props();
  let canvas: HTMLCanvasElement | undefined = $state();
  let width = $state(0);
  let height = $state(0);
  let pixelRatio = $state(window.devicePixelRatio);
  let axisFontLoaded = $state(false);

  onMount(() => {
    const measuredFont = getComputedStyle(document.documentElement).getPropertyValue('--font-measured').trim();
    void document.fonts.load(`12px ${measuredFont}`).then(() => {
      axisFontLoaded = true;
    }).catch(() => {
      // Keep drawing with the system fallback if the bundled font cannot load.
    });

    function watchResolution() {
      const query = window.matchMedia(`(resolution: ${pixelRatio}dppx)`);
      query.addEventListener('change', updateResolution, { once: true });
      return query;
    }

    function updateResolution() {
      pixelRatio = window.devicePixelRatio;
      resolution = watchResolution();
    }

    let resolution = watchResolution();
    return () => resolution.removeEventListener('change', updateResolution);
  });

  $effect(() => {
    // Repaint when the palette or axis font changes, even while paused.
    void theme;
    void axisFontLoaded;
    if (!canvas || width === 0 || height === 0) return;

    const frame: Parameters<typeof draw> = [
      canvas, width, height, pixelRatio, samples, endMs, source, paused ? messages.paused : messages.now,
    ];
    const request = requestAnimationFrame(() => draw(...frame));
    return () => cancelAnimationFrame(request);
  });

  function draw(
    element: HTMLCanvasElement,
    width: number,
    height: number,
    scale: number,
    samples: PlotSample[],
    endMs: number,
    source: TelemetrySource,
    endLabel: string,
  ) {
    const context = element.getContext('2d');
    if (!context) return;
    const ctx = context;

    const pixelWidth = Math.round(width * scale);
    const pixelHeight = Math.round(height * scale);
    if (element.width !== pixelWidth) element.width = pixelWidth;
    if (element.height !== pixelHeight) element.height = pixelHeight;
    ctx.setTransform(scale, 0, 0, scale, 0, 0);
    ctx.clearRect(0, 0, width, height);

    const styles = getComputedStyle(element);
    const token = (name: string) => styles.getPropertyValue(name).trim();
    const mutedColor = token('--text-muted');
    const gridColor = token('--chart-grid');
    const axisColor = token('--chart-axis');
    const gridOpacity = Number(token('--monitor-grid-opacity'));
    const startMs = endMs - HISTORY_MS;
    const compact = height < 155;
    const narrow = width < 260;
    const tickSize = compact ? 10 : Number.parseFloat(styles.fontSize);
    const expanded = tickSize >= 14 && height >= 480;
    const extraSpacing = Math.max(0, Math.round(tickSize - 11));
    const axisLabelGap = narrow ? 4 : 8;

    ctx.font = `${tickSize}px ${token('--font-measured')}`;
    const axisInset = (label: string) => Math.max(narrow ? 30 : 38, Math.ceil(ctx.measureText(label).width) + axisLabelGap + 4);
    const maxTemperature = source === 'usb' ? 500 : 400;
    const temperatureAxisLabel = `${maxTemperature}°C`;
    const powerAxisLabel = '100%';
    const left = axisInset(temperatureAxisLabel);
    const right = width - axisInset(powerAxisLabel);
    const plotWidth = right - left;
    const timeBaseline = height - (compact ? 7 : 8 + extraSpacing);
    const bottom = height - (compact ? 19 : 32 + extraSpacing * 2);
    const top = Math.ceil(tickSize / 2) + 3;
    if (plotWidth <= 0 || bottom <= top) return;
    const endpointWidth = Math.max(ctx.measureText(`−${HISTORY_SECONDS} s`).width, ctx.measureText(endLabel).width);
    const centeredTickWidth = ctx.measureText(`−${HISTORY_SECONDS / 2} s`).width;
    const endpointSpacing = endpointWidth + centeredTickWidth / 2 + axisLabelGap;
    const tickInterval = [10, 15, 20, 30, 60].find((seconds) =>
      (plotWidth * seconds) / HISTORY_SECONDS >= Math.max(72, endpointSpacing)
    ) ?? HISTORY_SECONDS;
    const xFor = (timestampMs: number) => left + (timestampMs - startMs) / HISTORY_MS * plotWidth;

    ctx.textBaseline = 'middle';
    ctx.lineWidth = 1;
    ctx.fillStyle = mutedColor;

    function gridLine(x1: number, y1: number, x2: number, y2: number, axis: boolean, opacity = gridOpacity) {
      ctx.strokeStyle = axis ? axisColor : gridColor;
      ctx.globalAlpha = axis ? 1 : opacity;
      ctx.beginPath();
      ctx.moveTo(x1 + 0.5, y1 + 0.5);
      ctx.lineTo(x2 + 0.5, y2 + 0.5);
      ctx.stroke();
      ctx.globalAlpha = 1;
    }

    for (let seconds = 0; seconds <= HISTORY_SECONDS; seconds += tickInterval) {
      const x = Math.round(xFor(startMs + seconds * 1_000));
      gridLine(x, top, x, bottom, seconds === 0 || seconds === HISTORY_SECONDS);
      ctx.textAlign = seconds === 0 ? 'left' : seconds === HISTORY_SECONDS ? 'right' : 'center';
      ctx.fillText(seconds === HISTORY_SECONDS ? endLabel : `−${HISTORY_SECONDS - seconds} s`, x, timeBaseline);
    }

    function trace(
      key: 'tipTemperatureC' | 'setpointC' | 'heaterDutyPercent',
      color: string,
      yFor: (value: number) => number,
      lineWidth: number,
      dash: number[] = [],
    ) {
      const halfWidth = lineWidth / 2;
      ctx.save();
      ctx.beginPath();
      ctx.rect(left - halfWidth, top - halfWidth, right - left + lineWidth, bottom - top + lineWidth);
      ctx.clip();
      ctx.strokeStyle = color;
      ctx.fillStyle = color;
      ctx.setLineDash(dash);
      ctx.lineWidth = lineWidth;
      ctx.lineJoin = 'round';
      ctx.beginPath();

      let previousY: number | undefined;
      for (const sample of samples) {
        const value = sample[key] ?? null;
        if (!hasReading(value)) {
          previousY = undefined;
          continue;
        }

        const x = xFor(sample.timestampMs);
        const y = yFor(value);
        if (previousY !== undefined && !sample.gapBefore) {
          if (key !== 'tipTemperatureC') ctx.lineTo(x, previousY);
          ctx.lineTo(x, y);
        } else {
          ctx.moveTo(x, y);
          ctx.fillRect(x - halfWidth, y - halfWidth, lineWidth, lineWidth);
        }
        previousY = y;
      }

      ctx.stroke();
      ctx.restore();
    }

    const yScale = (maximum: number) => (value: number) => bottom - value / maximum * (bottom - top);
    const temperatureY = yScale(maxTemperature);
    const dutyY = yScale(100);
    const dutyColor = token('--chart-heater-duty');
    const temperatureColor = token('--chart-primary');
    const dutyStep = compact ? 50 : expanded ? 10 : 25;
    for (let duty = 0; duty <= 100; duty += dutyStep) {
      const y = Math.round(dutyY(duty));
      const guideOpacity = expanded && duty % 20 !== 0 ? gridOpacity * 0.7 : gridOpacity;
      gridLine(left, y, right, y, duty === 0 || duty === 100, guideOpacity);
      ctx.textAlign = 'right';
      ctx.fillStyle = expanded && duty === 100 ? temperatureColor : mutedColor;
      ctx.fillText(duty === 100 ? temperatureAxisLabel : String(duty / 100 * maxTemperature), left - axisLabelGap, y);
      ctx.textAlign = 'left';
      ctx.fillStyle = dutyColor;
      ctx.fillText(duty === 100 ? powerAxisLabel : String(duty), right + axisLabelGap, y);
    }
    trace('heaterDutyPercent', dutyColor, dutyY, expanded ? 1.75 : 1.25);
    trace('tipTemperatureC', temperatureColor, temperatureY, expanded ? 3 : 2.5);
    trace('setpointC', token('--chart-setpoint'), temperatureY, expanded ? 1.75 : 1.25, [6, 4]);
  }
</script>

<div class="chart-strip">
  <h1 id="history-heading">{messages.history}</h1>
  <ul class="legend" aria-label={messages.legend}>
    <li><span class="swatch actual" aria-hidden="true"></span>{messages.actual}</li>
    <li><span class="swatch setpoint" aria-hidden="true"></span>{messages.setpoint}</li>
    <li><span class="swatch power" aria-hidden="true"></span>{messages.power}</li>
  </ul>
</div>

{#if paused || notice}
  <div class="chart-notices">
    {#if notice}<p role="status">{notice}</p>{/if}
    {#if paused}
      <p class="capture-state" aria-hidden="true"><Icon name="pause" size={13} />{messages.captureContinues}</p>
    {/if}
  </div>
{/if}

<div class="plot">
  <div class="plot-image" role="img" aria-label={messages.chartLabel(HISTORY_SECONDS)}>
    <canvas aria-hidden="true" bind:this={canvas} bind:clientWidth={width} bind:clientHeight={height}></canvas>
  </div>
  {#if emptyMessage}
    <p class="chart-empty" role="status">{emptyMessage}</p>
  {/if}
</div>

<style>
  .plot {
    position: relative;
    flex: 1;
    min-height: var(--plot-min-height, 190px);
  }

  .plot-image { position: absolute; inset: 0; }

  .chart-strip {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 6px 20px;
    padding: 9px 12px;
    border-bottom: 1px solid var(--border-divider);
    margin-bottom: 6px;
  }

  h1 { font-size: 14px; font-weight: 650; line-height: 1.25; }

  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 12px;
    padding: 0;
    color: var(--text-muted);
    font-size: var(--monitor-label-size, 12px);
    line-height: 1.25;
    list-style: none;
  }

  .chart-notices {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 12px;
    padding: 4px 12px 8px;
    color: var(--text-muted);
    font-size: 12px;
    line-height: 1.35;
  }

  .capture-state { display: inline-flex; align-items: center; gap: 5px; color: var(--accent-primary); }
  .chart-empty {
    position: absolute;
    inset: 46% auto auto 50%;
    translate: -50% -50%;
    width: max-content;
    max-width: min(44ch, calc(100% - 42px));
    padding: 8px 12px;
    border: 1px solid var(--border-divider);
    border-radius: var(--radius-control);
    background: var(--surface-panel);
    color: var(--text-muted);
    font-size: 13px;
    text-align: center;
    text-wrap: balance;
    overflow-wrap: anywhere;
  }

  .legend li { display: flex; align-items: center; gap: 6px; overflow-wrap: anywhere; }
  .swatch { flex: none; width: 15px; border-top: 2px solid; }
  .actual { border-color: var(--chart-primary); }
  .setpoint { border-color: var(--chart-setpoint); border-top-style: dashed; }
  .power {
    height: 6px;
    border: 0;
    background: var(--chart-heater-duty);
    clip-path: polygon(0 4px, 40% 4px, 40% 0, 100% 0, 100% 2px, 55% 2px, 55% 100%, 0 100%);
  }

  @media (width >= 1536px) and (height >= 720px) {
    .chart-strip { padding: 10px 12px 12px; margin-bottom: 8px; }
    h1 { font-size: 17px; }
    .legend { gap: 6px 18px; }
    .swatch { width: 18px; }
    .chart-notices { font-size: 14px; }
    .chart-empty { font-size: 15px; }
  }

  @media (max-height: 540px) {
    .chart-strip { margin-bottom: 3px; padding: 6px 8px; }
    .chart-notices { padding: 3px 8px 5px; }
    .chart-empty { padding: 5px 8px; font-size: 12px; }
  }

  @media (width < 540px) {
    h1 { font-size: 13px; }
    .chart-strip, .legend { column-gap: 10px; }
    .legend { font-size: 11px; }
    .swatch { width: 12px; }
    .chart-empty { max-width: min(44ch, calc(100% - 16px)); }
  }

  @media (height <= 400px) and (pointer: fine) {
    @container monitor (width < 460px) {
      .chart-strip { gap: 3px 10px; padding: 4px 6px; }
      .chart-notices { padding: 2px 6px 4px; }
      .chart-notices:has(> [role='status']) + .plot { min-height: 78px; }
      .capture-state, .chart-notices:has(> .capture-state:only-child) { display: none; }
    }
  }
</style>

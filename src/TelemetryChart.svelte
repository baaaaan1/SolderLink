<script lang="ts">
  import { onMount } from 'svelte';
  import type { Messages } from './i18n';
  import { hasReading, HISTORY_MS, HISTORY_SECONDS, type PlotSample, type TelemetrySource } from './telemetry';

  let { samples, endMs, source, paused, theme, messages }: {
    samples: PlotSample[];
    endMs: number;
    source: TelemetrySource;
    paused: boolean;
    theme: string;
    messages: Messages['monitor'];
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
    if (canvas && width > 0 && height > 0) {
      draw(canvas, width, height, pixelRatio, samples, endMs, source, paused ? messages.paused : messages.now);
    }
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
    const axisColor = token('--border-default');
    const gridOpacity = Number(token('--monitor-grid-opacity'));
    const startMs = endMs - HISTORY_MS;
    const compact = height < 155;
    const tickSize = compact ? 10 : Number.parseFloat(styles.fontSize);
    const extraSpacing = Math.max(0, Math.round(tickSize - 11));
    const axisLabelGap = 8;

    ctx.font = `${tickSize}px ${token('--font-measured')}`;
    const axisInset = (label: string) => Math.max(38, Math.ceil(ctx.measureText(label).width) + axisLabelGap + 4);
    const maxTemperature = source === 'usb' ? 500 : 400;
    const temperatureAxisLabel = `${maxTemperature}°C`;
    const powerAxisLabel = '100%';
    const left = axisInset(temperatureAxisLabel);
    const right = width - axisInset(powerAxisLabel);
    const plotWidth = right - left;
    const timeBaseline = height - (compact ? 7 : 8 + extraSpacing);
    const bottom = height - (compact ? 19 : 32 + extraSpacing * 2);
    const top = Math.ceil(tickSize / 2) + 3;
    const minTickSpacing = 96;
    const endpointWidth = Math.max(ctx.measureText(`−${HISTORY_SECONDS} s`).width, ctx.measureText(endLabel).width);
    const centeredTickWidth = ctx.measureText(`−${HISTORY_SECONDS / 2} s`).width;
    const endpointSpacing = endpointWidth + centeredTickWidth / 2 + axisLabelGap;
    const tickInterval = [10, 15, 20, 30, 60].find((seconds) =>
      (plotWidth * seconds) / HISTORY_SECONDS >= (seconds < 30 ? minTickSpacing : endpointSpacing)
    ) ?? HISTORY_SECONDS;
    const xFor = (timestampMs: number) => left + (timestampMs - startMs) / HISTORY_MS * plotWidth;

    ctx.textBaseline = 'middle';
    ctx.lineWidth = 1;
    ctx.fillStyle = mutedColor;

    function gridLine(x1: number, y1: number, x2: number, y2: number, axis: boolean) {
      ctx.strokeStyle = axis ? axisColor : gridColor;
      ctx.globalAlpha = axis ? Math.max(0.65, gridOpacity) : gridOpacity;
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
    for (const duty of [0, 25, 50, 75, 100]) {
      const y = Math.round(dutyY(duty));
      gridLine(left, y, right, y, duty === 0 || duty === 100);
      ctx.textAlign = 'right';
      ctx.fillStyle = mutedColor;
      ctx.fillText(duty === 100 ? temperatureAxisLabel : String(duty / 100 * maxTemperature), left - axisLabelGap, y);
      ctx.textAlign = 'left';
      ctx.fillStyle = dutyColor;
      ctx.fillText(duty === 100 ? powerAxisLabel : String(duty), right + axisLabelGap, y);
    }
    trace('heaterDutyPercent', dutyColor, dutyY, 1.25);
    trace('tipTemperatureC', token('--chart-primary'), temperatureY, 2.5);
    trace('setpointC', token('--chart-setpoint'), temperatureY, 1.25, [6, 4]);
  }
</script>

<div class="chart-strip">
  <ul class="legend" aria-label={messages.legend}>
    <li><span class="swatch actual" aria-hidden="true"></span>{messages.actual}</li>
    <li><span class="swatch setpoint" aria-hidden="true"></span>{messages.setpoint}</li>
    <li><span class="swatch power" aria-hidden="true"></span>{messages.power}</li>
  </ul>
  {#if paused}
    <span class="capture-state" aria-hidden="true">{messages.captureContinues}</span>
  {/if}
</div>

<div
  role="img"
  aria-label={messages.chartLabel(HISTORY_SECONDS)}
>
  <canvas aria-hidden="true" bind:this={canvas} bind:clientWidth={width} bind:clientHeight={height}></canvas>
</div>

<style>
  .chart-strip {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 2px 12px;
    padding: 5px 12px 6px;
    border-bottom: 1px solid var(--border-divider);
    margin-bottom: 6px;
  }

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

  .capture-state { color: var(--accent-primary); font-size: 12px; line-height: 1.25; }

  .legend li { display: flex; align-items: center; gap: 6px; white-space: nowrap; }
  .swatch { width: 15px; border-top: 2px solid; }
  .actual { border-color: var(--chart-primary); }
  .setpoint { border-color: var(--chart-setpoint); border-top-style: dashed; }
  .power {
    height: 6px;
    border: 0;
    background: var(--chart-heater-duty);
    clip-path: polygon(0 4px, 40% 4px, 40% 0, 100% 0, 100% 2px, 55% 2px, 55% 100%, 0 100%);
  }

  @media (max-height: 540px) {
    .chart-strip { margin-bottom: 3px; padding: 3px 6px; }
    .legend { gap: 2px 10px; font-size: 11px; }
    .capture-state { font-size: 11px; }
    .legend li { gap: 4px; }
    .swatch { width: 12px; }
  }
</style>

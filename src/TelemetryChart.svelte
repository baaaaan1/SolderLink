<script lang="ts">
  import { onMount } from 'svelte';
  import { hasReading, HISTORY_MS, HISTORY_SECONDS, type PlotSample, type TelemetrySource } from './telemetry';

  let { samples, endMs, source, theme }: {
    samples: PlotSample[];
    endMs: number;
    source: TelemetrySource;
    theme: string;
  } = $props();
  let canvas: HTMLCanvasElement | undefined = $state();
  let width = $state(0);
  let height = $state(0);
  let pixelRatio = $state(window.devicePixelRatio);
  const adcOnly = $derived(source === 'usb' && !samples.some((sample) =>
    hasReading(sample.tipTemperatureC) || hasReading(sample.setpointC) || hasReading(sample.heaterDutyPercent)
  ));

  onMount(() => {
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
    // Repaint in the new palette even while the telemetry is paused.
    void theme;
    if (canvas && width > 0 && height > 0) draw(canvas, width, height, pixelRatio, samples, endMs, adcOnly);
  });

  function draw(
    element: HTMLCanvasElement,
    width: number,
    height: number,
    scale: number,
    samples: PlotSample[],
    endMs: number,
    adcOnly: boolean,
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
    const startMs = endMs - HISTORY_MS;
    const compact = height < 155;
    const tickSize = compact ? 10 : Number.parseFloat(styles.fontSize);
    const titleFont = `${tickSize + 1}px ${token('--font-body')}`;
    const extraSpacing = Math.max(0, Math.round(tickSize - 11));
    const axisLabelGap = 8;

    ctx.font = `${tickSize}px ${token('--font-measured')}`;
    const axisInset = (label: string) => Math.max(38, Math.ceil(ctx.measureText(label).width) + axisLabelGap + 4);
    const left = axisInset(adcOnly ? '4095' : '400');
    const right = width - (adcOnly ? 8 : axisInset('100'));
    const plotWidth = right - left;
    const titleBaseline = compact ? 7 : 10 + extraSpacing;
    const timeBaseline = height - (compact ? 7 : 8 + extraSpacing);
    const bottom = height - (compact ? 19 : 32 + extraSpacing * 2);
    const top = compact ? 19 : 27 + extraSpacing * 2;
    const minTickSpacing = 96;
    const tickInterval = [10, 15, 20].find((seconds) =>
      (plotWidth * seconds) / HISTORY_SECONDS >= minTickSpacing
    ) ?? 30;
    const xFor = (timestampMs: number) => left + (timestampMs - startMs) / HISTORY_MS * plotWidth;

    ctx.textBaseline = 'middle';
    ctx.lineWidth = 1;
    ctx.strokeStyle = token('--chart-grid');
    ctx.fillStyle = mutedColor;

    function gridLine(x1: number, y1: number, x2: number, y2: number) {
      ctx.beginPath();
      ctx.moveTo(x1 + 0.5, y1 + 0.5);
      ctx.lineTo(x2 + 0.5, y2 + 0.5);
      ctx.stroke();
    }

    for (let seconds = 0; seconds <= HISTORY_SECONDS; seconds += tickInterval) {
      const x = Math.round(xFor(startMs + seconds * 1_000));
      gridLine(x, top, x, bottom);
      ctx.textAlign = seconds === 0 ? 'left' : seconds === HISTORY_SECONDS ? 'right' : 'center';
      ctx.fillText(seconds === HISTORY_SECONDS ? 'Now' : `−${HISTORY_SECONDS - seconds} s`, x, timeBaseline);
    }

    function trace(
      key: 'tipTemperatureC' | 'setpointC' | 'heaterDutyPercent' | 'pa0Mean',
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
          if (key === 'heaterDutyPercent') ctx.lineTo(x, previousY);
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
    if (adcOnly) {
      const adcY = yScale(4095);
      for (const count of [0, 1024, 2048, 3072, 4095]) {
        const y = Math.round(adcY(count));
        gridLine(left, y, right, y);
        ctx.textAlign = 'right';
        ctx.fillText(String(count), left - axisLabelGap, y);
      }
      ctx.textAlign = 'left';
      ctx.font = titleFont;
      ctx.fillText('Tip ADC (ADC counts)', left, titleBaseline);
      trace('pa0Mean', token('--chart-primary'), adcY, 2.5);
      return;
    }

    const temperatureY = yScale(400);
    const dutyY = yScale(100);
    const dutyColor = token('--chart-heater-duty');
    for (const duty of [0, 25, 50, 75, 100]) {
      const y = Math.round(dutyY(duty));
      gridLine(left, y, right, y);
      ctx.textAlign = 'right';
      ctx.fillStyle = mutedColor;
      ctx.fillText(String(duty * 4), left - axisLabelGap, y);
      ctx.textAlign = 'left';
      ctx.fillStyle = dutyColor;
      ctx.fillText(String(duty), right + axisLabelGap, y);
    }
    ctx.textAlign = 'left';
    ctx.fillStyle = mutedColor;
    ctx.font = titleFont;
    ctx.fillText('Temperature (°C)', left, titleBaseline);
    ctx.textAlign = 'right';
    ctx.fillStyle = dutyColor;
    ctx.fillText('Heater Duty (%)', right, titleBaseline);

    trace('heaterDutyPercent', dutyColor, dutyY, 1.25);
    trace('setpointC', token('--chart-setpoint'), temperatureY, 1.25, [6, 4]);
    trace('tipTemperatureC', token('--chart-primary'), temperatureY, 2.5);
  }
</script>

<div
  role="img"
  aria-label={adcOnly
    ? `Tip ADC (ADC counts) over the last ${HISTORY_SECONDS} seconds.`
    : `Tip Temp, Setpoint, and Heater Duty over the last ${HISTORY_SECONDS} seconds.`}
>
  <canvas aria-hidden="true" bind:this={canvas} bind:clientWidth={width} bind:clientHeight={height}></canvas>
</div>

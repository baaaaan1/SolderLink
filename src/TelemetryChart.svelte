<script lang="ts">
  import { hasReading, HISTORY_MS, HISTORY_SECONDS, type PlotSample } from './telemetry';

  let { samples, endMs }: { samples: PlotSample[]; endMs: number } = $props();
  let canvas: HTMLCanvasElement | undefined = $state();
  let width = $state(0);
  let height = $state(0);

  $effect(() => {
    if (canvas && width > 0 && height > 0) draw(canvas, width, height, samples, endMs);
  });

  function draw(
    element: HTMLCanvasElement,
    width: number,
    height: number,
    samples: PlotSample[],
    endMs: number,
  ) {
    const context = element.getContext('2d');
    if (!context) return;
    const ctx = context;

    const scale = window.devicePixelRatio;
    const pixelWidth = Math.round(width * scale);
    const pixelHeight = Math.round(height * scale);
    if (element.width !== pixelWidth) element.width = pixelWidth;
    if (element.height !== pixelHeight) element.height = pixelHeight;
    ctx.setTransform(scale, 0, 0, scale, 0, 0);
    ctx.clearRect(0, 0, width, height);

    const styles = getComputedStyle(element);
    const token = (name: string) => styles.getPropertyValue(name).trim();
    const startMs = endMs - HISTORY_MS;
    const left = 38;
    const right = width - 38;
    const timeBaseline = height - 8;
    const bottom = height - 32;
    const top = 27;
    const tickCount = width < 480 ? 5 : 7;
    const ticks = Array.from({ length: tickCount }, (_, index) => index * HISTORY_SECONDS / (tickCount - 1));
    const xFor = (timestampMs: number) => left + (timestampMs - startMs) / HISTORY_MS * (right - left);

    ctx.font = `11px ${token('--font-measured')}`;
    ctx.textBaseline = 'middle';
    ctx.lineWidth = 1;
    ctx.strokeStyle = token('--color-grid');
    ctx.fillStyle = token('--color-muted');

    function gridLine(x1: number, y1: number, x2: number, y2: number) {
      ctx.beginPath();
      ctx.moveTo(x1 + 0.5, y1 + 0.5);
      ctx.lineTo(x2 + 0.5, y2 + 0.5);
      ctx.stroke();
    }

    for (const seconds of ticks) {
      const x = Math.round(xFor(startMs + seconds * 1_000));
      gridLine(x, top, x, bottom);
      ctx.textAlign = seconds === 0 ? 'left' : seconds === HISTORY_SECONDS ? 'right' : 'center';
      ctx.fillText(seconds === HISTORY_SECONDS ? 'Sekarang' : `−${HISTORY_SECONDS - seconds} dtk`, x, timeBaseline);
    }

    const temperatureY = (value: number) => bottom - value / 400 * (bottom - top);
    const dutyY = (value: number) => bottom - value / 100 * (bottom - top);
    for (const duty of [0, 25, 50, 75, 100]) {
      const y = Math.round(dutyY(duty));
      gridLine(left, y, right, y);
      ctx.textAlign = 'right';
      ctx.fillText(String(duty * 4), left - 8, y);
      ctx.textAlign = 'left';
      ctx.fillText(String(duty), right + 8, y);
    }
    ctx.textAlign = 'left';
    ctx.font = `12px ${token('--font-body')}`;
    ctx.fillText('Suhu (°C)', left, 10);
    ctx.textAlign = 'right';
    ctx.fillText('Daya pemanas (%)', right, 10);

    function trace(
      key: 'tipTemperatureC' | 'setpointC' | 'heaterDutyPercent',
      color: string,
      yFor: (value: number) => number,
      dash: number[] = [],
    ) {
      ctx.save();
      ctx.beginPath();
      ctx.rect(left - 1, top - 1, right - left + 2, bottom - top + 2);
      ctx.clip();
      ctx.strokeStyle = color;
      ctx.fillStyle = color;
      ctx.setLineDash(dash);
      ctx.lineWidth = 2;
      ctx.beginPath();

      let previousWasValid = false;
      for (const sample of samples) {
        const value = sample[key];
        if (!hasReading(value)) {
          previousWasValid = false;
          continue;
        }

        const x = xFor(sample.timestampMs);
        const y = yFor(value);
        if (previousWasValid && !sample.gapBefore) {
          ctx.lineTo(x, y);
        } else {
          ctx.moveTo(x, y);
          ctx.fillRect(x - 1, y - 1, 2, 2);
        }
        previousWasValid = true;
      }

      ctx.stroke();
      ctx.restore();
    }

    trace('setpointC', token('--color-trace-target'), temperatureY, [7, 4]);
    trace('heaterDutyPercent', token('--color-trace-duty'), dutyY, [2, 4]);
    trace('tipTemperatureC', token('--color-trace-tip'), temperatureY);
  }
</script>

<div
  role="img"
  aria-label={`Grafik ${HISTORY_SECONDS} detik untuk suhu ujung, suhu target, dan daya pemanas dengan sumbu waktu bersama.`}
>
  <canvas aria-hidden="true" bind:this={canvas} bind:clientWidth={width} bind:clientHeight={height}></canvas>
</div>

<script lang="ts">
  import { colormap } from '$lib/colormap';

  interface Series {
    name: string;
    color: string;
    data: Float32Array | number[];
  }

  interface Props {
    series: Series[];
    xLabels?: Float32Array | number[];
    yMin?: number;
    yMax?: number;
    logY?: boolean;
    title?: string;
    xLabel?: string;
    yLabel?: string;
    gridY?: number[];
    pointAt?: number;
    pointLabel?: string;
  }

  let {
    series,
    xLabels = [],
    yMin,
    yMax,
    logY = false,
    title = '',
    xLabel = '',
    yLabel = '',
    gridY = [],
    pointAt = -1,
    pointLabel = ''
  }: Props = $props();

  let canvas: HTMLCanvasElement;

  function fmt(v: number, digits = 1): string {
    return isFinite(v) ? v.toFixed(digits) : '';
  }

  $effect(() => {
    if (!canvas) return;
    const c = canvas.getContext('2d');
    if (!c) return;
    const dpr = window.devicePixelRatio || 1;
    const padL = 54;
    const padR = 10;
    const padT = 22;
    const padB = 24;
    const cw = canvas.clientWidth;
    const ch = canvas.clientHeight;
    canvas.width = cw * dpr;
    canvas.height = ch * dpr;
    c.setTransform(dpr, 0, 0, dpr, 0, 0);
    c.fillStyle = '#0b0e14';
    c.fillRect(0, 0, cw, ch);

    const n = series.length > 0 ? series[0].data.length : 0;
    if (n === 0) {
      c.fillStyle = '#556';
      c.font = '13px system-ui';
      c.fillText('No data', padL, padT + 30);
      return;
    }
    const iw = cw - padL - padR;
    const ih = ch - padT - padB;

    let lo = yMin ?? Infinity;
    let hi = yMax ?? -Infinity;
    for (const s of series) {
      for (const v of s.data) {
        if (!isFinite(v)) continue;
        if (v < lo) lo = v;
        if (v > hi) hi = v;
      }
    }
    if (!isFinite(lo) || !isFinite(hi)) {
      lo = 0;
      hi = 1;
    }
    if (lo === hi) {
      lo -= 1;
      hi += 1;
    }
    if (logY) {
      lo = Math.log2(Math.max(lo, 1));
      hi = Math.log2(Math.max(hi, 1));
    }
    const toY = (v: number) => {
      const t = logY ? (Math.log2(Math.max(v, 1)) - lo) / (hi - lo) : (v - lo) / (hi - lo);
      return padT + ih - Math.max(0, Math.min(1, t)) * ih;
    };
    const x = (i: number) => padL + (i / Math.max(1, n - 1)) * iw;

    c.strokeStyle = 'rgba(255,255,255,0.07)';
    for (let tx = 0; tx <= 4; tx++) {
      const i = Math.round((tx / 4) * (n - 1));
      const label = xLabels.length ? fmt(xLabels[i], 2) : i;
      c.beginPath();
      c.moveTo(x(i), padT);
      c.lineTo(x(i), ch - padB);
      c.stroke();
      c.fillStyle = '#8890a0';
      c.font = '11px system-ui';
      c.fillText(String(label), x(i) - 12, ch - 8);
    }
    for (let ty = 0; ty <= 4; ty++) {
      const v = yMin ?? lo + (ty / 4) * (hi - lo);
      const vv = logY ? Math.pow(2, v) : v;
      const y = toY(vv);
      c.beginPath();
      c.moveTo(padL, y);
      c.lineTo(cw - padR, y);
      c.stroke();
      c.fillStyle = '#8890a0';
      c.fillText(fmt(vv, logY ? 0 : 1), 2, y + 4);
    }
    for (const g of gridY) {
      const y = toY(g);
      c.strokeStyle = 'rgba(255,255,255,0.14)';
      c.beginPath();
      c.moveTo(padL, y);
      c.lineTo(cw - padR, y);
      c.stroke();
      c.fillStyle = '#5a6474';
      c.fillText(String(g), 2, y + 4);
    }

    for (const s of series) {
      c.strokeStyle = s.color;
      c.lineWidth = 1.6;
      c.beginPath();
      let started = false;
      for (let i = 0; i < n; i++) {
        const v = s.data[i];
        if (!isFinite(v)) continue;
        const y = toY(v);
        if (!started) {
          c.moveTo(x(i), y);
          started = true;
        } else {
          c.lineTo(x(i), y);
        }
      }
      c.stroke();
    }

    if (pointAt >= 0 && pointAt < n) {
      c.fillStyle = '#ffffff';
      c.strokeStyle = '#00000088';
      c.beginPath();
      c.arc(x(pointAt), toY(series[0]?.data[pointAt] ?? 0), 3, 0, Math.PI * 2);
      c.fill();
      c.stroke();
      if (pointLabel) {
        c.fillStyle = '#ffd76a';
        c.font = '600 13px system-ui';
        c.fillText(pointLabel, x(pointAt) + 6, toY(series[0]?.data[pointAt] ?? 0) - 8);
      }
    }

    if (title) {
      c.fillStyle = '#c8d0dc';
      c.font = '600 12px system-ui';
      c.fillText(title, padL, 14);
    }
    if (xLabel) {
      c.fillStyle = '#556';
      c.fillText(xLabel, padL + iw - c.measureText(xLabel).width, ch - 8);
    }
    if (yLabel) {
      c.save();
      c.translate(4, padT + 10);
      c.fillText(yLabel, 0, 0);
      c.restore();
    }
  });
</script>

<canvas bind:this={canvas} style:width="100%" style:height="100%" class="line"></canvas>

<style>
  .line {
    display: block;
    width: 100%;
    height: 100%;
    min-height: 200px;
    border-radius: 8px;
    background: #0b0e14;
  }
</style>

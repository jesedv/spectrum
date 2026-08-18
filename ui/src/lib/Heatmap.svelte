<script lang="ts">
  import { onMount } from 'svelte';
  import { colormap } from '$lib/colormap';

  interface Props {
    values: (Float32Array | number[])[];
    xLabels?: Float32Array | number[];
    yLabels?: Float32Array | number[];
    logY?: boolean;
    logX?: boolean;
    title?: string;
    xLabel?: string;
    yLabel?: string;
    vmin?: number;
    vmax?: number;
    dbFloor?: number;
  }

  let {
    values,
    xLabels = [],
    yLabels = [],
    logY = false,
    logX = false,
    title = '',
    xLabel = '',
    yLabel = '',
    vmin,
    vmax,
    dbFloor = -80
  }: Props = $props();

  let canvas: HTMLCanvasElement;
  let w = 0;
  let h = 0;

  function fmt(v: number, digits = 0): string {
    if (!isFinite(v)) return '';
    return v.toFixed(digits);
  }

  $effect(() => {
    if (!canvas) return;
    const c = canvas.getContext('2d');
    if (!c) return;
    const dpr = window.devicePixelRatio || 1;
    const padL = 54;
    const padR = 8;
    const padT = 22;
    const padB = 24;
    const cw = canvas.clientWidth;
    const ch = canvas.clientHeight;
    canvas.width = cw * dpr;
    canvas.height = ch * dpr;
    c.setTransform(dpr, 0, 0, dpr, 0, 0);
    c.fillStyle = '#0b0e14';
    c.fillRect(0, 0, cw, ch);

    const nFrames = values.length;
    const nBins = nFrames > 0 ? values[0].length : 0;
    if (nFrames === 0 || nBins === 0) {
      c.fillStyle = '#556';
      c.font = '13px system-ui';
      c.fillText('No data', padL, padT + 30);
      return;
    }
    const iw = cw - padL - padR;
    const ih = ch - padT - padB;
    const frameToX = (f: number) => padL + (f / Math.max(1, nFrames - 1)) * iw;
    const xToFrame = (x: number) => ((x - padL) / iw) * (nFrames - 1);

    const yLo = logY ? (yLabels.length ? Math.log2(yLabels[0]) : 0) : 0;
    const yHi = logY ? (yLabels.length ? Math.log2(yLabels[yLabels.length - 1]) : 1) : Math.max(1, nBins - 1);
    const binToY = (b: number) => {
      const t = logY
        ? (Math.log2(b >= 0 && b < yLabels.length ? yLabels[b] : b + 1) - yLo) / (yHi - yLo)
        : b / Math.max(1, nBins - 1);
      return padT + ih - t * ih;
    };
    const yToBin = (y: number) => {
      const t = 1 - (y - padT) / ih;
      if (logY) {
        return Math.max(0, Math.round(Math.pow(2, yLo + t * (yHi - yLo))));
      }
      return Math.max(0, Math.round(t * (nBins - 1)));
    };

    const lo = vmin ?? 1e-3;
    let autoHi = 0;
    for (const row of values) {
      for (let i = 0; i < row.length; i++)
        if (row[i] > autoHi) autoHi = row[i];
    }
    const hi = vmax ?? (autoHi || 1);

    for (let px = 0; px < iw; px++) {
      const f = Math.max(0, Math.min(nFrames - 1, Math.floor(xToFrame(padL + px))));
      for (let py = 0; py < ih; py++) {
        const b = Math.max(0, Math.min(nBins - 1, yToBin(padT + ih - py)));
        const v = values[f][b];
        if (v <= 0) continue;
        const db = 20 * Math.log10(Math.max(v / hi, 1e-6));
        const t = Math.min(1, Math.max(0, (db - dbFloor) / -dbFloor));
        const [r, g, bl] = colormap(t);
        c.fillStyle = `rgb(${r},${g},${bl})`;
        c.fillRect(padL + px, padT + py, 1, 1);
      }
    }

    c.fillStyle = '#8890a0';
    c.font = '11px system-ui';
    for (let tx = 0; tx <= 4; tx++) {
      const f = Math.round((tx / 4) * (nFrames - 1));
      const label = xLabels.length ? fmt(xLabels[f], 2) : f;
      c.fillText(String(label), frameToX(f) - 12, ch - 8);
    }
    const yTicks = logY ? [32, 65, 131, 262, 523, 1047, 2093, 4186] : [0, 0.5, 1];
    for (const ty of yTicks) {
      const b = yLabels.length ? yLabels.findIndex((v) => Math.abs(v - ty) < 0.01) : ty;
      if (b < 0) continue;
      const y = binToY(b);
      c.strokeStyle = 'rgba(255,255,255,0.06)';
      c.beginPath();
      c.moveTo(padL, y);
      c.lineTo(cw - padR, y);
      c.stroke();
      c.fillText(logY ? String(ty) : (ty * 100).toFixed(0) + '%', 2, y + 4);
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
      c.translate(6, padT + 10);
      c.fillText(yLabel, 0, 0);
      c.restore();
    }
  });

  onMount(() => {
    w = canvas.clientWidth;
    h = canvas.clientHeight;
  });
</script>

<div class="heatmap">
  <canvas bind:this={canvas} style:width="100%" style:height="100%"></canvas>
</div>

<style>
  .heatmap {
    width: 100%;
    height: 100%;
    min-height: 260px;
  }
  canvas {
    display: block;
    border-radius: 8px;
    background: #0b0e14;
  }
</style>

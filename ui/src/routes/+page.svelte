<script lang="ts">
  import Heatmap from '$lib/Heatmap.svelte';
  import LineChart from '$lib/LineChart.svelte';
  import { ensureWasm, stft, cqt, features, mfcc, pitch, hpss, version } from '$lib/analysis';
  import type { StftResult, CqtResult, FrameFeatures, PitchFrame, HpssResult, MfccResult } from '$lib/analysis';
  import { decodeFile, createRecorder, synthTone, playSignal } from '$lib/audio';
  import { freqToNote } from '$lib/note';

  const TABS = ['spectrogram', 'cqt', 'pitch', 'features', 'mfcc', 'hpss'] as const;
  type Tab = (typeof TABS)[number];

  let tab: Tab = $state('spectrogram');
  let signal: Float32Array | null = $state(null);
  let sr: number = $state(44100);
  let fileName: string = $state('');
  let duration: number = $state(0);
  let busy: string = $state('');
  let errMsg: string = $state('');
  let wasmVer: string = $state('loading…');

  let spec: StftResult | null = $state<StftResult | null>(null);
  let cqtRes: CqtResult | null = $state<CqtResult | null>(null);
  let featRes: FrameFeatures[] | null = $state<FrameFeatures[] | null>(null);
  let mfccRes: MfccResult | null = $state<MfccResult | null>(null);
  let pitchRes: PitchFrame[] | null = $state<PitchFrame[] | null>(null);
  let hpssRes: HpssResult | null = $state<HpssResult | null>(null);

  const winSize = 2048;
  const hop = 512;

  $effect(() => {
    ensureWasm();
    void version().then((v) => {
      wasmVer = `spectrum-dsp ${v}`;
    });
  });

  async function runAsync<T>(name: string, fn: () => Promise<T>): Promise<T | null> {
    busy = name;
    errMsg = '';
    try {
      return await fn();
    } catch (e) {
      errMsg = e instanceof Error ? e.message : String(e);
      return null;
    } finally {
      busy = '';
    }
  }

  async function onFile(e: Event) {
    const input = e.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    const { signal: s, sr: rate, duration: d } = await decodeFile(file);
    loadSignal(s, rate, file.name, d);
  }

  function onRecord() {
    const rec = createRecorder();
    void rec.start().then(async () => {
      await new Promise((r) => setTimeout(r, 3000));
      const { signal: s, sr: rate } = rec.stop();
      loadSignal(s, rate, 'mic-recording', s.length / rate);
    });
  }

  function onSynth() {
    const { signal: s, sr: rate } = synthTone(44100, 3.0);
    loadSignal(s, rate, 'synthetic-glide', s.length / rate);
  }

  function loadSignal(s: Float32Array, rate: number, name: string, d: number) {
    signal = s;
    sr = rate;
    fileName = name;
    duration = d;
    spec = null;
    cqtRes = null;
    featRes = null;
    mfccRes = null;
    pitchRes = null;
    hpssRes = null;
    tab = 'spectrogram';
  }

  async function onPlay() {
    if (!signal) return;
    await runAsync('playing', () => playSignal(signal!, sr));
  }

  async function onPlayHpss(kind: 'harmonic' | 'percussive') {
    if (!hpssRes) return;
    const audio = hpssRes[kind];
    await runAsync('playing', () => playSignal(audio, sr));
  }

  $effect(() => {
    if (!signal || tab !== 'spectrogram' || spec) return;
    void runAsync('STFT', async () => {
      spec = await stft(signal!, sr, winSize, hop);
    });
  });

  $effect(() => {
    if (!signal || tab !== 'cqt' || cqtRes) return;
    void runAsync('CQT', async () => {
      cqtRes = await cqt(signal!, {
        sample_rate: sr,
        fmin: 65.41,
        fmax: Math.min(8000, sr / 2),
        bins_per_octave: 24,
        hop: 1024
      });
    });
  });

  $effect(() => {
    if (!signal || tab !== 'features' || featRes) return;
    void runAsync('features', async () => {
      featRes = await features(signal!, sr, winSize, hop);
    });
  });

  $effect(() => {
    if (!signal || tab !== 'mfcc' || mfccRes) return;
    void runAsync('MFCC', async () => {
      mfccRes = await mfcc(signal!, sr, winSize, hop, 40, 13);
    });
  });

  $effect(() => {
    if (!signal || tab !== 'pitch' || pitchRes) return;
    void runAsync('pitch', async () => {
      pitchRes = await pitch(signal!, sr, 65, 2000, 0.1, winSize, hop);
    });
  });

  $effect(() => {
    if (!signal || tab !== 'hpss' || hpssRes) return;
    void runAsync('HPSS', async () => {
      hpssRes = await hpss(signal!, winSize, hop, 31, 31);
    });
  });

  const cqtFreqs = $derived.by(() => {
    const r = cqtRes;
    if (!r || r.n_bins === 0) return [];
    return Array.from({ length: r.n_bins }, (_, k) => r.fmin * Math.pow(2, k / r.bins_per_octave));
  });

  const voicedFrames = $derived(pitchRes?.filter((f) => f.voiced) ?? []);
  const meanF0 = $derived(
    voicedFrames.length ? voicedFrames.reduce((s, f) => s + f.f0, 0) / voicedFrames.length : 0
  );
  const dominantNote = $derived(meanF0 > 0 ? freqToNote(meanF0) : null);

  const latest = $derived(featRes?.at(-1));

  const statCells = $derived.by(() => {
    const l = featRes?.at(-1);
    if (!l) return [];
    return [
      ['centroid', l.centroid, 'Hz'],
      ['bandwidth', l.bandwidth, 'Hz'],
      ['rolloff 85%', l.rolloff_85, 'Hz'],
      ['rolloff 95%', l.rolloff_95, 'Hz'],
      ['flatness', l.flatness, ''],
      ['spectral flux', l.flux, '']
    ] as [string, number, string][];
  });
</script>

<svelte:head>
  <title>Spectrum — Spectral Audio Analyzer</title>
</svelte:head>

<main class="app">
  <header class="topbar">
    <div class="brand">
      <span class="logo">𝄢</span>
      <div>
        <h1>Spectrum</h1>
        <p>{wasmVer}</p>
      </div>
    </div>
    <div class="actions">
      <label class="btn file">
        <input type="file" accept="audio/*,.wav,.mp3,.flac,.ogg,.m4a" onchange={onFile} />
        Open audio
      </label>
      <button class="btn" onclick={onRecord} disabled={busy !== ''}>Record 3s</button>
      <button class="btn" onclick={onSynth} disabled={busy !== ''}>Synth glide</button>
      <button class="btn play" onclick={onPlay} disabled={!signal || busy !== ''}>▶ Play</button>
    </div>
  </header>

  {#if signal}
    <div class="filebar">
      <span class="file-name">{fileName}</span>
      <span class="meta">
        {duration.toFixed(1)}s @ {(sr / 1000).toFixed(1)} kHz · FFT {winSize} · hop {hop}
        {#if busy}<span class="busy">analyzing…</span>{/if}
      </span>
    </div>
  {:else}
    <div class="empty">
      <div class="empty-card">
        <span class="logo big">𝄢</span>
        <p>Open an audio file, record from your microphone, or synthesize a test tone.</p>
        <p class="hint">All analysis runs locally in WebAssembly. Nothing is uploaded.</p>
      </div>
    </div>
  {/if}

  {#if errMsg}
    <div class="error">{errMsg}</div>
  {/if}

  {#if signal}
    <nav class="tabs">
      {#each TABS as t}
        <button class="tab" class:active={tab === t} onclick={() => (tab = t)}>{t}</button>
      {/each}
    </nav>

    <section class="content">
      {#if tab === 'spectrogram'}
        {#if spec}
          <Heatmap
            values={spec.magnitudes}
            xLabels={spec.times}
            yLabels={spec.freq}
            logY
            title="STFT magnitude spectrogram"
            xLabel="time (s)"
            yLabel="frequency (Hz)"
          />
        {:else}
          <p class="pending">Computing STFT…</p>
        {/if}
      {/if}

      {#if tab === 'cqt'}
        {#if cqtRes}
          <Heatmap
            values={cqtRes.magnitudes}
            xLabels={cqtRes.times}
            yLabels={cqtFreqs}
            logY
            title="Constant-Q transform (24 bins/octave)"
            xLabel="time (s)"
            yLabel="frequency (Hz)"
          />
        {:else}
          <p class="pending">Computing CQT…</p>
        {/if}
      {/if}

      {#if tab === 'pitch'}
        {#if pitchRes}
          <div class="note-row">
            {#if dominantNote}
              <div class="note-badge">
                <span class="note-name">{dominantNote.name}</span>
                <span class="note-oct">{dominantNote.octave}</span>
                <span class="note-f0">{meanF0.toFixed(1)} Hz</span>
                {#if dominantNote.cents !== 0}
                  <span class="note-cents">{dominantNote.cents > 0 ? '+' : ''}{dominantNote.cents} ¢</span>
                {/if}
              </div>
            {:else}
              <div class="note-badge muted">no voiced pitch</div>
            {/if}
            <div class="pitch-stats">
              <span>{voicedFrames.length}/{pitchRes.length} frames voiced</span>
              <span>confidence {voicedFrames.length ? (voicedFrames.reduce((s, f) => s + f.confidence, 0) / voicedFrames.length).toFixed(3) : '—'}</span>
            </div>
          </div>
          <LineChart
            series={[{ name: 'f0', color: '#4cc9f0', data: pitchRes.map((f) => (f.voiced ? f.f0 : NaN)) }]}
            xLabels={pitchRes.map((f) => f.time)}
            logY
            gridY={[65.41, 130.81, 261.63, 523.25, 1046.5]}
            title="YIN fundamental frequency"
            xLabel="time (s)"
            yLabel="frequency (Hz)"
          />
        {:else}
          <p class="pending">Running YIN pitch detection…</p>
        {/if}
      {/if}

      {#if tab === 'features'}
        {#if featRes}
          <LineChart
            series={[
              { name: 'centroid', color: '#4cc9f0', data: featRes.map((f) => f.centroid) },
              { name: 'bandwidth', color: '#f72585', data: featRes.map((f) => f.bandwidth) },
              { name: 'rolloff 95%', color: '#90be6d', data: featRes.map((f) => f.rolloff_95) }
            ]}
            xLabels={featRes.map((f) => f.time)}
            title="Spectral features"
            xLabel="time (s)"
            yLabel="Hz"
          />
          <div class="feature-table">
            {#each statCells as [label, value, unit]}
              <div class="cell">
                <span class="cell-label">{label}</span>
                <span class="cell-value">{value.toFixed(1)} {unit}</span>
              </div>
            {/each}
          </div>
        {:else}
          <p class="pending">Computing features…</p>
        {/if}
      {/if}

      {#if tab === 'mfcc'}
        {#if mfccRes}
          <Heatmap
            values={mfccRes.coeffs}
            xLabels={mfccRes.times}
            title="MFCC coefficients (13, 40 mels)"
            xLabel="time (s)"
            yLabel="coef"
            vmin={-4}
            vmax={4}
            dbFloor={-40}
          />
        {:else}
          <p class="pending">Computing MFCCs…</p>
        {/if}
      {/if}

      {#if tab === 'hpss'}
        {#if hpssRes}
          <div class="hpss-grid">
            <Heatmap
              values={hpssRes.harmonic_mask}
              xLabels={spec?.times ?? []}
              yLabels={spec?.freq ?? []}
              logY
              title="Harmonic mask (median filter, time axis)"
              xLabel="time (s)"
              yLabel="frequency (Hz)"
            />
            <Heatmap
              values={hpssRes.percussive_mask}
              xLabels={spec?.times ?? []}
              yLabels={spec?.freq ?? []}
              logY
              title="Percussive mask (median filter, freq axis)"
              xLabel="time (s)"
              yLabel="frequency (Hz)"
            />
          </div>
          <div class="hpss-play">
            <button class="btn" onclick={() => onPlayHpss('harmonic')} disabled={busy !== ''}>▶ Play harmonic</button>
            <button class="btn" onclick={() => onPlayHpss('percussive')} disabled={busy !== ''}>▶ Play percussive</button>
          </div>
        {:else}
          <p class="pending">Separating harmonic/percussive…</p>
        {/if}
      {/if}
    </section>
  {/if}
</main>

<style>
  :global(body) {
    margin: 0;
    background: #0a0d12;
    color: #d7dde8;
    font-family: 'Segoe UI', system-ui, sans-serif;
  }
  .app {
    max-width: 1200px;
    margin: 0 auto;
    padding: 16px 20px 60px;
  }
  .topbar {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 16px;
    flex-wrap: wrap;
    padding: 8px 0 16px;
    border-bottom: 1px solid #1c2330;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .logo {
    font-size: 28px;
    color: #4cc9f0;
  }
  .logo.big {
    font-size: 64px;
  }
  h1 {
    margin: 0;
    font-size: 20px;
    letter-spacing: 0.4px;
  }
  .brand p {
    margin: 0;
    color: #5a6474;
    font-size: 11px;
  }
  .actions {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }
  .btn {
    background: #151b26;
    border: 1px solid #2a3446;
    color: #d7dde8;
    padding: 7px 14px;
    border-radius: 8px;
    font-size: 13px;
    cursor: pointer;
    transition: background 0.15s;
  }
  .btn:hover:not(:disabled) {
    background: #1d2534;
  }
  .btn:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .btn.play {
    background: #0e6f8c;
    border-color: #18a0c2;
  }
  .file input {
    display: none;
  }
  .filebar {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
    padding: 10px 2px;
    color: #8890a0;
    font-size: 13px;
    flex-wrap: wrap;
  }
  .file-name {
    color: #d7dde8;
    font-weight: 600;
  }
  .busy {
    color: #4cc9f0;
    margin-left: 8px;
  }
  .empty {
    display: flex;
    justify-content: center;
    padding: 80px 0;
  }
  .empty-card {
    text-align: center;
    max-width: 420px;
    background: #11161f;
    border: 1px dashed #2a3446;
    border-radius: 14px;
    padding: 32px;
  }
  .empty-card .logo {
    display: block;
  }
  .hint {
    color: #5a6474;
    font-size: 12px;
  }
  .error {
    background: #3a1216;
    border: 1px solid #7a2530;
    color: #ffb3bb;
    padding: 10px 14px;
    border-radius: 8px;
    margin: 12px 0;
    font-size: 13px;
  }
  .tabs {
    display: flex;
    gap: 4px;
    margin: 18px 0 12px;
    flex-wrap: wrap;
  }
  .tab {
    background: transparent;
    border: 1px solid transparent;
    color: #8890a0;
    padding: 6px 14px;
    border-radius: 999px;
    font-size: 13px;
    text-transform: capitalize;
    cursor: pointer;
  }
  .tab.active {
    background: #151b26;
    border-color: #2a3446;
    color: #e6ecf5;
  }
  .content {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .content > :global(div.heatmap),
  .content > :global(canvas.line) {
    height: 340px;
  }
  .pending {
    color: #5a6474;
    font-size: 13px;
    padding: 40px;
    text-align: center;
    background: #0d1119;
    border-radius: 8px;
  }
  .note-row {
    display: flex;
    align-items: center;
    gap: 16px;
    flex-wrap: wrap;
  }
  .note-badge {
    display: flex;
    align-items: baseline;
    gap: 10px;
    background: #11161f;
    border: 1px solid #2a3446;
    padding: 10px 18px;
    border-radius: 12px;
  }
  .note-badge.muted {
    color: #5a6474;
  }
  .note-name {
    font-size: 34px;
    font-weight: 700;
    color: #ffd76a;
  }
  .note-oct {
    font-size: 20px;
    color: #8890a0;
  }
  .note-f0 {
    color: #d7dde8;
    font-size: 15px;
  }
  .note-cents {
    color: #90be6d;
    font-size: 13px;
  }
  .pitch-stats {
    color: #5a6474;
    font-size: 12px;
    display: flex;
    gap: 14px;
  }
  .feature-table {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(140px, 1fr));
    gap: 10px;
  }
  .cell {
    background: #11161f;
    border: 1px solid #1c2330;
    border-radius: 10px;
    padding: 10px 14px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .cell-label {
    color: #5a6474;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.6px;
  }
  .cell-value {
    font-size: 16px;
    font-weight: 600;
    color: #e6ecf5;
  }
  .hpss-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 14px;
  }
  .hpss-play {
    display: flex;
    gap: 10px;
  }
  @media (max-width: 800px) {
    .hpss-grid {
      grid-template-columns: 1fr;
    }
  }
</style>

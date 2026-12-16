# Spectrum

Spectral audio analysis in Rust + WebAssembly with SIMD — pitch detection, CQT, wavelets, source separation, and MFCCs running in the browser in real time.

## What It Does

Spectrum gives you studio-grade spectral analysis without leaving the browser:

- **STFT** — Short-Time Fourier Transform with configurable windows (Hann, Hamming, Blackman, etc.)
- **CQT** — Constant-Q Transform (log-frequency, musical scale-aligned)
- **Wavelets** — Daubechies, Gabor, Morlet (CWT, DWT)
- **MFCCs** — Mel-frequency cepstral coefficients for ML feature extraction
- **Pitch detection** — YIN and pYIN algorithms
- **Source separation** — HPSS (harmonic/percussive), NMF
- **Spectral features** — flux, centroid, rolloff, contrast, flatness, group delay
- **CLI** — offline analysis from the terminal

All algorithms target numeric parity with [librosa](https://librosa.org/) to 1e-5.

## Why

Web Audio API gives you raw FFT and a few nodes. If you need CQT, wavelets, pitch detection, or source separation, you're stuck with Python (librosa), C (aubio), or VAMP plugins — none of which run natively in the browser at real-time speed.

Spectrum compiles Rust DSP code to WASM with SIMD, so you get:

- **44.1 kHz / 1024-sample FFT in < 1 ms**
- **Real-time pitch detection < 10 ms latency**
- **WASM bundle ≤ 6 MB**
- **Zero server dependency**

Target users: audio engineers, music tech developers, voice AI pipelines, podcast tools, academic researchers.

## Quick Start

### Web (Live Analyzer)

```bash
# Prerequisites: Rust, wasm-pack, Node.js
./dev setup        # install dependencies
./dev start        # start dev server at localhost:5173
```

### CLI

Use a 16-bit PCM WAV file:

```bash
./dev cli stft --input audio.wav --json stft.json
./dev cli pitch --input audio.wav
```

### Rust API

This example uses mono `f32` samples at 48 kHz. Set the sample rate to match your input.

```rust
use spectrum_dsp::pitch::{pitch_track, YinParams};
use spectrum_dsp::stft::{Stft, StftConfig};

let mut stft = Stft::new(StftConfig {
    win_size: 1024,
    fft_size: 1024,
    hop: 512,
    sample_rate: 48_000.0,
    ..Default::default()
});
let spectrum = stft.frames(&audio_samples);

let params = YinParams {
    sample_rate: 48_000.0,
    ..Default::default()
};
let pitch = pitch_track(&audio_samples, &params);
```

## Architecture

```
spectrum/
├── crates/
│   ├── spectrum-dsp/    # Core algorithms (no WASM dependency)
│   ├── spectrum-wasm/   # wasm-bindgen bindings
│   └── spectrum-cli/    # clap CLI
├── ui/                  # SvelteKit + WebGL spectrogram
├── scripts/             # Build & dev automation
├── samples/             # Test audio
└── dev                  # Task runner
```

`dev` is the entry point for everything:

| Command | What it does |
|---------|-------------|
| `./dev start` | WASM build + Vite dev server |
| `./dev build` | Production build (WASM + UI) |
| `./dev check` | Lint, type-check, test |
| `./dev bench` | FFT & CQT benchmarks |
| `./dev cli` | Run CLI directly |
| `./dev clean` | Remove build artifacts |
| `./dev setup` | Install all dependencies |

## Algorithms

### STFT
Windowed FFT with overlap-add. Configurable window functions, hop size, and FFT size. Inverse STFT via phase vocoder for reconstruction.

### CQT
Constant-Q Transform with log-frequency resolution. Bins are geometrically spaced, matching musical octaves. Uses the filter-bank approach from Schörkhuber & Klapuri.

### Wavelets
Continuous wavelet transform (CWT) with Morlet, Gabor, and derivative of Gaussian wavelets. Discrete wavelet transform (DWT) with Daubechies wavelets (db4–db20).

### Pitch Detection
YIN algorithm (de Cheveigné & Kawahara 2002) — robust fundamental frequency estimation. pYIN adds probabilistic post-processing for multi-pitch and octave-error handling.

### Source Separation
Harmonic/Percussive Source Separation (HPSS) via median filtering (FitzGerald 2010). NMF-based decomposition for multi-source separation.

### MFCCs
Mel-frequency cepstral coefficients — standard feature set for speech/music ML. Includes pre-emphasis, mel filterbank, DCT, and delta/delta-delta.

## Benchmarks

Run `cargo bench` to measure FFT and CQT throughput on your hardware.

| Operation | Target |
|-----------|--------|
| 1024-point FFT | < 1 ms |
| CQT (6 octaves) | < 5 ms |
| YIN pitch frame | < 0.5 ms |
| HPSS (1 second) | < 20 ms |

## Tech Stack

| Layer | Tech |
|-------|------|
| Core DSP | Rust, RustFFT |
| WASM | wasm-bindgen, wasm-pack, SIMD |
| UI | SvelteKit, TypeScript |
| Rendering | WebGL spectrogram |
| Audio I/O | Web Audio API, AudioWorklet |
| CLI | clap |

## License

MIT or Apache-2.0 — your choice.

## Acknowledgments

Built on top of:

- [librosa](https://librosa.org/) — Python reference implementation
- [aubio](https://aubio.org/) — C audio analysis library
- [RustFFT](https://github.com/ejmahler/RustFFT) — Rust FFT
- [wasm-bindgen](https://github.com/rustwasm/wasm-bindgen) — Rust/JS interop

Key references:

- Müller, *Fundamentals of Music Processing* (Springer, 2nd ed.)
- de Cheveigné, "YIN, a fundamental frequency estimator for speech and music" (JASA 2002)
- Schörkhuber & Klapuri, "Constant-Q transform toolbox for music processing" (SMC 2010)
- FitzGerald, "Harmonic/Percussive Separation Using Median Filtering" (2010)

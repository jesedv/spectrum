# Spectrum — Development Guide

## Overview

Spectrum is a Rust + WASM spectral audio analysis library. This file describes the project structure, build system, and conventions for contributors.

## Repository Layout

```
spectrum/
├── Cargo.toml              # Workspace root
├── crates/
│   ├── spectrum-dsp/       # Core algorithms (STFT, CQT, wavelets, MFCC, pitch, HPSS)
│   ├── spectrum-wasm/      # wasm-bindgen bindings for browser use
│   └── spectrum-cli/       # clap CLI for offline analysis
├── ui/                     # SvelteKit live analyzer + WebGL spectrogram
│   └── src/lib/wasm/pkg/   # Pre-built WASM artifacts (committed for convenience)
├── scripts/                # Build, dev, bench, clean scripts
├── samples/                # Test audio files
└── dev                     # Task runner (entry point for all commands)
```

## Build & Test Commands

| Command | Description |
|---------|-------------|
| `./dev setup` | Install Rust toolchain, wasm-pack, Node.js deps |
| `./dev start` | WASM build + Vite dev server |
| `./dev build` | Production build (WASM + UI) |
| `./dev check` | Run lint, type-check, and tests |
| `./dev bench` | FFT and CQT benchmarks |
| `./dev cli` | Run CLI directly |
| `./dev clean` | Remove build artifacts |

Standalone:
- `cargo test` — Rust unit + integration tests
- `cargo bench` — Criterion benchmarks
- `cd ui && npm run dev` — UI dev server only

## Conventions

- **Numeric parity**: All algorithms match librosa / aubio output within epsilon.
- **Real-time safe**: No heap allocations in audio processing hot paths.
- **Streaming**: APIs support both batch and streaming modes.
- **NaN guards**: Every public function documents numerical stability assumptions.
- **Commit style**: Conventional commits — `feat(stft): ...`, `fix(pitch): ...`, `docs: ...`.

## Dependencies

### Rust
- `rustfft` — FFT
- `wasm-bindgen` + `serde-wasm-bindgen` — WASM interop
- `clap` — CLI
- `hound` — WAV file I/O (dev/test)

### UI
- SvelteKit + TypeScript
- Vite bundler
- WebGL for spectrogram canvas

## Non-Goals

- ML-based separation (Demucs-style) — server-side only
- Audio effects (reverb, delay)
- Music generation
- Cloud processing

## References

- [librosa](https://librosa.org/) — Python reference implementation
- [aubio](https://aubio.org/) — C audio analysis library
- Müller, *Fundamentals of Music Processing* (Springer, 2nd ed.)
- de Cheveigné, "YIN" (JASA 2002)

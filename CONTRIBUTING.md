# Contributing to Spectrum

Thanks for your interest in contributing to Spectrum.

## Getting Started

```bash
# Setup
git clone git@github.com:jesedv/spectrum.git
cd spectrum
./dev setup

# Run the dev server
./dev start

# Run all checks (lint, test, build)
./dev check
```

## Project Structure

```
spectrum/
├── crates/
│   ├── spectrum-dsp/    # Core DSP algorithms (Rust)
│   ├── spectrum-wasm/   # WASM bindings (wasm-bindgen)
│   └── spectrum-cli/    # Command-line interface
├── ui/                  # SvelteKit live analyzer
├── scripts/             # Build and dev scripts
└── samples/             # Test audio files
```

## Guidelines

### Rust crates
- Match librosa / aubio output within epsilon.
- Real-time-safe: no allocations in hot paths.
- Document numerical stability (NaN guards, epsilon noise floor).
- Add tests for every algorithm variant.

### UI
- SvelteKit + TypeScript.
- No external state management.
- WebGL for spectrogram rendering.

### Commits
- Conventional commits: `feat(stft): ...`, `fix(pitch): ...`, `docs: ...`
- One logical change per commit.

### Testing
- `cargo test` — Rust unit and integration tests.
- `cargo bench` — performance benchmarks.
- Test against known audio fixtures in `samples/`.

## Code of Conduct

Be respectful, constructive, and focused on the technical work.

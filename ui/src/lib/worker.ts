import init, * as wasm from './wasm/pkg/spectrum_wasm.js';

let loaded = false;
const ready = init().then(() => { loaded = true; });

function toF32(a: Float32Array | Float64Array | number[]): Float32Array {
  if (a instanceof Float32Array) return a;
  return new Float32Array(a);
}

function unpackColumns(rows: any[]): Float32Array[] {
  return rows.map((r) => toF32(r));
}

self.onmessage = async (e: MessageEvent) => {
  if (!loaded) await ready;
  const { id, method, args } = e.data;
  try {
    let result: any;
    switch (method) {
      case 'version':
        result = wasm.version();
        break;
      case 'stft': {
        const [signal, sampleRate, winSize, hop] = args;
        const r = wasm.stft_analyze(signal, sampleRate, winSize, hop);
        result = {
          magnitudes: unpackColumns(r.magnitudes),
          times: toF32(r.times),
          freq: toF32(r.freq),
          n_bins: r.n_bins,
          n_frames: r.n_frames,
        };
        break;
      }
      case 'cqt': {
        const [signal, opts] = args;
        const r = wasm.cqt_analyze(signal, opts);
        result = {
          magnitudes: unpackColumns(r.magnitudes),
          times: toF32(r.times),
          n_bins: r.n_bins,
          n_frames: r.n_frames,
          fmin: r.fmin,
          fmax: r.fmax,
          bins_per_octave: r.bins_per_octave,
        };
        break;
      }
      case 'features': {
        const [signal, sampleRate, winSize, hop, nMfcc, nMels] = args;
        const r = wasm.feature_analyze(signal, sampleRate, winSize, hop, nMfcc, nMels);
        result = r.map((f: any) => ({
          time: f.time,
          centroid: f.centroid,
          bandwidth: f.bandwidth,
          rolloff_85: f.rolloff_85,
          rolloff_95: f.rolloff_95,
          flatness: f.flatness,
          flux: f.flux,
          contrast: Array.from(f.contrast || []),
          spectral_valley: [],
        }));
        break;
      }
      case 'mfcc': {
        const [signal, sampleRate, winSize, hop, nMels, nCoefs] = args;
        const r = wasm.mfcc_analyze(signal, sampleRate, winSize, hop, nMels, nCoefs);
        result = {
          coeffs: unpackColumns(r.coeffs),
          times: toF32(r.times),
          n_coeffs: r.n_coeffs,
          n_frames: r.n_frames,
        };
        break;
      }
      case 'pitch': {
        const [signal, sampleRate, fmin, fmax, threshold, winLength, hop] = args;
        const r = wasm.pitch_analyze(signal, sampleRate, fmin, fmax, threshold, winLength, hop);
        result = r.map((f: any) => ({
          time: f.time,
          f0: f.f0,
          voiced: f.voiced,
          confidence: f.confidence,
        }));
        break;
      }
      case 'hpss': {
        const [signal, winSize, hop, winTime, winFreq] = args;
        const r = wasm.hpss_analyze(signal, winSize, hop, winTime, winFreq);
        result = {
          harmonic_mask: unpackColumns(r.harmonic_mask),
          percussive_mask: unpackColumns(r.percussive_mask),
          harmonic: toF32(r.harmonic),
          percussive: toF32(r.percussive),
          n_frames: r.n_frames,
          n_masks: r.n_masks,
        };
        break;
      }
      case 'dwt': {
        const [signal, waveletIdx, levels] = args;
        const r = wasm.dwt_analyze(signal, waveletIdx, levels);
        result = {
          approx: toF32(r.approx),
          details: r.details.map((d: any) => toF32(d)),
          level: r.level,
          wavelet: r.wavelet,
        };
        break;
      }
      default:
        throw new Error(`unknown method: ${method}`);
    }
    self.postMessage({ id, result });
  } catch (err: any) {
    self.postMessage({ id, error: err.message || String(err) });
  }
};

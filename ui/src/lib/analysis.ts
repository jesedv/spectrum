interface Pending {
  resolve: (v: any) => void;
  reject: (e: Error) => void;
}

let worker: Worker | null = null;
let idCounter = 0;
const pending = new Map<number, Pending>();

function getWorker(): Worker {
  if (!worker) {
    worker = new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' });
    worker.onmessage = (e: MessageEvent) => {
      const { id, result, error } = e.data;
      const p = pending.get(id);
      if (!p) return;
      pending.delete(id);
      if (error) p.reject(new Error(error));
      else p.resolve(result);
    };
    worker.onerror = (e) => {
      e.preventDefault();
      for (const [key, p] of pending) {
        pending.delete(key);
        p.reject(new Error(e.message));
      }
    };
  }
  return worker;
}

function call(method: string, ...args: any[]): Promise<any> {
  const id = ++idCounter;
  return new Promise((resolve, reject) => {
    pending.set(id, { resolve, reject });
    getWorker().postMessage({ id, method, args });
  });
}

export function ensureWasm(): void {
  getWorker();
}

export interface StftResult {
  magnitudes: Float32Array[];
  times: Float32Array;
  freq: Float32Array;
  n_bins: number;
  n_frames: number;
}

export interface CqtResult {
  magnitudes: Float32Array[];
  times: Float32Array;
  n_bins: number;
  n_frames: number;
  fmin: number;
  fmax: number;
  bins_per_octave: number;
}

export interface PitchFrame {
  time: number;
  f0: number;
  voiced: boolean;
  confidence: number;
}

export interface FrameFeatures {
  time: number;
  centroid: number;
  bandwidth: number;
  rolloff_85: number;
  rolloff_95: number;
  flatness: number;
  flux: number;
  contrast: number[];
  spectral_valley: number[];
}

export interface MfccResult {
  coeffs: Float32Array[];
  times: Float32Array;
  n_coeffs: number;
  n_frames: number;
}

export interface HpssResult {
  harmonic: Float32Array;
  percussive: Float32Array;
  harmonic_mask: Float32Array[];
  percussive_mask: Float32Array[];
  n_frames: number;
  n_masks: number;
}

export interface DwtResult {
  approx: Float32Array;
  details: Float32Array[];
  level: number;
  wavelet: number;
}

export async function version(): Promise<string> {
  return call('version');
}

export async function stft(signal: Float32Array, sr: number, win = 2048, hop = 512): Promise<StftResult> {
  return call('stft', signal, sr, win, hop);
}

export async function cqt(
  signal: Float32Array,
  params: { sample_rate: number; fmin: number; fmax: number; bins_per_octave: number; hop: number }
): Promise<CqtResult> {
  return call('cqt', signal, params);
}

export async function features(
  signal: Float32Array,
  sr: number,
  win = 2048,
  hop = 512,
  n_mfcc = 13,
  n_mels = 40
): Promise<FrameFeatures[]> {
  return call('features', signal, sr, win, hop, n_mfcc, n_mels);
}

export async function mfcc(
  signal: Float32Array,
  sr: number,
  win = 2048,
  hop = 512,
  n_mels = 40,
  n_mfcc = 13
): Promise<MfccResult> {
  return call('mfcc', signal, sr, win, hop, n_mels, n_mfcc);
}

export async function pitch(
  signal: Float32Array,
  sr: number,
  fmin = 65,
  fmax = 2000,
  threshold = 0.1,
  win_length = 2048,
  hop = 512
): Promise<PitchFrame[]> {
  return call('pitch', signal, sr, fmin, fmax, threshold, win_length, hop);
}

export async function hpss(
  signal: Float32Array,
  win = 2048,
  hop = 512,
  win_time = 31,
  win_freq = 31
): Promise<HpssResult> {
  return call('hpss', signal, win, hop, win_time, win_freq);
}

export async function dwt(signal: Float32Array, waveletIdx = 1, levels = 4): Promise<DwtResult> {
  return call('dwt', signal, waveletIdx, levels);
}

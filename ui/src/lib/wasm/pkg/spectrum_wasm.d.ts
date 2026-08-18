/* tslint:disable */
/* eslint-disable */

export function cqt_analyze(signal: Float32Array, params: any): any;

export function dwt_analyze(signal: Float32Array, wavelet_idx: number, levels: number): any;

export function feature_analyze(signal: Float32Array, sample_rate: number, win_size: number, hop: number, n_mfcc: number, n_mels: number): any;

export function hpss_analyze(signal: Float32Array, win_size: number, hop: number, win_time: number, win_freq: number): any;

export function mfcc_analyze(signal: Float32Array, sample_rate: number, win_size: number, hop: number, n_mels: number, n_mfcc: number): any;

export function pitch_analyze(signal: Float32Array, sample_rate: number, fmin: number, fmax: number, threshold: number, win_length: number, hop: number): any;

export function stft_analyze(signal: Float32Array, sample_rate: number, win_size: number, hop: number): any;

export function stft_complex_frames(signal: Float32Array, win_size: number, hop: number): any;

export function stft_inverse(re: Float32Array, im: Float32Array, width: number, win_size: number, hop: number): Float32Array;

export function version(): string;

export function window_function(window_idx: number, n: number): Float32Array;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly cqt_analyze: (a: number, b: number, c: any) => [number, number, number];
    readonly dwt_analyze: (a: number, b: number, c: number, d: number) => [number, number, number];
    readonly feature_analyze: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => [number, number, number];
    readonly hpss_analyze: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number, number];
    readonly mfcc_analyze: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => [number, number, number];
    readonly pitch_analyze: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => [number, number, number];
    readonly stft_analyze: (a: number, b: number, c: number, d: number, e: number) => [number, number, number];
    readonly stft_complex_frames: (a: number, b: number, c: number, d: number) => [number, number, number];
    readonly stft_inverse: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => [number, number];
    readonly version: () => [number, number];
    readonly window_function: (a: number, b: number) => [number, number];
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;

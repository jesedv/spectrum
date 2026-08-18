use serde::Serialize;
use serde_wasm_bindgen::to_value;
use spectrum_dsp::cqt::{self, CqtParams, CqtResult};
use spectrum_dsp::features::{self, FeatureConfig, FrameFeatures};
use spectrum_dsp::hpss::{self, HpssParams};
use spectrum_dsp::mfcc;
use spectrum_dsp::pitch::{self, PitchFrame, YinParams};
use spectrum_dsp::stft::{self, frequency_axis, Stft, StftConfig};
use spectrum_dsp::wavelet::{self, Wavelet};
use spectrum_dsp::{self, Window};
use wasm_bindgen::prelude::*;


fn ok<T: Serialize>(v: T) -> Result<JsValue, JsValue> {
    to_value(&v).map_err(|e| JsValue::from_str(&e.to_string()))
}

fn err(e: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&e.to_string())
}

fn parse<T: serde::de::DeserializeOwned>(v: JsValue) -> Result<T, JsValue> {
    serde_wasm_bindgen::from_value(v).map_err(err)
}

#[wasm_bindgen]
pub fn version() -> String {
    spectrum_dsp::VERSION.to_string()
}

#[wasm_bindgen]
pub fn stft_analyze(signal: &[f32], sample_rate: f32, win_size: usize, hop: usize) -> Result<JsValue, JsValue> {
    let cfg = StftConfig {
        window: spectrum_dsp::Window::Hann,
        win_size,
        hop,
        fft_size: win_size,
        sample_rate,
    };
    let mut stft = Stft::new(cfg);
    let magnitudes = stft.magnitudes(signal);
    let freq = frequency_axis(win_size, sample_rate);
    let times = stft.frame_times(signal.len(), sample_rate);
    ok(StftResult {
        times,
        magnitudes,
        freq,
    })
}

#[wasm_bindgen]
pub fn stft_complex_frames(signal: &[f32], win_size: usize, hop: usize) -> Result<JsValue, JsValue> {
    let cfg = StftConfig {
        window: spectrum_dsp::Window::Hann,
        win_size,
        hop,
        fft_size: win_size,
        sample_rate: 44100.0,
    };
    let mut stft = Stft::new(cfg);
    let frames = stft.frames(signal);
    let re: Vec<Vec<f32>> = frames
        .iter()
        .map(|f| f.iter().map(|c| c.re).collect())
        .collect();
    let im: Vec<Vec<f32>> = frames
        .iter()
        .map(|f| f.iter().map(|c| c.im).collect())
        .collect();
    ok(ComplexFrames { re, im })
}

#[wasm_bindgen]
pub fn stft_inverse(
    re: Vec<f32>,
    im: Vec<f32>,
    width: usize,
    win_size: usize,
    hop: usize,
) -> Vec<f32> {
    assert_eq!(re.len(), im.len());
    assert_eq!(width, win_size);
    let n_frames = re.len() / width;
    let mut frames: Vec<Vec<spectrum_dsp::Complex32>> = Vec::with_capacity(n_frames);
    for f in 0..n_frames {
        let base = f * width;
        frames.push(
            (0..width)
                .map(|j| {
                    spectrum_dsp::Complex32::new(re[base + j], im[base + j])
                })
                .collect(),
        );
    }
    stft::istft(&frames, &Window::Hann, win_size, hop)
}

#[wasm_bindgen]
pub fn cqt_analyze(signal: &[f32], params: JsValue) -> Result<JsValue, JsValue> {
    let params: CqtParams = parse(params)?;
    let res = cqt::cqt(signal, &params);
    let magnitudes = res.magnitudes.clone();
    let times = res.times.clone();
    ok(CqtOut {
        times,
        magnitudes,
        fmin: res.fmin,
        fmax: res.fmax,
        bins_per_octave: res.bins_per_octave,
        n_bins: res.n_bins,
    })
}

#[wasm_bindgen]
pub fn feature_analyze(
    signal: &[f32],
    sample_rate: f32,
    win_size: usize,
    hop: usize,
    n_mfcc: usize,
    n_mels: usize,
) -> Result<JsValue, JsValue> {
    let mut stft = Stft::new(StftConfig {
        window: spectrum_dsp::Window::Hann,
        win_size,
        hop,
        fft_size: win_size,
        sample_rate,
    });
    let mags = stft.magnitudes(signal);
    let cfg = FeatureConfig {
        sample_rate,
        hop,
        n_fft: win_size,
        n_mfcc,
        n_mels,
        ..Default::default()
    };
    let feats: Vec<FrameFeatures> = features::spectral_features(&mags, win_size, &cfg);
    ok(feats)
}

#[wasm_bindgen]
pub fn mfcc_analyze(
    signal: &[f32],
    sample_rate: f32,
    win_size: usize,
    hop: usize,
    n_mels: usize,
    n_mfcc: usize,
) -> Result<JsValue, JsValue> {
    let mut stft = Stft::new(StftConfig {
        window: spectrum_dsp::Window::Hann,
        win_size,
        hop,
        fft_size: win_size,
        sample_rate,
    });
    let mags = stft.magnitudes(signal);
    let mel = mfcc::mel_filterbank(sample_rate, win_size, n_mels, 0.0, sample_rate / 2.0);
    let dct = mfcc::dct_matrix(n_mels, n_mfcc);
    let coeffs: Vec<Vec<f32>> = mags
        .iter()
        .map(|f| mfcc::compute_mfcc(f, &mel, &dct))
        .collect();
    let times = stft.frame_times(signal.len(), sample_rate);
    ok(MfccOut { times, coeffs })
}

#[wasm_bindgen]
pub fn pitch_analyze(
    signal: &[f32],
    sample_rate: f32,
    fmin: f32,
    fmax: f32,
    threshold: f32,
    win_length: usize,
    hop: usize,
) -> Result<JsValue, JsValue> {
    let frames: Vec<PitchFrame> = pitch::pitch_track(
        signal,
        &YinParams {
            sample_rate,
            fmin,
            fmax,
            threshold,
            win_length,
            hop,
        },
    );
    ok(frames)
}

#[wasm_bindgen]
pub fn dwt_analyze(
    signal: &[f32],
    wavelet_idx: u8,
    levels: usize,
) -> Result<JsValue, JsValue> {
    let wavelet = match wavelet_idx {
        0 => Wavelet::Db2,
        _ => Wavelet::Db4,
    };
    let res = wavelet::dwt(signal, wavelet, levels);
    ok(DwtOut {
        approx: res.approx,
        details: res.details,
        level: res.level,
        wavelet: res.wavelet as u8,
    })
}

#[wasm_bindgen]
pub fn hpss_analyze(
    signal: &[f32],
    win_size: usize,
    hop: usize,
    win_time: usize,
    win_freq: usize,
) -> Result<JsValue, JsValue> {
    let mut stft = Stft::new(StftConfig {
        window: spectrum_dsp::Window::Hann,
        win_size,
        hop,
        fft_size: win_size,
        sample_rate: 44100.0,
    });
    let frames = stft.frames(signal);
    let n_bins = win_size / 2 + 1;
    let mags: Vec<Vec<f32>> = frames
        .iter()
        .map(|f| f[..n_bins].iter().map(|c| c.norm()).collect())
        .collect();
    let (h_mask, p_mask) = hpss::hpss_masks(
        &mags,
        &HpssParams {
            win_time,
            win_freq,
            ..Default::default()
        },
    );
    let apply_mask = |mask: &[Vec<f32>]| -> Vec<Vec<spectrum_dsp::Complex32>> {
        frames
            .iter()
            .zip(mask.iter())
            .map(|(f, m)| {
                let mut out = vec![spectrum_dsp::Complex32::new(0.0, 0.0); win_size];
                for (c, (orig, m)) in out.iter_mut().zip(f.iter().zip(m.iter())) {
                    *c = spectrum_dsp::Complex32::new(orig.re * m, orig.im * m);
                }
                out
            })
            .collect()
    };
    let h = stft::istft(&apply_mask(&h_mask), &Window::Hann, win_size, hop);
    let p = stft::istft(&apply_mask(&p_mask), &Window::Hann, win_size, hop);
    let n = h.len().min(p.len()).min(signal.len());
    ok(HpssOut {
        harmonic: h[..n].to_vec(),
        percussive: p[..n].to_vec(),
        harmonic_mask: h_mask,
        percussive_mask: p_mask,
    })
}

#[wasm_bindgen]
pub fn window_function(window_idx: u8, n: usize) -> Vec<f32> {
    let w = match window_idx {
        0 => Window::Hann,
        1 => Window::Hamming,
        2 => Window::BlackmanHarris,
        3 => Window::Rectangular,
        _ => Window::Hann,
    };
    spectrum_dsp::window::make(&w, n)
}

#[derive(Serialize)]
struct StftResult {
    times: Vec<f32>,
    magnitudes: Vec<Vec<f32>>,
    freq: Vec<f32>,
}

#[derive(Serialize)]
struct ComplexFrames {
    re: Vec<Vec<f32>>,
    im: Vec<Vec<f32>>,
}

#[derive(Serialize)]
struct CqtOut {
    times: Vec<f32>,
    magnitudes: Vec<Vec<f32>>,
    fmin: f32,
    fmax: f32,
    bins_per_octave: usize,
    n_bins: usize,
}

#[derive(Serialize)]
struct MfccOut {
    times: Vec<f32>,
    coeffs: Vec<Vec<f32>>,
}

#[derive(Serialize)]
struct DwtOut {
    approx: Vec<f32>,
    details: Vec<Vec<f32>>,
    level: usize,
    wavelet: u8,
}

#[derive(Serialize)]
struct HpssOut {
    harmonic: Vec<f32>,
    percussive: Vec<f32>,
    harmonic_mask: Vec<Vec<f32>>,
    percussive_mask: Vec<Vec<f32>>,
}

#[allow(dead_code)]
fn _unused(_: CqtResult) {}

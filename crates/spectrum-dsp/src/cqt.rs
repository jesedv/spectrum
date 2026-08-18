use rustfft::num_complex::Complex32;
use rustfft::FftPlanner;

use crate::window;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct CqtParams {
    pub sample_rate: f32,
    pub fmin: f32,
    pub fmax: f32,
    pub bins_per_octave: usize,
    pub hop: usize,
    pub fft_size: Option<usize>,
}

impl Default for CqtParams {
    fn default() -> Self {
        CqtParams {
            sample_rate: 44100.0,
            fmin: 65.41,
            fmax: 8000.0,
            bins_per_octave: 24,
            hop: 1024,
            fft_size: None,
        }
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct CqtResult {
    pub times: Vec<f32>,
    pub magnitudes: Vec<Vec<f32>>,
    pub fmin: f32,
    pub fmax: f32,
    pub bins_per_octave: usize,
    pub n_bins: usize,
}

pub fn cqt(signal: &[f32], params: &CqtParams) -> CqtResult {
    let sr = params.sample_rate.max(1.0);
    let fmin = params.fmin.max(1.0);
    let fmax = params.fmax.min(sr / 2.0);
    let bpo = params.bins_per_octave.max(1);
    if fmax <= fmin {
        return CqtResult {
            times: Vec::new(),
            magnitudes: Vec::new(),
            fmin,
            fmax,
            bins_per_octave: bpo,
            n_bins: 0,
        };
    }

    let q = 1.0 / (2f32.powf(1.0 / bpo as f32) - 1.0);
    let n_bins = ((bpo as f32) * (fmax / fmin).log2()).floor() as usize;
    if n_bins == 0 {
        return CqtResult {
            times: Vec::new(),
            magnitudes: Vec::new(),
            fmin,
            fmax,
            bins_per_octave: bpo,
            n_bins: 0,
        };
    }

    let auto_fft = |fmin: f32, q: f32, sr: f32| -> usize {
        let needed = 2.0 * sr * q / fmin;
        let mut n = 1usize;
        while (n as f32) < needed {
            n <<= 1;
        }
        n.max(1024)
    };
    let fft_size = params.fft_size.unwrap_or_else(|| auto_fft(fmin, q, sr)).max(1024);
    let hop = params.hop.max(1);
    let df = sr / fft_size as f32;
    let n_half = fft_size / 2 + 1;

    let kernel: Vec<Vec<(usize, f32)>> = (0..n_bins)
        .map(|k| {
            let fk = fmin * 2f32.powf(k as f32 / bpo as f32);
            let c = fk / df;
            let hw = (q * 1.05).ceil() as i64;
            let mut row = Vec::new();
            let mut wsum = 0.0f32;
            let j0 = ((c - hw as f32).floor() as i64).max(0);
            let j1 = ((c + hw as f32).ceil() as i64).min(n_half as i64 - 1);
            for j in j0..=j1 {
                let t = (j as f32 - c) / q;
                if t.abs() <= 1.0 {
                    let w = 0.5 + 0.5 * (std::f32::consts::PI * t).cos();
                    row.push((j as usize, w));
                    wsum += w * w;
                }
            }
            if wsum > 0.0 {
                for (_, w) in row.iter_mut() {
                    *w /= wsum.sqrt();
                }
            }
            row
        })
        .collect();

    let n_frames = if signal.len() < fft_size {
        (signal.len().max(hop) - hop) / hop + 1
    } else {
        (signal.len() - fft_size) / hop + 1
    };

    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(fft_size);
    let win = window::hann(fft_size);
    let mut buffer: Vec<Complex32> = vec![Complex32::new(0.0, 0.0); fft_size];
    let mut magnitudes = Vec::with_capacity(n_frames);

    for f in 0..n_frames {
        let start = f * hop;
        for i in 0..fft_size {
            let v = if start + i < signal.len() {
                signal[start + i] * win[i]
            } else {
                0.0
            };
            buffer[i] = Complex32::new(v, 0.0);
        }
        fft.process(&mut buffer);
        let mut frame = vec![0.0f32; n_bins];
        for (k, row) in kernel.iter().enumerate() {
            let mut acc = 0.0f32;
            for &(j, w) in row {
                let mag = buffer[j].norm();
                acc += (w * mag) * (w * mag);
            }
            frame[k] = acc.sqrt();
        }
        magnitudes.push(frame);
    }

    let times: Vec<f32> = (0..n_frames)
        .map(|i| i as f32 * hop as f32 / sr)
        .collect();

    CqtResult {
        times,
        magnitudes,
        fmin,
        fmax,
        bins_per_octave: bpo,
        n_bins,
    }
}

use crate::stft::frequency_axis;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct FrameFeatures {
    pub time: f32,
    pub centroid: f32,
    pub bandwidth: f32,
    pub rolloff_85: f32,
    pub rolloff_95: f32,
    pub flatness: f32,
    pub flux: f32,
    pub contrast: Vec<f32>,
    pub mfcc: Vec<f32>,
}

pub struct FeatureConfig {
    pub sample_rate: f32,
    pub hop: usize,
    pub n_fft: usize,
    pub n_mfcc: usize,
    pub n_mels: usize,
    pub contrast_octaves: usize,
    pub contrast_fmin: f32,
}

impl Default for FeatureConfig {
    fn default() -> Self {
        FeatureConfig {
            sample_rate: 44100.0,
            hop: 512,
            n_fft: 2048,
            n_mfcc: 13,
            n_mels: 40,
            contrast_octaves: 6,
            contrast_fmin: 200.0,
        }
    }
}

fn median(slice: &[f32]) -> f32 {
    let mut v = slice.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = v.len();
    if n == 0 {
        0.0
    } else if n % 2 == 1 {
        v[n / 2]
    } else {
        0.5 * (v[n / 2 - 1] + v[n / 2])
    }
}

fn spectral_contrast(frame: &[f32], freq: &[f32], fmin: f32, octaves: usize) -> Vec<f32> {
    let fmax = *freq.last().unwrap_or(&1.0);
    let mut out = Vec::new();
    for o in 0..octaves {
        let lo = fmin * 2f32.powf(o as f32);
        let hi = lo * 2.0;
        if lo > fmax {
            break;
        }
        let mut vals: Vec<f32> = frame
            .iter()
            .zip(freq.iter())
            .filter(|(_, f)| **f >= lo && **f < hi)
            .map(|(m, _)| *m)
            .collect();
        if vals.is_empty() {
            continue;
        }
        vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let peak = vals.last().copied().unwrap_or(0.0).max(1e-6);
        let valley = vals.first().copied().unwrap_or(0.0).max(1e-6);
        out.push((peak / valley).log10() * 10.0);
    }
    out
}

pub fn spectral_features(
    mags: &[Vec<f32>],
    n_fft: usize,
    config: &FeatureConfig,
) -> Vec<FrameFeatures> {
    if mags.is_empty() {
        return Vec::new();
    }
    let sr = config.sample_rate.max(1.0);
    let freq = frequency_axis(n_fft, sr);
    let mel = crate::mfcc::mel_filterbank(sr, n_fft, config.n_mels, 0.0, sr / 2.0);
    let dct = crate::mfcc::dct_matrix(config.n_mels, config.n_mfcc);
    let n_bins = mags[0].len();
    let eps = 1e-8f32;

    let mut out = Vec::with_capacity(mags.len());
    let mut prev: Option<&[f32]> = None;
    for (t, frame) in mags.iter().enumerate() {
        let sum: f32 = frame.iter().sum();
        let centroid = if sum > eps {
            frame
                .iter()
                .zip(freq.iter())
                .map(|(m, f)| m * f)
                .sum::<f32>()
                / sum
        } else {
            0.0
        };
        let bandwidth = if sum > eps {
            (frame
                .iter()
                .zip(freq.iter())
                .map(|(m, f)| (f - centroid) * (f - centroid) * m)
                .sum::<f32>()
                / sum)
                .sqrt()
        } else {
            0.0
        };

        let total = sum.max(eps);
        let mut rolloff_85 = 0.0f32;
        let mut rolloff_95 = 0.0f32;
        let mut acc = 0.0f32;
        for (i, m) in frame.iter().enumerate() {
            acc += m;
            if rolloff_85 == 0.0 && acc >= 0.85 * total {
                rolloff_85 = freq[i];
            }
            if rolloff_95 == 0.0 && acc >= 0.95 * total {
                rolloff_95 = freq[i];
            }
        }

        let log_sum: f32 = frame.iter().map(|m| (m + eps).ln()).sum();
        let flatness = ((log_sum / n_bins as f32).exp()) / (sum / n_bins as f32 + eps);

        let flux = if let Some(p) = prev {
            frame
                .iter()
                .zip(p.iter())
                .map(|(c, pr)| {
                    let d = (c - pr).max(0.0);
                    d * d
                })
                .sum::<f32>()
                .sqrt()
        } else {
            0.0
        };
        prev = Some(&mags[t]);

        let contrast = spectral_contrast(frame, &freq, config.contrast_fmin, config.contrast_octaves);
        let mfcc = crate::mfcc::compute_mfcc(frame, &mel, &dct);

        out.push(FrameFeatures {
            time: t as f32 * config.hop as f32 / sr,
            centroid,
            bandwidth,
            rolloff_85,
            rolloff_95,
            flatness,
            flux,
            contrast,
            mfcc,
        });
    }
    out
}

pub fn median_filter_rows(matrix: &[Vec<f32>], width: usize) -> Vec<Vec<f32>> {
    matrix
        .iter()
        .map(|row| {
            (0..row.len())
                .map(|i| {
                    let lo = i.saturating_sub(width / 2);
                    let hi = (i + width / 2 + 1).min(row.len());
                    median(&row[lo..hi])
                })
                .collect()
        })
        .collect()
}

pub fn median_filter_cols(matrix: &[Vec<f32>], height: usize) -> Vec<Vec<f32>> {
    if matrix.is_empty() || matrix[0].is_empty() {
        return matrix.to_vec();
    }
    let n_rows = matrix.len();
    let n_cols = matrix[0].len();
    let mut col: Vec<f32> = Vec::with_capacity(n_rows);
    let mut out = vec![vec![0.0f32; n_cols]; n_rows];
    for j in 0..n_cols {
        col.clear();
        col.extend((0..n_rows).map(|i| matrix[i][j]));
        for (i, o) in out.iter_mut().enumerate() {
            let lo = i.saturating_sub(height / 2);
            let hi = (i + height / 2 + 1).min(n_rows);
            o[j] = median(&col[lo..hi]);
        }
    }
    out
}

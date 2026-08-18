const EPS: f32 = 1e-8;

pub fn hz_to_mel(f: f32) -> f32 {
    2595.0 * (1.0 + f / 700.0).log10()
}

pub fn mel_to_hz(m: f32) -> f32 {
    700.0 * (10f32.powf(m / 2595.0) - 1.0)
}

pub fn mel_filterbank(
    sample_rate: f32,
    n_fft: usize,
    n_mels: usize,
    fmin: f32,
    fmax: f32,
) -> Vec<Vec<f32>> {
    if n_mels == 0 {
        return Vec::new();
    }
    let fmax = if fmax <= fmin { sample_rate / 2.0 } else { fmax };
    let mel_min = hz_to_mel(fmin.max(1.0));
    let mel_max = hz_to_mel(fmax);
    let n_bins = n_fft / 2 + 1;
    let mut centers = Vec::with_capacity(n_mels + 2);
    for i in 0..n_mels + 2 {
        let mel = mel_min + (mel_max - mel_min) * i as f32 / (n_mels + 1) as f32;
        centers.push(mel_to_hz(mel) * n_fft as f32 / sample_rate);
    }

    let mut filters = vec![vec![0.0f32; n_bins]; n_mels];
    for (m, f) in filters.iter_mut().enumerate() {
        let left = centers[m];
        let mid = centers[m + 1];
        let right = centers[m + 2];
        for (i, v) in f.iter_mut().enumerate() {
            let x = i as f32;
            *v = if x >= left && x < mid {
                (x - left) / (mid - left + EPS)
            } else if x >= mid && x < right {
                (right - x) / (right - mid + EPS)
            } else {
                0.0
            };
        }
    }
    filters
}

pub fn dct_matrix(input_size: usize, output_size: usize) -> Vec<Vec<f32>> {
    if input_size == 0 {
        return Vec::new();
    }
    (0..output_size)
        .map(|k| {
            let f = if k == 0 {
                (1.0 / input_size as f32).sqrt()
            } else {
                (2.0 / input_size as f32).sqrt()
            };
            (0..input_size)
                .map(|n| {
                    f * (std::f32::consts::PI * k as f32 * (2.0 * n as f32 + 1.0) / (2.0 * input_size as f32)).cos()
                })
                .collect()
        })
        .collect()
}

pub fn compute_mfcc(frame: &[f32], mel: &[Vec<f32>], dct: &[Vec<f32>]) -> Vec<f32> {
    let n_mels = mel.len();
    if n_mels == 0 {
        return Vec::new();
    }
    let mut energies = vec![0.0f32; n_mels];
    for (m, filt) in mel.iter().enumerate() {
        let mut e = 0.0f32;
        for (i, w) in filt.iter().enumerate() {
            if i < frame.len() {
                let v = frame[i];
                e += w * v * v;
            }
        }
        energies[m] = (e.max(EPS)).log10();
    }
    dct.iter()
        .map(|row| {
            row.iter()
                .zip(energies.iter())
                .map(|(c, e)| c * e)
                .sum()
        })
        .collect()
}

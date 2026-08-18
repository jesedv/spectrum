use rustfft::{FftPlanner, Fft};

use crate::window::{self, Window};

pub use rustfft::num_complex::Complex32;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct StftConfig {
    pub window: Window,
    pub win_size: usize,
    pub hop: usize,
    pub fft_size: usize,
    pub sample_rate: f32,
}

impl Default for StftConfig {
    fn default() -> Self {
        StftConfig {
            window: Window::Hann,
            win_size: 2048,
            hop: 512,
            fft_size: 2048,
            sample_rate: 44100.0,
        }
    }
}

pub struct Stft {
    pub config: StftConfig,
    fft: std::sync::Arc<dyn Fft<f32>>,
    win: Vec<f32>,
}

impl Stft {
    pub fn new(config: StftConfig) -> Self {
        assert!(config.win_size >= 1 && config.hop >= 1 && config.fft_size >= config.win_size);
        let win = window::make(&config.window, config.win_size);
        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(config.fft_size);
        Stft { config, fft, win }
    }

    pub fn n_frames(&self, n_samples: usize) -> usize {
        if n_samples < self.config.win_size {
            return 0;
        }
        1 + (n_samples - self.config.win_size) / self.config.hop
    }

    pub fn frame_times(&self, n_samples: usize, sample_rate: f32) -> Vec<f32> {
        (0..self.n_frames(n_samples))
            .map(|i| i as f32 * self.config.hop as f32 / sample_rate)
            .collect()
    }

    pub fn frames(&mut self, signal: &[f32]) -> Vec<Vec<Complex32>> {
        let n_frames = self.n_frames(signal.len());
        let mut out = Vec::with_capacity(n_frames);
        let fft_size = self.config.fft_size;
        let mut buffer: Vec<Complex32> = vec![Complex32::new(0.0, 0.0); fft_size];
        for f in 0..n_frames {
            let start = f * self.config.hop;
            buffer.fill(Complex32::new(0.0, 0.0));
            for (i, b) in buffer.iter_mut().enumerate().take(self.config.win_size) {
                let idx = start + i;
                let v = if idx < signal.len() { signal[idx] } else { 0.0 };
                *b = Complex32::new(v * self.win[i], 0.0);
            }
            self.fft.process(&mut buffer);
            out.push(buffer.clone());
        }
        out
    }

    pub fn magnitudes(&mut self, signal: &[f32]) -> Vec<Vec<f32>> {
        let frames = self.frames(signal);
        let n_bins = self.config.fft_size / 2 + 1;
        frames
            .into_iter()
            .map(|f| f[..n_bins].iter().map(|c| c.norm()).collect())
            .collect()
    }

    pub fn n_bins(&self) -> usize {
        self.config.fft_size / 2 + 1
    }

    pub fn bin_frequencies(&self, sample_rate: f32) -> Vec<f32> {
        (0..self.n_bins())
            .map(|i| i as f32 * sample_rate / self.config.fft_size as f32)
            .collect()
    }
}

pub fn istft(frames: &[Vec<Complex32>], window: &Window, fft_size: usize, hop: usize) -> Vec<f32> {
    if frames.is_empty() {
        return Vec::new();
    }
    let mut planner = FftPlanner::<f32>::new();
    let ifft = planner.plan_fft_inverse(fft_size);
    let win = window::make(window, fft_size);
    let total = (frames.len() - 1) * hop + fft_size;
    let mut accum: Vec<f32> = vec![0.0; total];
    let mut wsum: Vec<f32> = vec![0.0; total];
    let mut buffer: Vec<Complex32> = vec![Complex32::new(0.0, 0.0); fft_size];
    let scale = 1.0 / fft_size as f32;
    for (i, frame) in frames.iter().enumerate() {
        buffer.copy_from_slice(frame);
        ifft.process(&mut buffer);
        let start = i * hop;
        for j in 0..fft_size {
            let v = buffer[j].re * scale * win[j];
            accum[start + j] += v;
            wsum[start + j] += win[j] * win[j];
        }
    }
    accum
        .into_iter()
        .zip(wsum)
        .map(|(a, w)| if w > 1e-8 { a / w } else { 0.0 })
        .collect()
}

pub fn frequency_axis(fft_size: usize, sample_rate: f32) -> Vec<f32> {
    (0..fft_size / 2 + 1)
        .map(|i| i as f32 * sample_rate / fft_size as f32)
        .collect()
}

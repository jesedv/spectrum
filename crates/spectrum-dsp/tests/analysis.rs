use spectrum_dsp::cqt::{self, CqtParams};
use spectrum_dsp::features::{self, FeatureConfig};
use spectrum_dsp::hpss::{self, HpssParams};
use spectrum_dsp::mfcc;
use spectrum_dsp::pitch::{self, YinParams};
use spectrum_dsp::stft::{frequency_axis, istft, Stft, StftConfig};
use spectrum_dsp::wavelet::{self, Wavelet};
use spectrum_dsp::Window;

const SR: f32 = 44100.0;

fn sine(freq: f32, seconds: f32, amp: f32) -> Vec<f32> {
    let n = (SR * seconds) as usize;
    (0..n)
        .map(|i| amp * (2.0 * std::f32::consts::PI * freq * i as f32 / SR).sin())
        .collect()
}

#[test]
fn stft_magnitude_peak_at_tone_frequency() {
    let signal = sine(1000.0, 0.5, 0.9);
    let mut stft = Stft::new(StftConfig {
        sample_rate: SR,
        ..Default::default()
    });
    let mags = stft.magnitudes(&signal);
    let freq = frequency_axis(stft.config.fft_size, SR);
    let frame = &mags[mags.len() / 2];
    let peak_bin = frame
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
        .unwrap()
        .0;
    let peak_freq = freq[peak_bin];
    assert!(
        (peak_freq - 1000.0).abs() < SR / stft.config.fft_size as f32 + 1.0,
        "peak {} expected ~1000",
        peak_freq
    );
    let peak = frame[peak_bin];
    assert!(peak > 0.5 * 0.9 * 0.5, "peak magnitude too small: {peak}");
}

#[test]
fn stft_istft_roundtrip_hann_50pct() {
    let signal = sine(440.0, 0.4, 0.8);
    let cfg = StftConfig {
        window: Window::Hann,
        win_size: 2048,
        hop: 1024,
        fft_size: 2048,
        sample_rate: SR,
    };
    let mut stft = Stft::new(cfg.clone());
    let frames = stft.frames(&signal);
    let rebuilt = istft(&frames, &Window::Hann, 2048, 1024);
    let n = signal.len().min(rebuilt.len());
    let mut err = 0.0f64;
    for i in 1024..n - 1024 {
        let d = (signal[i] - rebuilt[i]) as f64;
        err += d * d;
    }
    let mse = err / (n - 2048) as f64;
    assert!(mse < 1e-6, "roundtrip MSE too high: {mse}");
}

#[test]
fn cqt_peaks_at_center_frequencies() {
    let sr = 44100.0;
    let fmin = 65.41;
    let bpo = 24;
    let target = 523.25f32;
    let signal = sine(target, 1.0, 0.8);
    let res = cqt::cqt(
        &signal,
        &CqtParams {
            sample_rate: sr,
            fmin,
            fmax: 8000.0,
            bins_per_octave: bpo,
            hop: 1024,
            fft_size: None,
        },
    );
    let frame = &res.magnitudes[res.magnitudes.len() / 2];
    let peak = frame
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
        .unwrap();
    let peak_freq = fmin * 2f32.powf(peak.0 as f32 / bpo as f32);
    let target_bin = (bpo as f32 * (target / fmin).log2()).round() as i32;
    let nearest = res
        .magnitudes
        .first()
        .map(|_| frame[(target_bin.max(0) as usize).min(frame.len() - 1)])
        .unwrap();
    assert!(*peak.1 > 0.3, "CQT peak too small: {}", peak.1);
    assert!(
        (peak_freq - target).abs() / target < 0.06,
        "peak bin freq {peak_freq} vs target {target}"
    );
    assert!(nearest >= 0.4 * peak.1, "target-bin magnitude too low");
}

#[test]
fn yin_detects_440hz() {
    let signal = sine(440.0, 1.0, 0.7);
    let frames = pitch::pitch_track(
        &signal,
        &YinParams {
            sample_rate: SR,
            fmin: 65.0,
            fmax: 2000.0,
            threshold: 0.1,
            win_length: 2048,
            hop: 512,
        },
    );
    let voiced: Vec<f32> = frames.iter().filter(|f| f.voiced).map(|f| f.f0).collect();
    assert!(voiced.len() > frames.len() / 2, "too few voiced frames");
    let mean_f0 = voiced.iter().sum::<f32>() / voiced.len() as f32;
    assert!(
        (mean_f0 - 440.0).abs() < 2.0,
        "detected f0 {mean_f0} expected ~440"
    );
}

#[test]
fn yin_rejects_silence() {
    let signal = vec![0.0f32; 44100];
    let frames = pitch::pitch_track(
        &signal,
        &YinParams {
            sample_rate: SR,
            ..Default::default()
        },
    );
    assert!(frames.iter().all(|f| !f.voiced));
}

#[test]
fn spectral_centroid_tracks_tone() {
    let signal = sine(2000.0, 0.3, 0.6);
    let mut stft = Stft::new(StftConfig {
        window: Window::Hann,
        win_size: 2048,
        hop: 512,
        fft_size: 2048,
        sample_rate: SR,
    });
    let mags = stft.magnitudes(&signal);
    let cfg = FeatureConfig {
        sample_rate: SR,
        hop: 512,
        n_fft: 2048,
        ..Default::default()
    };
    let feats = features::spectral_features(&mags, 2048, &cfg);
    let mid = feats[feats.len() / 2].centroid;
    assert!(
        (mid - 2000.0).abs() < 120.0,
        "centroid {mid} expected ~2000"
    );
}

#[test]
fn hpss_separates_tone_and_click() {
    let mut signal = sine(1000.0, 0.5, 0.8);
    signal[10000] += 1.0;
    let mut stft = Stft::new(StftConfig::default());
    let mags = stft.magnitudes(&signal);
    let (h, p) = hpss::hpss_masks(&mags, &HpssParams::default());
    let mid = mags.len() / 2;
    let tone_bin = 1000.0 / (SR / 2048.0);
    let tone_bin = tone_bin.round() as usize;
    let h_energy: f32 = h[mid..mid + 5].iter().map(|r| r[tone_bin]).sum();
    let p_energy: f32 = p[mid..mid + 5].iter().map(|r| r[tone_bin]).sum();
    assert!(
        h_energy > 2.0 * p_energy,
        "tone should be harmonic: h={h_energy} p={p_energy}"
    );
    let click_frame = 10000 / 512;
    let p_at_click: f32 = p[click_frame].iter().sum();
    let h_at_click: f32 = h[click_frame].iter().sum();
    assert!(
        p_at_click > h_at_click,
        "click should be percussive: p={p_at_click} h={h_at_click}"
    );
}

#[test]
fn dwt_preserves_energy() {
    let signal = sine(440.0, 0.2, 0.5);
    let result = wavelet::dwt(&signal, Wavelet::Db4, 4);
    let ratios = wavelet::energy_ratio(&result);
    let sum: f32 = ratios.iter().sum();
    assert!((sum - 1.0).abs() < 1e-3, "energy ratios sum {sum}");
}

#[test]
fn mfcc_returns_expected_shape() {
    let mel = mfcc::mel_filterbank(SR, 2048, 40, 0.0, SR / 2.0);
    assert_eq!(mel.len(), 40);
    assert_eq!(mel[0].len(), 2048 / 2 + 1);
    let signal = sine(440.0, 0.2, 0.8);
    let mut stft = Stft::new(StftConfig::default());
    let mags = stft.magnitudes(&signal);
    let dct = mfcc::dct_matrix(40, 13);
    let c = mfcc::compute_mfcc(&mags[mags.len() / 2], &mel, &dct);
    assert_eq!(c.len(), 13);
    assert!(c[0].is_finite());
}

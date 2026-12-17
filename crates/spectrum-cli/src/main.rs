use clap::{Parser, Subcommand};
use hound::{WavReader, WavWriter};
use spectrum_dsp::cqt::{self, CqtParams};
use spectrum_dsp::features::{self, FeatureConfig};
use spectrum_dsp::hpss::{self, HpssParams};
use spectrum_dsp::mfcc;
use spectrum_dsp::pitch::{self, YinParams};
use spectrum_dsp::stft::{frequency_axis, istft, Stft, StftConfig};
use spectrum_dsp::Window;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "spectrum-cli", version, about = "Spectral audio analysis")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    Stft {
        #[arg(short, long)]
        input: PathBuf,
        #[arg(long, default_value_t = 2048)]
        win_size: usize,
        #[arg(long, default_value_t = 512)]
        hop: usize,
        #[arg(long)]
        json: Option<PathBuf>,
    },
    Cqt {
        #[arg(short, long)]
        input: PathBuf,
        #[arg(long, default_value_t = 65.41)]
        fmin: f32,
        #[arg(long, default_value_t = 8000.0)]
        fmax: f32,
        #[arg(long, default_value_t = 24)]
        bpo: usize,
        #[arg(long, default_value_t = 1024)]
        hop: usize,
        #[arg(long)]
        json: Option<PathBuf>,
    },
    Features {
        #[arg(short, long)]
        input: PathBuf,
        #[arg(long, default_value_t = 2048)]
        win_size: usize,
        #[arg(long, default_value_t = 512)]
        hop: usize,
        #[arg(long)]
        json: Option<PathBuf>,
    },
    Mfcc {
        #[arg(short, long)]
        input: PathBuf,
        #[arg(long, default_value_t = 2048)]
        win_size: usize,
        #[arg(long, default_value_t = 512)]
        hop: usize,
        #[arg(long)]
        json: Option<PathBuf>,
    },
    Pitch {
        #[arg(short, long)]
        input: PathBuf,
        #[arg(long)]
        json: Option<PathBuf>,
    },
    Hpss {
        #[arg(short, long)]
        input: PathBuf,
        #[arg(short, long)]
        out_dir: PathBuf,
        #[arg(long, default_value_t = 2048)]
        win_size: usize,
        #[arg(long, default_value_t = 512)]
        hop: usize,
    },
}

fn read_wav(path: &PathBuf) -> hound::Result<(Vec<f32>, f32)> {
    let mut reader = WavReader::open(path)?;
    let spec = reader.spec();
    let channels = spec.channels as usize;
    let samples: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Int => {
            let scale = 2.0_f32.powi(i32::from(spec.bits_per_sample) - 1);
            reader
                .samples::<i32>()
                .map(|sample| sample.map(|value| value as f32 / scale))
                .collect::<hound::Result<_>>()?
        }
        hound::SampleFormat::Float => reader.samples::<f32>().collect::<hound::Result<_>>()?,
    };
    let mono: Vec<f32> = samples
        .chunks(channels)
        .map(|c| c.iter().sum::<f32>() / channels as f32)
        .collect();
    Ok((mono, spec.sample_rate as f32))
}

fn write_json<T: serde::Serialize>(data: &T, json: &Option<PathBuf>) {
    let s = serde_json::to_string_pretty(data).unwrap();
    match json {
        Some(p) => std::fs::write(p, s).expect("failed to write json"),
        None => println!("{s}"),
    }
}

fn write_wav(path: &PathBuf, signal: &[f32], sr: u32) {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: sr,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut w = WavWriter::create(path, spec).expect("failed to create wav");
    for &s in signal {
        w.write_sample((s.clamp(-1.0, 1.0) * 32767.0) as i16).unwrap();
    }
    w.finalize().unwrap();
}

fn main() -> hound::Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Stft { input, win_size, hop, json } => {
            let (signal, sr) = read_wav(&input)?;
            let mut stft = Stft::new(StftConfig {
                window: Window::Hann,
                win_size,
                hop,
                fft_size: win_size,
                sample_rate: sr,
            });
            let magnitudes = stft.magnitudes(&signal);
            let times = stft.frame_times(signal.len(), sr);
            let freq = frequency_axis(win_size, sr);
            write_json(&serde_json::json!({ "times": times, "freq": freq, "magnitudes": magnitudes }), &json);
        }
        Cmd::Cqt { input, fmin, fmax, bpo, hop, json } => {
            let (signal, sr) = read_wav(&input)?;
            let res = cqt::cqt(
                &signal,
                &CqtParams {
                    sample_rate: sr,
                    fmin,
                    fmax,
                    bins_per_octave: bpo,
                    hop,
                    fft_size: None,
                },
            );
            write_json(&res, &json);
        }
        Cmd::Features { input, win_size, hop, json } => {
            let (signal, sr) = read_wav(&input)?;
            let mut stft = Stft::new(StftConfig {
                window: Window::Hann,
                win_size,
                hop,
                fft_size: win_size,
                sample_rate: sr,
            });
            let mags = stft.magnitudes(&signal);
            let cfg = FeatureConfig {
                sample_rate: sr,
                hop,
                n_fft: win_size,
                ..Default::default()
            };
            let feats = features::spectral_features(&mags, win_size, &cfg);
            write_json(&feats, &json);
        }
        Cmd::Mfcc { input, win_size, hop, json } => {
            let (signal, sr) = read_wav(&input)?;
            let mut stft = Stft::new(StftConfig {
                window: Window::Hann,
                win_size,
                hop,
                fft_size: win_size,
                sample_rate: sr,
            });
            let mags = stft.magnitudes(&signal);
            let mel = mfcc::mel_filterbank(sr, win_size, 40, 0.0, sr / 2.0);
            let dct = mfcc::dct_matrix(40, 13);
            let coeffs: Vec<Vec<f32>> = mags
                .iter()
                .map(|f| mfcc::compute_mfcc(f, &mel, &dct))
                .collect();
            write_json(&coeffs, &json);
        }
        Cmd::Pitch { input, json } => {
            let (signal, sr) = read_wav(&input)?;
            let frames = pitch::pitch_track(
                &signal,
                &YinParams {
                    sample_rate: sr,
                    ..Default::default()
                },
            );
            write_json(&frames, &json);
        }
        Cmd::Hpss { input, out_dir, win_size, hop } => {
            let (signal, sr) = read_wav(&input)?;
            let mut stft = Stft::new(StftConfig {
                window: Window::Hann,
                win_size,
                hop,
                fft_size: win_size,
                sample_rate: sr,
            });
            let frames = stft.frames(&signal);
            let mags: Vec<Vec<f32>> = frames
                .iter()
                .map(|f| f.iter().map(|c| c.norm()).collect())
                .collect();
            let (h_mask, p_mask) = hpss::hpss_masks(&mags, &HpssParams::default());
            let apply = |mask: &[Vec<f32>]| {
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
                    .collect::<Vec<_>>()
            };
            std::fs::create_dir_all(&out_dir).expect("mkdir");
            let h = istft(&apply(&h_mask), &Window::Hann, win_size, hop);
            let p = istft(&apply(&p_mask), &Window::Hann, win_size, hop);
            write_wav(&out_dir.join("harmonic.wav"), &h, sr as u32);
            write_wav(&out_dir.join("percussive.wav"), &p, sr as u32);
            println!("wrote {:?}/harmonic.wav and percussive.wav", out_dir);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_pcm_and_float_wav_at_the_same_level() -> hound::Result<()> {
        let path = std::env::temp_dir().join(format!("spectrum-pcm-{}.wav", std::process::id()));
        for bits in [8_u16, 16, 24, 32] {
            let spec = hound::WavSpec {
                channels: 2,
                sample_rate: 48_000,
                bits_per_sample: bits,
                sample_format: hound::SampleFormat::Int,
            };
            let mut writer = WavWriter::create(&path, spec)?;
            writer.write_sample(1_i32 << (bits - 2))?;
            writer.write_sample(0_i32)?;
            writer.finalize()?;
            assert_eq!(read_wav(&path)?, (vec![0.25], 48_000.0));
        }

        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: 48_000,
            bits_per_sample: 32,
            sample_format: hound::SampleFormat::Float,
        };
        let mut writer = WavWriter::create(&path, spec)?;
        writer.write_sample(0.5_f32)?;
        writer.write_sample(0.0_f32)?;
        writer.finalize()?;
        assert_eq!(read_wav(&path)?, (vec![0.25], 48_000.0));
        std::fs::remove_file(path)?;
        Ok(())
    }
}

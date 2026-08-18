#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct YinParams {
    pub sample_rate: f32,
    pub fmin: f32,
    pub fmax: f32,
    pub threshold: f32,
    pub win_length: usize,
    pub hop: usize,
}

impl Default for YinParams {
    fn default() -> Self {
        YinParams {
            sample_rate: 44100.0,
            fmin: 65.0,
            fmax: 2000.0,
            threshold: 0.1,
            win_length: 2048,
            hop: 512,
        }
    }
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct PitchFrame {
    pub time: f32,
    pub f0: f32,
    pub voiced: bool,
    pub confidence: f32,
}

pub struct Yin<'a> {
    pub params: YinParams,
    signal: &'a [f32],
    tau_min: usize,
    tau_max: usize,
    buffer: Vec<f32>,
    dprime: Vec<f32>,
}

impl<'a> Yin<'a> {
    pub fn new(params: YinParams, signal: &'a [f32]) -> Self {
        let sr = params.sample_rate.max(1.0);
        let tau_min = (sr / params.fmax).max(2.0) as usize;
        let tau_max = ((sr / params.fmin).max(tau_min as f32)) as usize;
        let win_length = params.win_length;
        Yin {
            params,
            signal,
            tau_min,
            tau_max,
            buffer: vec![0.0f32; win_length + tau_max],
            dprime: vec![0.0f32; tau_max + 1],
        }
    }

    pub fn n_frames(&self) -> usize {
        if self.signal.len() < self.params.win_length + 1 {
            return 0;
        }
        1 + (self.signal.len() - self.params.win_length - 1) / self.params.hop
    }

    pub fn analyze(&mut self) -> Vec<PitchFrame> {
        let n = self.n_frames();
        let mut out = Vec::with_capacity(n);
        for f in 0..n {
            out.push(self.compute_frame(f * self.params.hop));
        }
        out
    }

    pub fn debug_dprime(&mut self, start: usize, lo: usize, hi: usize) -> Vec<f32> {
        let win = self.params.win_length;
        for i in 0..win + self.tau_max {
            let idx = start + i;
            self.buffer[i] = if idx < self.signal.len() {
                self.signal[idx]
            } else {
                0.0
            };
        }
        for tau in 0..=self.tau_max {
            let mut acc = 0.0f32;
            for j in 0..win {
                let diff = self.buffer[j] - self.buffer[j + tau];
                acc += diff * diff;
            }
            self.dprime[tau] = acc;
        }
        self.dprime[0] = 1.0;
        let mut running = 0.0f32;
        for tau in 1..=self.tau_max {
            running += self.dprime[tau];
            self.dprime[tau] = if running > 0.0 {
                self.dprime[tau] * tau as f32 / running
            } else {
                1.0
            };
        }
        self.dprime[lo..hi.min(self.tau_max + 1)].to_vec()
    }

    fn compute_frame(&mut self, start: usize) -> PitchFrame {
        let win = self.params.win_length;
        let tau_max = self.tau_max;
        for i in 0..win + tau_max {
            let idx = start + i;
            self.buffer[i] = if idx < self.signal.len() {
                self.signal[idx]
            } else {
                0.0
            };
        }

        for tau in 0..=tau_max {
            let mut acc = 0.0f32;
            for j in 0..win {
                let diff = self.buffer[j] - self.buffer[j + tau];
                acc += diff * diff;
            }
            self.dprime[tau] = acc;
        }
        self.dprime[0] = 1.0;
        let mut running = 0.0f32;
        for tau in 1..=tau_max {
            running += self.dprime[tau];
            self.dprime[tau] = if running > 0.0 {
                self.dprime[tau] * tau as f32 / running
            } else {
                1.0
            };
        }

        let threshold = self.params.threshold;
        let mut crossed = false;
        let mut tau_best = self.tau_max;
        let mut min_val = f32::MAX;
        for tau in self.tau_min..=self.tau_max {
            let v = self.dprime[tau];
            if v < min_val {
                min_val = v;
                tau_best = tau;
            }
            if !crossed && v < threshold {
                tau_best = tau;
                crossed = true;
                break;
            }
        }

        if crossed {
            let mut local = tau_best;
            while local < self.tau_max && self.dprime[local + 1] < self.dprime[local] {
                local += 1;
            }
            tau_best = local;
        }

        let (tau_refined, confidence) = self.parabolic_interpolation(tau_best);
        let sr = self.params.sample_rate;
        let f0 = sr / tau_refined;
        let voiced = crossed && f0 >= self.params.fmin && f0 <= self.params.fmax;
        PitchFrame {
            time: start as f32 / sr,
            f0,
            voiced,
            confidence,
        }
    }

    fn parabolic_interpolation(&self, tau: usize) -> (f32, f32) {
        let n = self.dprime.len();
        if tau == 0 || tau > n - 2 {
            return (tau as f32, self.dprime[tau]);
        }
        let x0 = self.dprime[tau - 1];
        let x1 = self.dprime[tau];
        let x2 = self.dprime[tau + 1];
        let denom = 2.0 * (x0 - 2.0 * x1 + x2);
        let shift = if denom.abs() > 1e-12 {
            (x0 - x2) / denom
        } else {
            0.0
        };
        let refined = tau as f32 + shift;
        let confidence = x1 - 0.25 * (x0 - x2) * shift;
        (refined, confidence)
    }
}

pub fn pitch_track(signal: &[f32], params: &YinParams) -> Vec<PitchFrame> {
    Yin::new(params.clone(), signal).analyze()
}

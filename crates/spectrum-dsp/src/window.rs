use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Window {
    #[default]
    Hann,
    Hamming,
    BlackmanHarris,
    Gaussian { sigma: f32 },
    Rectangular,
}

pub fn make(window: &Window, n: usize) -> Vec<f32> {
    if n == 0 {
        return Vec::new();
    }
    if n == 1 {
        return vec![1.0];
    }
    match *window {
        Window::Hann => hann(n),
        Window::Hamming => (0..n)
            .map(|i| 0.54 - 0.46 * (2.0 * PI * i as f32 / (n - 1) as f32).cos())
            .collect(),
        Window::BlackmanHarris => (0..n)
            .map(|i| {
                let a = 2.0 * PI * i as f32 / (n - 1) as f32;
                0.35875 - 0.48829 * a.cos() + 0.14128 * (2.0 * a).cos() - 0.01168 * (3.0 * a).cos()
            })
            .collect(),
        Window::Gaussian { sigma } => {
            let c = (n - 1) as f32 / 2.0;
            let s = sigma * c;
            (0..n)
                .map(|i| {
                    let x = (i as f32 - c) / s;
                    (-0.5 * x * x).exp()
                })
                .collect()
        }
        Window::Rectangular => vec![1.0; n],
    }
}

pub fn hann(n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| 0.5 - 0.5 * (2.0 * PI * i as f32 / (n - 1) as f32).cos())
        .collect()
}

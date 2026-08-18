#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Wavelet {
    Db2,
    #[default]
    Db4,
}

#[allow(clippy::excessive_precision)]
fn coeffs(w: Wavelet) -> Vec<f32> {
    match w {
        Wavelet::Db2 => vec![
            0.4829629131445341,
            0.8365163037378079,
            0.2241438680420134,
            -0.1294095225512604,
        ],
        Wavelet::Db4 => vec![
            0.2303778133088964,
            0.7148465705529154,
            0.6308807679298587,
            -0.0279837694168599,
            -0.1870348117190931,
            0.0308413818355607,
            0.0328830116668852,
            -0.0105974017850690,
        ],
    }
}

fn high_pass(low: &[f32]) -> Vec<f32> {
    let n = low.len();
    (0..n)
        .map(|i| {
            let j = n - 1 - i;
            if i % 2 == 0 {
                low[j]
            } else {
                -low[j]
            }
        })
        .collect()
}

fn next_pow2(x: usize) -> usize {
    let mut n = 1usize;
    while n < x {
        n <<= 1;
    }
    n
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct DwtResult {
    pub approx: Vec<f32>,
    pub details: Vec<Vec<f32>>,
    pub level: usize,
    pub wavelet: Wavelet,
}

pub fn dwt(x: &[f32], wavelet: Wavelet, max_level: usize) -> DwtResult {
    if x.is_empty() {
        return DwtResult {
            approx: Vec::new(),
            details: Vec::new(),
            level: 0,
            wavelet,
        };
    }
    let lo = coeffs(wavelet);
    let hi = high_pass(&lo);
    let n = lo.len();
    let levels = max_level.min((x.len() as f32).log2().floor() as usize).max(1);

    let mut current: Vec<f32> = x.to_vec();
    let mut details = Vec::with_capacity(levels);
    for _ in 0..levels {
        let len = next_pow2(current.len());
        let mut a = vec![0.0f32; len];
        a[..current.len()].copy_from_slice(&current);
        let mut c_low = Vec::with_capacity(len / 2);
        let mut c_high = Vec::with_capacity(len / 2);
        for i in 0..len / 2 {
            let mut lo_acc = 0.0f32;
            let mut hi_acc = 0.0f32;
            for k in 0..n {
                let idx = (2 * i + k) % len;
                lo_acc += lo[k] * a[idx];
                hi_acc += hi[k] * a[idx];
            }
            c_low.push(lo_acc);
            c_high.push(hi_acc);
        }
        current = c_low;
        details.push(c_high);
    }

    DwtResult {
        approx: current,
        details,
        level: levels,
        wavelet,
    }
}

pub fn energy_ratio(result: &DwtResult) -> Vec<f32> {
    let total: f32 = result
        .approx
        .iter()
        .chain(result.details.iter().flatten())
        .map(|v| v * v)
        .sum();
    if total <= 0.0 {
        return vec![0.0; result.details.len() + 1];
    }
    let mut ratios = vec![result.approx.iter().map(|v| v * v).sum::<f32>() / total];
    for d in &result.details {
        ratios.push(d.iter().map(|v| v * v).sum::<f32>() / total);
    }
    ratios
}

use crate::features::{median_filter_cols, median_filter_rows};

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct HpssParams {
    pub win_time: usize,
    pub win_freq: usize,
    pub mask_floor: f32,
}

impl Default for HpssParams {
    fn default() -> Self {
        HpssParams {
            win_time: 31,
            win_freq: 31,
            mask_floor: 0.2,
        }
    }
}

pub fn hpss_masks(
    mags: &[Vec<f32>],
    params: &HpssParams,
) -> (Vec<Vec<f32>>, Vec<Vec<f32>>) {
    if mags.is_empty() || mags[0].is_empty() {
        return (Vec::new(), Vec::new());
    }
    let h_filtered = median_filter_cols(mags, params.win_time);
    let p_filtered = median_filter_rows(mags, params.win_freq);
    let floor = params.mask_floor;

    let mut h_mask = Vec::with_capacity(mags.len());
    let mut p_mask = Vec::with_capacity(mags.len());
    for i in 0..mags.len() {
        let mut hm = vec![0.0f32; mags[i].len()];
        let mut pm = vec![0.0f32; mags[i].len()];
        for j in 0..mags[i].len() {
            let h = h_filtered[i][j];
            let p = p_filtered[i][j];
            let h2 = h * h;
            let p2 = p * p;
            let denom = h2 + p2;
            if denom <= 1e-12 {
                hm[j] = 0.0;
                pm[j] = 0.0;
            } else {
                let mut hmv = h2 / denom;
                let mut pmv = p2 / denom;
                let maxv = hmv.max(pmv);
                if hmv < floor && maxv > floor {
                    hmv = 0.0;
                    pmv = 1.0;
                }
                if pmv < floor && maxv > floor {
                    pmv = 0.0;
                    hmv = 1.0;
                }
                hm[j] = hmv;
                pm[j] = pmv;
            }
        }
        h_mask.push(hm);
        p_mask.push(pm);
    }
    (h_mask, p_mask)
}

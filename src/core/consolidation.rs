//! One-dimensional consolidation: Terzaghi's theory and clay compression strains.

use std::f64::consts::PI;

use super::config::Drainage;

/// Terms of the Fourier series (accurate for Tv >= 1e-3).
pub const TERMS: usize = 200;

/// Below this Tv the series is replaced by √(4Tv/π).
pub const TV_SMALL: f64 = 1e-3;

/// Degree of consolidation taken as the end of primary consolidation.
pub const U_END_OF_PRIMARY: f64 = 0.95;

/// Average degree of consolidation U for time factor Tv.
pub fn degree(tv: f64) -> f64 {
    let tv = tv.max(0.0);
    if tv == 0.0 {
        return 0.0;
    }
    if tv < TV_SMALL {
        return (4.0 * tv / PI).sqrt().clamp(0.0, 1.0);
    }
    let mut sum = 0.0;
    for m in 0..TERMS {
        let big_m = PI * ((2 * m + 1) as f64) / 2.0;
        let m2 = big_m * big_m;
        sum += (2.0 / m2) * (-tv * m2).exp();
    }
    (1.0 - sum).clamp(0.0, 1.0)
}

/// Time factor Tv at which the average degree of consolidation is U.
pub fn time_factor(u: f64) -> Result<f64, String> {
    if !(0.0 < u && u < 1.0) {
        return Err("the degree of consolidation must be between 0 and 1".to_string());
    }
    let mut lo = 0.0_f64;
    let mut hi = 10.0_f64;
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if degree(mid) < u {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok(0.5 * (lo + hi))
}

/// Longest drainage path: half the layer when both faces drain.
pub fn drainage_path(thickness: f64, drainage: Drainage) -> f64 {
    match drainage {
        Drainage::Double => thickness / 2.0,
        Drainage::Single => thickness,
    }
}

/// Time (in the units of cv) to reach degree of consolidation U.
pub fn time_for(u: f64, cv: f64, h_dr: f64) -> f64 {
    if cv <= 0.0 {
        return f64::NAN;
    }
    match time_factor(u) {
        Ok(tv) => tv * h_dr * h_dr / cv,
        Err(_) => f64::NAN,
    }
}

/// U at time `t` for a layer with coefficient `cv` and drainage path `h_dr`.
pub fn degree_at(t: f64, cv: f64, h_dr: f64) -> f64 {
    if cv <= 0.0 || h_dr <= 0.0 {
        return 1.0;
    }
    degree(cv * t / (h_dr * h_dr))
}

/// Vertical strain Δe / (1 + e0) of clay loaded from σ'0 by Δσ.
pub fn primary_strain(sigma0: f64, dsigma: f64, sigma_p: f64, cc: f64, cr: f64, e0: f64) -> f64 {
    let s0 = sigma0.max(1e-6);
    let sf = (s0 + dsigma.max(0.0)).max(s0);
    let sp = sigma_p.max(s0);
    let recompression = cr * (sf.min(sp) / s0).log10();
    let virgin = cc * (sf.max(sp) / sp).log10();
    (recompression + virgin) / (1.0 + e0)
}

/// Secondary compression strain Cα/(1 + e0)·log10(t / t_p), zero before t_p.
pub fn secondary_strain(t: f64, t_p: f64, calpha: f64, e0: f64) -> f64 {
    if calpha <= 0.0 || !t_p.is_finite() || t_p <= 0.0 {
        return 0.0;
    }
    calpha / (1.0 + e0) * (t / t_p).max(1.0).log10()
}

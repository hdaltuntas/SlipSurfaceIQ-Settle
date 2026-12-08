//! Parametric and probabilistic (reliability) studies for SlipSurfaceIQ Settle.

use std::collections::{BTreeMap, HashSet};
use std::f64::consts::PI;
use std::path::Path;

use crate::i18n::{tr, Lang};

use super::config::{
    Behaviour, Distribution, ProjectConfig, SamplingMethod, Shape, StudySpec, StudyVariableSpec,
    VarMode,
};
use super::engine::SettlementAnalysis;
use super::summary::longest_t90;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StudyOutput {
    STotal,
    SImm,
    SCons,
    SSec,
    Beta,
    T90,
}

impl StudyOutput {
    pub const ALL: [Self; 6] = [
        Self::STotal,
        Self::SImm,
        Self::SCons,
        Self::SSec,
        Self::Beta,
        Self::T90,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::STotal => "s_total",
            Self::SImm => "s_imm",
            Self::SCons => "s_cons",
            Self::SSec => "s_sec",
            Self::Beta => "beta",
            Self::T90 => "t90",
        }
    }

    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            Self::STotal => tr(lang, "out_s_total"),
            Self::SImm => tr(lang, "out_s_imm"),
            Self::SCons => tr(lang, "out_s_cons"),
            Self::SSec => tr(lang, "out_s_sec"),
            Self::Beta => tr(lang, "out_beta"),
            Self::T90 => tr(lang, "out_t90"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudyView {
    Oat,
    Hist,
    Scatter,
    Tornado,
}

impl StudyView {
    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            Self::Oat => tr(lang, "study_fig_oat"),
            Self::Hist => tr(lang, "study_fig_hist"),
            Self::Scatter => tr(lang, "study_fig_scatter"),
            Self::Tornado => tr(lang, "study_fig_tornado"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct VariableChoice {
    pub value: String,
    pub label: String,
    pub base: f64,
}

pub fn available_variables(cfg: &ProjectConfig) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if cfg.foundation.shape == Shape::Embankment {
        for key in ["height", "gamma", "crest", "slope_left", "slope_right"] {
            out.push((format!("embankment.{key}"), "embankment".to_string()));
        }
    } else {
        out.push(("foundation.q".to_string(), "foundation".to_string()));
        out.push(("foundation.B".to_string(), "foundation".to_string()));
        if cfg.foundation.shape == Shape::Rectangle {
            out.push(("foundation.L".to_string(), "foundation".to_string()));
        }
        out.push(("foundation.Df".to_string(), "foundation".to_string()));
    }
    out.push(("groundwater.depth".to_string(), "groundwater".to_string()));
    for (i, layer) in cfg.soil_profile.iter().enumerate() {
        let mut keys = vec!["thickness", "gamma", "gamma_sat", "E", "nu"];
        if layer.behaviour == Behaviour::Cohesive {
            keys.extend(["Cc", "Cr", "e0", "OCR", "cv", "Calpha"]);
        }
        for key in keys {
            out.push((format!("soil_profile.{i}.{key}"), layer.name.clone()));
        }
    }
    out
}

pub fn pretty_label(cfg: &ProjectConfig, path: &str, lang: Lang) -> String {
    let parts: Vec<&str> = path.split('.').collect();
    let var_key = parts.last().copied().unwrap_or(path);
    let var_name = {
        let k = format!("var_{var_key}");
        let lbl = tr(lang, &k);
        if lbl.is_empty() {
            var_key
        } else {
            lbl
        }
    };
    if parts.first().copied() == Some("soil_profile") && parts.len() >= 3 {
        let idx: usize = parts[1].parse().unwrap_or(usize::MAX);
        let layer_name = cfg
            .soil_profile
            .get(idx)
            .map(|l| l.name.as_str())
            .unwrap_or(parts[1]);
        return format!("{layer_name} · {var_name}");
    }
    let grp = match parts.first().copied() {
        Some("foundation") => Some(tr(lang, "grp_foundation")),
        Some("groundwater") => Some(tr(lang, "grp_water")),
        Some("embankment") => Some(tr(lang, "grp_embankment")),
        _ => None,
    };
    match grp {
        Some(g) => format!("{g} · {var_name}"),
        None => var_name.to_string(),
    }
}

pub fn get_value(cfg: &ProjectConfig, path: &str) -> Option<f64> {
    let parts: Vec<&str> = path.split('.').collect();
    match parts.as_slice() {
        ["foundation", "q"] => Some(cfg.foundation.q),
        ["foundation", "B"] => Some(cfg.foundation.b),
        ["foundation", "L"] => Some(cfg.foundation.l),
        ["foundation", "Df"] => Some(cfg.foundation.df),
        ["embankment", "crest"] => Some(cfg.embankment.crest),
        ["embankment", "height"] => Some(cfg.embankment.height),
        ["embankment", "slope_left"] => Some(cfg.embankment.slope_left),
        ["embankment", "slope_right"] => Some(cfg.embankment.slope_right),
        ["embankment", "gamma"] => Some(cfg.embankment.gamma),
        ["groundwater", "depth"] => Some(cfg.groundwater.depth),
        ["soil_profile", idx_str, field] => {
            let idx: usize = idx_str.parse().ok()?;
            let layer = cfg.soil_profile.get(idx)?;
            match *field {
                "thickness" => Some(layer.thickness),
                "gamma" => Some(layer.gamma),
                "gamma_sat" => Some(layer.gamma_sat),
                "E" => Some(layer.e_mpa),
                "nu" => Some(layer.nu),
                "Cc" => Some(layer.cc),
                "Cr" => Some(layer.cr),
                "e0" => Some(layer.e0),
                "OCR" => Some(layer.ocr),
                "cv" => Some(layer.cv),
                "Calpha" => Some(layer.calpha),
                _ => None,
            }
        }
        _ => None,
    }
}

pub fn set_value(cfg: &mut ProjectConfig, path: &str, value: f64) -> bool {
    let parts: Vec<&str> = path.split('.').collect();
    match parts.as_slice() {
        ["foundation", "q"] => {
            cfg.foundation.q = value;
            true
        }
        ["foundation", "B"] => {
            cfg.foundation.b = value;
            true
        }
        ["foundation", "L"] => {
            cfg.foundation.l = value;
            true
        }
        ["foundation", "Df"] => {
            cfg.foundation.df = value;
            true
        }
        ["embankment", "crest"] => {
            cfg.embankment.crest = value;
            true
        }
        ["embankment", "height"] => {
            cfg.embankment.height = value;
            true
        }
        ["embankment", "slope_left"] => {
            cfg.embankment.slope_left = value;
            true
        }
        ["embankment", "slope_right"] => {
            cfg.embankment.slope_right = value;
            true
        }
        ["embankment", "gamma"] => {
            cfg.embankment.gamma = value;
            true
        }
        ["groundwater", "depth"] => {
            cfg.groundwater.depth = value;
            true
        }
        ["soil_profile", idx_str, field] => {
            let Ok(idx) = idx_str.parse::<usize>() else {
                return false;
            };
            let Some(layer) = cfg.soil_profile.get_mut(idx) else {
                return false;
            };
            match *field {
                "thickness" => layer.thickness = value,
                "gamma" => layer.gamma = value,
                "gamma_sat" => layer.gamma_sat = value,
                "E" => layer.e_mpa = value,
                "nu" => layer.nu = value,
                "Cc" => layer.cc = value,
                "Cr" => layer.cr = value,
                "e0" => layer.e0 = value,
                "OCR" => layer.ocr = value,
                "cv" => layer.cv = value,
                "Calpha" => layer.calpha = value,
                _ => return false,
            }
            true
        }
        _ => false,
    }
}

pub fn variable_choices(cfg: &ProjectConfig, lang: Lang) -> Vec<VariableChoice> {
    available_variables(cfg)
        .into_iter()
        .filter_map(|(path, _)| {
            get_value(cfg, &path).map(|base| VariableChoice {
                label: pretty_label(cfg, &path, lang),
                value: path,
                base,
            })
        })
        .collect()
}

/// Acklam's rational approximation for the inverse standard normal CDF Φ⁻¹(p).
/// Relative accuracy better than 1.15e-9 across (0, 1).
pub fn norm_inv_cdf(p: f64) -> f64 {
    let p = p.clamp(1e-12, 1.0 - 1e-12);
    const A: [f64; 6] = [
        -3.969_683_028_665_376e1,
        2.209_460_984_245_205e2,
        -2.759_285_104_469_687e2,
        1.383_577_518_672_69e2,
        -3.066_479_806_614_716e1,
        2.506_628_277_459_239,
    ];
    const B: [f64; 5] = [
        -5.447_609_879_822_406e1,
        1.615_858_368_580_409e2,
        -1.556_989_798_598_866e2,
        6.680_131_188_771_972e1,
        -1.328_068_155_288_572e1,
    ];
    const C: [f64; 6] = [
        -7.784_894_002_430_293e-3,
        -3.223_964_580_411_365e-1,
        -2.400_758_277_161_838,
        -2.549_732_539_343_734,
        4.374_664_141_464_968,
        2.938_163_982_698_783,
    ];
    const D: [f64; 4] = [
        7.784_695_709_041_462e-3,
        3.224_671_290_700_398e-1,
        2.445_134_137_142_996,
        3.754_408_661_907_416,
    ];
    const P_LOW: f64 = 0.02425;
    const P_HIGH: f64 = 1.0 - P_LOW;

    if p < P_LOW {
        let q = (-2.0 * p.ln()).sqrt();
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else if p <= P_HIGH {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    } else {
        let q = (-2.0 * (1.0 - p).ln()).sqrt();
        -(((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    }
}

/// Deterministic Xoshiro256** PRNG seeded with SplitMix64.
struct Rng {
    s: [u64; 4],
}

impl Rng {
    fn seed(seed: u64) -> Self {
        let mut x = seed;
        let mut next_sm = || -> u64 {
            x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = x;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        };
        Self {
            s: [next_sm(), next_sm(), next_sm(), next_sm()],
        }
    }

    fn next_u64(&mut self) -> u64 {
        let result = (self.s[1].wrapping_mul(5)).rotate_left(7).wrapping_mul(9);
        let t = self.s[1] << 17;
        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];
        self.s[2] ^= t;
        self.s[3] = self.s[3].rotate_left(45);
        result
    }

    fn next_f64(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) * (1.0 / ((1u64 << 53) as f64))
    }

    fn permutation(&mut self, n: usize) -> Vec<usize> {
        let mut arr: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            let j = (self.next_u64() as usize) % (i + 1);
            arr.swap(i, j);
        }
        arr
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct StudyVariable {
    pub path: String,
    pub label: String,
    pub mode: VarMode,
    pub vmin: f64,
    pub vmax: f64,
    pub dist: Distribution,
    pub mean: f64,
    pub cov: f64,
    pub n_points: usize,
    pub base: Option<f64>,
}

impl StudyVariable {
    pub fn from_spec(spec: &StudyVariableSpec) -> Result<Self, String> {
        let label = if spec.label.trim().is_empty() {
            spec.path.clone()
        } else {
            spec.label.clone()
        };
        if spec.mode == VarMode::Range && spec.max <= spec.min {
            return Err(format!("{label}: max must be greater than min"));
        }
        if spec.mode == VarMode::Dist {
            if spec.cov < 0.0 {
                return Err(format!("{label}: the CoV cannot be negative"));
            }
            if spec.dist == Distribution::Lognormal && spec.mean <= 0.0 {
                return Err(format!(
                    "{label}: a lognormal variable needs a positive mean"
                ));
            }
        }
        Ok(Self {
            path: spec.path.clone(),
            label,
            mode: spec.mode,
            vmin: spec.min,
            vmax: spec.max,
            dist: spec.dist,
            mean: spec.mean,
            cov: spec.cov,
            n_points: spec.n_points.max(2),
            base: None,
        })
    }

    pub fn ppf(&self, u: f64) -> f64 {
        let u = u.clamp(1e-12, 1.0 - 1e-12);
        if self.mode == VarMode::Range {
            return self.vmin + u * (self.vmax - self.vmin);
        }
        let sd = self.mean.abs() * self.cov;
        match self.dist {
            Distribution::Uniform => {
                let half = 3.0_f64.sqrt() * sd;
                self.mean - half + 2.0 * half * u
            }
            Distribution::Normal => {
                let z = norm_inv_cdf(u);
                self.mean + sd * z
            }
            Distribution::Lognormal => {
                let z = norm_inv_cdf(u);
                let s_ln = (1.0 + self.cov * self.cov).ln().sqrt();
                let m_ln = self.mean.ln() - 0.5 * s_ln * s_ln;
                (m_ln + s_ln * z).exp()
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct StudyRow {
    pub inputs: BTreeMap<String, f64>,
    pub varied: Option<String>,
    pub s_total: Option<f64>,
    pub s_imm: Option<f64>,
    pub s_cons: Option<f64>,
    pub s_sec: Option<f64>,
    pub beta: Option<f64>,
    pub t90: Option<f64>,
    pub error: String,
}

impl StudyRow {
    pub fn get_output(&self, out: StudyOutput) -> Option<f64> {
        match out {
            StudyOutput::STotal => self.s_total,
            StudyOutput::SImm => self.s_imm,
            StudyOutput::SCons => self.s_cons,
            StudyOutput::SSec => self.s_sec,
            StudyOutput::Beta => self.beta,
            StudyOutput::T90 => self.t90,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct OutputStats {
    pub n: usize,
    pub mean: f64,
    pub std: f64,
    pub p5: f64,
    pub p50: f64,
    pub p95: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReliabilityResult {
    pub limit_state: &'static str,
    pub n: usize,
    pub n_fail: usize,
    pub pf: f64,
    pub pf_lo: f64,
    pub pf_hi: f64,
    pub beta: f64,
    pub capacity: f64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct StudySummary {
    pub n_total: usize,
    pub n_ok: usize,
    pub stats: BTreeMap<StudyOutput, OutputStats>,
    pub reliability: Vec<ReliabilityResult>,
    pub spearman: BTreeMap<StudyOutput, BTreeMap<String, f64>>,
}

#[derive(Debug, Clone)]
pub struct Study {
    pub base_cfg: ProjectConfig,
    pub variables: Vec<StudyVariable>,
    pub method: SamplingMethod,
    pub n: usize,
    pub seed: u64,
    pub s_allow: Option<f64>,
    pub beta_allow: Option<f64>,
    pub rows: Vec<StudyRow>,
    pub summary: StudySummary,
}

impl Study {
    pub fn new(base_cfg: ProjectConfig, spec: &StudySpec, lang: Lang) -> Result<Self, String> {
        let mut variables = Vec::new();
        let valid_paths: HashSet<String> = available_variables(&base_cfg)
            .into_iter()
            .map(|(p, _)| p)
            .collect();

        for vs in &spec.variables {
            let mut v = StudyVariable::from_spec(vs)?;
            if !valid_paths.contains(&v.path) {
                return Err(format!("{}: not an input this project has", v.label));
            }
            v.base = get_value(&base_cfg, &v.path);
            if vs.label.trim().is_empty() {
                v.label = pretty_label(&base_cfg, &v.path, lang);
            }
            variables.push(v);
        }
        if variables.is_empty() {
            return Err(tr(lang, "study_no_vars").to_string());
        }
        if spec.method == SamplingMethod::Oat && !variables.iter().any(|v| v.mode == VarMode::Range)
        {
            return Err("a one-at-a-time sweep needs at least one range variable".to_string());
        }

        let s_allow = if base_cfg.criteria.s_allow > 0.0 {
            Some(base_cfg.criteria.s_allow)
        } else {
            None
        };
        let beta_allow = if base_cfg.criteria.distortion_allow > 0.0 {
            Some(1000.0 / base_cfg.criteria.distortion_allow)
        } else {
            None
        };

        Ok(Self {
            base_cfg,
            variables,
            method: spec.method,
            n: spec.n.max(1),
            seed: spec.seed,
            s_allow,
            beta_allow,
            rows: Vec::new(),
            summary: StudySummary::default(),
        })
    }

    pub fn sample_points(&self) -> Vec<(BTreeMap<String, f64>, Option<String>)> {
        let mut rng = Rng::seed(self.seed);
        if self.method == SamplingMethod::Oat {
            let mut out = Vec::new();
            for var in &self.variables {
                if var.mode != VarMode::Range {
                    continue;
                }
                let pts = var.n_points.max(2);
                for i in 0..pts {
                    let frac = (i as f64) / ((pts - 1) as f64);
                    let val = var.vmin + frac * (var.vmax - var.vmin);
                    let mut m = BTreeMap::new();
                    m.insert(var.path.clone(), val);
                    out.push((m, Some(var.path.clone())));
                }
            }
            return out;
        }

        let n = self.n.max(1);
        let mut columns: Vec<(String, Vec<f64>)> = Vec::with_capacity(self.variables.len());
        for var in &self.variables {
            let vals: Vec<f64> = if self.method == SamplingMethod::Lhs {
                let perm = rng.permutation(n);
                perm.into_iter()
                    .map(|p| var.ppf(((p as f64) + rng.next_f64()) / (n as f64)))
                    .collect()
            } else {
                (0..n).map(|_| var.ppf(rng.next_f64())).collect()
            };
            columns.push((var.path.clone(), vals));
        }

        let mut rows = Vec::with_capacity(n);
        for i in 0..n {
            let mut m = BTreeMap::new();
            for (path, vals) in &columns {
                m.insert(path.clone(), vals[i]);
            }
            rows.push((m, None));
        }
        rows
    }

    pub fn run(&mut self, lang: Lang) {
        self.run_with_progress(|_, _| {}, || false, lang);
    }

    pub fn run_with_progress<P, C>(&mut self, mut progress: P, is_cancelled: C, lang: Lang)
    where
        P: FnMut(usize, usize),
        C: Fn() -> bool,
    {
        let samples = self.sample_points();
        let total = samples.len();
        let mut rows = Vec::with_capacity(total);
        for (i, (inputs, varied)) in samples.into_iter().enumerate() {
            if is_cancelled() {
                break;
            }
            rows.push(evaluate_sample(&self.base_cfg, inputs, varied, lang));
            progress(i + 1, total);
        }
        self.rows = rows;
        self.summary = summarize(self);
    }

    pub fn capacity_for(&self, output: StudyOutput) -> Option<f64> {
        match output {
            StudyOutput::STotal => self.s_allow,
            StudyOutput::Beta => self.beta_allow,
            _ => None,
        }
    }

    pub fn available_views(&self) -> Vec<StudyView> {
        if self.rows.is_empty() {
            return Vec::new();
        }
        if self.method == SamplingMethod::Oat {
            vec![StudyView::Oat, StudyView::Hist]
        } else {
            vec![StudyView::Hist, StudyView::Scatter, StudyView::Tornado]
        }
    }

    pub fn default_outputs(&self) -> Vec<StudyOutput> {
        StudyOutput::ALL
            .iter()
            .copied()
            .filter(|out| self.summary.stats.contains_key(out))
            .collect()
    }
}

fn evaluate_sample(
    base_cfg: &ProjectConfig,
    inputs: BTreeMap<String, f64>,
    varied: Option<String>,
    lang: Lang,
) -> StudyRow {
    let mut cfg = base_cfg.clone();
    for (path, &val) in &inputs {
        set_value(&mut cfg, path, val);
    }
    let mut row = StudyRow {
        inputs,
        varied,
        s_total: None,
        s_imm: None,
        s_cons: None,
        s_sec: None,
        beta: None,
        t90: None,
        error: String::new(),
    };
    match SettlementAnalysis::from_config(cfg).and_then(|mut a| {
        a.run()?;
        Ok(a)
    }) {
        Ok(a) => {
            if let Some(res) = &a.results {
                if let Some(gov) = res.points.iter().find(|p| p.key == res.governing) {
                    row.s_total = Some(gov.total);
                    row.s_imm = Some(gov.immediate);
                    row.s_cons = Some(gov.consolidation);
                    row.s_sec = Some(gov.secondary);
                }
                row.beta = res.distortion.map(|d| d * 1000.0);
                let t90 = longest_t90(res);
                if t90.is_finite() {
                    row.t90 = Some(t90);
                }
            }
        }
        Err(err) => {
            row.error = err.explain(lang);
        }
    }
    row
}

fn percentile_sorted(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    if sorted.len() == 1 {
        return sorted[0];
    }
    let pos = (p / 100.0) * ((sorted.len() - 1) as f64);
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    let frac = pos - (lo as f64);
    sorted[lo] + frac * (sorted[hi] - sorted[lo])
}

fn ranks(values: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_by(|&a, &b| values[a].total_cmp(&values[b]));
    let mut r = vec![0.0; values.len()];
    for (rank, idx) in order.into_iter().enumerate() {
        r[idx] = rank as f64;
    }
    r
}

pub fn spearman(xs: &[f64], ys: &[f64]) -> f64 {
    let mut fx = Vec::new();
    let mut fy = Vec::new();
    for (&x, &y) in xs.iter().zip(ys.iter()) {
        if x.is_finite() && y.is_finite() {
            fx.push(x);
            fy.push(y);
        }
    }
    let n = fx.len();
    if n < 3 {
        return f64::NAN;
    }
    let rx = ranks(&fx);
    let ry = ranks(&fy);
    let mx = rx.iter().sum::<f64>() / (n as f64);
    let my = ry.iter().sum::<f64>() / (n as f64);
    let mut num = 0.0;
    let mut sx = 0.0;
    let mut sy = 0.0;
    for i in 0..n {
        let dx = rx[i] - mx;
        let dy = ry[i] - my;
        num += dx * dy;
        sx += dx * dx;
        sy += dy * dy;
    }
    if sx == 0.0 || sy == 0.0 {
        f64::NAN
    } else {
        num / (sx * sy).sqrt()
    }
}

pub fn reliability(limit_state: &'static str, values: &[f64], capacity: f64) -> ReliabilityResult {
    let valid: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    let n = valid.len();
    let k = valid.iter().filter(|&&v| v > capacity).count();
    let pf = if n > 0 {
        (k as f64) / (n as f64)
    } else {
        f64::NAN
    };
    let z = 1.959_964_f64;
    let (pf_lo, pf_hi) = if n > 0 {
        let nf = n as f64;
        let centre = (pf + z * z / (2.0 * nf)) / (1.0 + z * z / nf);
        let half = z * (pf * (1.0 - pf) / nf + z * z / (4.0 * nf * nf)).sqrt() / (1.0 + z * z / nf);
        let lo = if k == 0 {
            0.0
        } else {
            (centre - half).clamp(0.0, pf)
        };
        let hi = if k == n {
            1.0
        } else {
            (centre + half).clamp(pf, 1.0)
        };
        (lo, hi)
    } else {
        (f64::NAN, f64::NAN)
    };
    let beta = if n == 0 {
        f64::NAN
    } else if pf <= 0.0 {
        f64::INFINITY
    } else if pf >= 1.0 {
        f64::NEG_INFINITY
    } else {
        -norm_inv_cdf(pf)
    };
    ReliabilityResult {
        limit_state,
        n,
        n_fail: k,
        pf,
        pf_lo,
        pf_hi,
        beta,
        capacity,
    }
}

pub fn summarize(study: &Study) -> StudySummary {
    let ok: Vec<&StudyRow> = study.rows.iter().filter(|r| r.error.is_empty()).collect();
    let mut out = StudySummary {
        n_total: study.rows.len(),
        n_ok: ok.len(),
        stats: BTreeMap::new(),
        reliability: Vec::new(),
        spearman: BTreeMap::new(),
    };

    for &key in &StudyOutput::ALL {
        let mut vals: Vec<f64> = ok
            .iter()
            .filter_map(|r| r.get_output(key))
            .filter(|v| v.is_finite())
            .collect();
        if !vals.is_empty() {
            let n = vals.len();
            let mean = vals.iter().sum::<f64>() / (n as f64);
            let mut std = if n > 1 {
                let var = vals.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / ((n - 1) as f64);
                var.sqrt()
            } else {
                0.0
            };
            if std <= 1e-9 * mean.abs().max(1.0) {
                std = 0.0;
            }
            vals.sort_by(|a, b| a.total_cmp(b));
            out.stats.insert(
                key,
                OutputStats {
                    n,
                    mean,
                    std,
                    p5: percentile_sorted(&vals, 5.0),
                    p50: percentile_sorted(&vals, 50.0),
                    p95: percentile_sorted(&vals, 95.0),
                },
            );
        }
    }

    if study.method != SamplingMethod::Oat {
        for (name, output, cap_opt) in [
            ("ls_settlement", StudyOutput::STotal, study.s_allow),
            ("ls_distortion", StudyOutput::Beta, study.beta_allow),
        ] {
            if let Some(cap) = cap_opt {
                let vals: Vec<f64> = ok.iter().filter_map(|r| r.get_output(output)).collect();
                if vals.iter().any(|v| v.is_finite()) {
                    out.reliability.push(reliability(name, &vals, cap));
                }
            }
        }
    }

    for &key in &StudyOutput::ALL {
        let mut rho_map = BTreeMap::new();
        for var in &study.variables {
            let rows_for_var: Vec<&StudyRow> = if study.method != SamplingMethod::Oat {
                ok.clone()
            } else {
                ok.iter()
                    .copied()
                    .filter(|r| r.varied.as_deref() == Some(var.path.as_str()))
                    .collect()
            };
            let xs: Vec<f64> = rows_for_var
                .iter()
                .map(|r| r.inputs.get(&var.path).copied().unwrap_or(f64::NAN))
                .collect();
            let ys: Vec<f64> = rows_for_var
                .iter()
                .map(|r| r.get_output(key).unwrap_or(f64::NAN))
                .collect();
            let rho = spearman(&xs, &ys);
            if rho.is_finite() {
                rho_map.insert(var.path.clone(), rho);
            }
        }
        if !rho_map.is_empty() {
            out.spearman.insert(key, rho_map);
        }
    }

    out
}

pub fn beta_text(beta: f64, n: usize) -> String {
    if beta == f64::INFINITY {
        let bound = -norm_inv_cdf(3.0 / (n.max(1) as f64)).clamp(-10.0, 10.0);
        format!("> {bound:.2}")
    } else if beta == f64::NEG_INFINITY {
        "−∞".to_string()
    } else {
        format!("{beta:.2}")
    }
}

pub fn summary_text(study: &Study, lang: Lang) -> String {
    let s = &study.summary;
    let method_lbl = study.method.label(lang);
    let info_line = match lang {
        Lang::En => format!(
            "Method: {method_lbl}; samples: {}; successful: {}",
            s.n_total, s.n_ok
        ),
        Lang::Tr => format!(
            "Yöntem: {method_lbl}; örnek: {}; başarılı: {}",
            s.n_total, s.n_ok
        ),
    };
    let mut lines = vec![
        tr(lang, "st_title").to_string(),
        "-".repeat(78),
        info_line,
        String::new(),
        tr(lang, "st_stats_title").to_string(),
        format!(
            "  {:<36}{:>6}{:>10}{:>10}{:>10}{:>10}{:>10}",
            "",
            "n",
            tr(lang, "st_mean"),
            tr(lang, "st_std"),
            "P5",
            "P50",
            "P95"
        ),
    ];
    for &key in &StudyOutput::ALL {
        if let Some(st) = s.stats.get(&key) {
            lines.push(format!(
                "  {:<36}{:>6}{:>10.3}{:>10.3}{:>10.3}{:>10.3}{:>10.3}",
                key.label(lang),
                st.n,
                st.mean,
                st.std,
                st.p5,
                st.p50,
                st.p95
            ));
        }
    }
    if !s.reliability.is_empty() {
        lines.push(String::new());
        lines.push(tr(lang, "st_rel_title").to_string());
        for r in &s.reliability {
            let name = tr(lang, r.limit_state);
            let beta = beta_text(r.beta, r.n);
            match lang {
                Lang::En => lines.push(format!(
                    "  {name}: {} of {}, P = {:.3} (95 % CI {:.3} – {:.3}), β = {beta}",
                    r.n_fail, r.n, r.pf, r.pf_lo, r.pf_hi
                )),
                Lang::Tr => lines.push(format!(
                    "  {name}: {} örnekte {}, P = {:.3} (%95 GA {:.3} – {:.3}), β = {beta}",
                    r.n, r.n_fail, r.pf, r.pf_lo, r.pf_hi
                )),
            }
        }
    }

    lines.push(String::new());
    lines.push(tr(lang, "st_sens_title").to_string());
    if let Some(rho_map) = s.spearman.get(&StudyOutput::STotal) {
        let mut items: Vec<_> = study
            .variables
            .iter()
            .filter_map(|v| rho_map.get(&v.path).map(|&val| (v.label.as_str(), val)))
            .collect();
        items.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
        for (lbl, val) in items {
            lines.push(format!("  {lbl:<40}{val:+.2}"));
        }
    } else {
        lines.push(format!("  {}", tr(lang, "st_no_sens")));
    }

    let _ = PI;
    lines.join("\n")
}

fn csv_escape(field: &str) -> String {
    if field.contains(',') || field.contains('"') || field.contains('\n') || field.contains('\r') {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

pub fn export_csv(study: &Study, path: &Path) -> Result<(), String> {
    let mut headers: Vec<String> = study.variables.iter().map(|v| v.path.clone()).collect();
    for out in &StudyOutput::ALL {
        headers.push(out.key().to_string());
    }
    headers.push("error".to_string());

    let mut out = String::new();
    out.push_str(
        &headers
            .iter()
            .map(|h| csv_escape(h))
            .collect::<Vec<_>>()
            .join(","),
    );
    out.push('\n');

    for row in &study.rows {
        let mut cells: Vec<String> = Vec::with_capacity(headers.len());
        for var in &study.variables {
            match row.inputs.get(&var.path) {
                Some(v) if v.is_finite() => cells.push(format!("{v:.6}")),
                _ => cells.push(String::new()),
            }
        }
        for &o in &StudyOutput::ALL {
            match row.get_output(o) {
                Some(v) if v.is_finite() => cells.push(format!("{v:.6}")),
                _ => cells.push(String::new()),
            }
        }
        cells.push(csv_escape(&row.error));
        out.push_str(&cells.join(","));
        out.push('\n');
    }

    std::fs::write(path, out).map_err(|e| format!("Failed to write {}: {e}", path.display()))
}

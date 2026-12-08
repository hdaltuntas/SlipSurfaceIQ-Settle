//! Settlement analysis of a shallow foundation or embankment on a layered soil profile.

use std::collections::BTreeMap;

use crate::i18n::{tr, Lang};

use super::config::{
    Behaviour, Drainage, EmbankmentConfig, ImmediateMethod, ProjectConfig, Rigidity, Shape,
    StressMethod,
};
use super::{consolidation as cons, stress};

pub const PROFILE_POINTS: usize = 61;
pub const CHAR_RECT: f64 = 0.74;
pub const CHAR_CIRCLE: f64 = 0.845;
pub const TIME_POINTS: usize = 240;
pub const T_MIN: f64 = 1e-3;

#[derive(Debug, Clone, PartialEq)]
pub enum SettleError {
    Dimensions,
    Pressure,
    Depth,
    NoLayers,
    LayerE { name: String },
    Gamma { name: String },
    LayerNu { name: String },
    LayerE0 { name: String },
    Sublayer,
    Life,
    Embankment,
}

impl SettleError {
    pub fn key(&self) -> &'static str {
        match self {
            Self::Dimensions => "err_dimensions",
            Self::Pressure => "err_pressure",
            Self::Depth => "err_depth",
            Self::NoLayers => "err_no_layers",
            Self::LayerE { .. } => "err_layer_E",
            Self::Gamma { .. } => "err_gamma",
            Self::LayerNu { .. } => "err_layer_nu",
            Self::LayerE0 { .. } => "err_layer_e0",
            Self::Sublayer => "err_sublayer",
            Self::Life => "err_life",
            Self::Embankment => "err_embankment",
        }
    }

    pub fn explain(&self, lang: Lang) -> String {
        match self {
            Self::LayerE { name } => match lang {
                Lang::En => format!("Layer '{name}': the modulus E must be greater than zero."),
                Lang::Tr => format!("'{name}' tabakası: E modülü sıfırdan büyük olmalıdır."),
            },
            Self::Gamma { name } => match lang {
                Lang::En => format!("Layer '{name}': γ must be positive and γsat greater than γw."),
                Lang::Tr => {
                    format!("'{name}' tabakası: γ pozitif, γdoy ise γw'den büyük olmalıdır.")
                }
            },
            Self::LayerNu { name } => match lang {
                Lang::En => format!("Layer '{name}': Poisson's ratio must be between 0 and 0.5."),
                Lang::Tr => {
                    format!("'{name}' tabakası: Poisson oranı 0 ile 0.5 arasında olmalıdır.")
                }
            },
            Self::LayerE0 { name } => match lang {
                Lang::En => {
                    format!("Layer '{name}': the initial void ratio e0 must be greater than zero.")
                }
                Lang::Tr => format!(
                    "'{name}' tabakası: başlangıç boşluk oranı e0 sıfırdan büyük olmalıdır."
                ),
            },
            _ => tr(lang, self.key()).to_string(),
        }
    }
}

impl std::fmt::Display for SettleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.explain(Lang::En))
    }
}

impl std::error::Error for SettleError {}

#[derive(Debug, Clone, PartialEq)]
pub enum Warning {
    Swapped,
    Compensated,
    BelowProfile { depth: f64 },
    NoCc { name: String },
    NoCv { name: String },
    NoTp { name: String },
    Ocr { name: String },
    SchmertmannZone,
    EmbSchmertmann,
}

impl Warning {
    pub fn key(&self) -> &'static str {
        match self {
            Self::Swapped => "warn_swapped",
            Self::Compensated => "warn_compensated",
            Self::BelowProfile { .. } => "warn_below_profile",
            Self::NoCc { .. } => "warn_no_cc",
            Self::NoCv { .. } => "warn_no_cv",
            Self::NoTp { .. } => "warn_no_tp",
            Self::Ocr { .. } => "warn_ocr",
            Self::SchmertmannZone => "warn_schmertmann_zone",
            Self::EmbSchmertmann => "warn_emb_schmertmann",
        }
    }

    pub fn text(&self, lang: Lang) -> String {
        match self {
            Self::BelowProfile { depth } => match lang {
                Lang::En => format!(
                    "The stress increase is still significant at the base of the profile ({depth:.1} m); the soil below it is taken as incompressible."
                ),
                Lang::Tr => format!(
                    "Gerilme artışı profil tabanında ({depth:.1} m) hâlâ önemli; altındaki zemin sıkışmaz kabul edildi."
                ),
            },
            Self::NoCc { name } => match lang {
                Lang::En => format!(
                    "Cohesive layer '{name}' has no Cc or Cr: its consolidation settlement is zero."
                ),
                Lang::Tr => format!(
                    "Kohezyonlu '{name}' tabakasında Cc veya Cr yok: konsolidasyon oturması sıfır."
                ),
            },
            Self::NoCv { name } => match lang {
                Lang::En => format!(
                    "Cohesive layer '{name}' has no cv: it is taken as consolidating at once."
                ),
                Lang::Tr => format!(
                    "Kohezyonlu '{name}' tabakasında cv yok: konsolidasyonun hemen tamamlandığı kabul edildi."
                ),
            },
            Self::NoTp { name } => match lang {
                Lang::En => format!(
                    "Layer '{name}' has Cα but no cv, so the end of primary consolidation is unknown: its secondary compression is not computed."
                ),
                Lang::Tr => format!(
                    "'{name}' tabakasında Cα var ama cv yok; birincil konsolidasyonun sonu bilinmediğinden ikincil sıkışma hesaplanmadı."
                ),
            },
            Self::Ocr { name } => match lang {
                Lang::En => format!(
                    "Layer '{name}': an OCR below 1 (under-consolidation) is not supported; OCR = 1 was used."
                ),
                Lang::Tr => format!(
                    "'{name}' tabakası: 1'den küçük OCR (eksik konsolidasyon) desteklenmez; OCR = 1 alındı."
                ),
            },
            _ => tr(lang, self.key()).to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PointKey {
    Center,
    Char,
    Edge,
    Corner,
    Shoulder,
    Midslope,
    Toe,
}

impl PointKey {
    pub fn key_str(self) -> &'static str {
        match self {
            Self::Center => "center",
            Self::Char => "char",
            Self::Edge => "edge",
            Self::Corner => "corner",
            Self::Shoulder => "shoulder",
            Self::Midslope => "midslope",
            Self::Toe => "toe",
        }
    }

    pub fn label(self, lang: Lang) -> &'static str {
        let k = match self {
            Self::Center => "point_center",
            Self::Char => "point_char",
            Self::Edge => "point_edge",
            Self::Corner => "point_corner",
            Self::Shoulder => "point_shoulder",
            Self::Midslope => "point_midslope",
            Self::Toe => "point_toe",
        };
        tr(lang, k)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerMethod {
    Elastic,
    Schmertmann,
    Cohesive,
}

impl LayerMethod {
    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            Self::Elastic => tr(lang, "method_elastic"),
            Self::Schmertmann => tr(lang, "method_schmertmann"),
            Self::Cohesive => tr(lang, "method_cohesive"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SoilLayer {
    pub name: String,
    pub thickness: f64,
    pub top: f64,
    pub bottom: f64,
    pub behaviour: Behaviour,
    pub gamma: f64,
    pub gamma_sat: f64,
    pub e_kpa: f64,
    pub e_mpa: f64,
    pub nu: f64,
    pub cc: f64,
    pub cr: f64,
    pub e0: f64,
    pub ocr: f64,
    pub cv: f64,
    pub calpha: f64,
    pub drainage: Drainage,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    pub layers: Vec<SoilLayer>,
    pub zw: f64,
    pub gw: f64,
    pub depth: f64,
}

impl Profile {
    pub fn new(mut layers: Vec<SoilLayer>, water_depth: f64, gamma_w: f64) -> Self {
        let mut top = 0.0;
        for layer in &mut layers {
            layer.top = top;
            layer.bottom = top + layer.thickness;
            top = layer.bottom;
        }
        Self {
            layers,
            zw: water_depth,
            gw: gamma_w,
            depth: top,
        }
    }

    pub fn total_stress(&self, z: f64) -> f64 {
        let mut sigma = 0.0;
        let last_idx = self.layers.len().saturating_sub(1);
        for (i, layer) in self.layers.iter().enumerate() {
            let top = layer.top;
            let bottom = if i < last_idx {
                layer.bottom
            } else {
                f64::INFINITY
            };
            let seg_bot = z.clamp(top, bottom);
            let dry = (seg_bot.min(self.zw) - top).max(0.0);
            let wet = (seg_bot - top.max(self.zw)).max(0.0);
            sigma += layer.gamma * dry + layer.gamma_sat * wet;
        }
        sigma
    }

    pub fn pore_pressure(&self, z: f64) -> f64 {
        self.gw * (z - self.zw).max(0.0)
    }

    pub fn effective_stress(&self, z: f64) -> f64 {
        self.total_stress(z) - self.pore_pressure(z)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct EmbankmentResolved {
    pub crest: f64,
    pub height: f64,
    pub slope_left: f64,
    pub slope_right: f64,
    pub gamma: f64,
    pub run_left: f64,
    pub run_right: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PointSettlement {
    pub key: PointKey,
    pub coords: Vec<f64>,
    pub immediate: f64,
    pub consolidation: f64,
    pub secondary: f64,
    pub total: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayerResult {
    pub index: usize,
    pub name: String,
    pub behaviour: Behaviour,
    pub method: LayerMethod,
    pub top: f64,
    pub bottom: f64,
    pub h_dr: f64,
    pub cv: f64,
    pub t50: f64,
    pub t90: f64,
    pub t_p: f64,
    pub immediate: f64,
    pub consolidation: f64,
    pub secondary: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SchmertmannResult {
    pub c1: f64,
    pub c2: f64,
    pub izp: f64,
    pub iz0: f64,
    pub z_peak: f64,
    pub z_end: f64,
    pub sigma_peak: f64,
    pub s: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TimeCurve {
    pub t: Vec<f64>,
    pub s: Vec<f64>,
    pub primary: Vec<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckStatus {
    Ok,
    NotOk,
    Na,
}

impl CheckStatus {
    pub fn short_text(self, lang: Lang) -> &'static str {
        match self {
            Self::Ok => tr(lang, "ok_short"),
            Self::NotOk => tr(lang, "notok_short"),
            Self::Na => tr(lang, "na_short"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TotalCheck {
    pub actual: f64,
    pub allowable: f64,
    pub status: CheckStatus,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DistortionCheck {
    pub actual: Option<f64>,
    pub allowable: Option<f64>,
    pub status: CheckStatus,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Checks {
    pub total: TotalCheck,
    pub distortion: DistortionCheck,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SublayerGrid {
    pub top: Vec<f64>,
    pub bot: Vec<f64>,
    pub mid: Vec<f64>,
    pub dz: Vec<f64>,
    pub zb_top: Vec<f64>,
    pub zb_bot: Vec<f64>,
    pub zb_mid: Vec<f64>,
    pub layer: Vec<usize>,
    pub sigma_v0: Vec<f64>,
    pub u0: Vec<f64>,
    pub sigma_eff: Vec<f64>,
    pub sigma_p: Vec<f64>,
    pub active: Vec<bool>,
    pub dsigma: BTreeMap<PointKey, Vec<f64>>,
    pub immediate: BTreeMap<PointKey, Vec<f64>>,
    pub consolidation: BTreeMap<PointKey, Vec<f64>>,
    pub secondary: BTreeMap<PointKey, Vec<f64>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SettlementProfileCurve {
    pub x: Vec<f64>,
    pub immediate: Vec<f64>,
    pub consolidation: Vec<f64>,
    pub secondary: Vec<f64>,
    pub total: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AnalysisResults {
    pub q: f64,
    pub q_net: f64,
    pub sigma_base: f64,
    pub sigma_base_eff: f64,
    pub compensated: bool,
    pub z_limit: f64,
    pub points: Vec<PointSettlement>,
    pub governing: PointKey,
    pub total: f64,
    pub distortion: Option<f64>,
    pub checks: Checks,
    pub layers: Vec<LayerResult>,
    pub schmertmann: Option<SchmertmannResult>,
    pub time: TimeCurve,
    pub at_life: f64,
    pub sub: SublayerGrid,
    pub warnings: Vec<Warning>,
}

#[derive(Debug, Clone)]
pub struct SettlementAnalysis {
    pub config: ProjectConfig,
    pub shape: Shape,
    pub b: f64,
    pub l: f64,
    pub df: f64,
    pub q: f64,
    pub net_pressure: bool,
    pub embankment: Option<EmbankmentResolved>,
    pub stress_method: StressMethod,
    pub immediate_method: ImmediateMethod,
    pub rigidity: Rigidity,
    pub sublayer: f64,
    pub depth_ratio: f64,
    pub design_life: f64,
    pub creep: bool,
    pub s_allow: f64,
    pub distortion_allow: f64,
    pub profile: Profile,
    pub warnings: Vec<Warning>,
    pub results: Option<AnalysisResults>,
    pub section_profile: Option<SettlementProfileCurve>,
}

struct Context {
    zb_top: Vec<f64>,
    zb_bot: Vec<f64>,
    zb_mid: Vec<f64>,
    dz: Vec<f64>,
    lay: Vec<usize>,
    cohesive: Vec<bool>,
    compressible: Vec<bool>,
    sig_eff: Vec<f64>,
    sig_p: Vec<f64>,
    active: Vec<bool>,
    q_net: f64,
    compensated: bool,
    schm: Option<SchmertmannResult>,
    zone: Vec<bool>,
    centre_el: f64,
    creep: Vec<(Vec<bool>, f64, f64)>,
}

struct PointParts {
    dsigma: Vec<f64>,
    immediate: Vec<f64>,
    consolidation: Vec<f64>,
    secondary: Vec<f64>,
}

impl SettlementAnalysis {
    pub fn from_config(config: ProjectConfig) -> Result<Self, SettleError> {
        let mut warnings = Vec::new();
        let f = &config.foundation;
        let shape = f.shape;
        let mut embankment = None;
        let (mut b, mut l, df, q, net_pressure) = if shape == Shape::Embankment {
            let e = Self::read_embankment(&config.embankment)?;
            let width = e.crest + e.run_left + e.run_right;
            let q_fill = e.gamma * e.height;
            embankment = Some(e);
            (width, width, 0.0, q_fill, false)
        } else {
            let mut bb = f.b;
            let mut ll = if shape == Shape::Rectangle { f.l } else { f.b };
            if bb <= 0.0 || (shape == Shape::Rectangle && ll <= 0.0) {
                return Err(SettleError::Dimensions);
            }
            if f.q < 0.0 {
                return Err(SettleError::Pressure);
            }
            if f.df < 0.0 {
                return Err(SettleError::Depth);
            }
            if shape == Shape::Rectangle && ll < bb {
                std::mem::swap(&mut bb, &mut ll);
                warnings.push(Warning::Swapped);
            }
            (bb, ll, f.df, f.q, f.net_pressure)
        };

        let o = &config.options;
        let stress_method = o.stress_method;
        let mut immediate_method = o.immediate_method;
        let mut rigidity = o.rigidity;
        if embankment.is_some() {
            rigidity = Rigidity::Flexible;
            if immediate_method == ImmediateMethod::Schmertmann {
                immediate_method = ImmediateMethod::Elastic;
                warnings.push(Warning::EmbSchmertmann);
            }
        }
        let sublayer = o.sublayer;
        let depth_ratio = o.depth_ratio.max(0.0);
        let design_life = o.design_life;
        let creep = o.creep;
        if sublayer <= 0.0 {
            return Err(SettleError::Sublayer);
        }
        if design_life <= 0.0 {
            return Err(SettleError::Life);
        }

        let s_allow = config.criteria.s_allow.max(0.0);
        let distortion_allow = config.criteria.distortion_allow.max(0.0);
        let gamma_w = config.groundwater.gamma_water;

        let mut layers = Vec::new();
        for row in &config.soil_profile {
            if row.thickness <= 0.0 {
                continue;
            }
            let name = {
                let trimmed = row.name.trim();
                if trimmed.is_empty() {
                    "Layer".to_string()
                } else {
                    trimmed.to_string()
                }
            };
            if row.gamma <= 0.0 || row.gamma_sat <= gamma_w {
                return Err(SettleError::Gamma { name });
            }
            if !(0.0..=0.5).contains(&row.nu) {
                return Err(SettleError::LayerNu { name });
            }
            let mut ocr = row.ocr;
            if row.behaviour == Behaviour::Cohesive {
                if row.e0 <= 0.0 {
                    return Err(SettleError::LayerE0 { name });
                }
                if ocr < 1.0 {
                    warnings.push(Warning::Ocr { name: name.clone() });
                    ocr = 1.0;
                }
            }
            layers.push(SoilLayer {
                name,
                thickness: row.thickness,
                top: 0.0,
                bottom: 0.0,
                behaviour: row.behaviour,
                gamma: row.gamma,
                gamma_sat: row.gamma_sat,
                e_kpa: row.e_mpa * 1000.0,
                e_mpa: row.e_mpa,
                nu: row.nu,
                cc: row.cc.max(0.0),
                cr: row.cr.max(0.0),
                e0: row.e0,
                ocr,
                cv: row.cv.max(0.0),
                calpha: row.calpha.max(0.0),
                drainage: row.drainage,
            });
        }
        if layers.is_empty() {
            return Err(SettleError::NoLayers);
        }

        let profile = Profile::new(layers, config.groundwater.depth, gamma_w);
        if df >= profile.depth {
            return Err(SettleError::Depth);
        }
        for layer in &profile.layers {
            if layer.bottom <= df {
                continue;
            }
            if layer.e_kpa <= 0.0 {
                return Err(SettleError::LayerE {
                    name: layer.name.clone(),
                });
            }
        }

        // Ensure unused mut lints don't trigger on b/l assignment
        let _ = (&mut b, &mut l);

        Ok(Self {
            config,
            shape,
            b,
            l,
            df,
            q,
            net_pressure,
            embankment,
            stress_method,
            immediate_method,
            rigidity,
            sublayer,
            depth_ratio,
            design_life,
            creep,
            s_allow,
            distortion_allow,
            profile,
            warnings,
            results: None,
            section_profile: None,
        })
    }

    fn read_embankment(e: &EmbankmentConfig) -> Result<EmbankmentResolved, SettleError> {
        if e.height <= 0.0
            || e.crest < 0.0
            || e.gamma <= 0.0
            || !(e.slope_left > 0.0
                && e.slope_left <= 90.0
                && e.slope_right > 0.0
                && e.slope_right <= 90.0)
        {
            return Err(SettleError::Embankment);
        }
        let run_l = stress::slope_run(e.height, e.slope_left);
        let run_r = stress::slope_run(e.height, e.slope_right);
        if e.crest + run_l + run_r <= 0.0 {
            return Err(SettleError::Embankment);
        }
        Ok(EmbankmentResolved {
            crest: e.crest,
            height: e.height,
            slope_left: e.slope_left,
            slope_right: e.slope_right,
            gamma: e.gamma,
            run_left: run_l,
            run_right: run_r,
        })
    }

    pub fn points(&self) -> Vec<(PointKey, Vec<f64>)> {
        let (b, l) = (self.b, self.l);
        if let Some(e) = &self.embankment {
            let edge = e.crest / 2.0;
            return vec![
                (PointKey::Center, vec![0.0]),
                (PointKey::Shoulder, vec![edge]),
                (PointKey::Midslope, vec![edge + e.run_right / 2.0]),
                (PointKey::Toe, vec![edge + e.run_right]),
            ];
        }
        match self.shape {
            Shape::Circle => {
                let r = b / 2.0;
                vec![
                    (PointKey::Center, vec![0.0]),
                    (PointKey::Char, vec![CHAR_CIRCLE * r]),
                    (PointKey::Edge, vec![r]),
                ]
            }
            Shape::Strip => vec![
                (PointKey::Center, vec![0.0]),
                (PointKey::Char, vec![CHAR_RECT * b / 2.0]),
                (PointKey::Edge, vec![b / 2.0]),
            ],
            Shape::Rectangle | Shape::Embankment => vec![
                (PointKey::Center, vec![0.0, 0.0]),
                (
                    PointKey::Char,
                    vec![CHAR_RECT * b / 2.0, CHAR_RECT * l / 2.0],
                ),
                (PointKey::Edge, vec![b / 2.0, 0.0]),
                (PointKey::Corner, vec![b / 2.0, l / 2.0]),
            ],
        }
    }

    pub fn governing_point(&self) -> PointKey {
        if self.rigidity == Rigidity::Rigid {
            PointKey::Char
        } else {
            PointKey::Center
        }
    }

    fn point_pair(coords: &[f64]) -> (f64, f64) {
        match coords {
            [x, y, ..] => (*x, *y),
            [x] => (*x, 0.0),
            [] => (0.0, 0.0),
        }
    }

    pub fn influence_at(&self, coords: &[f64], zb: f64) -> f64 {
        let pt = Self::point_pair(coords);
        if let Some(e) = &self.embankment {
            if self.stress_method == StressMethod::TwoToOne {
                return stress::embankment_two_to_one(
                    e.crest,
                    e.height,
                    e.slope_left,
                    e.slope_right,
                    zb,
                );
            }
            return stress::embankment(e.crest, e.height, e.slope_left, e.slope_right, pt.0, zb);
        }
        stress::influence(self.shape, self.b, self.l, pt, zb, self.stress_method)
    }

    pub fn elastic_factor_at(&self, coords: &[f64], h: f64, nu: f64) -> f64 {
        let pt = Self::point_pair(coords);
        if let Some(e) = &self.embankment {
            return stress::embankment_elastic_factor(
                e.crest,
                e.height,
                e.slope_left,
                e.slope_right,
                pt.0,
                h,
                nu,
            );
        }
        stress::elastic_depth_factor(self.shape, self.b, self.l, pt, h, nu)
    }

    pub fn section_influence(&self, x: f64, zb: f64) -> f64 {
        if let Some(e) = &self.embankment {
            if self.stress_method == StressMethod::TwoToOne {
                return stress::embankment_two_to_one(
                    e.crest,
                    e.height,
                    e.slope_left,
                    e.slope_right,
                    zb,
                );
            }
            return stress::embankment(e.crest, e.height, e.slope_left, e.slope_right, x, zb);
        }
        if self.stress_method == StressMethod::TwoToOne {
            return stress::two_to_one(self.shape, self.b, self.l, zb);
        }
        match self.shape {
            Shape::Rectangle | Shape::Embankment => stress::rectangle(self.b, self.l, x, 0.0, zb),
            Shape::Strip => stress::strip(self.b, x, zb),
            Shape::Circle => stress::circle(self.b / 2.0, x.abs(), zb),
        }
    }

    pub fn section_point(&self, x: f64) -> Vec<f64> {
        match self.shape {
            Shape::Rectangle => vec![x, 0.0],
            Shape::Circle => vec![x.abs()],
            Shape::Strip | Shape::Embankment => vec![x],
        }
    }

    #[allow(clippy::type_complexity)]
    fn build_sublayers(&self) -> (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>, Vec<usize>) {
        let mut tops = Vec::new();
        let mut bots = Vec::new();
        let mut mids = Vec::new();
        let mut dzs = Vec::new();
        let mut idxs = Vec::new();
        for (i, layer) in self.profile.layers.iter().enumerate() {
            let top = layer.top.max(self.df);
            let bottom = layer.bottom;
            if bottom <= top + 1e-9 {
                continue;
            }
            let n = (((bottom - top) / self.sublayer) - 1e-9).ceil().max(1.0) as usize;
            let step = (bottom - top) / (n as f64);
            for k in 0..n {
                let t0 = top + (k as f64) * step;
                let t1 = if k + 1 == n {
                    bottom
                } else {
                    top + ((k + 1) as f64) * step
                };
                tops.push(t0);
                bots.push(t1);
                mids.push(0.5 * (t0 + t1));
                dzs.push(t1 - t0);
                idxs.push(i);
            }
        }
        (tops, bots, mids, dzs, idxs)
    }

    pub fn schmertmann_shape(&self) -> (f64, f64, f64) {
        let ratio = match self.shape {
            Shape::Strip => 10.0,
            Shape::Circle => 1.0,
            Shape::Rectangle | Shape::Embankment => (self.l / self.b).clamp(1.0, 10.0),
        };
        let f = (ratio - 1.0) / 9.0;
        let z_peak = self.b * (0.5 + 0.5 * f);
        let z_end = self.b * (2.0 + 2.0 * f);
        let iz0 = 0.1 + 0.1 * f;
        (z_peak, z_end, iz0)
    }

    pub fn schmertmann_iz(zb: f64, iz0: f64, izp: f64, z_peak: f64, z_end: f64) -> f64 {
        if zb <= z_peak {
            iz0 + (izp - iz0) * zb / z_peak
        } else {
            (izp * (z_end - zb) / (z_end - z_peak)).max(0.0)
        }
    }

    fn compute_schmertmann(
        &self,
        q_net: f64,
        sigma_base_eff: f64,
        zb_mid: &[f64],
        dz: &[f64],
        lay: &[usize],
    ) -> SchmertmannResult {
        let (z_peak, z_end, iz0) = self.schmertmann_shape();
        let sigma_peak = self.profile.effective_stress(self.df + z_peak);
        let izp = if sigma_peak > 0.0 {
            0.5 + 0.1 * (q_net / sigma_peak).sqrt()
        } else {
            0.5
        };
        let c1 = (1.0 - 0.5 * sigma_base_eff / q_net).max(0.5);
        let c2 = if self.creep && self.design_life > 0.1 {
            1.0 + 0.2 * (self.design_life / 0.1).log10()
        } else {
            1.0
        };
        let mut s = Vec::with_capacity(zb_mid.len());
        for k in 0..zb_mid.len() {
            let iz = Self::schmertmann_iz(zb_mid[k], iz0, izp, z_peak, z_end);
            let e = self.profile.layers[lay[k]].e_kpa;
            s.push(c1 * c2 * q_net * iz / e * dz[k] * 1000.0);
        }
        SchmertmannResult {
            c1,
            c2,
            izp,
            iz0,
            z_peak,
            z_end,
            sigma_peak,
            s,
        }
    }

    fn elastic_at(&self, ctx: &Context, coords: &[f64]) -> Vec<f64> {
        let n_sub = ctx.zb_mid.len();
        let mut values = vec![0.0; n_sub];
        if ctx.compensated {
            return values;
        }
        for (i, layer) in self.profile.layers.iter().enumerate() {
            let indices: Vec<usize> = ctx
                .lay
                .iter()
                .enumerate()
                .filter_map(|(k, &li)| if li == i { Some(k) } else { None })
                .collect();
            if indices.is_empty() {
                continue;
            }
            let first_k = indices[0];
            let mut prev_factor = self.elastic_factor_at(coords, ctx.zb_top[first_k], layer.nu);
            for k in indices {
                let next_factor = self.elastic_factor_at(coords, ctx.zb_bot[k], layer.nu);
                values[k] = ctx.q_net / layer.e_kpa * (next_factor - prev_factor) * 1000.0;
                prev_factor = next_factor;
            }
        }
        values
    }

    fn settle_at(&self, ctx: &Context, coords: &[f64]) -> PointParts {
        let n_sub = ctx.zb_mid.len();
        let mut dsigma = Vec::with_capacity(n_sub);
        for &zb in &ctx.zb_mid {
            dsigma.push(ctx.q_net * self.influence_at(coords, zb));
        }

        let elastic = self.elastic_at(ctx, coords);
        let mut immediate: Vec<f64> = (0..n_sub)
            .map(|k| if ctx.active[k] { elastic[k] } else { 0.0 })
            .collect();

        if let Some(schm) = &ctx.schm {
            let zone_el: f64 = (0..n_sub)
                .filter(|&k| ctx.zone[k])
                .map(|k| elastic[k])
                .sum();
            let ratio = if ctx.centre_el > 0.0 {
                zone_el / ctx.centre_el
            } else {
                1.0
            };
            for k in 0..n_sub {
                if !ctx.cohesive[k] {
                    immediate[k] = schm.s[k] * ratio;
                }
            }
        }

        let mut consolidation = vec![0.0; n_sub];
        for k in 0..n_sub {
            if ctx.active[k] && ctx.compressible[k] {
                let layer = &self.profile.layers[ctx.lay[k]];
                let strain = cons::primary_strain(
                    ctx.sig_eff[k],
                    dsigma[k],
                    ctx.sig_p[k],
                    layer.cc,
                    layer.cr,
                    layer.e0,
                );
                consolidation[k] = strain * ctx.dz[k] * 1000.0;
            }
        }

        let mut secondary = vec![0.0; n_sub];
        for (mask, creep_strain, oc_factor) in &ctx.creep {
            for k in 0..n_sub {
                if mask[k] && dsigma[k] > 0.0 {
                    let virgin = ctx.sig_eff[k] + dsigma[k] > ctx.sig_p[k];
                    let factor = if virgin { 1.0 } else { *oc_factor };
                    secondary[k] = creep_strain * factor * ctx.dz[k] * 1000.0;
                }
            }
        }

        PointParts {
            dsigma,
            immediate,
            consolidation,
            secondary,
        }
    }

    fn layer_method(&self, layer: &SoilLayer) -> LayerMethod {
        if layer.behaviour == Behaviour::Cohesive {
            LayerMethod::Cohesive
        } else if self.immediate_method == ImmediateMethod::Schmertmann {
            LayerMethod::Schmertmann
        } else {
            LayerMethod::Elastic
        }
    }

    fn build_time_curve(
        &self,
        layer_rows: &[LayerResult],
        lay: &[usize],
        consolidation: &[f64],
        secondary: &[f64],
        s_immediate: f64,
    ) -> TimeCurve {
        let mut t_max = 2.0 * self.design_life;
        for info in layer_rows {
            if info.t_p.is_finite() {
                t_max = t_max.max(2.0 * info.t_p);
            }
        }
        t_max = t_max.max(10.0 * T_MIN);

        let log_min = T_MIN.log10();
        let log_max = t_max.log10();
        let mut t = Vec::with_capacity(TIME_POINTS + 1);
        for i in 0..TIME_POINTS {
            let frac = (i as f64) / ((TIME_POINTS - 1) as f64);
            t.push(10.0_f64.powf(log_min + frac * (log_max - log_min)));
        }
        if !t.iter().any(|&v| (v - self.design_life).abs() <= 1e-12) {
            t.push(self.design_life);
        }
        t.sort_by(|a, b| a.total_cmp(b));

        let mut primary = vec![s_immediate; t.len()];
        let mut creep = vec![0.0; t.len()];
        for info in layer_rows {
            let layer = &self.profile.layers[info.index];
            let s_c: f64 = lay
                .iter()
                .enumerate()
                .filter(|&(_, &li)| li == info.index)
                .map(|(k, _)| consolidation[k])
                .sum();
            if s_c > 0.0 {
                for (ti, &tv) in t.iter().enumerate() {
                    primary[ti] += cons::degree_at(tv, layer.cv, info.h_dr) * s_c;
                }
            }
            let s_s_life: f64 = lay
                .iter()
                .enumerate()
                .filter(|&(_, &li)| li == info.index)
                .map(|(k, _)| secondary[k])
                .sum();
            if s_s_life > 0.0 {
                let life =
                    cons::secondary_strain(self.design_life, info.t_p, layer.calpha, layer.e0);
                if life > 0.0 {
                    for (ti, &tv) in t.iter().enumerate() {
                        let now = cons::secondary_strain(tv, info.t_p, layer.calpha, layer.e0);
                        creep[ti] += s_s_life * now / life;
                    }
                }
            }
        }
        let s: Vec<f64> = primary
            .iter()
            .zip(creep.iter())
            .map(|(p, c)| p + c)
            .collect();
        TimeCurve { t, s, primary }
    }

    pub fn run(&mut self) -> Result<&AnalysisResults, SettleError> {
        self.section_profile = None;
        let (top, bot, mid, dz, lay) = self.build_sublayers();
        let n_sub = mid.len();
        let zb_mid: Vec<f64> = mid.iter().map(|&z| z - self.df).collect();
        let zb_top: Vec<f64> = top.iter().map(|&z| z - self.df).collect();
        let zb_bot: Vec<f64> = bot.iter().map(|&z| z - self.df).collect();
        let cohesive: Vec<bool> = lay
            .iter()
            .map(|&i| self.profile.layers[i].behaviour == Behaviour::Cohesive)
            .collect();

        let sig_v0: Vec<f64> = mid.iter().map(|&z| self.profile.total_stress(z)).collect();
        let u0: Vec<f64> = mid.iter().map(|&z| self.profile.pore_pressure(z)).collect();
        let sig_eff: Vec<f64> = sig_v0.iter().zip(u0.iter()).map(|(t, u)| t - u).collect();
        let sig_p: Vec<f64> = (0..n_sub)
            .map(|k| {
                if cohesive[k] {
                    self.profile.layers[lay[k]].ocr * sig_eff[k]
                } else {
                    f64::NAN
                }
            })
            .collect();

        let sigma_base = self.profile.total_stress(self.df);
        let sigma_base_eff = self.profile.effective_stress(self.df);
        let mut q_net = if self.net_pressure {
            self.q - sigma_base
        } else {
            self.q
        };
        let compensated = q_net <= 0.0;
        if compensated {
            self.warnings.push(Warning::Compensated);
            q_net = 0.0;
        }

        let points = self.points();
        let centre_coords = &points[0].1;
        let centre_dsig: Vec<f64> = zb_mid
            .iter()
            .map(|&zb| self.influence_at(centre_coords, zb) * q_net)
            .collect();

        let mut active = vec![false; n_sub];
        let z_limit = if self.depth_ratio <= 0.0 {
            active.fill(true);
            *bot.last().unwrap_or(&self.df)
        } else {
            let mut last = None;
            for k in 0..n_sub {
                if centre_dsig[k] >= self.depth_ratio * sig_eff[k] {
                    last = Some(k);
                }
            }
            if let Some(last_idx) = last {
                active[..=last_idx].fill(true);
                bot[last_idx]
            } else {
                self.df
            }
        };

        if !compensated && n_sub > 0 && centre_dsig[n_sub - 1] >= 0.1 * sig_eff[n_sub - 1] {
            self.warnings.push(Warning::BelowProfile {
                depth: self.profile.depth,
            });
        }

        let compressible: Vec<bool> = (0..n_sub)
            .map(|k| {
                let l = &self.profile.layers[lay[k]];
                cohesive[k] && (l.cc > 0.0 || l.cr > 0.0)
            })
            .collect();

        let mut layer_rows = Vec::new();
        let mut creep_entries = Vec::new();
        for (i, layer) in self.profile.layers.iter().enumerate() {
            let rows: Vec<usize> = lay
                .iter()
                .enumerate()
                .filter_map(|(k, &li)| if li == i { Some(k) } else { None })
                .collect();
            if rows.is_empty() {
                continue;
            }
            let loaded: f64 = rows.iter().map(|&k| dz[k]).sum();
            let mut info = LayerResult {
                index: i,
                name: layer.name.clone(),
                behaviour: layer.behaviour,
                method: self.layer_method(layer),
                top: top[rows[0]],
                bottom: bot[*rows.last().unwrap()],
                h_dr: f64::NAN,
                cv: layer.cv,
                t50: f64::NAN,
                t90: f64::NAN,
                t_p: f64::NAN,
                immediate: 0.0,
                consolidation: 0.0,
                secondary: 0.0,
            };
            if layer.behaviour == Behaviour::Cohesive {
                let has_c = layer.cc > 0.0 || layer.cr > 0.0;
                if !has_c {
                    self.warnings.push(Warning::NoCc {
                        name: layer.name.clone(),
                    });
                }
                let h_dr = cons::drainage_path(loaded, layer.drainage);
                info.h_dr = h_dr;
                if layer.cv > 0.0 {
                    info.t50 = cons::time_for(0.5, layer.cv, h_dr);
                    info.t90 = cons::time_for(0.9, layer.cv, h_dr);
                    info.t_p = cons::time_for(cons::U_END_OF_PRIMARY, layer.cv, h_dr);
                } else if has_c {
                    self.warnings.push(Warning::NoCv {
                        name: layer.name.clone(),
                    });
                }
                if layer.calpha > 0.0 && !compensated {
                    if info.t_p.is_finite() {
                        let strain = cons::secondary_strain(
                            self.design_life,
                            info.t_p,
                            layer.calpha,
                            layer.e0,
                        );
                        let oc_factor = if layer.cc > 0.0 {
                            layer.cr / layer.cc
                        } else {
                            1.0
                        };
                        let mask: Vec<bool> =
                            (0..n_sub).map(|k| lay[k] == i && active[k]).collect();
                        creep_entries.push((mask, strain, oc_factor));
                    } else {
                        self.warnings.push(Warning::NoTp {
                            name: layer.name.clone(),
                        });
                    }
                }
            }
            layer_rows.push(info);
        }

        let mut ctx = Context {
            zb_top,
            zb_bot,
            zb_mid,
            dz: dz.clone(),
            lay,
            cohesive,
            compressible,
            sig_eff,
            sig_p,
            active,
            q_net,
            compensated,
            schm: None,
            zone: vec![false; n_sub],
            centre_el: 0.0,
            creep: creep_entries,
        };

        let mut schmertmann_res = None;
        if self.immediate_method == ImmediateMethod::Schmertmann && !compensated {
            let schm =
                self.compute_schmertmann(q_net, sigma_base_eff, &ctx.zb_mid, &ctx.dz, &ctx.lay);
            let zone: Vec<bool> = (0..n_sub)
                .map(|k| !ctx.cohesive[k] && ctx.zb_mid[k] < schm.z_end)
                .collect();
            let centre_el_all = self.elastic_at(&ctx, centre_coords);
            let centre_el: f64 = (0..n_sub)
                .filter(|&k| zone[k])
                .map(|k| centre_el_all[k])
                .sum();
            if schm.z_end > self.profile.depth - self.df + 1e-9 {
                self.warnings.push(Warning::SchmertmannZone);
            }
            ctx.zone = zone;
            ctx.centre_el = centre_el;
            ctx.schm = Some(schm.clone());
            schmertmann_res = Some(schm);
        }

        let mut dsig_map = BTreeMap::new();
        let mut imm_map = BTreeMap::new();
        let mut cons_map = BTreeMap::new();
        let mut sec_map = BTreeMap::new();
        let mut point_results = Vec::with_capacity(points.len());

        for (key, coords) in &points {
            let part = self.settle_at(&ctx, coords);
            let s_i: f64 = part.immediate.iter().sum();
            let s_c: f64 = part.consolidation.iter().sum();
            let s_s: f64 = part.secondary.iter().sum();
            dsig_map.insert(*key, part.dsigma);
            imm_map.insert(*key, part.immediate);
            cons_map.insert(*key, part.consolidation);
            sec_map.insert(*key, part.secondary);
            point_results.push(PointSettlement {
                key: *key,
                coords: coords.clone(),
                immediate: s_i,
                consolidation: s_c,
                secondary: s_s,
                total: s_i + s_c + s_s,
            });
        }

        let gov = self.governing_point();
        let gov_imm = &imm_map[&gov];
        let gov_cons = &cons_map[&gov];
        let gov_sec = &sec_map[&gov];
        for info in &mut layer_rows {
            let mut s_i = 0.0;
            let mut s_c = 0.0;
            let mut s_s = 0.0;
            for k in 0..n_sub {
                if ctx.lay[k] == info.index {
                    s_i += gov_imm[k];
                    s_c += gov_cons[k];
                    s_s += gov_sec[k];
                }
            }
            info.immediate = s_i;
            info.consolidation = s_c;
            info.secondary = s_s;
        }

        let gov_point_res = point_results.iter().find(|p| p.key == gov).unwrap().clone();
        let time_curve = self.build_time_curve(
            &layer_rows,
            &ctx.lay,
            gov_cons,
            gov_sec,
            gov_point_res.immediate,
        );
        let at_life = linear_interp(self.design_life, &time_curve.t, &time_curve.s);

        let half = self.b / 2.0;
        let distortion = if self.rigidity == Rigidity::Flexible && self.embankment.is_none() {
            let center_tot = point_results
                .iter()
                .find(|p| p.key == PointKey::Center)
                .map(|p| p.total)
                .unwrap_or(0.0);
            let edge_tot = point_results
                .iter()
                .find(|p| p.key == PointKey::Edge)
                .map(|p| p.total)
                .unwrap_or(0.0);
            let diff = (center_tot - edge_tot).abs();
            Some(if half > 0.0 {
                diff / 1000.0 / half
            } else {
                0.0
            })
        } else {
            None
        };

        let total = gov_point_res.total;
        let total_status = if self.s_allow <= 0.0 {
            CheckStatus::Na
        } else if total <= self.s_allow {
            CheckStatus::Ok
        } else {
            CheckStatus::NotOk
        };
        let dist_allow_val = if self.distortion_allow > 0.0 {
            Some(1.0 / self.distortion_allow)
        } else {
            None
        };
        let dist_status = match (distortion, dist_allow_val) {
            (Some(d), Some(a)) => {
                if d <= a {
                    CheckStatus::Ok
                } else {
                    CheckStatus::NotOk
                }
            }
            _ => CheckStatus::Na,
        };

        let checks = Checks {
            total: TotalCheck {
                actual: total,
                allowable: self.s_allow,
                status: total_status,
            },
            distortion: DistortionCheck {
                actual: distortion,
                allowable: dist_allow_val,
                status: dist_status,
            },
        };

        self.results = Some(AnalysisResults {
            q: self.q,
            q_net,
            sigma_base,
            sigma_base_eff,
            compensated,
            z_limit,
            points: point_results,
            governing: gov,
            total,
            distortion,
            checks,
            layers: layer_rows,
            schmertmann: schmertmann_res,
            time: time_curve,
            at_life,
            sub: SublayerGrid {
                top,
                bot,
                mid,
                dz,
                zb_top: ctx.zb_top,
                zb_bot: ctx.zb_bot,
                zb_mid: ctx.zb_mid,
                layer: ctx.lay,
                sigma_v0: sig_v0,
                u0,
                sigma_eff: ctx.sig_eff,
                sigma_p: ctx.sig_p,
                active: ctx.active,
                dsigma: dsig_map,
                immediate: imm_map,
                consolidation: cons_map,
                secondary: sec_map,
            },
            warnings: self.warnings.clone(),
        });

        Ok(self.results.as_ref().unwrap())
    }

    /// Settlement along the section through the centre (across B), out to ±B.
    #[allow(clippy::unnecessary_unwrap)]
    pub fn compute_settlement_profile(&mut self, n: usize) -> &SettlementProfileCurve {
        if self.section_profile.is_some() {
            return self.section_profile.as_ref().unwrap();
        }
        let res = self
            .results
            .as_ref()
            .expect("call run() before compute_settlement_profile()");
        let n_sub = res.sub.mid.len();
        let cohesive: Vec<bool> = res
            .sub
            .layer
            .iter()
            .map(|&i| self.profile.layers[i].behaviour == Behaviour::Cohesive)
            .collect();
        let compressible: Vec<bool> = (0..n_sub)
            .map(|k| {
                let l = &self.profile.layers[res.sub.layer[k]];
                cohesive[k] && (l.cc > 0.0 || l.cr > 0.0)
            })
            .collect();

        let mut creep_entries = Vec::new();
        for info in &res.layers {
            let layer = &self.profile.layers[info.index];
            if layer.behaviour == Behaviour::Cohesive
                && layer.calpha > 0.0
                && !res.compensated
                && info.t_p.is_finite()
            {
                let strain =
                    cons::secondary_strain(self.design_life, info.t_p, layer.calpha, layer.e0);
                let oc_factor = if layer.cc > 0.0 {
                    layer.cr / layer.cc
                } else {
                    1.0
                };
                let mask: Vec<bool> = (0..n_sub)
                    .map(|k| res.sub.layer[k] == info.index && res.sub.active[k])
                    .collect();
                creep_entries.push((mask, strain, oc_factor));
            }
        }

        let mut zone = vec![false; n_sub];
        if let Some(schm) = &res.schmertmann {
            for k in 0..n_sub {
                zone[k] = !cohesive[k] && res.sub.zb_mid[k] < schm.z_end;
            }
        }
        let mut ctx = Context {
            zb_top: res.sub.zb_top.clone(),
            zb_bot: res.sub.zb_bot.clone(),
            zb_mid: res.sub.zb_mid.clone(),
            dz: res.sub.dz.clone(),
            lay: res.sub.layer.clone(),
            cohesive,
            compressible,
            sig_eff: res.sub.sigma_eff.clone(),
            sig_p: res.sub.sigma_p.clone(),
            active: res.sub.active.clone(),
            q_net: res.q_net,
            compensated: res.compensated,
            schm: res.schmertmann.clone(),
            zone,
            centre_el: 0.0,
            creep: creep_entries,
        };
        if ctx.schm.is_some() {
            let centre_coords = self.points()[0].1.clone();
            let cel = self.elastic_at(&ctx, &centre_coords);
            ctx.centre_el = (0..n_sub).filter(|&k| ctx.zone[k]).map(|k| cel[k]).sum();
        }

        let half = self.b / 2.0;
        let n_pts = n.max(2);
        let mut xs = Vec::with_capacity(n_pts);
        let mut imm = Vec::with_capacity(n_pts);
        let mut cons = Vec::with_capacity(n_pts);
        let mut sec = Vec::with_capacity(n_pts);
        let mut tot = Vec::with_capacity(n_pts);
        for i in 0..n_pts {
            let xi = -2.0 * half + 4.0 * half * (i as f64) / ((n_pts - 1) as f64);
            let parts = self.settle_at(&ctx, &self.section_point(xi));
            let si: f64 = parts.immediate.iter().sum();
            let sc: f64 = parts.consolidation.iter().sum();
            let ss: f64 = parts.secondary.iter().sum();
            xs.push(xi);
            imm.push(si);
            cons.push(sc);
            sec.push(ss);
            tot.push(si + sc + ss);
        }

        self.section_profile = Some(SettlementProfileCurve {
            x: xs,
            immediate: imm,
            consolidation: cons,
            secondary: sec,
            total: tot,
        });
        self.section_profile.as_ref().unwrap()
    }
}

pub fn linear_interp(x: f64, xs: &[f64], ys: &[f64]) -> f64 {
    if xs.is_empty() || ys.is_empty() {
        return f64::NAN;
    }
    if x <= xs[0] {
        return ys[0];
    }
    let last = xs.len() - 1;
    if x >= xs[last] {
        return ys[last];
    }
    let idx = xs.partition_point(|&v| v < x);
    let i0 = idx.saturating_sub(1);
    let i1 = idx.min(last);
    let dx = xs[i1] - xs[i0];
    if dx.abs() <= 1e-18 {
        ys[i0]
    } else {
        ys[i0] + (ys[i1] - ys[i0]) * (x - xs[i0]) / dx
    }
}

//! Configuration types, defaults, and `.settle` JSON persistence.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::i18n::{tr, Lang};

pub const FILE_FORMAT: &str = "slipsurface-settle";
pub const FILE_VERSION: &str = "0.1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    #[default]
    Rectangle,
    Strip,
    Circle,
    Embankment,
}

impl Shape {
    pub const ALL: [Self; 4] = [Self::Rectangle, Self::Strip, Self::Circle, Self::Embankment];

    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Rectangle => "shape_rectangle",
            Self::Strip => "shape_strip",
            Self::Circle => "shape_circle",
            Self::Embankment => "shape_embankment",
        }
    }

    pub fn label(self, lang: Lang) -> &'static str {
        tr(lang, self.i18n_key())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum StressMethod {
    #[default]
    Boussinesq,
    TwoToOne,
}

impl StressMethod {
    pub const ALL: [Self; 2] = [Self::Boussinesq, Self::TwoToOne];

    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Boussinesq => "stress_boussinesq",
            Self::TwoToOne => "stress_two_to_one",
        }
    }

    pub fn label(self, lang: Lang) -> &'static str {
        tr(lang, self.i18n_key())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ImmediateMethod {
    #[default]
    Elastic,
    Schmertmann,
}

impl ImmediateMethod {
    pub const ALL: [Self; 2] = [Self::Elastic, Self::Schmertmann];

    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Elastic => "immediate_elastic",
            Self::Schmertmann => "immediate_schmertmann",
        }
    }

    pub fn label(self, lang: Lang) -> &'static str {
        tr(lang, self.i18n_key())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Rigidity {
    #[default]
    Flexible,
    Rigid,
}

impl Rigidity {
    pub const ALL: [Self; 2] = [Self::Flexible, Self::Rigid];

    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Flexible => "rigidity_flexible",
            Self::Rigid => "rigidity_rigid",
        }
    }

    pub fn label(self, lang: Lang) -> &'static str {
        tr(lang, self.i18n_key())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Behaviour {
    #[default]
    Granular,
    Cohesive,
}

impl Behaviour {
    pub const ALL: [Self; 2] = [Self::Granular, Self::Cohesive];

    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            Self::Granular => tr(lang, "behaviour_granular"),
            Self::Cohesive => tr(lang, "behaviour_cohesive"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Drainage {
    #[default]
    Double,
    Single,
}

impl Drainage {
    pub const ALL: [Self; 2] = [Self::Double, Self::Single];

    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            Self::Double => tr(lang, "drainage_double"),
            Self::Single => tr(lang, "drainage_single"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SamplingMethod {
    Oat,
    #[default]
    Lhs,
    Mc,
}

impl SamplingMethod {
    pub const ALL: [Self; 3] = [Self::Oat, Self::Lhs, Self::Mc];

    pub fn key(self) -> &'static str {
        match self {
            Self::Oat => "method_oat",
            Self::Lhs => "method_lhs",
            Self::Mc => "method_mc",
        }
    }

    pub fn label(self, lang: Lang) -> &'static str {
        tr(lang, self.key())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum VarMode {
    #[default]
    Range,
    Dist,
}

impl VarMode {
    pub const ALL: [Self; 2] = [Self::Range, Self::Dist];

    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            Self::Range => tr(lang, "mode_range"),
            Self::Dist => tr(lang, "mode_dist"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Distribution {
    #[default]
    Normal,
    Lognormal,
    Uniform,
}

impl Distribution {
    pub const ALL: [Self; 3] = [Self::Normal, Self::Lognormal, Self::Uniform];

    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            Self::Normal => tr(lang, "dist_normal"),
            Self::Lognormal => tr(lang, "dist_lognormal"),
            Self::Uniform => tr(lang, "dist_uniform"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectInfo {
    pub title: String,
    pub analyst: String,
}

impl Default for ProjectInfo {
    fn default() -> Self {
        Self {
            title: "Project: Raft on soft clay".to_string(),
            analyst: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FoundationConfig {
    pub shape: Shape,
    #[serde(rename = "B")]
    pub b: f64,
    #[serde(rename = "L")]
    pub l: f64,
    #[serde(rename = "Df")]
    pub df: f64,
    pub q: f64,
    pub net_pressure: bool,
}

impl Default for FoundationConfig {
    fn default() -> Self {
        Self {
            shape: Shape::Rectangle,
            b: 8.0,
            l: 16.0,
            df: 1.5,
            q: 100.0,
            net_pressure: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EmbankmentConfig {
    pub crest: f64,
    pub height: f64,
    pub slope_left: f64,
    pub slope_right: f64,
    pub gamma: f64,
}

impl Default for EmbankmentConfig {
    fn default() -> Self {
        Self {
            crest: 12.0,
            height: 4.0,
            slope_left: 26.57,
            slope_right: 26.57,
            gamma: 20.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GroundwaterConfig {
    pub depth: f64,
    pub gamma_water: f64,
}

impl Default for GroundwaterConfig {
    fn default() -> Self {
        Self {
            depth: 2.0,
            gamma_water: 9.81,
        }
    }
}

fn default_layer_name() -> String {
    "Fill".to_string()
}
fn default_thickness() -> f64 {
    1.5
}
fn default_gamma() -> f64 {
    18.0
}
fn default_gamma_sat() -> f64 {
    19.0
}
fn default_e_mpa() -> f64 {
    10.0
}
fn default_nu() -> f64 {
    0.30
}
fn default_e0() -> f64 {
    0.6
}
fn default_ocr() -> f64 {
    1.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SoilLayerInput {
    #[serde(default = "default_layer_name")]
    pub name: String,
    #[serde(default = "default_thickness")]
    pub thickness: f64,
    #[serde(default)]
    pub behaviour: Behaviour,
    #[serde(default = "default_gamma")]
    pub gamma: f64,
    #[serde(default = "default_gamma_sat")]
    pub gamma_sat: f64,
    #[serde(rename = "E", default = "default_e_mpa")]
    pub e_mpa: f64,
    #[serde(default = "default_nu")]
    pub nu: f64,
    #[serde(rename = "Cc", default)]
    pub cc: f64,
    #[serde(rename = "Cr", default)]
    pub cr: f64,
    #[serde(default = "default_e0")]
    pub e0: f64,
    #[serde(rename = "OCR", default = "default_ocr")]
    pub ocr: f64,
    #[serde(default)]
    pub cv: f64,
    #[serde(rename = "Calpha", default)]
    pub calpha: f64,
    #[serde(default)]
    pub drainage: Drainage,
}

impl Default for SoilLayerInput {
    fn default() -> Self {
        Self {
            name: "Layer".to_string(),
            thickness: 3.0,
            behaviour: Behaviour::Granular,
            gamma: 18.5,
            gamma_sat: 20.0,
            e_mpa: 25.0,
            nu: 0.30,
            cc: 0.0,
            cr: 0.0,
            e0: 0.6,
            ocr: 1.0,
            cv: 0.0,
            calpha: 0.0,
            drainage: Drainage::Double,
        }
    }
}

impl SoilLayerInput {
    pub fn granular_preset(name: String) -> Self {
        Self {
            name,
            thickness: 3.0,
            behaviour: Behaviour::Granular,
            gamma: 18.5,
            gamma_sat: 20.0,
            e_mpa: 25.0,
            nu: 0.30,
            cc: 0.0,
            cr: 0.0,
            e0: 0.60,
            ocr: 1.0,
            cv: 0.0,
            calpha: 0.0,
            drainage: Drainage::Double,
        }
    }

    pub fn cohesive_preset(name: String) -> Self {
        Self {
            name,
            thickness: 4.0,
            behaviour: Behaviour::Cohesive,
            gamma: 17.5,
            gamma_sat: 18.0,
            e_mpa: 8.0,
            nu: 0.50,
            cc: 0.30,
            cr: 0.05,
            e0: 1.00,
            ocr: 1.2,
            cv: 1.5,
            calpha: 0.008,
            drainage: Drainage::Double,
        }
    }
}

pub fn default_soil_profile() -> Vec<SoilLayerInput> {
    vec![
        SoilLayerInput {
            name: "Fill".to_string(),
            thickness: 1.5,
            behaviour: Behaviour::Granular,
            gamma: 18.0,
            gamma_sat: 19.0,
            e_mpa: 10.0,
            nu: 0.30,
            cc: 0.0,
            cr: 0.0,
            e0: 0.6,
            ocr: 1.0,
            cv: 0.0,
            calpha: 0.0,
            drainage: Drainage::Double,
        },
        SoilLayerInput {
            name: "Medium dense sand".to_string(),
            thickness: 3.5,
            behaviour: Behaviour::Granular,
            gamma: 18.5,
            gamma_sat: 20.0,
            e_mpa: 25.0,
            nu: 0.30,
            cc: 0.0,
            cr: 0.0,
            e0: 0.6,
            ocr: 1.0,
            cv: 0.0,
            calpha: 0.0,
            drainage: Drainage::Double,
        },
        SoilLayerInput {
            name: "Soft clay".to_string(),
            thickness: 6.0,
            behaviour: Behaviour::Cohesive,
            gamma: 17.0,
            gamma_sat: 17.5,
            e_mpa: 6.0,
            nu: 0.50,
            cc: 0.32,
            cr: 0.05,
            e0: 1.05,
            ocr: 1.3,
            cv: 1.5,
            calpha: 0.010,
            drainage: Drainage::Double,
        },
        SoilLayerInput {
            name: "Dense sand".to_string(),
            thickness: 10.0,
            behaviour: Behaviour::Granular,
            gamma: 19.5,
            gamma_sat: 21.0,
            e_mpa: 60.0,
            nu: 0.30,
            cc: 0.0,
            cr: 0.0,
            e0: 0.5,
            ocr: 1.0,
            cv: 0.0,
            calpha: 0.0,
            drainage: Drainage::Double,
        },
    ]
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OptionsConfig {
    pub stress_method: StressMethod,
    pub immediate_method: ImmediateMethod,
    pub rigidity: Rigidity,
    pub sublayer: f64,
    pub depth_ratio: f64,
    pub design_life: f64,
    pub creep: bool,
}

impl Default for OptionsConfig {
    fn default() -> Self {
        Self {
            stress_method: StressMethod::Boussinesq,
            immediate_method: ImmediateMethod::Elastic,
            rigidity: Rigidity::Flexible,
            sublayer: 0.25,
            depth_ratio: 0.10,
            design_life: 50.0,
            creep: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CriteriaConfig {
    pub s_allow: f64,
    pub distortion_allow: f64,
}

impl Default for CriteriaConfig {
    fn default() -> Self {
        Self {
            s_allow: 150.0,
            distortion_allow: 500.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectConfig {
    pub project_info: ProjectInfo,
    pub foundation: FoundationConfig,
    pub embankment: EmbankmentConfig,
    pub groundwater: GroundwaterConfig,
    pub soil_profile: Vec<SoilLayerInput>,
    pub options: OptionsConfig,
    pub criteria: CriteriaConfig,
}

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            project_info: ProjectInfo::default(),
            foundation: FoundationConfig::default(),
            embankment: EmbankmentConfig::default(),
            groundwater: GroundwaterConfig::default(),
            soil_profile: default_soil_profile(),
            options: OptionsConfig::default(),
            criteria: CriteriaConfig::default(),
        }
    }
}

fn default_n_points() -> usize {
    5
}
fn default_cov() -> f64 {
    0.10
}
fn default_max() -> f64 {
    1.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudyVariableSpec {
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub mode: VarMode,
    #[serde(default)]
    pub min: f64,
    #[serde(default = "default_max")]
    pub max: f64,
    #[serde(default)]
    pub dist: Distribution,
    #[serde(default)]
    pub mean: f64,
    #[serde(default = "default_cov")]
    pub cov: f64,
    #[serde(default = "default_n_points")]
    pub n_points: usize,
}

impl Default for StudyVariableSpec {
    fn default() -> Self {
        Self {
            path: "foundation.q".to_string(),
            label: "Foundation · q".to_string(),
            mode: VarMode::Dist,
            min: 80.0,
            max: 120.0,
            dist: Distribution::Normal,
            mean: 100.0,
            cov: 0.10,
            n_points: 5,
        }
    }
}

fn default_study_n() -> usize {
    500
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StudySpec {
    pub method: SamplingMethod,
    pub n: usize,
    pub seed: u64,
    pub variables: Vec<StudyVariableSpec>,
}

impl Default for StudySpec {
    fn default() -> Self {
        Self {
            method: SamplingMethod::Lhs,
            n: default_study_n(),
            seed: 0,
            variables: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectFile {
    pub format: String,
    pub version: String,
    #[serde(flatten)]
    pub config: ProjectConfig,
    #[serde(default)]
    pub study: StudySpec,
}

impl Default for ProjectFile {
    fn default() -> Self {
        Self {
            format: FILE_FORMAT.to_string(),
            version: FILE_VERSION.to_string(),
            config: ProjectConfig::default(),
            study: StudySpec::default(),
        }
    }
}

#[derive(Debug, Deserialize)]
struct RawProjectFile {
    format: Option<String>,
    version: Option<String>,
    #[serde(default)]
    project_info: ProjectInfo,
    #[serde(default)]
    foundation: FoundationConfig,
    #[serde(default)]
    embankment: EmbankmentConfig,
    #[serde(default)]
    groundwater: GroundwaterConfig,
    soil_profile: Option<Vec<SoilLayerInput>>,
    #[serde(default)]
    options: OptionsConfig,
    #[serde(default)]
    criteria: CriteriaConfig,
    #[serde(default)]
    study: StudySpec,
}

impl ProjectFile {
    pub fn new(config: ProjectConfig, study: StudySpec) -> Self {
        Self {
            format: FILE_FORMAT.to_string(),
            version: FILE_VERSION.to_string(),
            config,
            study,
        }
    }

    pub fn load_from_str(contents: &str) -> Result<Self, String> {
        let raw: RawProjectFile =
            serde_json::from_str(contents).map_err(|e| format!("Invalid JSON: {e}"))?;
        if let Some(fmt) = raw.format.as_deref() {
            if fmt != FILE_FORMAT {
                return Err(format!("Not a valid .settle project file (format: {fmt})"));
            }
        }
        let soil_profile = match raw.soil_profile {
            Some(v) => v,
            None => default_soil_profile(),
        };
        Ok(Self {
            format: raw.format.unwrap_or_else(|| FILE_FORMAT.to_string()),
            version: raw.version.unwrap_or_else(|| FILE_VERSION.to_string()),
            config: ProjectConfig {
                project_info: raw.project_info,
                foundation: raw.foundation,
                embankment: raw.embankment,
                groundwater: raw.groundwater,
                soil_profile,
                options: raw.options,
                criteria: raw.criteria,
            },
            study: raw.study,
        })
    }

    pub fn load_from_path(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
        Self::load_from_str(&text)
    }

    pub fn to_pretty_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self).map_err(|e| format!("Serialization error: {e}"))
    }

    pub fn save_to_path(&self, path: &Path) -> Result<(), String> {
        let json = self.to_pretty_json()?;
        std::fs::write(path, json).map_err(|e| format!("Failed to write {}: {e}", path.display()))
    }
}

pub fn example_study_variables(cfg: &ProjectConfig) -> Vec<StudyVariableSpec> {
    let mut vars = vec![StudyVariableSpec {
        path: "foundation.q".to_string(),
        label: "Foundation · q".to_string(),
        mode: VarMode::Dist,
        min: cfg.foundation.q * 0.8,
        max: cfg.foundation.q * 1.2,
        dist: Distribution::Normal,
        mean: cfg.foundation.q,
        cov: 0.10,
        n_points: 5,
    }];
    if let Some((idx, layer)) = cfg
        .soil_profile
        .iter()
        .enumerate()
        .find(|(_, l)| l.behaviour == Behaviour::Cohesive && l.cc > 0.0)
    {
        vars.push(StudyVariableSpec {
            path: format!("soil_profile.{idx}.Cc"),
            label: format!("{} · Cc", layer.name),
            mode: VarMode::Dist,
            min: layer.cc * 0.75,
            max: layer.cc * 1.25,
            dist: Distribution::Lognormal,
            mean: layer.cc,
            cov: 0.25,
            n_points: 5,
        });
    }
    vars
}

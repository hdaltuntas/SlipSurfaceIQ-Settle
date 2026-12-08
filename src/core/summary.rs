//! Summary KPI cards, formatted text output, and status-bar headline.

use crate::i18n::{format_duration, tr, Lang};

use super::config::Behaviour;
use super::engine::{AnalysisResults, CheckStatus, SettlementAnalysis};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardState {
    Neutral,
    Ok,
    Bad,
    Na,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SummaryCard {
    pub key: &'static str,
    pub title: String,
    pub value: String,
    pub sub: String,
    pub state: CardState,
}

pub fn distortion_text(value: Option<f64>) -> String {
    match value {
        None => "—".to_string(),
        Some(v) if v <= 0.0 => "0".to_string(),
        Some(v) => format_with_commas((1.0 / v).round() as i64),
    }
}

fn format_with_commas(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3 + 3);
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    let rev: String = out.chars().rev().collect();
    if n < 0 {
        format!("1/-{rev}")
    } else {
        format!("1/{rev}")
    }
}

pub fn longest_t90(res: &AnalysisResults) -> f64 {
    res.layers
        .iter()
        .filter(|info| info.t90.is_finite())
        .map(|info| info.t90)
        .fold(
            f64::NAN,
            |acc, v| if acc.is_finite() { acc.max(v) } else { v },
        )
}

pub fn cards(analysis: &SettlementAnalysis, lang: Lang) -> Vec<SummaryCard> {
    let res = analysis
        .results
        .as_ref()
        .expect("analysis must be run first");
    let gov = res
        .points
        .iter()
        .find(|p| p.key == res.governing)
        .expect("governing point missing");
    let life = analysis.design_life;
    let t90 = longest_t90(res);

    let sec_title = match lang {
        Lang::En => format!("Secondary ({life} yr)"),
        Lang::Tr => format!("İkincil ({life} yıl)"),
    };
    let at_life_sub = match lang {
        Lang::En => format!("After {life} years: {:.1} mm", res.at_life),
        Lang::Tr => format!("{life} yıl sonunda: {:.1} mm", res.at_life),
    };

    let dist_sub = if res.distortion.is_some() {
        String::new()
    } else if analysis.embankment.is_some() {
        tr(lang, "card_dist_emb").to_string()
    } else {
        tr(lang, "rigidity_rigid").to_string()
    };

    let status_state = |s: CheckStatus| match s {
        CheckStatus::Ok => CardState::Ok,
        CheckStatus::NotOk => CardState::Bad,
        CheckStatus::Na => CardState::Na,
    };

    let c_tot = &res.checks.total;
    let c_dist = &res.checks.distortion;

    vec![
        SummaryCard {
            key: "total",
            title: tr(lang, "card_total").to_string(),
            value: format!("{:.1} mm", gov.total),
            sub: res.governing.label(lang).to_string(),
            state: CardState::Neutral,
        },
        SummaryCard {
            key: "immediate",
            title: tr(lang, "card_immediate").to_string(),
            value: format!("{:.1} mm", gov.immediate),
            sub: String::new(),
            state: CardState::Neutral,
        },
        SummaryCard {
            key: "consolidation",
            title: tr(lang, "card_consolidation").to_string(),
            value: format!("{:.1} mm", gov.consolidation),
            sub: String::new(),
            state: CardState::Neutral,
        },
        SummaryCard {
            key: "secondary",
            title: sec_title,
            value: format!("{:.1} mm", gov.secondary),
            sub: String::new(),
            state: CardState::Neutral,
        },
        SummaryCard {
            key: "time",
            title: tr(lang, "card_time").to_string(),
            value: format_duration(lang, t90),
            sub: at_life_sub,
            state: if t90.is_finite() {
                CardState::Neutral
            } else {
                CardState::Na
            },
        },
        SummaryCard {
            key: "distortion",
            title: tr(lang, "card_distortion").to_string(),
            value: distortion_text(res.distortion),
            sub: dist_sub,
            state: if res.distortion.is_some() {
                CardState::Neutral
            } else {
                CardState::Na
            },
        },
        SummaryCard {
            key: "check_total",
            title: tr(lang, "card_check_total").to_string(),
            value: c_tot.status.short_text(lang).to_string(),
            sub: if c_tot.status != CheckStatus::Na {
                format!("{:.1} / {:.1} mm", c_tot.actual, c_tot.allowable)
            } else {
                String::new()
            },
            state: status_state(c_tot.status),
        },
        SummaryCard {
            key: "check_dist",
            title: tr(lang, "card_check_dist").to_string(),
            value: c_dist.status.short_text(lang).to_string(),
            sub: if c_dist.status != CheckStatus::Na {
                format!(
                    "{} / {}",
                    distortion_text(c_dist.actual),
                    distortion_text(c_dist.allowable)
                )
            } else {
                String::new()
            },
            state: status_state(c_dist.status),
        },
    ]
}

fn row_line(first: &str, values: &[String]) -> String {
    let mut out = format!("  {first:<30}");
    for v in values {
        out.push_str(&format!("{v:>12}"));
    }
    out
}

pub fn results_text(analysis: &SettlementAnalysis, lang: Lang) -> String {
    let res = analysis
        .results
        .as_ref()
        .expect("analysis must be run first");
    let mut lines = vec![tr(lang, "res_title").to_string(), "-".repeat(78)];

    if let Some(e) = &analysis.embankment {
        match lang {
            Lang::En => {
                lines.push(format!(
                    "Embankment: crest {:.2} m, height {:.2} m, slopes {:.1}° / {:.1}°, γ = {:.1} kN/m³, base width {:.2} m",
                    e.crest, e.height, e.slope_left, e.slope_right, e.gamma, analysis.b
                ));
                lines.push(format!(
                    "Fill load q = γ·H = {:.1} kPa under the crest",
                    res.q
                ));
            }
            Lang::Tr => {
                lines.push(format!(
                    "Dolgu: tepe {:.2} m, yükseklik {:.2} m, şevler {:.1}° / {:.1}°, γ = {:.1} kN/m³, taban genişliği {:.2} m",
                    e.crest, e.height, e.slope_left, e.slope_right, e.gamma, analysis.b
                ));
                lines.push(format!(
                    "Dolgu yükü q = γ·H = {:.1} kPa (tepe altında)",
                    res.q
                ));
            }
        }
    } else {
        let l_part = if analysis.shape == super::config::Shape::Rectangle {
            format!(", L = {:.2} m", analysis.l)
        } else {
            String::new()
        };
        let shape_lbl = analysis.shape.label(lang);
        let rig_lbl = analysis.rigidity.label(lang);
        match lang {
            Lang::En => {
                lines.push(format!(
                    "Foundation: {shape_lbl}, B = {:.2} m{l_part}, Df = {:.2} m, {rig_lbl}",
                    analysis.b, analysis.df
                ));
                lines.push(format!(
                    "Gross pressure q = {:.1} kPa; overburden at the base σv0 = {:.1} kPa; net pressure q_net = {:.1} kPa",
                    res.q, res.sigma_base, res.q_net
                ));
            }
            Lang::Tr => {
                lines.push(format!(
                    "Temel: {shape_lbl}, B = {:.2} m{l_part}, Df = {:.2} m, {rig_lbl}",
                    analysis.b, analysis.df
                ));
                lines.push(format!(
                    "Brüt basınç q = {:.1} kPa; taban seviyesinde örtü yükü σv0 = {:.1} kPa; net basınç q_net = {:.1} kPa",
                    res.q, res.sigma_base, res.q_net
                ));
            }
        }
    }

    let stress_lbl = analysis.stress_method.label(lang);
    let imm_lbl = analysis.immediate_method.label(lang);
    match lang {
        Lang::En => {
            lines.push(format!(
                "Stress distribution: {stress_lbl}; immediate settlement: {imm_lbl}"
            ));
            lines.push(format!(
                "Influence depth: {:.2} m below ground ({:.2} m below the base)",
                res.z_limit,
                res.z_limit - analysis.df
            ));
        }
        Lang::Tr => {
            lines.push(format!(
                "Gerilme dağılımı: {stress_lbl}; ani oturma: {imm_lbl}"
            ));
            lines.push(format!(
                "Etki derinliği: zeminden {:.2} m (taban altında {:.2} m)",
                res.z_limit,
                res.z_limit - analysis.df
            ));
        }
    }
    if res.compensated {
        lines.push(tr(lang, "res_compensated").to_string());
    }

    let heads = vec![
        tr(lang, "head_immediate").to_string(),
        tr(lang, "head_consolidation").to_string(),
        tr(lang, "head_secondary").to_string(),
        tr(lang, "head_total").to_string(),
    ];
    lines.push(String::new());
    lines.push(tr(lang, "res_points_title").to_string());
    lines.push(row_line(tr(lang, "head_point"), &heads));
    for p in &res.points {
        lines.push(row_line(
            p.key.label(lang),
            &[
                format!("{:.1}", p.immediate),
                format!("{:.1}", p.consolidation),
                format!("{:.1}", p.secondary),
                format!("{:.1}", p.total),
            ],
        ));
    }

    let gov_low = res.governing.label(lang).to_lowercase();
    lines.push(String::new());
    match lang {
        Lang::En => lines.push(format!("Settlement by layer, {gov_low} (mm)")),
        Lang::Tr => lines.push(format!("Tabakalara göre oturma, {gov_low} (mm)")),
    }
    lines.push(row_line(tr(lang, "head_layer"), &heads));
    for info in &res.layers {
        let tot = info.immediate + info.consolidation + info.secondary;
        let short_name: String = info.name.chars().take(30).collect();
        lines.push(row_line(
            &short_name,
            &[
                format!("{:.1}", info.immediate),
                format!("{:.1}", info.consolidation),
                format!("{:.1}", info.secondary),
                format!("{tot:.1}"),
            ],
        ));
    }

    if let Some(schm) = &res.schmertmann {
        lines.push(String::new());
        match lang {
            Lang::En => lines.push(format!(
                "Schmertmann: C1 = {:.3}, C2 = {:.3}, Izp = {:.3} at {:.2} m, influence zone to {:.2} m below the base",
                schm.c1, schm.c2, schm.izp, schm.z_peak, schm.z_end
            )),
            Lang::Tr => lines.push(format!(
                "Schmertmann: C1 = {:.3}, C2 = {:.3}, Izp = {:.3} ({:.2} m'de), etki bölgesi taban altında {:.2} m'ye kadar",
                schm.c1, schm.c2, schm.izp, schm.z_peak, schm.z_end
            )),
        }
    }

    let clays: Vec<_> = res
        .layers
        .iter()
        .filter(|l| l.behaviour == Behaviour::Cohesive)
        .collect();
    if !clays.is_empty() {
        lines.push(String::new());
        lines.push(tr(lang, "res_time_title").to_string());
        for info in clays {
            let t50 = format_duration(lang, info.t50);
            let t90 = format_duration(lang, info.t90);
            match lang {
                Lang::En => lines.push(format!(
                    "  {}: H_dr = {:.2} m, cv = {:.2} m²/yr, t50 = {t50}, t90 = {t90}",
                    info.name, info.h_dr, info.cv
                )),
                Lang::Tr => lines.push(format!(
                    "  {}: H_dr = {:.2} m, cv = {:.2} m²/yıl, t50 = {t50}, t90 = {t90}",
                    info.name, info.h_dr, info.cv
                )),
            }
        }
    }
    match lang {
        Lang::En => lines.push(format!(
            "  Settlement after {} years: {:.1} mm",
            analysis.design_life, res.at_life
        )),
        Lang::Tr => lines.push(format!(
            "  {} yıl sonundaki oturma: {:.1} mm",
            analysis.design_life, res.at_life
        )),
    }

    lines.push(String::new());
    lines.push(tr(lang, "res_checks_title").to_string());
    let ct = &res.checks.total;
    if ct.status != CheckStatus::Na {
        let st = ct.status.short_text(lang);
        match lang {
            Lang::En => lines.push(format!(
                "  Total settlement {:.1} mm, allowable {:.1} mm: {st}",
                ct.actual, ct.allowable
            )),
            Lang::Tr => lines.push(format!(
                "  Toplam oturma {:.1} mm, izin verilen {:.1} mm: {st}",
                ct.actual, ct.allowable
            )),
        }
    }
    let cd = &res.checks.distortion;
    if cd.status != CheckStatus::Na {
        let st = cd.status.short_text(lang);
        let x = distortion_text(cd.actual);
        let a = distortion_text(cd.allowable);
        match lang {
            Lang::En => lines.push(format!("  Angular distortion {x}, allowable {a}: {st}")),
            Lang::Tr => lines.push(format!("  Açısal distorsiyon {x}, izin verilen {a}: {st}")),
        }
    }
    if analysis.embankment.is_some() {
        lines.push(format!("  {}", tr(lang, "res_emb_dist")));
    } else if analysis.rigidity == super::config::Rigidity::Rigid {
        lines.push(format!("  {}", tr(lang, "res_rigid")));
    }

    if !res.warnings.is_empty() {
        lines.push(String::new());
        lines.push(tr(lang, "warnings_title").to_string());
        for w in &res.warnings {
            lines.push(format!("  • {}", w.text(lang)));
        }
    }

    lines.join("\n")
}

pub fn headline(analysis: &SettlementAnalysis, lang: Lang) -> String {
    let res = analysis
        .results
        .as_ref()
        .expect("analysis must be run first");
    let status = res.checks.total.status.short_text(lang);
    format!(
        "s = {:.1} mm · t90 = {} · {}: {status}",
        res.total,
        format_duration(lang, longest_t90(res)),
        tr(lang, "card_check_total")
    )
}

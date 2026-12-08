//! Interactive `egui_plot` engineering charts for settlement analysis and parametric studies.

use std::collections::BTreeMap;

use egui::{Align2, Color32, RichText, Stroke, Ui};
use egui_plot::{
    Bar, BarChart, CoordinatesFormatter, Corner, GridMark, HLine, Legend, Line, LineStyle,
    MarkerShape, Plot, PlotBounds, PlotPoint, Points, Polygon, Text, VLine,
};

use crate::core::config::Behaviour;
use crate::core::engine::{AnalysisResults, SettlementAnalysis, PROFILE_POINTS};
use crate::core::stress;
use crate::core::study::{Study, StudyOutput, StudyView};
use crate::i18n::{tr, Lang};

use super::theme::{
    self, ACCENT, BAD, COLOR_ALLOW, COLOR_CONS, COLOR_IMM, COLOR_IZ, COLOR_SEC, COLOR_SIGMA_EFF,
    COLOR_SIGMA_P, COLOR_TOTAL, COLOR_WATER, FILL_COHESIVE, FILL_EMBANKMENT, FILL_FOUNDATION,
    FILL_GRANULAR, OK, SERIES_PALETTE, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, WARN,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AnalysisPlotKind {
    #[default]
    Schematic,
    Stress,
    Influence,
    SettlementDepth,
    Time,
    Points,
    Profile,
}

impl AnalysisPlotKind {
    pub const ALL: [Self; 7] = [
        Self::Schematic,
        Self::Stress,
        Self::Influence,
        Self::SettlementDepth,
        Self::Time,
        Self::Points,
        Self::Profile,
    ];

    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Schematic => "fig_schematic",
            Self::Stress => "fig_stress",
            Self::Influence => "fig_influence",
            Self::SettlementDepth => "fig_settlement_depth",
            Self::Time => "fig_time",
            Self::Points => "fig_points",
            Self::Profile => "fig_profile",
        }
    }

    pub fn label(self, lang: Lang) -> &'static str {
        tr(lang, self.i18n_key())
    }
}

pub fn show_analysis_plot(
    ui: &mut Ui,
    analysis: &mut SettlementAnalysis,
    kind: AnalysisPlotKind,
    lang: Lang,
    reset_view: bool,
) {
    if kind == AnalysisPlotKind::Profile && analysis.section_profile.is_none() {
        analysis.compute_settlement_profile(PROFILE_POINTS);
    }
    let Some(res) = analysis.results.as_ref() else {
        return;
    };

    match kind {
        AnalysisPlotKind::Schematic => plot_schematic(ui, analysis, res, lang, reset_view),
        AnalysisPlotKind::Stress => plot_stress(ui, analysis, res, lang, reset_view),
        AnalysisPlotKind::Influence => plot_influence(ui, analysis, res, lang, reset_view),
        AnalysisPlotKind::SettlementDepth => {
            plot_settlement_depth(ui, analysis, res, lang, reset_view)
        }
        AnalysisPlotKind::Time => plot_time(ui, analysis, res, lang, reset_view),
        AnalysisPlotKind::Points => plot_points(ui, analysis, res, lang, reset_view),
        AnalysisPlotKind::Profile => plot_profile(ui, analysis, res, lang, reset_view),
    }
}

fn base_legend() -> Legend {
    Legend::default()
        .background_alpha(0.85)
        .position(Corner::RightTop)
}

fn apply_reset<'a>(mut plot: Plot<'a>, reset: bool) -> Plot<'a> {
    if reset {
        plot = plot.reset();
    }
    plot
}

fn plot_schematic(
    ui: &mut Ui,
    analysis: &SettlementAnalysis,
    res: &AnalysisResults,
    lang: Lang,
    reset_view: bool,
) {
    let half_w = if let Some(e) = &analysis.embankment {
        e.crest * 0.5 + e.run_left.max(e.run_right) + 4.0
    } else {
        (analysis.b * 2.0).max(4.0)
    };
    let max_depth = analysis.profile.depth.max(res.z_limit + 1.0);
    let top_elev = analysis
        .embankment
        .as_ref()
        .map_or(0.0, |e| -e.height - 0.8);

    // Precompute marching-squares stress bulb isobars (Δσ / q_net) on section grid.
    let nx = 56usize;
    let nz = 48usize;
    let z_start = analysis.df.max(0.0);
    let z_end =
        (res.z_limit * 1.25).clamp(z_start + 1.0, analysis.profile.depth.max(z_start + 1.0));
    let xs: Vec<f64> = (0..nx)
        .map(|i| -half_w + 2.0 * half_w * (i as f64) / ((nx - 1) as f64))
        .collect();
    let zs: Vec<f64> = (0..nz)
        .map(|j| z_start + (z_end - z_start) * (j as f64) / ((nz - 1) as f64))
        .collect();
    let mut grid = vec![0.0; nx * nz];
    for (ix, &x) in xs.iter().enumerate() {
        for (iz, &z) in zs.iter().enumerate() {
            grid[ix * nz + iz] = analysis.section_influence(x, z - analysis.df);
        }
    }

    let levels = [
        (0.5, Color32::from_rgb(0xE6, 0x94, 0x9D)),
        (0.3, Color32::from_rgb(0xEB, 0xCB, 0x8B)),
        (0.2, Color32::from_rgb(0x8F, 0xC9, 0xC3)),
        (0.1, Color32::from_rgb(0x88, 0xC0, 0xD0)),
    ];

    let mut plot = Plot::new("plot_schematic")
        .invert_y(true)
        .data_aspect(1.0)
        .x_axis_label(tr(lang, "ax_x"))
        .y_axis_label(tr(lang, "ax_depth"))
        .legend(base_legend())
        .default_x_bounds(-half_w, half_w)
        .default_y_bounds(top_elev, max_depth);
    plot = apply_reset(plot, reset_view);

    plot.show(ui, |plot_ui| {
        // Soil layers background bands
        for (idx, layer) in analysis.profile.layers.iter().enumerate() {
            let fill = if layer.behaviour == Behaviour::Cohesive {
                FILL_COHESIVE
            } else {
                FILL_GRANULAR
            };
            let poly = Polygon::new(
                if idx == 0 {
                    lang.pick("Soil strata", "Zemin tabakaları")
                } else {
                    ""
                },
                vec![
                    [-half_w, layer.top],
                    [half_w, layer.top],
                    [half_w, layer.bottom],
                    [-half_w, layer.bottom],
                ],
            )
            .fill_color(fill)
            .stroke(Stroke::new(0.8, Color32::from_rgb(0x52, 0x60, 0x72)));
            plot_ui.polygon(poly);

            let z_mid = 0.5 * (layer.top + layer.bottom);
            plot_ui.text(
                Text::new(
                    "",
                    PlotPoint::new(-half_w + 0.4, z_mid),
                    RichText::new(format!("{} ({:.1} m)", layer.name, layer.thickness))
                        .size(11.0)
                        .color(TEXT_SECONDARY),
                )
                .anchor(Align2::LEFT_CENTER),
            );
        }

        // Ground surface line z = 0
        plot_ui.hline(HLine::new("", 0.0).stroke(Stroke::new(1.2, TEXT_SECONDARY)));

        // Water table
        let zw = analysis.profile.zw;
        if zw >= 0.0 && zw <= max_depth {
            plot_ui.hline(
                HLine::new(tr(lang, "lg_water"), zw)
                    .stroke(Stroke::new(1.5, COLOR_WATER))
                    .style(LineStyle::dashed_dense()),
            );
        }

        // Influence depth z_limit
        plot_ui.hline(
            HLine::new(tr(lang, "lg_zlimit"), res.z_limit)
                .stroke(Stroke::new(1.5, WARN))
                .style(LineStyle::dashed_loose()),
        );

        // Stress bulb contours (Δσ / q_net)
        let mut first_isobar = true;
        for &(lvl, color) in &levels {
            let polylines = stress::contour_polylines(&xs, &zs, &grid, lvl);
            for pts in polylines {
                let name = if first_isobar {
                    first_isobar = false;
                    tr(lang, "lg_isobar").to_string()
                } else {
                    String::new()
                };
                if let Some(deepest) = pts.iter().max_by(|a, b| a[1].total_cmp(&b[1])).copied() {
                    plot_ui.text(
                        Text::new(
                            "",
                            PlotPoint::new(deepest[0], deepest[1] + 0.25),
                            RichText::new(format!("{lvl:.1}")).size(10.0).color(color),
                        )
                        .anchor(Align2::CENTER_TOP),
                    );
                }
                plot_ui.line(Line::new(name, pts).color(color).width(1.6));
            }
        }

        // Foundation / Embankment outline
        if let Some(e) = &analysis.embankment {
            let x_l_toe = -(e.crest * 0.5 + e.run_left);
            let x_l_sh = -(e.crest * 0.5);
            let x_r_sh = e.crest * 0.5;
            let x_r_toe = e.crest * 0.5 + e.run_right;
            plot_ui.polygon(
                Polygon::new(
                    tr(lang, "grp_embankment"),
                    vec![
                        [x_l_toe, 0.0],
                        [x_l_sh, -e.height],
                        [x_r_sh, -e.height],
                        [x_r_toe, 0.0],
                    ],
                )
                .fill_color(FILL_EMBANKMENT)
                .stroke(Stroke::new(2.0, WARN)),
            );
        } else {
            let hb = analysis.b * 0.5;
            let top_y = (analysis.df - 0.55).max(-0.6);
            plot_ui.polygon(
                Polygon::new(
                    tr(lang, "grp_foundation"),
                    vec![
                        [-hb, top_y],
                        [hb, top_y],
                        [hb, analysis.df],
                        [-hb, analysis.df],
                    ],
                )
                .fill_color(FILL_FOUNDATION)
                .stroke(Stroke::new(2.0, ACCENT)),
            );
            plot_ui.text(
                Text::new(
                    "",
                    PlotPoint::new(0.0, analysis.df - 0.12),
                    RichText::new(format!("q = {:.0} kPa", analysis.q))
                        .font(theme::bold_font(11.0))
                        .color(ACCENT),
                )
                .anchor(Align2::CENTER_BOTTOM),
            );
        }
    });
}

fn plot_stress(
    ui: &mut Ui,
    analysis: &SettlementAnalysis,
    res: &AnalysisResults,
    lang: Lang,
    reset_view: bool,
) {
    let sub = &res.sub;
    let gov_ds = sub
        .dsigma
        .get(&res.governing)
        .or_else(|| sub.dsigma.values().next());

    let pts_eff: Vec<[f64; 2]> = sub
        .mid
        .iter()
        .zip(sub.sigma_eff.iter())
        .map(|(&z, &s)| [s, z])
        .collect();

    let pts_final: Vec<[f64; 2]> = if let Some(ds) = gov_ds {
        sub.mid
            .iter()
            .zip(sub.sigma_eff.iter())
            .zip(ds.iter())
            .map(|((&z, &sv), &d)| [sv + d, z])
            .collect()
    } else {
        Vec::new()
    };

    let pts_p: Vec<[f64; 2]> = sub
        .mid
        .iter()
        .zip(sub.sigma_p.iter())
        .zip(sub.layer.iter())
        .filter(|((_, sp), &li)| {
            sp.is_finite() && analysis.profile.layers[li].behaviour == Behaviour::Cohesive
        })
        .map(|((&z, &sp), _)| [sp, z])
        .collect();

    let mut plot = Plot::new("plot_stress")
        .invert_y(true)
        .x_axis_label(tr(lang, "ax_stress"))
        .y_axis_label(tr(lang, "ax_depth"))
        .legend(base_legend());
    plot = apply_reset(plot, reset_view);

    plot.show(ui, |plot_ui| {
        plot_ui.line(
            Line::new(tr(lang, "lg_sigma_eff"), pts_eff)
                .color(COLOR_SIGMA_EFF)
                .width(2.0),
        );
        if !pts_final.is_empty() {
            plot_ui.line(
                Line::new(tr(lang, "lg_final"), pts_final)
                    .color(ACCENT)
                    .width(2.2),
            );
        }
        if !pts_p.is_empty() {
            plot_ui.line(
                Line::new(tr(lang, "lg_sigma_p"), pts_p)
                    .color(COLOR_SIGMA_P)
                    .style(LineStyle::dashed_dense())
                    .width(2.0),
            );
        }

        let zw = analysis.profile.zw;
        if zw >= 0.0 && zw <= analysis.profile.depth {
            plot_ui.hline(
                HLine::new(tr(lang, "lg_water"), zw)
                    .stroke(Stroke::new(1.3, COLOR_WATER))
                    .style(LineStyle::dashed_dense()),
            );
        }
        plot_ui.hline(
            HLine::new(tr(lang, "lg_zlimit"), res.z_limit)
                .stroke(Stroke::new(1.4, WARN))
                .style(LineStyle::dashed_loose()),
        );
    });
}

fn plot_influence(
    ui: &mut Ui,
    analysis: &SettlementAnalysis,
    res: &AnalysisResults,
    lang: Lang,
    reset_view: bool,
) {
    let q_denom = if res.q_net.abs() > 1e-9 {
        res.q_net
    } else {
        1.0
    };

    let mut plot = Plot::new("plot_influence")
        .invert_y(true)
        .x_axis_label(tr(lang, "ax_influence"))
        .y_axis_label(tr(lang, "ax_depth"))
        .legend(base_legend());
    plot = apply_reset(plot, reset_view);

    plot.show(ui, |plot_ui| {
        for (i, pt) in res.points.iter().enumerate() {
            if let Some(ds) = res.sub.dsigma.get(&pt.key) {
                let series: Vec<[f64; 2]> = res
                    .sub
                    .mid
                    .iter()
                    .zip(ds.iter())
                    .map(|(&z, &d)| [(d / q_denom).max(0.0), z])
                    .collect();
                let color = SERIES_PALETTE[i % SERIES_PALETTE.len()];
                plot_ui.line(
                    Line::new(pt.key.label(lang), series)
                        .color(color)
                        .width(2.0),
                );
            }
        }

        if let Some(schm) = &res.schmertmann {
            let iz_pts: Vec<[f64; 2]> = (0..=80)
                .map(|k| {
                    let zb = schm.z_end * (k as f64) / 80.0;
                    let iz = SettlementAnalysis::schmertmann_iz(
                        zb,
                        schm.iz0,
                        schm.izp,
                        schm.z_peak,
                        schm.z_end,
                    );
                    [iz, zb + analysis.df]
                })
                .collect();
            plot_ui.line(
                Line::new(tr(lang, "lg_iz"), iz_pts)
                    .color(COLOR_IZ)
                    .style(LineStyle::dashed_dense())
                    .width(2.2),
            );
        }

        plot_ui.hline(
            HLine::new(tr(lang, "lg_zlimit"), res.z_limit)
                .stroke(Stroke::new(1.3, WARN))
                .style(LineStyle::dashed_loose()),
        );
    });
}

fn cumulative_below(zs: &[f64], ds: &[f64]) -> Vec<[f64; 2]> {
    let n = zs.len().min(ds.len());
    if n == 0 {
        return Vec::new();
    }
    let mut cum = vec![0.0; n];
    let mut acc = 0.0;
    for i in (0..n).rev() {
        acc += ds[i];
        cum[i] = acc;
    }
    (0..n).map(|i| [cum[i], zs[i]]).collect()
}

fn plot_settlement_depth(
    ui: &mut Ui,
    analysis: &SettlementAnalysis,
    res: &AnalysisResults,
    lang: Lang,
    reset_view: bool,
) {
    let gov = res.governing;
    let imm = res.sub.immediate.get(&gov);
    let cons = res.sub.consolidation.get(&gov);
    let sec = res.sub.secondary.get(&gov);
    let zs = &res.sub.top;

    let mut plot = Plot::new("plot_settlement_depth")
        .invert_y(true)
        .x_axis_label(tr(lang, "ax_cumulative"))
        .y_axis_label(tr(lang, "ax_depth"))
        .legend(base_legend());
    plot = apply_reset(plot, reset_view);

    plot.show(ui, |plot_ui| {
        if let (Some(vi), Some(vc), Some(vs)) = (imm, cons, sec) {
            let n = vi.len().min(vc.len()).min(vs.len());
            let tot_vec: Vec<f64> = (0..n).map(|i| vi[i] + vc[i] + vs[i]).collect();
            plot_ui.line(
                Line::new(tr(lang, "head_total"), cumulative_below(zs, &tot_vec))
                    .color(COLOR_TOTAL)
                    .width(2.4),
            );
            plot_ui.line(
                Line::new(tr(lang, "head_immediate"), cumulative_below(zs, vi))
                    .color(COLOR_IMM)
                    .width(1.8),
            );
            plot_ui.line(
                Line::new(tr(lang, "head_consolidation"), cumulative_below(zs, vc))
                    .color(COLOR_CONS)
                    .width(1.8),
            );
            if vs.iter().any(|&v| v > 1e-6) {
                plot_ui.line(
                    Line::new(tr(lang, "head_secondary"), cumulative_below(zs, vs))
                        .color(COLOR_SEC)
                        .style(LineStyle::dashed_dense())
                        .width(1.8),
                );
            }
        }

        for layer in &analysis.profile.layers {
            if layer.top > analysis.df {
                plot_ui.hline(
                    HLine::new("", layer.top)
                        .stroke(Stroke::new(0.8, Color32::from_rgb(0x52, 0x60, 0x72)))
                        .style(LineStyle::dotted_dense()),
                );
            }
        }
    });
}

fn format_log10_year(mark: GridMark, _range: &std::ops::RangeInclusive<f64>) -> String {
    let val = mark.value;
    if (val - val.round()).abs() < 1e-6 {
        let yrs = 10.0_f64.powf(val.round());
        if yrs >= 1.0 {
            format!("{yrs:.0}")
        } else if yrs >= 0.01 {
            format!("{yrs:.2}")
        } else {
            format!("{yrs:.3}")
        }
    } else {
        String::new()
    }
}

fn plot_time(
    ui: &mut Ui,
    analysis: &SettlementAnalysis,
    res: &AnalysisResults,
    lang: Lang,
    reset_view: bool,
) {
    let curve = &res.time;
    let pts_primary: Vec<[f64; 2]> = curve
        .t
        .iter()
        .zip(curve.primary.iter())
        .filter(|(&t, _)| t > 0.0)
        .map(|(&t, &s)| [t.log10(), s])
        .collect();
    let pts_total: Vec<[f64; 2]> = curve
        .t
        .iter()
        .zip(curve.s.iter())
        .filter(|(&t, _)| t > 0.0)
        .map(|(&t, &s)| [t.log10(), s])
        .collect();

    let mut plot = Plot::new("plot_time")
        .invert_y(true)
        .x_axis_label(tr(lang, "ax_time"))
        .y_axis_label(tr(lang, "ax_settlement"))
        .x_axis_formatter(format_log10_year)
        .coordinates_formatter(
            Corner::LeftBottom,
            CoordinatesFormatter::new(move |pt, _| {
                let years = 10.0_f64.powf(pt.x);
                format!(
                    "t = {years:.2} {}\ns = {:.1} mm",
                    lang.pick("yr", "yıl"),
                    pt.y
                )
            }),
        )
        .legend(base_legend());
    plot = apply_reset(plot, reset_view);

    plot.show(ui, |plot_ui| {
        plot_ui.line(
            Line::new(tr(lang, "lg_primary"), pts_primary)
                .color(COLOR_IMM)
                .style(LineStyle::dashed_dense())
                .width(1.9),
        );
        plot_ui.line(
            Line::new(tr(lang, "lg_total"), pts_total)
                .color(COLOR_CONS)
                .width(2.4),
        );

        if analysis.design_life > 0.0 {
            plot_ui.vline(
                VLine::new(tr(lang, "lg_life"), analysis.design_life.log10())
                    .stroke(Stroke::new(1.5, WARN))
                    .style(LineStyle::dashed_loose()),
            );
        }
        if analysis.s_allow > 0.0 {
            plot_ui.hline(
                HLine::new(tr(lang, "lg_allow"), analysis.s_allow)
                    .stroke(Stroke::new(1.5, COLOR_ALLOW))
                    .style(LineStyle::dashed_dense()),
            );
        }

        // t90 markers for cohesive layers
        let mut t90_shown = false;
        for layer in &res.layers {
            if layer.t90.is_finite() && layer.t90 > 0.0 {
                let name = if !t90_shown {
                    t90_shown = true;
                    "t90".to_string()
                } else {
                    String::new()
                };
                plot_ui.vline(
                    VLine::new(name, layer.t90.log10())
                        .stroke(Stroke::new(1.2, Color32::from_rgb(0xB4, 0x8E, 0xAD)))
                        .style(LineStyle::dotted_dense()),
                );
            }
        }
    });
}

fn plot_points(
    ui: &mut Ui,
    analysis: &SettlementAnalysis,
    res: &AnalysisResults,
    lang: Lang,
    reset_view: bool,
) {
    let labels: Vec<String> = res
        .points
        .iter()
        .map(|p| {
            let suffix = if p.key == res.governing { " ★" } else { "" };
            format!("{}{suffix}", p.key.label(lang))
        })
        .collect();

    let bars_imm: Vec<Bar> = res
        .points
        .iter()
        .enumerate()
        .map(|(i, p)| Bar::new(i as f64, p.immediate).width(0.55).fill(COLOR_IMM))
        .collect();
    let bars_cons: Vec<Bar> = res
        .points
        .iter()
        .enumerate()
        .map(|(i, p)| {
            Bar::new(i as f64, p.consolidation)
                .width(0.55)
                .fill(COLOR_CONS)
        })
        .collect();
    let bars_sec: Vec<Bar> = res
        .points
        .iter()
        .enumerate()
        .map(|(i, p)| Bar::new(i as f64, p.secondary).width(0.55).fill(COLOR_SEC))
        .collect();

    let labels_for_axis = labels.clone();
    let mut plot = Plot::new("plot_points")
        .y_axis_label(tr(lang, "ax_settlement"))
        .x_axis_formatter(move |mark, _| {
            let idx_f = mark.value.round();
            if (mark.value - idx_f).abs() < 0.05 && idx_f >= 0.0 {
                let idx = idx_f as usize;
                labels_for_axis.get(idx).cloned().unwrap_or_default()
            } else {
                String::new()
            }
        })
        .default_x_bounds(-0.6, (res.points.len() as f64 - 0.4).max(1.0))
        .include_y(0.0)
        .legend(base_legend());
    plot = apply_reset(plot, reset_view);

    plot.show(ui, |plot_ui| {
        let chart_imm = BarChart::new(tr(lang, "head_immediate"), bars_imm).color(COLOR_IMM);
        let chart_cons = BarChart::new(tr(lang, "head_consolidation"), bars_cons)
            .color(COLOR_CONS)
            .stack_on(&[&chart_imm]);
        let chart_sec = BarChart::new(tr(lang, "head_secondary"), bars_sec)
            .color(COLOR_SEC)
            .stack_on(&[&chart_imm, &chart_cons]);

        plot_ui.bar_chart(chart_imm);
        plot_ui.bar_chart(chart_cons);
        plot_ui.bar_chart(chart_sec);

        if analysis.s_allow > 0.0 {
            plot_ui.hline(
                HLine::new(tr(lang, "lg_allow"), analysis.s_allow)
                    .stroke(Stroke::new(1.5, COLOR_ALLOW))
                    .style(LineStyle::dashed_dense()),
            );
        }
    });
}

fn plot_profile(
    ui: &mut Ui,
    analysis: &SettlementAnalysis,
    _res: &AnalysisResults,
    lang: Lang,
    reset_view: bool,
) {
    let Some(prof) = analysis.section_profile.as_ref() else {
        return;
    };

    let pts_imm: Vec<[f64; 2]> = prof
        .x
        .iter()
        .zip(prof.immediate.iter())
        .map(|(&x, &y)| [x, y])
        .collect();
    let pts_pri: Vec<[f64; 2]> = prof
        .x
        .iter()
        .zip(prof.immediate.iter())
        .zip(prof.consolidation.iter())
        .map(|((&x, &i), &c)| [x, i + c])
        .collect();
    let pts_tot: Vec<[f64; 2]> = prof
        .x
        .iter()
        .zip(prof.total.iter())
        .map(|(&x, &y)| [x, y])
        .collect();

    let mut plot = Plot::new("plot_profile")
        .invert_y(true)
        .x_axis_label(tr(lang, "ax_x"))
        .y_axis_label(tr(lang, "ax_settlement"))
        .legend(base_legend());
    plot = apply_reset(plot, reset_view);

    plot.show(ui, |plot_ui| {
        plot_ui.line(
            Line::new(tr(lang, "head_immediate"), pts_imm)
                .color(COLOR_IMM)
                .width(1.8),
        );
        plot_ui.line(
            Line::new(tr(lang, "lg_primary"), pts_pri)
                .color(COLOR_CONS)
                .style(LineStyle::dashed_dense())
                .width(1.8),
        );
        plot_ui.line(
            Line::new(tr(lang, "head_total"), pts_tot)
                .color(COLOR_TOTAL)
                .width(2.4),
        );

        // Mark footing edges
        let hb = analysis.b * 0.5;
        plot_ui.vline(
            VLine::new("", -hb)
                .stroke(Stroke::new(1.0, TEXT_MUTED))
                .style(LineStyle::dotted_dense()),
        );
        plot_ui.vline(
            VLine::new("", hb)
                .stroke(Stroke::new(1.0, TEXT_MUTED))
                .style(LineStyle::dotted_dense()),
        );

        if analysis.s_allow > 0.0 {
            plot_ui.hline(
                HLine::new(tr(lang, "lg_allow"), analysis.s_allow)
                    .stroke(Stroke::new(1.5, COLOR_ALLOW))
                    .style(LineStyle::dashed_dense()),
            );
        }
    });
}

// ── Parametric Study Plots ───────────────────────────────────────────────────

pub fn show_study_plot(
    ui: &mut Ui,
    study: &Study,
    view: StudyView,
    output: StudyOutput,
    scatter_var_idx: usize,
    lang: Lang,
    reset_view: bool,
) {
    match view {
        StudyView::Oat => plot_study_oat(ui, study, output, lang, reset_view),
        StudyView::Hist => plot_study_hist(ui, study, output, lang, reset_view),
        StudyView::Scatter => {
            plot_study_scatter(ui, study, output, scatter_var_idx, lang, reset_view)
        }
        StudyView::Tornado => plot_study_tornado(ui, study, output, lang, reset_view),
    }
}

fn plot_study_oat(ui: &mut Ui, study: &Study, output: StudyOutput, lang: Lang, reset_view: bool) {
    let mut plot = Plot::new("study_plot_oat")
        .x_axis_label(lang.pick(
            "Relative change from range midpoint (%)",
            "Aralık ortasına göre değişim (%)",
        ))
        .y_axis_label(output.label(lang))
        .legend(base_legend());
    plot = apply_reset(plot, reset_view);

    plot.show(ui, |plot_ui| {
        for (idx, var) in study.variables.iter().enumerate() {
            let mut pts: Vec<[f64; 2]> = study
                .rows
                .iter()
                .filter(|r| r.error.is_empty() && r.varied.as_deref() == Some(var.path.as_str()))
                .filter_map(|r| {
                    let x = r.inputs.get(&var.path).copied()?;
                    let y = r.get_output(output)?;
                    let mid = 0.5 * (var.vmin + var.vmax);
                    let pct = if mid.abs() > 1e-9 {
                        (x - mid) / mid * 100.0
                    } else {
                        ((x - var.vmin) / (var.vmax - var.vmin).max(1e-9) - 0.5) * 100.0
                    };
                    if y.is_finite() {
                        Some([pct, y])
                    } else {
                        None
                    }
                })
                .collect();
            if pts.is_empty() {
                continue;
            }
            pts.sort_by(|a, b| a[0].total_cmp(&b[0]));
            let color = SERIES_PALETTE[idx % SERIES_PALETTE.len()];
            plot_ui.line(Line::new(&var.label, pts.clone()).color(color).width(2.0));
            plot_ui.points(
                Points::new("", pts)
                    .color(color)
                    .radius(3.5)
                    .shape(MarkerShape::Circle),
            );
        }

        if let Some(cap) = study.capacity_for(output) {
            plot_ui.hline(
                HLine::new(tr(lang, "lg_allow"), cap)
                    .stroke(Stroke::new(1.6, COLOR_ALLOW))
                    .style(LineStyle::dashed_dense()),
            );
        }
    });
}

fn plot_study_hist(ui: &mut Ui, study: &Study, output: StudyOutput, lang: Lang, reset_view: bool) {
    let vals: Vec<f64> = study
        .rows
        .iter()
        .filter(|r| r.error.is_empty())
        .filter_map(|r| r.get_output(output))
        .filter(|v| v.is_finite())
        .collect();

    if vals.is_empty() {
        ui.centered_and_justified(|ui| {
            ui.label(RichText::new(tr(lang, "study_no_data")).color(TEXT_MUTED));
        });
        return;
    }

    let vmin = vals.iter().copied().fold(f64::INFINITY, f64::min);
    let vmax = vals.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let n_bins = 20usize.clamp(6, vals.len().max(6));
    let span = (vmax - vmin).max(1e-6);
    let bin_w = span / (n_bins as f64);
    let mut counts = vec![0usize; n_bins];
    for &v in &vals {
        let mut bi = ((v - vmin) / bin_w).floor() as usize;
        if bi >= n_bins {
            bi = n_bins - 1;
        }
        counts[bi] += 1;
    }

    let cap = study.capacity_for(output);
    let bars: Vec<Bar> = counts
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            let center = vmin + ((i as f64) + 0.5) * bin_w;
            let fill = if cap.is_some_and(|lim| center > lim) {
                Color32::from_rgba_premultiplied(230, 148, 157, 210)
            } else {
                Color32::from_rgba_premultiplied(143, 201, 195, 210)
            };
            Bar::new(center, c as f64)
                .width(bin_w * 0.88)
                .fill(fill)
                .stroke(Stroke::new(0.8, TEXT_PRIMARY))
        })
        .collect();

    let stats = study.summary.stats.get(&output);

    let mut plot = Plot::new("study_plot_hist")
        .x_axis_label(output.label(lang))
        .y_axis_label(lang.pick("Count", "Sayı"))
        .include_y(0.0)
        .legend(base_legend());
    plot = apply_reset(plot, reset_view);

    plot.show(ui, |plot_ui| {
        plot_ui.bar_chart(BarChart::new(tr(lang, "study_fig_hist"), bars).color(ACCENT));

        if let Some(st) = stats {
            plot_ui.vline(
                VLine::new(lang.pick("Mean", "Ortalama"), st.mean)
                    .stroke(Stroke::new(1.6, WARN))
                    .style(LineStyle::dashed_dense()),
            );
            plot_ui.vline(
                VLine::new("P95", st.p95)
                    .stroke(Stroke::new(1.4, OK))
                    .style(LineStyle::dotted_dense()),
            );
        }
        if let Some(lim) = cap {
            plot_ui.vline(
                VLine::new(tr(lang, "lg_allow"), lim)
                    .stroke(Stroke::new(1.8, COLOR_ALLOW))
                    .style(LineStyle::dashed_loose()),
            );
        }
    });
}

fn plot_study_scatter(
    ui: &mut Ui,
    study: &Study,
    output: StudyOutput,
    scatter_var_idx: usize,
    lang: Lang,
    reset_view: bool,
) {
    let Some(var) = study
        .variables
        .get(scatter_var_idx)
        .or_else(|| study.variables.first())
    else {
        return;
    };

    let cap = study.capacity_for(output);
    let mut pass_pts = Vec::new();
    let mut fail_pts = Vec::new();
    for r in study.rows.iter().filter(|r| r.error.is_empty()) {
        if let (Some(&x), Some(y)) = (r.inputs.get(&var.path), r.get_output(output)) {
            if x.is_finite() && y.is_finite() {
                if cap.is_some_and(|c| y > c) {
                    fail_pts.push([x, y]);
                } else {
                    pass_pts.push([x, y]);
                }
            }
        }
    }

    let rho_suffix = study
        .summary
        .spearman
        .get(&output)
        .and_then(|m| m.get(&var.path))
        .filter(|r| r.is_finite())
        .map(|r| format!("  (ρ = {r:+.3})"))
        .unwrap_or_default();

    let mut plot = Plot::new("study_plot_scatter")
        .x_axis_label(format!("{}{rho_suffix}", var.label))
        .y_axis_label(output.label(lang))
        .legend(base_legend());
    plot = apply_reset(plot, reset_view);

    plot.show(ui, |plot_ui| {
        if !pass_pts.is_empty() {
            plot_ui.points(
                Points::new(lang.pick("Pass / Safe", "Uygun"), pass_pts)
                    .color(ACCENT)
                    .radius(3.2),
            );
        }
        if !fail_pts.is_empty() {
            plot_ui.points(
                Points::new(lang.pick("Exceeds criterion", "Ölçütü aşan"), fail_pts)
                    .color(BAD)
                    .radius(3.6),
            );
        }
        if let Some(lim) = cap {
            plot_ui.hline(
                HLine::new(tr(lang, "lg_allow"), lim)
                    .stroke(Stroke::new(1.6, COLOR_ALLOW))
                    .style(LineStyle::dashed_dense()),
            );
        }
    });
}

fn plot_study_tornado(
    ui: &mut Ui,
    study: &Study,
    output: StudyOutput,
    lang: Lang,
    reset_view: bool,
) {
    let Some(map) = study.summary.spearman.get(&output) else {
        ui.centered_and_justified(|ui| {
            ui.label(RichText::new(tr(lang, "st_no_sens")).color(TEXT_MUTED));
        });
        return;
    };

    let label_lookup: BTreeMap<&str, &str> = study
        .variables
        .iter()
        .map(|v| (v.path.as_str(), v.label.as_str()))
        .collect();

    let mut entries: Vec<(String, f64)> = map
        .iter()
        .filter(|(_, rho)| rho.is_finite())
        .map(|(path, &rho)| {
            let lbl = label_lookup
                .get(path.as_str())
                .copied()
                .unwrap_or(path.as_str())
                .to_string();
            (lbl, rho)
        })
        .collect();

    if entries.is_empty() {
        ui.centered_and_justified(|ui| {
            ui.label(RichText::new(tr(lang, "st_no_sens")).color(TEXT_MUTED));
        });
        return;
    }

    // Sort strongest at top (higher Y value appears higher on screen)
    entries.sort_by(|a, b| a.1.abs().total_cmp(&b.1.abs()));

    let bars: Vec<Bar> = entries
        .iter()
        .enumerate()
        .map(|(i, (lbl, rho))| {
            let fill = if *rho >= 0.0 { ACCENT } else { BAD };
            Bar::new(i as f64, *rho)
                .horizontal()
                .width(0.55)
                .name(lbl)
                .fill(fill)
        })
        .collect();

    let labels: Vec<String> = entries.iter().map(|(l, _)| l.clone()).collect();
    let max_idx = (entries.len() as f64 - 0.3).max(0.7);
    let mut plot = Plot::new("study_plot_tornado")
        .x_axis_label("Spearman ρ")
        .y_axis_formatter(move |mark, _| {
            let idx_f = mark.value.round();
            if (mark.value - idx_f).abs() < 0.05 && idx_f >= 0.0 {
                labels.get(idx_f as usize).cloned().unwrap_or_default()
            } else {
                String::new()
            }
        })
        .default_x_bounds(-1.05, 1.05)
        .default_y_bounds(-0.7, max_idx)
        .y_axis_min_width(140.0);
    plot = apply_reset(plot, reset_view);

    plot.show(ui, |plot_ui| {
        plot_ui.bar_chart(BarChart::new(tr(lang, "study_fig_tornado"), bars).horizontal());
        plot_ui.vline(VLine::new("", 0.0).stroke(Stroke::new(1.0, TEXT_MUTED)));
        let _ = PlotBounds::NOTHING;
    });
}

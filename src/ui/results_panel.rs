//! Right results panel: Summary KPIs & tables, Interactive Plots, Parametric Study, and Report.

use egui::{ComboBox, ProgressBar, RichText, ScrollArea, Stroke, Ui};
use egui_extras::{Column, TableBuilder};

use crate::core::engine::{CheckStatus, SettlementAnalysis};
use crate::core::study::{summary_text, Study, StudyOutput, StudyView};
use crate::core::summary::{self, CardState};
use crate::i18n::{format_duration, tr, Lang};

use super::plots::{self, AnalysisPlotKind};
use super::theme::{
    self, ACCENT, BAD, BG_INPUT, BG_SURFACE, BORDER, BORDER_SUBTLE, OK, TEXT_MUTED, TEXT_PRIMARY,
    TEXT_SECONDARY, WARN,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ResultsTab {
    #[default]
    Summary,
    Charts,
    Study,
    Report,
}

impl ResultsTab {
    pub const ALL: [Self; 4] = [Self::Summary, Self::Charts, Self::Study, Self::Report];

    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            Self::Summary => lang.pick("Summary", "Özet"),
            Self::Charts => lang.pick("Charts", "Grafikler"),
            Self::Study => lang.pick("Parametric Study", "Parametrik Çalışma"),
            Self::Report => lang.pick("Calculation Report", "Hesap Raporu"),
        }
    }
}

#[derive(Debug, Default)]
pub struct ResultsPanelOutcome {
    pub run_study: bool,
    pub cancel_study: bool,
    pub export_csv: bool,
    pub export_html: bool,
    pub export_txt: bool,
    pub copy_summary: bool,
    pub reset_plot_once: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut Ui,
    lang: Lang,
    active_tab: &mut ResultsTab,
    plot_kind: &mut AnalysisPlotKind,
    reset_plot_flag: &mut bool,
    analysis: Option<&mut SettlementAnalysis>,
    analysis_error: Option<&str>,
    study_result: Option<&Study>,
    study_error: Option<&str>,
    study_running: bool,
    study_progress: (usize, usize),
    has_study_vars: bool,
    study_view: &mut StudyView,
    study_output: &mut StudyOutput,
    scatter_var_idx: &mut usize,
) -> ResultsPanelOutcome {
    let mut outcome = ResultsPanelOutcome::default();

    ui.horizontal_wrapped(|ui| {
        for tab in ResultsTab::ALL {
            if theme::tab_chip(ui, *active_tab == tab, tab.label(lang)).clicked() {
                *active_tab = tab;
            }
        }
    });
    ui.add_space(6.0);
    ui.separator();
    ui.add_space(6.0);

    match *active_tab {
        ResultsTab::Summary => {
            if let Some(err) = analysis_error {
                show_error_card(ui, lang, err);
            } else if let Some(a) = analysis {
                show_summary_tab(ui, lang, a);
            }
        }
        ResultsTab::Charts => {
            if let Some(err) = analysis_error {
                show_error_card(ui, lang, err);
            } else if let Some(a) = analysis {
                ui.horizontal_wrapped(|ui| {
                    for kind in AnalysisPlotKind::ALL {
                        if theme::tab_chip(ui, *plot_kind == kind, kind.label(lang)).clicked() {
                            *plot_kind = kind;
                            *reset_plot_flag = true;
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::secondary_button(ui, lang.pick("Reset view", "Görünümü sıfırla"))
                            .clicked()
                        {
                            *reset_plot_flag = true;
                        }
                    });
                });
                ui.add_space(6.0);

                let do_reset = std::mem::take(reset_plot_flag);
                outcome.reset_plot_once = do_reset;

                egui::Frame::new()
                    .fill(theme::BG_CANVAS)
                    .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                    .corner_radius(egui::CornerRadius::same(7))
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        ui.set_min_size(ui.available_size());
                        plots::show_analysis_plot(ui, a, *plot_kind, lang, do_reset);
                    });
            }
        }
        ResultsTab::Study => {
            show_study_results_tab(
                ui,
                lang,
                study_result,
                study_error,
                study_running,
                study_progress,
                has_study_vars,
                study_view,
                study_output,
                scatter_var_idx,
                reset_plot_flag,
                &mut outcome,
            );
        }
        ResultsTab::Report => {
            show_report_tab(
                ui,
                lang,
                analysis,
                analysis_error,
                study_result,
                &mut outcome,
            );
        }
    }

    outcome
}

fn show_error_card(ui: &mut Ui, lang: Lang, err: &str) {
    egui::Frame::new()
        .fill(egui::Color32::from_rgb(0x46, 0x2E, 0x35))
        .stroke(Stroke::new(1.0, BAD))
        .corner_radius(egui::CornerRadius::same(7))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new(lang.pick("Input Error", "Girdi Hatası"))
                    .font(theme::bold_font(14.0))
                    .color(BAD),
            );
            ui.add_space(4.0);
            ui.label(RichText::new(err).color(TEXT_PRIMARY));
        });
}

fn show_summary_tab(ui: &mut Ui, lang: Lang, analysis: &SettlementAnalysis) {
    let Some(res) = analysis.results.as_ref() else {
        return;
    };

    ScrollArea::vertical()
        .id_salt("summary_tab_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // Warning banner
            if !res.warnings.is_empty() {
                egui::Frame::new()
                    .fill(egui::Color32::from_rgb(0x42, 0x3A, 0x2B))
                    .stroke(Stroke::new(1.0, WARN))
                    .corner_radius(egui::CornerRadius::same(7))
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(
                            RichText::new(tr(lang, "warnings_title"))
                                .font(theme::bold_font(12.5))
                                .color(WARN),
                        );
                        for w in &res.warnings {
                            ui.label(
                                RichText::new(format!("• {}", w.text(lang)))
                                    .size(11.5)
                                    .color(TEXT_PRIMARY),
                            );
                        }
                    });
                ui.add_space(8.0);
            }

            // 8 KPI cards in 4x2 grid
            let cards = summary::cards(analysis, lang);
            for chunk in cards.chunks(4) {
                ui.columns(chunk.len(), |cols| {
                    for (col_idx, card) in chunk.iter().enumerate() {
                        let (border, val_color) = match card.state {
                            CardState::Neutral => (BORDER_SUBTLE, TEXT_PRIMARY),
                            CardState::Ok => (OK, OK),
                            CardState::Bad => (BAD, BAD),
                            CardState::Na => (BORDER_SUBTLE, TEXT_MUTED),
                        };
                        egui::Frame::new()
                            .fill(BG_SURFACE)
                            .stroke(Stroke::new(1.0, border))
                            .corner_radius(egui::CornerRadius::same(7))
                            .inner_margin(egui::Margin::symmetric(10, 8))
                            .show(&mut cols[col_idx], |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.set_min_height(66.0);
                                ui.label(
                                    RichText::new(&card.title).size(11.0).color(TEXT_SECONDARY),
                                );
                                ui.add_space(2.0);
                                ui.label(
                                    RichText::new(&card.value)
                                        .font(theme::bold_font(17.0))
                                        .color(val_color),
                                );
                                if !card.sub.is_empty() {
                                    ui.label(RichText::new(&card.sub).size(10.5).color(TEXT_MUTED));
                                }
                            });
                    }
                });
                ui.add_space(6.0);
            }

            // Base stress strip
            theme::card_frame().show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    metric_pill(ui, "q", &format!("{:.1} kPa", res.q));
                    metric_pill(ui, "q_net", &format!("{:.1} kPa", res.q_net));
                    metric_pill(ui, "σ'v0(Df)", &format!("{:.1} kPa", res.sigma_base_eff));
                    metric_pill(ui, "z_limit", &format!("{:.2} m", res.z_limit));
                    metric_pill(
                        ui,
                        lang.pick("After design life", "Tasarım ömrü"),
                        &format!("{:.1} mm", res.at_life),
                    );
                });
            });

            ui.add_space(8.0);

            // Evaluation points table
            theme::section_card(ui, tr(lang, "res_points_title"), |ui| {
                TableBuilder::new(ui)
                    .id_salt("summary_points_table")
                    .striped(true)
                    .vscroll(false)
                    .column(Column::initial(175.0).at_least(130.0))
                    .column(Column::remainder().at_least(70.0))
                    .column(Column::remainder().at_least(70.0))
                    .column(Column::remainder().at_least(70.0))
                    .column(Column::remainder().at_least(70.0))
                    .header(24.0, |mut h| {
                        for txt in [
                            tr(lang, "head_point"),
                            tr(lang, "head_immediate"),
                            tr(lang, "head_consolidation"),
                            tr(lang, "head_secondary"),
                            tr(lang, "head_total"),
                        ] {
                            h.col(|ui| {
                                ui.label(
                                    RichText::new(txt)
                                        .font(theme::bold_font(11.5))
                                        .color(TEXT_SECONDARY),
                                );
                            });
                        }
                    })
                    .body(|mut body| {
                        for pt in &res.points {
                            let gov = pt.key == res.governing;
                            let suffix = if gov { " ★" } else { "" };
                            body.row(23.0, |mut r| {
                                r.set_selected(gov);
                                r.col(|ui| {
                                    let lbl = format!("{}{suffix}", pt.key.label(lang));
                                    let rt = if gov {
                                        RichText::new(lbl)
                                            .font(theme::bold_font(12.0))
                                            .color(ACCENT)
                                    } else {
                                        RichText::new(lbl).color(TEXT_PRIMARY)
                                    };
                                    ui.label(rt);
                                });
                                for val in [pt.immediate, pt.consolidation, pt.secondary] {
                                    r.col(|ui| {
                                        ui.label(
                                            RichText::new(format!("{val:.1} mm"))
                                                .font(theme::mono_font(11.5)),
                                        );
                                    });
                                }
                                r.col(|ui| {
                                    ui.label(
                                        RichText::new(format!("{:.1} mm", pt.total))
                                            .font(theme::bold_font(12.0))
                                            .color(if gov { ACCENT } else { TEXT_PRIMARY }),
                                    );
                                });
                            });
                        }
                    });
            });

            ui.add_space(8.0);

            // Layer breakdown table
            theme::section_card(
                ui,
                lang.pick(
                    "Settlement by layer (governing point)",
                    "Tabakalara göre oturma (etkili nokta)",
                ),
                |ui| {
                    egui::ScrollArea::horizontal()
                        .id_salt("summary_layers_hscroll")
                        .show(ui, |ui| {
                            TableBuilder::new(ui)
                                .id_salt("summary_layers_table")
                                .striped(true)
                                .vscroll(false)
                                .column(Column::initial(135.0))
                                .column(Column::exact(84.0))
                                .column(Column::initial(215.0))
                                .column(Column::exact(68.0))
                                .column(Column::exact(68.0))
                                .column(Column::exact(68.0))
                                .column(Column::exact(68.0))
                                .column(Column::exact(76.0))
                                .header(24.0, |mut h| {
                                    for txt in [
                                        tr(lang, "head_layer"),
                                        lang.pick("Depth (m)", "Derinlik (m)"),
                                        lang.pick("Method", "Yöntem"),
                                        tr(lang, "head_immediate"),
                                        tr(lang, "head_consolidation"),
                                        tr(lang, "head_secondary"),
                                        tr(lang, "head_total"),
                                        "t90",
                                    ] {
                                        h.col(|ui| {
                                            ui.label(
                                                RichText::new(txt)
                                                    .font(theme::bold_font(11.5))
                                                    .color(TEXT_SECONDARY),
                                            );
                                        });
                                    }
                                })
                                .body(|mut body| {
                                    for l in &res.layers {
                                        let tot = l.immediate + l.consolidation + l.secondary;
                                        body.row(26.0, |mut r| {
                                            r.col(|ui| {
                                                ui.label(&l.name);
                                            });
                                            r.col(|ui| {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{:.1}–{:.1}",
                                                        l.top, l.bottom
                                                    ))
                                                    .font(theme::mono_font(11.0)),
                                                );
                                            });
                                            r.col(|ui| {
                                                ui.label(
                                                    RichText::new(l.method.label(lang))
                                                        .size(11.0)
                                                        .color(TEXT_SECONDARY),
                                                );
                                            });
                                            for val in
                                                [l.immediate, l.consolidation, l.secondary, tot]
                                            {
                                                r.col(|ui| {
                                                    ui.label(
                                                        RichText::new(format!("{val:.1}"))
                                                            .font(theme::mono_font(11.5)),
                                                    );
                                                });
                                            }
                                            r.col(|ui| {
                                                let t90_str = if l.t90.is_finite() {
                                                    format_duration(lang, l.t90)
                                                } else {
                                                    "—".to_string()
                                                };
                                                ui.label(RichText::new(t90_str).size(11.5).color(
                                                    if l.t90.is_finite() {
                                                        ACCENT
                                                    } else {
                                                        TEXT_MUTED
                                                    },
                                                ));
                                            });
                                        });
                                    }
                                });
                        });
                },
            );

            ui.add_space(8.0);
            egui::CollapsingHeader::new(
                lang.pick("Plain-text calculation summary", "Düz metin hesap özeti"),
            )
            .default_open(false)
            .show(ui, |ui| {
                let txt = summary::results_text(analysis, lang);
                ui.label(
                    RichText::new(txt)
                        .font(theme::mono_font(11.0))
                        .color(TEXT_SECONDARY),
                );
            });
        });
}

fn metric_pill(ui: &mut Ui, label: &str, value: &str) {
    egui::Frame::new()
        .fill(BG_INPUT)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(egui::CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{label}:"))
                        .size(11.0)
                        .color(TEXT_MUTED),
                );
                ui.label(
                    RichText::new(value)
                        .font(theme::mono_font(11.5))
                        .color(ACCENT),
                );
            });
        });
}

#[allow(clippy::too_many_arguments)]
fn show_study_results_tab(
    ui: &mut Ui,
    lang: Lang,
    study_result: Option<&Study>,
    study_error: Option<&str>,
    study_running: bool,
    study_progress: (usize, usize),
    has_study_vars: bool,
    study_view: &mut StudyView,
    study_output: &mut StudyOutput,
    scatter_var_idx: &mut usize,
    reset_plot_flag: &mut bool,
    outcome: &mut ResultsPanelOutcome,
) {
    // Top action & selector bar
    ui.horizontal_wrapped(|ui| {
        if study_running {
            if theme::secondary_button(ui, tr(lang, "study_cancel")).clicked() {
                outcome.cancel_study = true;
            }
            let (done, total) = study_progress;
            let frac = if total > 0 {
                (done as f32) / (total as f32)
            } else {
                0.0
            };
            ui.add(
                ProgressBar::new(frac)
                    .desired_width(200.0)
                    .text(format!("{done} / {total}")),
            );
        } else {
            ui.add_enabled_ui(has_study_vars, |ui| {
                if theme::accent_button(ui, tr(lang, "study_run")).clicked() {
                    outcome.run_study = true;
                }
            });
        }

        ui.add_enabled_ui(study_result.is_some() && !study_running, |ui| {
            if theme::secondary_button(ui, tr(lang, "study_export_csv")).clicked() {
                outcome.export_csv = true;
            }
        });

        if let Some(st) = study_result {
            ui.separator();
            let views = st.available_views();
            if !views.contains(study_view) {
                if let Some(&first) = views.first() {
                    *study_view = first;
                }
            }
            for &v in &views {
                if theme::tab_chip(ui, *study_view == v, v.label(lang)).clicked() {
                    *study_view = v;
                    *reset_plot_flag = true;
                }
            }

            let outputs = st.default_outputs();
            if !outputs.contains(study_output) {
                if let Some(&first) = outputs.first() {
                    *study_output = first;
                }
            }
            if !outputs.is_empty() {
                ComboBox::from_id_salt("study_output_combo")
                    .selected_text(study_output.label(lang))
                    .width(200.0)
                    .show_ui(ui, |ui| {
                        for out in outputs {
                            if ui
                                .selectable_value(study_output, out, out.label(lang))
                                .changed()
                            {
                                *reset_plot_flag = true;
                            }
                        }
                    })
                    .response
                    .accessible_name(lang.pick("Output variable", "Çıktı değişkeni"));
            }

            if *study_view == StudyView::Scatter && !st.variables.is_empty() {
                if *scatter_var_idx >= st.variables.len() {
                    *scatter_var_idx = 0;
                }
                let var_label = st.variables[*scatter_var_idx].label.clone();
                ComboBox::from_id_salt("study_scatter_var_combo")
                    .selected_text(var_label)
                    .width(170.0)
                    .show_ui(ui, |ui| {
                        for (i, v) in st.variables.iter().enumerate() {
                            if ui.selectable_value(scatter_var_idx, i, &v.label).changed() {
                                *reset_plot_flag = true;
                            }
                        }
                    })
                    .response
                    .accessible_name(
                        lang.pick("Scatter input variable", "Saçılım girdi değişkeni"),
                    );
            }
        }
    });

    ui.add_space(6.0);

    if let Some(err) = study_error {
        show_error_card(ui, lang, err);
        return;
    }

    let Some(st) = study_result else {
        theme::card_frame().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new(tr(lang, "study_no_data"))
                    .size(13.0)
                    .color(TEXT_MUTED),
            );
            ui.label(
                RichText::new(lang.pick(
                    "Configure study variables in the left 'Parametric Study' tab, then click 'Run study'.",
                    "Soldaki 'Parametrik Çalışma' sekmesinden değişkenleri ayarlayıp 'Çalışmayı başlat' düğmesine tıklayın.",
                ))
                .size(11.5)
                .color(TEXT_SECONDARY),
            );
        });
        return;
    };

    let avail_h = ui.available_height().max(380.0);
    let plot_h = (avail_h * 0.56).max(240.0);
    let do_reset = std::mem::take(reset_plot_flag);

    egui::Frame::new()
        .fill(theme::BG_CANVAS)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(7))
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_height(plot_h);
            plots::show_study_plot(
                ui,
                st,
                *study_view,
                *study_output,
                *scatter_var_idx,
                lang,
                do_reset,
            );
        });

    ui.add_space(8.0);

    ScrollArea::vertical()
        .id_salt("study_summary_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if !st.summary.reliability.is_empty() {
                theme::section_card(ui, tr(lang, "st_rel_title"), |ui| {
                    TableBuilder::new(ui)
                        .id_salt("study_rel_table")
                        .striped(true)
                        .vscroll(false)
                        .column(Column::initial(175.0))
                        .column(Column::exact(68.0))
                        .column(Column::exact(84.0))
                        .column(Column::exact(145.0))
                        .column(Column::exact(70.0))
                        .header(22.0, |mut h| {
                            for txt in [
                                lang.pick("Limit state", "Sınır durum"),
                                lang.pick("Fail/N", "Aşan/N"),
                                "Pf (%)",
                                lang.pick("95% Wilson CI", "%95 Güven Aralığı"),
                                "β",
                            ] {
                                h.col(|ui| {
                                    ui.label(
                                        RichText::new(txt)
                                            .font(theme::bold_font(11.5))
                                            .color(TEXT_SECONDARY),
                                    );
                                });
                            }
                        })
                        .body(|mut body| {
                            for rel in &st.summary.reliability {
                                body.row(22.0, |mut r| {
                                    r.col(|ui| {
                                        ui.label(tr(lang, rel.limit_state));
                                    });
                                    r.col(|ui| {
                                        ui.label(format!("{}/{}", rel.n_fail, rel.n));
                                    });
                                    r.col(|ui| {
                                        let pct = rel.pf * 100.0;
                                        let col = if pct > 5.0 {
                                            BAD
                                        } else if pct > 1.0 {
                                            WARN
                                        } else {
                                            OK
                                        };
                                        ui.label(
                                            RichText::new(format!("{pct:.2}%"))
                                                .font(theme::bold_font(11.5))
                                                .color(col),
                                        );
                                    });
                                    r.col(|ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "{:.1}–{:.1}%",
                                                rel.pf_lo * 100.0,
                                                rel.pf_hi * 100.0
                                            ))
                                            .font(theme::mono_font(11.0)),
                                        );
                                    });
                                    r.col(|ui| {
                                        let b = if rel.beta.is_infinite() {
                                            if rel.beta.is_sign_positive() {
                                                "> 6".to_string()
                                            } else {
                                                "< -6".to_string()
                                            }
                                        } else {
                                            format!("{:.2}", rel.beta)
                                        };
                                        ui.label(
                                            RichText::new(b)
                                                .font(theme::mono_font(11.5))
                                                .color(ACCENT),
                                        );
                                    });
                                });
                            }
                        });
                });
                ui.add_space(6.0);
            }

            if !st.summary.stats.is_empty() {
                theme::section_card(ui, tr(lang, "st_stats_title"), |ui| {
                    TableBuilder::new(ui)
                        .id_salt("study_stats_table")
                        .striped(true)
                        .vscroll(false)
                        .column(Column::initial(200.0))
                        .column(Column::exact(68.0))
                        .column(Column::exact(68.0))
                        .column(Column::exact(68.0))
                        .column(Column::exact(68.0))
                        .column(Column::exact(68.0))
                        .header(22.0, |mut h| {
                            for txt in [
                                lang.pick("Output", "Çıktı"),
                                tr(lang, "st_mean"),
                                tr(lang, "st_std"),
                                "P5",
                                "P50",
                                "P95",
                            ] {
                                h.col(|ui| {
                                    ui.label(
                                        RichText::new(txt)
                                            .font(theme::bold_font(11.5))
                                            .color(TEXT_SECONDARY),
                                    );
                                });
                            }
                        })
                        .body(|mut body| {
                            for (&out, s) in &st.summary.stats {
                                body.row(22.0, |mut r| {
                                    r.col(|ui| {
                                        ui.label(out.label(lang));
                                    });
                                    for v in [s.mean, s.std, s.p5, s.p50, s.p95] {
                                        r.col(|ui| {
                                            ui.label(
                                                RichText::new(format!("{v:.2}"))
                                                    .font(theme::mono_font(11.0)),
                                            );
                                        });
                                    }
                                });
                            }
                        });
                });
                ui.add_space(6.0);
            }

            egui::CollapsingHeader::new(lang.pick("Study text summary", "Çalışma metin özeti"))
                .default_open(false)
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(summary_text(st, lang))
                            .font(theme::mono_font(11.0))
                            .color(TEXT_SECONDARY),
                    );
                });
        });
}

fn show_report_tab(
    ui: &mut Ui,
    lang: Lang,
    analysis: Option<&mut SettlementAnalysis>,
    analysis_error: Option<&str>,
    study_result: Option<&Study>,
    outcome: &mut ResultsPanelOutcome,
) {
    let valid = analysis_error.is_none() && analysis.as_ref().is_some_and(|a| a.results.is_some());
    ui.horizontal_wrapped(|ui| {
        ui.add_enabled_ui(valid, |ui| {
            if theme::accent_button(
                ui,
                lang.pick("Export HTML Report…", "HTML Rapor Dışa Aktar…"),
            )
            .clicked()
            {
                outcome.export_html = true;
            }
            if theme::secondary_button(ui, lang.pick("Export TXT Report…", "TXT Rapor Dışa Aktar…"))
                .clicked()
            {
                outcome.export_txt = true;
            }
            if theme::secondary_button(ui, lang.pick("Copy summary", "Özeti kopyala")).clicked() {
                outcome.copy_summary = true;
            }
        });
    });

    ui.add_space(6.0);
    if let Some(err) = analysis_error {
        show_error_card(ui, lang, err);
        return;
    }

    let Some(a) = analysis else {
        return;
    };

    theme::card_frame().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(
            RichText::new(lang.pick(
                "Self-contained HTML reports embed all 7 vector SVG figures, layer tables, and @media print styling for browser printing or PDF saving.",
                "Tek dosyalı HTML raporlar 7 vektör SVG grafiği, tabaka tablolarını ve yazıcı/PDF çıktısı için @media print biçimlendirmesini içerir.",
            ))
            .size(11.5)
            .color(ACCENT),
        );
    });

    ui.add_space(8.0);
    ScrollArea::vertical()
        .id_salt("report_preview_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            theme::card_frame().show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                let mut text = summary::results_text(a, lang);
                if let Some(st) = study_result {
                    text.push_str("\n\n");
                    text.push_str(&summary_text(st, lang));
                }
                ui.label(
                    RichText::new(text)
                        .font(theme::mono_font(11.5))
                        .color(TEXT_PRIMARY),
                );
            });
        });

    let _ = CheckStatus::Ok;
}

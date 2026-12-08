//! Left workbench input panel: project/foundation, soil profile, options/criteria, and parametric study.

use egui::{ComboBox, DragValue, Grid, RichText, ScrollArea, TextEdit, Ui};
use egui_extras::{Column, TableBuilder};

use crate::core::config::{
    example_study_variables, Behaviour, Distribution, Drainage, ImmediateMethod, ProjectConfig,
    Rigidity, SamplingMethod, Shape, SoilLayerInput, StressMethod, StudySpec, StudyVariableSpec,
    VarMode,
};
use crate::core::study;
use crate::i18n::{tr, Lang};

use super::theme::{self, ACCENT, BORDER_SUBTLE, TEXT_MUTED, TEXT_SECONDARY, WARN};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputTab {
    #[default]
    Foundation,
    SoilProfile,
    OptionsCriteria,
    Study,
}

impl InputTab {
    pub const ALL: [Self; 4] = [
        Self::Foundation,
        Self::SoilProfile,
        Self::OptionsCriteria,
        Self::Study,
    ];

    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            Self::Foundation => lang.pick("Foundation / Project", "Temel / Proje"),
            Self::SoilProfile => lang.pick("Soil Profile", "Zemin Profili"),
            Self::OptionsCriteria => lang.pick("Analysis / Criteria", "Analiz / Ölçütler"),
            Self::Study => lang.pick("Parametric Study", "Parametrik Çalışma"),
        }
    }
}

#[derive(Debug, Default)]
pub struct InputPanelState {
    pub selected_layer: usize,
}

#[derive(Debug, Default)]
pub struct InputPanelOutcome {
    pub config_changed: bool,
    pub study_changed: bool,
    pub run_analysis: bool,
    pub run_study: bool,
}

pub fn show(
    ui: &mut Ui,
    lang: Lang,
    active_tab: &mut InputTab,
    state: &mut InputPanelState,
    config: &mut ProjectConfig,
    study_spec: &mut StudySpec,
    study_running: bool,
) -> InputPanelOutcome {
    let mut outcome = InputPanelOutcome::default();

    ui.horizontal_wrapped(|ui| {
        for tab in InputTab::ALL {
            if theme::tab_chip(ui, *active_tab == tab, tab.label(lang)).clicked() {
                *active_tab = tab;
            }
        }
    });
    ui.add_space(6.0);
    ui.separator();
    ui.add_space(6.0);

    ScrollArea::vertical()
        .id_salt("input_panel_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| match *active_tab {
            InputTab::Foundation => {
                outcome.config_changed |= show_foundation_tab(ui, lang, config);
            }
            InputTab::SoilProfile => {
                outcome.config_changed |= show_soil_profile_tab(ui, lang, state, config);
            }
            InputTab::OptionsCriteria => {
                outcome.config_changed |= show_options_criteria_tab(ui, lang, config);
            }
            InputTab::Study => {
                let (sc, rs) = show_study_tab(ui, lang, config, study_spec, study_running);
                outcome.study_changed |= sc;
                outcome.run_study |= rs;
            }
        });

    ui.add_space(8.0);
    ui.separator();
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if theme::accent_button(ui, tr(lang, "run_analysis_button")).clicked() {
            outcome.run_analysis = true;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let depth: f64 = config.soil_profile.iter().map(|l| l.thickness).sum();
            ui.label(
                RichText::new(format!(
                    "{}: {} | {:.1} m",
                    lang.pick("Layers", "Tabaka"),
                    config.soil_profile.len(),
                    depth
                ))
                .size(11.5)
                .color(TEXT_MUTED),
            );
        });
    });

    outcome
}

fn drag_f64(
    ui: &mut Ui,
    value: &mut f64,
    speed: f64,
    range: std::ops::RangeInclusive<f64>,
    suffix: &str,
    decimals: usize,
) -> bool {
    let mut dv = DragValue::new(value)
        .speed(speed)
        .range(range)
        .fixed_decimals(decimals);
    if !suffix.is_empty() {
        dv = dv.suffix(format!(" {suffix}"));
    }
    ui.add_sized([145.0, 22.0], dv).changed()
}

fn show_foundation_tab(ui: &mut Ui, lang: Lang, cfg: &mut ProjectConfig) -> bool {
    let mut changed = false;

    theme::section_card(ui, tr(lang, "group_project"), |ui| {
        Grid::new("project_grid")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                let title_lbl = ui.label(tr(lang, "title_label"));
                changed |= ui
                    .add(
                        TextEdit::singleline(&mut cfg.project_info.title)
                            .desired_width(f32::INFINITY),
                    )
                    .labelled_by(title_lbl.id)
                    .changed();
                ui.end_row();

                let analyst_lbl = ui.label(tr(lang, "analyst_label"));
                changed |= ui
                    .add(
                        TextEdit::singleline(&mut cfg.project_info.analyst)
                            .desired_width(f32::INFINITY),
                    )
                    .labelled_by(analyst_lbl.id)
                    .changed();
                ui.end_row();
            });
    });

    ui.add_space(8.0);

    let shape_title = if cfg.foundation.shape == Shape::Embankment {
        tr(lang, "group_embankment")
    } else {
        tr(lang, "group_foundation")
    };

    theme::section_card(ui, shape_title, |ui| {
        Grid::new("foundation_shape_grid")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                let shape_lbl = ui.label(tr(lang, "shape_label"));
                ComboBox::from_id_salt("foundation_shape_combo")
                    .selected_text(cfg.foundation.shape.label(lang))
                    .width(210.0)
                    .show_ui(ui, |ui| {
                        for sh in Shape::ALL {
                            if ui
                                .selectable_value(&mut cfg.foundation.shape, sh, sh.label(lang))
                                .changed()
                            {
                                changed = true;
                            }
                        }
                    })
                    .response
                    .labelled_by(shape_lbl.id);
                ui.end_row();
            });

        ui.add_space(4.0);

        if cfg.foundation.shape == Shape::Embankment {
            Grid::new("embankment_grid")
                .num_columns(2)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    ui.label(tr(lang, "emb_crest_label"));
                    changed |= drag_f64(ui, &mut cfg.embankment.crest, 0.25, 0.0..=500.0, "m", 2);
                    ui.end_row();

                    ui.label(tr(lang, "emb_height_label"));
                    changed |= drag_f64(ui, &mut cfg.embankment.height, 0.1, 0.1..=100.0, "m", 2);
                    ui.end_row();

                    ui.label(tr(lang, "emb_slope_left_label"));
                    changed |=
                        drag_f64(ui, &mut cfg.embankment.slope_left, 0.25, 1.0..=90.0, "°", 2);
                    ui.end_row();

                    ui.label(tr(lang, "emb_slope_right_label"));
                    changed |= drag_f64(
                        ui,
                        &mut cfg.embankment.slope_right,
                        0.25,
                        1.0..=90.0,
                        "°",
                        2,
                    );
                    ui.end_row();

                    ui.label(tr(lang, "emb_gamma_label"));
                    changed |= drag_f64(ui, &mut cfg.embankment.gamma, 0.2, 1.0..=40.0, "kN/m³", 2);
                    ui.end_row();
                });

            ui.add_space(4.0);
            ui.label(
                RichText::new(tr(lang, "emb_note"))
                    .size(11.0)
                    .color(TEXT_MUTED),
            );
        } else {
            Grid::new("footing_grid")
                .num_columns(2)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    ui.label(tr(lang, "B_label"));
                    changed |= drag_f64(ui, &mut cfg.foundation.b, 0.1, 0.1..=500.0, "m", 2);
                    ui.end_row();

                    ui.label(tr(lang, "L_label"));
                    let is_rect = cfg.foundation.shape == Shape::Rectangle;
                    ui.add_enabled_ui(is_rect, |ui| {
                        changed |= drag_f64(ui, &mut cfg.foundation.l, 0.1, 0.1..=1000.0, "m", 2);
                    });
                    ui.end_row();

                    ui.label(tr(lang, "Df_label"));
                    changed |= drag_f64(ui, &mut cfg.foundation.df, 0.05, 0.0..=100.0, "m", 2);
                    ui.end_row();

                    ui.label(tr(lang, "q_label"));
                    changed |= drag_f64(ui, &mut cfg.foundation.q, 1.0, 0.0..=5000.0, "kPa", 1);
                    ui.end_row();
                });

            ui.add_space(4.0);
            changed |= ui
                .checkbox(&mut cfg.foundation.net_pressure, tr(lang, "net_label"))
                .changed();
        }
    });

    ui.add_space(8.0);

    theme::section_card(ui, tr(lang, "group_water"), |ui| {
        Grid::new("water_grid")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                ui.label(tr(lang, "water_depth_label"));
                changed |= drag_f64(ui, &mut cfg.groundwater.depth, 0.1, 0.0..=500.0, "m", 2);
                ui.end_row();

                ui.label(tr(lang, "gamma_w_label"));
                changed |= drag_f64(
                    ui,
                    &mut cfg.groundwater.gamma_water,
                    0.01,
                    0.1..=20.0,
                    "kN/m³",
                    2,
                );
                ui.end_row();
            });
    });

    changed
}

fn show_soil_profile_tab(
    ui: &mut Ui,
    lang: Lang,
    state: &mut InputPanelState,
    cfg: &mut ProjectConfig,
) -> bool {
    let mut changed = false;
    if state.selected_layer >= cfg.soil_profile.len() {
        state.selected_layer = cfg.soil_profile.len().saturating_sub(1);
    }

    let total_depth: f64 = cfg.soil_profile.iter().map(|l| l.thickness).sum();

    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!(
                "{}: {total_depth:.2} m  ({} {})",
                lang.pick("Total depth", "Toplam derinlik"),
                cfg.soil_profile.len(),
                lang.pick("layers", "tabaka"),
            ))
            .font(theme::bold_font(12.0))
            .color(ACCENT),
        );
    });
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        if theme::secondary_button(ui, lang.pick("+ Granular", "+ Granüler")).clicked() {
            let name = format!(
                "{} {}",
                tr(lang, "behaviour_granular"),
                cfg.soil_profile.len() + 1
            );
            cfg.soil_profile.push(SoilLayerInput::granular_preset(name));
            state.selected_layer = cfg.soil_profile.len() - 1;
            changed = true;
        }
        if theme::secondary_button(ui, lang.pick("+ Cohesive", "+ Kohezyonlu")).clicked() {
            let name = format!(
                "{} {}",
                tr(lang, "behaviour_cohesive"),
                cfg.soil_profile.len() + 1
            );
            cfg.soil_profile.push(SoilLayerInput::cohesive_preset(name));
            state.selected_layer = cfg.soil_profile.len() - 1;
            changed = true;
        }
        let can_up = state.selected_layer > 0 && !cfg.soil_profile.is_empty();
        ui.add_enabled_ui(can_up, |ui| {
            if theme::secondary_button(ui, "↑").clicked() {
                cfg.soil_profile
                    .swap(state.selected_layer, state.selected_layer - 1);
                state.selected_layer -= 1;
                changed = true;
            }
        });
        let can_down = state.selected_layer + 1 < cfg.soil_profile.len();
        ui.add_enabled_ui(can_down, |ui| {
            if theme::secondary_button(ui, "↓").clicked() {
                cfg.soil_profile
                    .swap(state.selected_layer, state.selected_layer + 1);
                state.selected_layer += 1;
                changed = true;
            }
        });
        let can_del = cfg.soil_profile.len() > 1;
        ui.add_enabled_ui(can_del, |ui| {
            if theme::secondary_button(ui, lang.pick("Remove", "Sil")).clicked() {
                cfg.soil_profile.remove(state.selected_layer);
                if state.selected_layer >= cfg.soil_profile.len() {
                    state.selected_layer = cfg.soil_profile.len().saturating_sub(1);
                }
                changed = true;
            }
        });
    });

    ui.add_space(6.0);

    egui::Frame::new()
        .fill(theme::BG_SURFACE)
        .stroke(egui::Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(6))
        .inner_margin(egui::Margin::same(6))
        .show(ui, |ui| {
            egui::ScrollArea::horizontal()
                .id_salt("soil_table_hscroll")
                .show(ui, |ui| {
                    let headers = [
                        "#",
                        tr(lang, "col_name"),
                        tr(lang, "col_thickness"),
                        tr(lang, "col_behaviour"),
                        tr(lang, "col_gamma"),
                        tr(lang, "col_gamma_sat"),
                        tr(lang, "col_E"),
                        tr(lang, "col_nu"),
                        tr(lang, "col_Cc"),
                        tr(lang, "col_Cr"),
                        tr(lang, "col_e0"),
                        tr(lang, "col_OCR"),
                        tr(lang, "col_cv"),
                        tr(lang, "col_Calpha"),
                        tr(lang, "col_drainage"),
                    ];
                    TableBuilder::new(ui)
                        .id_salt("soil_profile_table")
                        .striped(true)
                        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                        .min_scrolled_height(260.0)
                        .max_scroll_height(420.0)
                        .column(Column::exact(28.0))
                        .column(Column::initial(124.0).resizable(true))
                        .column(Column::exact(58.0))
                        .column(Column::exact(96.0))
                        .column(Column::exact(58.0))
                        .column(Column::exact(58.0))
                        .column(Column::exact(62.0))
                        .column(Column::exact(50.0))
                        .column(Column::exact(54.0))
                        .column(Column::exact(54.0))
                        .column(Column::exact(54.0))
                        .column(Column::exact(54.0))
                        .column(Column::exact(64.0))
                        .column(Column::exact(58.0))
                        .column(Column::exact(96.0))
                        .header(26.0, |mut header| {
                            for h in headers {
                                header.col(|ui| {
                                    ui.label(
                                        RichText::new(h)
                                            .font(theme::bold_font(11.5))
                                            .color(TEXT_SECONDARY),
                                    );
                                });
                            }
                        })
                        .body(|mut body| {
                            for (idx, layer) in cfg.soil_profile.iter_mut().enumerate() {
                                let selected = state.selected_layer == idx;
                                let is_coh = layer.behaviour == Behaviour::Cohesive;
                                body.row(26.0, |mut row| {
                                    row.set_selected(selected);
                                    row.col(|ui| {
                                        if ui
                                            .selectable_label(selected, format!("{}", idx + 1))
                                            .clicked()
                                        {
                                            state.selected_layer = idx;
                                        }
                                    });
                                    row.col(|ui| {
                                        let r = ui
                                            .add(
                                                TextEdit::singleline(&mut layer.name)
                                                    .desired_width(116.0),
                                            )
                                            .accessible_name(format!(
                                                "{} {}",
                                                tr(lang, "col_name"),
                                                idx + 1
                                            ));
                                        if r.gained_focus() {
                                            state.selected_layer = idx;
                                        }
                                        changed |= r.changed();
                                    });
                                    row.col(|ui| {
                                        changed |= table_f64(
                                            ui,
                                            &mut layer.thickness,
                                            0.1,
                                            0.05..=500.0,
                                            2,
                                        );
                                    });
                                    row.col(|ui| {
                                        let prev = layer.behaviour;
                                        ComboBox::from_id_salt(("layer_behaviour", idx))
                                            .selected_text(layer.behaviour.label(lang))
                                            .width(88.0)
                                            .show_ui(ui, |ui| {
                                                for b in Behaviour::ALL {
                                                    ui.selectable_value(
                                                        &mut layer.behaviour,
                                                        b,
                                                        b.label(lang),
                                                    );
                                                }
                                            })
                                            .response
                                            .accessible_name(format!(
                                                "{} {}",
                                                tr(lang, "col_behaviour"),
                                                idx + 1
                                            ));
                                        if layer.behaviour != prev {
                                            if layer.behaviour == Behaviour::Cohesive
                                                && layer.cc == 0.0
                                                && layer.cr == 0.0
                                            {
                                                let preset = SoilLayerInput::cohesive_preset(
                                                    layer.name.clone(),
                                                );
                                                layer.nu = preset.nu;
                                                layer.cc = preset.cc;
                                                layer.cr = preset.cr;
                                                layer.e0 = preset.e0;
                                                layer.ocr = preset.ocr;
                                                layer.cv = preset.cv;
                                                layer.calpha = preset.calpha;
                                            }
                                            changed = true;
                                        }
                                    });
                                    row.col(|ui| {
                                        changed |=
                                            table_f64(ui, &mut layer.gamma, 0.1, 1.0..=35.0, 1);
                                    });
                                    row.col(|ui| {
                                        changed |=
                                            table_f64(ui, &mut layer.gamma_sat, 0.1, 5.0..=35.0, 1);
                                    });
                                    row.col(|ui| {
                                        changed |=
                                            table_f64(ui, &mut layer.e_mpa, 0.5, 0.1..=5000.0, 1);
                                    });
                                    row.col(|ui| {
                                        changed |= table_f64(ui, &mut layer.nu, 0.01, 0.0..=0.5, 2);
                                    });
                                    row.col(|ui| {
                                        ui.add_enabled_ui(is_coh, |ui| {
                                            changed |=
                                                table_f64(ui, &mut layer.cc, 0.01, 0.0..=5.0, 3);
                                        });
                                    });
                                    row.col(|ui| {
                                        ui.add_enabled_ui(is_coh, |ui| {
                                            changed |=
                                                table_f64(ui, &mut layer.cr, 0.005, 0.0..=2.0, 3);
                                        });
                                    });
                                    row.col(|ui| {
                                        ui.add_enabled_ui(is_coh, |ui| {
                                            changed |=
                                                table_f64(ui, &mut layer.e0, 0.02, 0.05..=10.0, 2);
                                        });
                                    });
                                    row.col(|ui| {
                                        ui.add_enabled_ui(is_coh, |ui| {
                                            changed |=
                                                table_f64(ui, &mut layer.ocr, 0.05, 0.5..=30.0, 2);
                                        });
                                    });
                                    row.col(|ui| {
                                        ui.add_enabled_ui(is_coh, |ui| {
                                            changed |=
                                                table_f64(ui, &mut layer.cv, 0.1, 0.0..=500.0, 2);
                                        });
                                    });
                                    row.col(|ui| {
                                        ui.add_enabled_ui(is_coh, |ui| {
                                            changed |= table_f64(
                                                ui,
                                                &mut layer.calpha,
                                                0.001,
                                                0.0..=0.5,
                                                4,
                                            );
                                        });
                                    });
                                    row.col(|ui| {
                                        ui.add_enabled_ui(is_coh, |ui| {
                                            let prev = layer.drainage;
                                            ComboBox::from_id_salt(("layer_drainage", idx))
                                                .selected_text(layer.drainage.label(lang))
                                                .width(88.0)
                                                .show_ui(ui, |ui| {
                                                    for d in Drainage::ALL {
                                                        ui.selectable_value(
                                                            &mut layer.drainage,
                                                            d,
                                                            d.label(lang),
                                                        );
                                                    }
                                                })
                                                .response
                                                .accessible_name(format!(
                                                    "{} {}",
                                                    tr(lang, "col_drainage"),
                                                    idx + 1
                                                ));
                                            if layer.drainage != prev {
                                                changed = true;
                                            }
                                        });
                                    });
                                });
                            }
                        });
                });
        });

    ui.add_space(6.0);
    ui.label(
        RichText::new(tr(lang, "soil_note"))
            .size(11.0)
            .color(TEXT_MUTED),
    );

    changed
}

fn table_f64(
    ui: &mut Ui,
    value: &mut f64,
    speed: f64,
    range: std::ops::RangeInclusive<f64>,
    decimals: usize,
) -> bool {
    ui.add(
        DragValue::new(value)
            .speed(speed)
            .range(range)
            .fixed_decimals(decimals),
    )
    .changed()
}

fn show_options_criteria_tab(ui: &mut Ui, lang: Lang, cfg: &mut ProjectConfig) -> bool {
    let mut changed = false;
    let is_emb = cfg.foundation.shape == Shape::Embankment;

    theme::section_card(ui, tr(lang, "group_options"), |ui| {
        Grid::new("options_grid")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                let stress_lbl = ui.label(tr(lang, "stress_method_label"));
                ComboBox::from_id_salt("stress_method_combo")
                    .selected_text(cfg.options.stress_method.label(lang))
                    .width(205.0)
                    .show_ui(ui, |ui| {
                        for m in StressMethod::ALL {
                            if ui
                                .selectable_value(&mut cfg.options.stress_method, m, m.label(lang))
                                .changed()
                            {
                                changed = true;
                            }
                        }
                    })
                    .response
                    .labelled_by(stress_lbl.id);
                ui.end_row();

                let imm_lbl = ui.label(tr(lang, "immediate_method_label"));
                ui.add_enabled_ui(!is_emb, |ui| {
                    ComboBox::from_id_salt("immediate_method_combo")
                        .selected_text(cfg.options.immediate_method.label(lang))
                        .width(205.0)
                        .show_ui(ui, |ui| {
                            for m in ImmediateMethod::ALL {
                                if ui
                                    .selectable_value(
                                        &mut cfg.options.immediate_method,
                                        m,
                                        m.label(lang),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                            }
                        })
                        .response
                        .labelled_by(imm_lbl.id);
                });
                ui.end_row();

                let rig_lbl = ui.label(tr(lang, "rigidity_label"));
                ui.add_enabled_ui(!is_emb, |ui| {
                    ComboBox::from_id_salt("rigidity_combo")
                        .selected_text(cfg.options.rigidity.label(lang))
                        .width(205.0)
                        .show_ui(ui, |ui| {
                            for r in Rigidity::ALL {
                                if ui
                                    .selectable_value(&mut cfg.options.rigidity, r, r.label(lang))
                                    .changed()
                                {
                                    changed = true;
                                }
                            }
                        })
                        .response
                        .labelled_by(rig_lbl.id);
                });
                ui.end_row();

                ui.label(tr(lang, "sublayer_label"));
                changed |= drag_f64(ui, &mut cfg.options.sublayer, 0.05, 0.05..=5.0, "m", 2);
                ui.end_row();

                ui.label(tr(lang, "depth_ratio_label"));
                changed |= drag_f64(ui, &mut cfg.options.depth_ratio, 0.01, 0.0..=0.5, "", 2);
                ui.end_row();

                ui.label(tr(lang, "design_life_label"));
                changed |= drag_f64(
                    ui,
                    &mut cfg.options.design_life,
                    1.0,
                    0.1..=500.0,
                    lang.pick("yr", "yıl"),
                    1,
                );
                ui.end_row();
            });

        ui.add_space(4.0);
        changed |= ui
            .checkbox(&mut cfg.options.creep, tr(lang, "creep_label"))
            .changed();
        ui.add_space(4.0);
        ui.label(
            RichText::new(tr(lang, "options_note"))
                .size(11.0)
                .color(TEXT_MUTED),
        );
    });

    ui.add_space(8.0);

    theme::section_card(ui, tr(lang, "group_criteria"), |ui| {
        Grid::new("criteria_grid")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                ui.label(tr(lang, "s_allow_label"));
                changed |= drag_f64(ui, &mut cfg.criteria.s_allow, 5.0, 0.0..=5000.0, "mm", 1);
                ui.end_row();

                ui.label(tr(lang, "distortion_label"));
                changed |= drag_f64(
                    ui,
                    &mut cfg.criteria.distortion_allow,
                    10.0,
                    0.0..=10000.0,
                    "",
                    0,
                );
                ui.end_row();
            });

        ui.add_space(4.0);
        ui.label(
            RichText::new(tr(lang, "criteria_note"))
                .size(11.0)
                .color(TEXT_MUTED),
        );
    });

    changed
}

fn show_study_tab(
    ui: &mut Ui,
    lang: Lang,
    cfg: &ProjectConfig,
    spec: &mut StudySpec,
    study_running: bool,
) -> (bool, bool) {
    let mut changed = false;
    let mut run_study = false;

    theme::section_card(ui, tr(lang, "group_study"), |ui| {
        Grid::new("study_options_grid")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                let method_lbl = ui.label(tr(lang, "study_method"));
                ComboBox::from_id_salt("study_method_combo")
                    .selected_text(spec.method.label(lang))
                    .width(205.0)
                    .show_ui(ui, |ui| {
                        for m in SamplingMethod::ALL {
                            if ui
                                .selectable_value(&mut spec.method, m, m.label(lang))
                                .changed()
                            {
                                changed = true;
                            }
                        }
                    })
                    .response
                    .labelled_by(method_lbl.id);
                ui.end_row();

                ui.label(tr(lang, "study_n"));
                let sample_enabled = spec.method != SamplingMethod::Oat;
                ui.add_enabled_ui(sample_enabled, |ui| {
                    let mut n_u32 = spec.n as u32;
                    if ui
                        .add_sized(
                            [145.0, 22.0],
                            DragValue::new(&mut n_u32).speed(10).range(10..=20000),
                        )
                        .changed()
                    {
                        spec.n = n_u32 as usize;
                        changed = true;
                    }
                });
                ui.end_row();

                ui.label(tr(lang, "study_seed"));
                let mut seed_u32 = spec.seed as u32;
                if ui
                    .add_sized(
                        [145.0, 22.0],
                        DragValue::new(&mut seed_u32).speed(1).range(0..=999_999),
                    )
                    .changed()
                {
                    spec.seed = seed_u32 as u64;
                    changed = true;
                }
                ui.end_row();
            });

        ui.add_space(4.0);
        ui.label(
            RichText::new(tr(lang, "study_note"))
                .size(11.0)
                .color(TEXT_MUTED),
        );
    });

    ui.add_space(8.0);

    let choices = study::variable_choices(cfg, lang);

    ui.horizontal_wrapped(|ui| {
        if theme::secondary_button(ui, lang.pick("+ Add variable", "+ Değişken ekle")).clicked() {
            if let Some(first) = choices
                .iter()
                .find(|c| {
                    !spec
                        .variables
                        .iter()
                        .any(|existing| existing.path == c.value)
                })
                .or_else(|| choices.first())
            {
                let base = first.base;
                let (vmin, vmax) = if base > 0.0 {
                    (base * 0.8, base * 1.2)
                } else {
                    (0.0, 1.0)
                };
                spec.variables.push(StudyVariableSpec {
                    path: first.value.clone(),
                    label: first.label.clone(),
                    mode: if spec.method == SamplingMethod::Oat {
                        VarMode::Range
                    } else {
                        VarMode::Dist
                    },
                    min: vmin,
                    max: vmax,
                    dist: Distribution::Normal,
                    mean: base,
                    cov: 0.10,
                    n_points: 5,
                });
                changed = true;
            }
        }
        if theme::secondary_button(ui, lang.pick("Load example", "Örnek yükle")).clicked() {
            spec.variables = example_study_variables(cfg);
            for v in &mut spec.variables {
                v.label = study::pretty_label(cfg, &v.path, lang);
            }
            changed = true;
        }
        if !spec.variables.is_empty()
            && theme::secondary_button(ui, lang.pick("Clear", "Temizle")).clicked()
        {
            spec.variables.clear();
            changed = true;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_enabled_ui(!study_running && !spec.variables.is_empty(), |ui| {
                if theme::accent_button(ui, tr(lang, "study_run")).clicked() {
                    run_study = true;
                }
            });
        });
    });

    ui.add_space(6.0);

    if spec.variables.is_empty() {
        theme::card_frame().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new(tr(lang, "study_no_vars")).color(WARN));
        });
    } else {
        let mut remove_idx: Option<usize> = None;
        for (idx, var) in spec.variables.iter_mut().enumerate() {
            theme::card_frame().show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("#{}", idx + 1))
                            .font(theme::bold_font(12.0))
                            .color(ACCENT),
                    );
                    let current_label = study::pretty_label(cfg, &var.path, lang);
                    ComboBox::from_id_salt(("study_var_path", idx))
                        .selected_text(current_label)
                        .width(195.0)
                        .show_ui(ui, |ui| {
                            for ch in &choices {
                                if ui
                                    .selectable_label(var.path == ch.value, &ch.label)
                                    .clicked()
                                {
                                    var.path = ch.value.clone();
                                    var.label = ch.label.clone();
                                    var.mean = ch.base;
                                    if ch.base > 0.0 {
                                        var.min = ch.base * 0.8;
                                        var.max = ch.base * 1.2;
                                    } else {
                                        var.min = 0.0;
                                        var.max = 1.0;
                                    }
                                    changed = true;
                                }
                            }
                        })
                        .response
                        .accessible_name(format!("{} {}", tr(lang, "col_param"), idx + 1));

                    ComboBox::from_id_salt(("study_var_mode", idx))
                        .selected_text(var.mode.label(lang))
                        .width(96.0)
                        .show_ui(ui, |ui| {
                            for m in VarMode::ALL {
                                if ui
                                    .selectable_value(&mut var.mode, m, m.label(lang))
                                    .changed()
                                {
                                    changed = true;
                                }
                            }
                        })
                        .response
                        .accessible_name(format!("{} {}", tr(lang, "col_mode"), idx + 1));

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("×").clicked() {
                            remove_idx = Some(idx);
                        }
                    });
                });

                ui.add_space(4.0);
                if var.mode == VarMode::Range {
                    ui.horizontal(|ui| {
                        ui.label(tr(lang, "col_min"));
                        changed |= ui
                            .add(DragValue::new(&mut var.min).speed(0.1).fixed_decimals(3))
                            .changed();
                        ui.label(tr(lang, "col_max"));
                        changed |= ui
                            .add(DragValue::new(&mut var.max).speed(0.1).fixed_decimals(3))
                            .changed();
                        ui.label(tr(lang, "col_points"));
                        let mut pts = var.n_points as u32;
                        if ui
                            .add(DragValue::new(&mut pts).speed(1).range(2..=51))
                            .changed()
                        {
                            var.n_points = pts as usize;
                            changed = true;
                        }
                    });
                } else {
                    ui.horizontal(|ui| {
                        ComboBox::from_id_salt(("study_var_dist", idx))
                            .selected_text(var.dist.label(lang))
                            .width(108.0)
                            .show_ui(ui, |ui| {
                                for d in Distribution::ALL {
                                    if ui
                                        .selectable_value(&mut var.dist, d, d.label(lang))
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                }
                            })
                            .response
                            .accessible_name(format!("{} {}", tr(lang, "col_dist"), idx + 1));
                        ui.label(tr(lang, "col_mean"));
                        changed |= ui
                            .add(DragValue::new(&mut var.mean).speed(0.1).fixed_decimals(3))
                            .changed();
                        ui.label(tr(lang, "col_cov"));
                        changed |= ui
                            .add(
                                DragValue::new(&mut var.cov)
                                    .speed(0.01)
                                    .range(0.0..=2.0)
                                    .fixed_decimals(3),
                            )
                            .changed();
                    });
                }
            });
            ui.add_space(4.0);
        }
        if let Some(rm) = remove_idx {
            spec.variables.remove(rm);
            changed = true;
        }
    }

    (changed, run_study)
}

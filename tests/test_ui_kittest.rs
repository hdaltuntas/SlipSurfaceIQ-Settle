use egui_kittest::Harness;

use slipsurface_settle::core::config::{SamplingMethod, Shape};
use slipsurface_settle::i18n::Lang;
use slipsurface_settle::ui::input_panel::InputTab;
use slipsurface_settle::ui::plots::AnalysisPlotKind;
use slipsurface_settle::ui::results_panel::ResultsTab;
use slipsurface_settle::ui::theme;
use slipsurface_settle::ui::SettleApp;

#[test]
fn ui_renders_all_tabs_plots_languages_and_about_without_missing_glyphs() {
    let app = SettleApp::new(Lang::Tr, None, None);
    let mut harness = Harness::builder()
        .with_size(egui::Vec2::new(1440.0, 900.0))
        .with_context_setup(theme::configure_context)
        .build_ui_state(|ui, state| state.ui_contents(ui), app);

    // 1. Default Turkish overview
    harness.step();
    assert!(harness.state().analysis.is_some());

    // 2. Exercise all 4 input tabs
    for tab in InputTab::ALL {
        harness.state_mut().input_tab = tab;
        harness.step();
    }

    // 3. Exercise all 7 interactive analysis plots in both TR and EN
    harness.state_mut().results_tab = ResultsTab::Charts;
    for lang in [Lang::Tr, Lang::En] {
        harness.state_mut().lang = lang;
        for kind in AnalysisPlotKind::ALL {
            harness.state_mut().plot_kind = kind;
            harness.state_mut().reset_plot_flag = true;
            harness.step();
        }
    }

    // 4. Exercise Embankment geometry across Schematic + Profile + Report
    harness.state_mut().config.foundation.shape = Shape::Embankment;
    harness.state_mut().recompute_analysis();
    harness.state_mut().results_tab = ResultsTab::Charts;
    harness.state_mut().plot_kind = AnalysisPlotKind::Schematic;
    harness.step();
    harness.state_mut().results_tab = ResultsTab::Report;
    harness.step();

    // 5. Exercise Study views (OAT & LHS Histogram/Scatter/Tornado)
    harness.state_mut().config.foundation.shape = Shape::Rectangle;
    harness.state_mut().recompute_analysis();
    harness.state_mut().study_spec.method = SamplingMethod::Lhs;
    harness.state_mut().study_spec.n = 25;
    harness.state_mut().run_study_blocking();
    harness.state_mut().results_tab = ResultsTab::Study;
    let views = harness
        .state()
        .study_result
        .as_ref()
        .expect("study")
        .available_views();
    for view in views {
        harness.state_mut().study_view = view;
        harness.state_mut().reset_plot_flag = true;
        harness.step();
    }

    // 6. Exercise About dialog in both languages
    harness.state_mut().show_about = true;
    harness.state_mut().lang = Lang::Tr;
    harness.step();
    harness.state_mut().lang = Lang::En;
    harness.step();
}

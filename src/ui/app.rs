//! Root `eframe::App` workbench state, menus, file dialogs, background study runner, and screenshot capture.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};

use egui::{
    Align2, CentralPanel, ColorImage, Context, CornerRadius, Frame, Key, Margin, MenuBar, Panel,
    RichText, Stroke, TextureHandle, TextureOptions, Ui, Vec2, ViewportCommand, Window,
};

use crate::core::config::{
    default_soil_profile, example_study_variables, CriteriaConfig, EmbankmentConfig,
    FoundationConfig, GroundwaterConfig, OptionsConfig, ProjectConfig, ProjectFile, ProjectInfo,
    SamplingMethod, Shape, StudySpec,
};
use crate::core::engine::SettlementAnalysis;
use crate::core::study::{self, Study, StudyOutput, StudyView};
use crate::core::summary;
use crate::i18n::{tr, Lang};
use crate::report;
use crate::{APP_NAME, APP_VERSION};

use super::about;
use super::input_panel::{self, InputPanelState, InputTab};
use super::plots::AnalysisPlotKind;
use super::results_panel::{self, ResultsTab};
use super::theme::{
    self, ACCENT, BAD, BG_CANVAS, BG_PANEL, BORDER_SUBTLE, OK, TEXT_MUTED, TEXT_PRIMARY,
    TEXT_SECONDARY,
};

#[derive(Debug, Clone)]
pub struct ScreenshotRequest {
    pub output_dir: PathBuf,
}

#[derive(Debug, Clone)]
enum PendingAction {
    NewProject,
    OpenProject(Option<PathBuf>),
    LoadDefaultExample,
    LoadEmbankmentExample,
    CloseWindow,
}

struct StudyWorker {
    done: Arc<AtomicUsize>,
    total: Arc<AtomicUsize>,
    cancel: Arc<AtomicBool>,
    rx: mpsc::Receiver<Result<Study, String>>,
}

struct ScreenshotMachine {
    output_dir: PathBuf,
    step: usize,
    stage_initialized: bool,
    warmup_frames: u8,
    in_flight: Option<PathBuf>,
    tx: mpsc::Sender<(PathBuf, Arc<ColorImage>)>,
    rx: mpsc::Receiver<(PathBuf, Arc<ColorImage>)>,
}

impl ScreenshotMachine {
    fn new(output_dir: PathBuf) -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            output_dir,
            step: 0,
            stage_initialized: false,
            warmup_frames: 4,
            in_flight: None,
            tx,
            rx,
        }
    }
}

pub struct SettleApp {
    pub lang: Lang,
    pub config: ProjectConfig,
    pub study_spec: StudySpec,
    pub project_path: Option<PathBuf>,
    pub dirty: bool,
    pub auto_run: bool,

    pub input_tab: InputTab,
    pub input_state: InputPanelState,
    pub results_tab: ResultsTab,
    pub plot_kind: AnalysisPlotKind,
    pub reset_plot_flag: bool,

    pub analysis: Option<SettlementAnalysis>,
    pub analysis_error: Option<String>,

    pub study_result: Option<Study>,
    pub study_error: Option<String>,
    pub study_view: StudyView,
    pub study_output: StudyOutput,
    pub scatter_var_idx: usize,
    worker: Option<StudyWorker>,

    pub show_about: bool,
    pending_action: Option<PendingAction>,
    allow_close: bool,
    pub status_msg: String,

    brand_tex: Option<TextureHandle>,
    screenshot_machine: Option<ScreenshotMachine>,
}

impl Default for SettleApp {
    fn default() -> Self {
        Self::new(Lang::Tr, None, None)
    }
}

impl SettleApp {
    pub fn new(
        lang: Lang,
        initial_project: Option<PathBuf>,
        screenshot_req: Option<ScreenshotRequest>,
    ) -> Self {
        let mut config = ProjectConfig::default();
        let mut study_spec = StudySpec {
            variables: example_study_variables(&config),
            ..StudySpec::default()
        };
        let mut project_path = None;
        let mut status_msg = String::new();

        if let Some(path) = initial_project {
            match ProjectFile::load_from_path(&path) {
                Ok(pf) => {
                    config = pf.config;
                    study_spec = pf.study;
                    project_path = Some(path);
                }
                Err(e) => {
                    status_msg = e;
                }
            }
        }

        let mut app = Self {
            lang,
            config,
            study_spec,
            project_path,
            dirty: false,
            auto_run: true,
            input_tab: InputTab::Foundation,
            input_state: InputPanelState::default(),
            results_tab: ResultsTab::Summary,
            plot_kind: AnalysisPlotKind::Schematic,
            reset_plot_flag: false,
            analysis: None,
            analysis_error: None,
            study_result: None,
            study_error: None,
            study_view: StudyView::Hist,
            study_output: StudyOutput::STotal,
            scatter_var_idx: 0,
            worker: None,
            show_about: false,
            pending_action: None,
            allow_close: false,
            status_msg,
            brand_tex: None,
            screenshot_machine: screenshot_req.map(|r| ScreenshotMachine::new(r.output_dir)),
        };
        app.refresh_study_labels();
        app.recompute_analysis();
        app
    }

    pub fn recompute_analysis(&mut self) {
        match SettlementAnalysis::from_config(self.config.clone()) {
            Ok(mut a) => match a.run() {
                Ok(_) => {
                    self.analysis = Some(a);
                    self.analysis_error = None;
                }
                Err(err) => {
                    self.analysis = None;
                    self.analysis_error = Some(err.explain(self.lang));
                }
            },
            Err(err) => {
                self.analysis = None;
                self.analysis_error = Some(err.explain(self.lang));
            }
        }
    }

    pub fn toggle_language(&mut self) {
        self.lang = self.lang.toggle();
        self.refresh_study_labels();
        if let Some(err_check) = SettlementAnalysis::from_config(self.config.clone()).err() {
            self.analysis_error = Some(err_check.explain(self.lang));
        }
        self.reset_plot_flag = true;
    }

    fn refresh_study_labels(&mut self) {
        for v in &mut self.study_spec.variables {
            v.label = study::pretty_label(&self.config, &v.path, self.lang);
        }
        if let Some(st) = &mut self.study_result {
            for v in &mut st.variables {
                v.label = study::pretty_label(&self.config, &v.path, self.lang);
            }
        }
    }

    pub fn start_study_background(&mut self, ctx: &Context) {
        if self.worker.is_some() {
            return;
        }
        let cfg = self.config.clone();
        let spec = self.study_spec.clone();
        let lang = self.lang;
        match Study::new(cfg, &spec, lang) {
            Ok(mut study_inst) => {
                self.study_error = None;
                let total_est = if study_inst.method == SamplingMethod::Oat {
                    study_inst
                        .variables
                        .iter()
                        .filter(|v| v.mode == crate::core::config::VarMode::Range)
                        .map(|v| v.n_points.max(2))
                        .sum()
                } else {
                    study_inst.n.max(1)
                };
                let done = Arc::new(AtomicUsize::new(0));
                let total = Arc::new(AtomicUsize::new(total_est));
                let cancel = Arc::new(AtomicBool::new(false));
                let (tx, rx) = mpsc::channel();

                let done_bg = Arc::clone(&done);
                let total_bg = Arc::clone(&total);
                let cancel_bg = Arc::clone(&cancel);
                let ctx_bg = ctx.clone();

                std::thread::spawn(move || {
                    study_inst.run_with_progress(
                        |d, t| {
                            done_bg.store(d, Ordering::Relaxed);
                            total_bg.store(t, Ordering::Relaxed);
                            ctx_bg.request_repaint();
                        },
                        || cancel_bg.load(Ordering::Relaxed),
                        lang,
                    );
                    let _ = tx.send(Ok(study_inst));
                    ctx_bg.request_repaint();
                });

                self.worker = Some(StudyWorker {
                    done,
                    total,
                    cancel,
                    rx,
                });
                self.results_tab = ResultsTab::Study;
            }
            Err(err) => {
                self.study_error = Some(err);
                self.results_tab = ResultsTab::Study;
            }
        }
    }

    pub fn run_study_blocking(&mut self) {
        match Study::new(self.config.clone(), &self.study_spec, self.lang) {
            Ok(mut st) => {
                st.run(self.lang);
                self.study_view = st
                    .available_views()
                    .first()
                    .copied()
                    .unwrap_or(StudyView::Hist);
                self.study_output = st
                    .default_outputs()
                    .first()
                    .copied()
                    .unwrap_or(StudyOutput::STotal);
                self.study_result = Some(st);
                self.study_error = None;
            }
            Err(err) => {
                self.study_error = Some(err);
            }
        }
    }

    fn tick_background_study(&mut self, ctx: &Context) {
        let mut finished: Option<Result<Study, String>> = None;
        if let Some(w) = &self.worker {
            match w.rx.try_recv() {
                Ok(res) => finished = Some(res),
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    finished = Some(Err("Study worker terminated unexpectedly.".to_string()));
                }
            }
        }
        if let Some(res) = finished {
            self.worker = None;
            match res {
                Ok(st) => {
                    self.study_view = st
                        .available_views()
                        .first()
                        .copied()
                        .unwrap_or(StudyView::Hist);
                    self.study_output = st
                        .default_outputs()
                        .first()
                        .copied()
                        .unwrap_or(StudyOutput::STotal);
                    self.study_result = Some(st);
                    self.study_error = None;
                    self.reset_plot_flag = true;
                }
                Err(err) => {
                    self.study_error = Some(err);
                }
            }
        }
    }

    fn apply_action(&mut self, action: PendingAction, ctx: &Context) {
        match action {
            PendingAction::NewProject => {
                self.config = ProjectConfig::default();
                self.study_spec = StudySpec {
                    variables: example_study_variables(&self.config),
                    ..StudySpec::default()
                };
                self.project_path = None;
                self.dirty = false;
                self.study_result = None;
                self.study_error = None;
                self.refresh_study_labels();
                self.recompute_analysis();
                self.reset_plot_flag = true;
            }
            PendingAction::OpenProject(maybe_path) => {
                let picked = maybe_path.or_else(|| {
                    rfd::FileDialog::new()
                        .add_filter("SlipSurfaceIQ Settle", &["settle", "json"])
                        .pick_file()
                });
                if let Some(path) = picked {
                    match ProjectFile::load_from_path(&path) {
                        Ok(pf) => {
                            self.config = pf.config;
                            self.study_spec = pf.study;
                            self.project_path = Some(path);
                            self.dirty = false;
                            self.study_result = None;
                            self.study_error = None;
                            self.refresh_study_labels();
                            self.recompute_analysis();
                            self.reset_plot_flag = true;
                            self.status_msg = self
                                .lang
                                .pick("Project loaded.", "Proje yüklendi.")
                                .to_string();
                        }
                        Err(e) => {
                            self.status_msg = e;
                        }
                    }
                }
            }
            PendingAction::LoadDefaultExample => {
                self.config = ProjectConfig::default();
                self.study_spec = StudySpec {
                    variables: example_study_variables(&self.config),
                    ..StudySpec::default()
                };
                self.project_path = None;
                self.dirty = false;
                self.study_result = None;
                self.study_error = None;
                self.refresh_study_labels();
                self.recompute_analysis();
                self.reset_plot_flag = true;
            }
            PendingAction::LoadEmbankmentExample => {
                self.config = ProjectConfig {
                    project_info: ProjectInfo {
                        title: self
                            .lang
                            .pick(
                                "Example: Roadway embankment on soft clay",
                                "Örnek: Yumuşak kil üzerinde yol dolgusu",
                            )
                            .to_string(),
                        analyst: String::new(),
                    },
                    foundation: FoundationConfig {
                        shape: Shape::Embankment,
                        ..FoundationConfig::default()
                    },
                    embankment: EmbankmentConfig::default(),
                    groundwater: GroundwaterConfig {
                        depth: 1.0,
                        gamma_water: 9.81,
                    },
                    soil_profile: default_soil_profile(),
                    options: OptionsConfig::default(),
                    criteria: CriteriaConfig {
                        s_allow: 250.0,
                        distortion_allow: 0.0,
                    },
                };
                self.study_spec = StudySpec {
                    variables: example_study_variables(&self.config),
                    ..StudySpec::default()
                };
                self.project_path = None;
                self.dirty = false;
                self.study_result = None;
                self.study_error = None;
                self.refresh_study_labels();
                self.recompute_analysis();
                self.reset_plot_flag = true;
            }
            PendingAction::CloseWindow => {
                self.allow_close = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }

    fn request_guarded_action(&mut self, action: PendingAction, ctx: &Context) {
        if self.dirty {
            self.pending_action = Some(action);
        } else {
            self.apply_action(action, ctx);
        }
    }

    fn save_project(&mut self, save_as: bool) -> bool {
        let target = if save_as || self.project_path.is_none() {
            rfd::FileDialog::new()
                .add_filter("SlipSurfaceIQ Settle", &["settle", "json"])
                .set_file_name("project.settle")
                .save_file()
        } else {
            self.project_path.clone()
        };

        if let Some(mut path) = target {
            if path.extension().is_none() {
                path.set_extension("settle");
            }
            let pf = ProjectFile::new(self.config.clone(), self.study_spec.clone());
            match pf.save_to_path(&path) {
                Ok(()) => {
                    self.project_path = Some(path);
                    self.dirty = false;
                    self.status_msg = self
                        .lang
                        .pick("Project saved.", "Proje kaydedildi.")
                        .to_string();
                    true
                }
                Err(e) => {
                    self.status_msg = e;
                    false
                }
            }
        } else {
            false
        }
    }

    fn export_html_dialog(&mut self) {
        if self.analysis.is_none() {
            return;
        }
        if let Some(mut path) = rfd::FileDialog::new()
            .add_filter("HTML Report", &["html"])
            .set_file_name("settlement_report.html")
            .save_file()
        {
            if path.extension().is_none() {
                path.set_extension("html");
            }
            if let Some(a) = self.analysis.as_mut() {
                match report::export_html(&path, a, self.lang, self.study_result.as_ref()) {
                    Ok(()) => {
                        self.status_msg = format!(
                            "{}: {}",
                            self.lang.pick("HTML exported", "HTML dışa aktarıldı"),
                            path.display()
                        );
                    }
                    Err(e) => self.status_msg = e,
                }
            }
        }
    }

    fn export_txt_dialog(&mut self) {
        let Some(a) = self.analysis.as_ref() else {
            return;
        };
        if let Some(mut path) = rfd::FileDialog::new()
            .add_filter("Text Report", &["txt"])
            .set_file_name("settlement_report.txt")
            .save_file()
        {
            if path.extension().is_none() {
                path.set_extension("txt");
            }
            match report::export_txt(&path, a, self.lang, self.study_result.as_ref()) {
                Ok(()) => {
                    self.status_msg = format!(
                        "{}: {}",
                        self.lang.pick("TXT exported", "TXT dışa aktarıldı"),
                        path.display()
                    );
                }
                Err(e) => self.status_msg = e,
            }
        }
    }

    fn export_csv_dialog(&mut self) {
        let Some(st) = self.study_result.as_ref() else {
            return;
        };
        if let Some(mut path) = rfd::FileDialog::new()
            .add_filter("CSV", &["csv"])
            .set_file_name("study_results.csv")
            .save_file()
        {
            if path.extension().is_none() {
                path.set_extension("csv");
            }
            match study::export_csv(st, &path) {
                Ok(()) => {
                    self.status_msg = format!(
                        "{}: {}",
                        self.lang.pick("CSV exported", "CSV dışa aktarıldı"),
                        path.display()
                    );
                }
                Err(e) => self.status_msg = e,
            }
        }
    }

    fn handle_close_request(&mut self, ctx: &Context) {
        let close_requested = ctx.input(|i| i.viewport().close_requested());
        if close_requested && self.dirty && !self.allow_close && self.screenshot_machine.is_none() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.pending_action = Some(PendingAction::CloseWindow);
        }
    }

    fn ensure_brand_texture(&mut self, ctx: &Context) {
        if self.brand_tex.is_some() {
            return;
        }
        if let Some(img) = theme::rasterize_svg(theme::SYMBOL_SVG, 64, 64) {
            let tex = ctx.load_texture("brand_symbol", img, TextureOptions::LINEAR);
            self.brand_tex = Some(tex);
        }
    }

    fn step_screenshot_machine(&mut self, ctx: &Context) {
        let Some(mut sm) = self.screenshot_machine.take() else {
            return;
        };

        // Check completed in-flight screenshot
        if let Ok((path, img)) = sm.rx.try_recv() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let w = img.width() as u32;
            let h = img.height() as u32;
            let rgba: Vec<u8> = img
                .pixels()
                .iter()
                .flat_map(|c| c.to_srgba_unmultiplied())
                .collect();
            if let Some(buf) = image::RgbaImage::from_raw(w, h, rgba) {
                let _ = buf.save(&path);
            }
            sm.in_flight = None;
            sm.step += 1;
            sm.stage_initialized = false;
            sm.warmup_frames = 5;
        }

        if sm.in_flight.is_none() {
            match sm.step {
                0 => {
                    if !sm.stage_initialized {
                        self.lang = Lang::Tr;
                        self.config = ProjectConfig::default();
                        self.study_spec = StudySpec {
                            variables: example_study_variables(&self.config),
                            ..StudySpec::default()
                        };
                        self.input_tab = InputTab::Foundation;
                        self.results_tab = ResultsTab::Summary;
                        self.refresh_study_labels();
                        self.recompute_analysis();
                        sm.stage_initialized = true;
                        sm.warmup_frames = 6;
                    }
                }
                1 => {
                    if !sm.stage_initialized {
                        self.lang = Lang::Tr;
                        self.input_tab = InputTab::SoilProfile;
                        self.results_tab = ResultsTab::Charts;
                        self.plot_kind = AnalysisPlotKind::Schematic;
                        self.reset_plot_flag = true;
                        sm.stage_initialized = true;
                        sm.warmup_frames = 5;
                    }
                }
                2 => {
                    if !sm.stage_initialized {
                        self.lang = Lang::En;
                        self.input_tab = InputTab::OptionsCriteria;
                        self.results_tab = ResultsTab::Charts;
                        self.plot_kind = AnalysisPlotKind::Time;
                        self.refresh_study_labels();
                        self.reset_plot_flag = true;
                        sm.stage_initialized = true;
                        sm.warmup_frames = 5;
                    }
                }
                3 => {
                    if !sm.stage_initialized {
                        self.lang = Lang::Tr;
                        self.input_tab = InputTab::Study;
                        self.results_tab = ResultsTab::Study;
                        self.study_spec = StudySpec {
                            method: SamplingMethod::Lhs,
                            n: 200,
                            seed: 42,
                            variables: example_study_variables(&self.config),
                        };
                        self.refresh_study_labels();
                        self.run_study_blocking();
                        self.study_view = StudyView::Hist;
                        self.study_output = StudyOutput::STotal;
                        self.reset_plot_flag = true;
                        sm.stage_initialized = true;
                        sm.warmup_frames = 5;
                    }
                }
                _ => {
                    self.allow_close = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                    return;
                }
            }

            if sm.warmup_frames > 0 {
                sm.warmup_frames -= 1;
            } else {
                let filename = match sm.step {
                    0 => "settle-overview-tr.png",
                    1 => "settle-charts-stress-bulb-tr.png",
                    2 => "settle-charts-time-en.png",
                    _ => "settle-study-lhs-tr.png",
                };
                let target = sm.output_dir.join(filename);
                sm.in_flight = Some(target.clone());
                let tx = sm.tx.clone();
                ctx.request_screenshot(move |img| {
                    let _ = tx.send((target, img));
                });
            }
        }

        ctx.request_repaint();
        self.screenshot_machine = Some(sm);
    }

    /// Public UI builder callable directly by both `eframe::App::ui` and `egui_kittest`.
    pub fn ui_contents(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.ensure_brand_texture(&ctx);
        self.tick_background_study(&ctx);
        self.handle_close_request(&ctx);

        if ctx.input(|i| i.key_pressed(Key::F5)) {
            self.recompute_analysis();
        }

        // Top panel: Menu bar + Brand header toolbar
        Panel::top("top_panel")
            .frame(
                Frame::new()
                    .fill(BG_PANEL)
                    .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                    .inner_margin(Margin::symmetric(10, 6)),
            )
            .show(ui, |ui| {
                self.show_top_bar(ui, &ctx);
            });

        // Bottom panel: Status headline & engineering checks
        Panel::bottom("bottom_status_bar")
            .frame(
                Frame::new()
                    .fill(BG_PANEL)
                    .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                    .inner_margin(Margin::symmetric(12, 5)),
            )
            .show(ui, |ui| {
                self.show_status_bar(ui);
            });

        // Left panel: Input workbench
        let study_running = self.worker.is_some();
        Panel::left("left_input_panel")
            .resizable(true)
            .default_size(470.0)
            .size_range(380.0..=640.0)
            .frame(
                Frame::new()
                    .fill(BG_PANEL)
                    .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                    .inner_margin(Margin::same(10)),
            )
            .show(ui, |ui| {
                let in_out = input_panel::show(
                    ui,
                    self.lang,
                    &mut self.input_tab,
                    &mut self.input_state,
                    &mut self.config,
                    &mut self.study_spec,
                    study_running,
                );
                if in_out.config_changed {
                    self.dirty = true;
                    self.refresh_study_labels();
                    if self.auto_run {
                        self.recompute_analysis();
                    }
                }
                if in_out.study_changed {
                    self.dirty = true;
                }
                if in_out.run_analysis {
                    self.recompute_analysis();
                }
                if in_out.run_study {
                    self.start_study_background(&ctx);
                }
            });

        // Central panel: Results tabs & plots
        CentralPanel::default()
            .frame(Frame::new().fill(BG_CANVAS).inner_margin(Margin::same(10)))
            .show(ui, |ui| {
                let progress = self
                    .worker
                    .as_ref()
                    .map(|w| {
                        (
                            w.done.load(Ordering::Relaxed),
                            w.total.load(Ordering::Relaxed),
                        )
                    })
                    .unwrap_or((0, 0));
                let has_vars = !self.study_spec.variables.is_empty();
                let res_out = results_panel::show(
                    ui,
                    self.lang,
                    &mut self.results_tab,
                    &mut self.plot_kind,
                    &mut self.reset_plot_flag,
                    self.analysis.as_mut(),
                    self.analysis_error.as_deref(),
                    self.study_result.as_ref(),
                    self.study_error.as_deref(),
                    study_running,
                    progress,
                    has_vars,
                    &mut self.study_view,
                    &mut self.study_output,
                    &mut self.scatter_var_idx,
                );

                if res_out.run_study {
                    self.start_study_background(&ctx);
                }
                if res_out.cancel_study {
                    if let Some(w) = &self.worker {
                        w.cancel.store(true, Ordering::Relaxed);
                    }
                }
                if res_out.export_csv {
                    self.export_csv_dialog();
                }
                if res_out.export_html {
                    self.export_html_dialog();
                }
                if res_out.export_txt {
                    self.export_txt_dialog();
                }
                if res_out.copy_summary {
                    if let Some(a) = &self.analysis {
                        let mut txt = summary::results_text(a, self.lang);
                        if let Some(st) = &self.study_result {
                            txt.push_str("\n\n");
                            txt.push_str(&study::summary_text(st, self.lang));
                        }
                        ctx.copy_text(txt);
                        self.status_msg = self
                            .lang
                            .pick("Summary copied to clipboard.", "Özet panoya kopyalandı.")
                            .to_string();
                    }
                }
            });

        // Modals
        about::show(
            &ctx,
            &mut self.show_about,
            self.lang,
            self.brand_tex.as_ref(),
        );
        self.show_confirm_modal(&ctx);

        self.step_screenshot_machine(&ctx);
    }

    fn show_top_bar(&mut self, ui: &mut Ui, ctx: &Context) {
        let lang = self.lang;
        MenuBar::new().ui(ui, |ui| {
            ui.menu_button(lang.pick("File", "Dosya"), |ui| {
                if ui.button(lang.pick("New project", "Yeni proje")).clicked() {
                    self.request_guarded_action(PendingAction::NewProject, ctx);
                    ui.close();
                }
                if ui.button(lang.pick("Open project…", "Proje aç…")).clicked() {
                    self.request_guarded_action(PendingAction::OpenProject(None), ctx);
                    ui.close();
                }
                if ui.button(lang.pick("Save", "Kaydet")).clicked() {
                    self.save_project(false);
                    ui.close();
                }
                if ui.button(lang.pick("Save as…", "Farklı kaydet…")).clicked() {
                    self.save_project(true);
                    ui.close();
                }
                ui.separator();
                if ui
                    .button(lang.pick(
                        "Load default example (Raft)",
                        "Varsayılan örneği yükle (Radye)",
                    ))
                    .clicked()
                {
                    self.request_guarded_action(PendingAction::LoadDefaultExample, ctx);
                    ui.close();
                }
                if ui
                    .button(lang.pick("Load embankment example", "Dolgu örneğini yükle"))
                    .clicked()
                {
                    self.request_guarded_action(PendingAction::LoadEmbankmentExample, ctx);
                    ui.close();
                }
                ui.separator();
                if ui
                    .add_enabled(
                        self.analysis.is_some(),
                        egui::Button::new(
                            lang.pick("Export HTML report…", "HTML rapor dışa aktar…"),
                        ),
                    )
                    .clicked()
                {
                    self.export_html_dialog();
                    ui.close();
                }
                if ui
                    .add_enabled(
                        self.analysis.is_some(),
                        egui::Button::new(lang.pick("Export TXT report…", "TXT rapor dışa aktar…")),
                    )
                    .clicked()
                {
                    self.export_txt_dialog();
                    ui.close();
                }
                if ui
                    .add_enabled(
                        self.study_result.is_some(),
                        egui::Button::new(tr(lang, "study_export_csv")),
                    )
                    .clicked()
                {
                    self.export_csv_dialog();
                    ui.close();
                }
                ui.separator();
                if ui.button(lang.pick("Quit", "Çıkış")).clicked() {
                    self.request_guarded_action(PendingAction::CloseWindow, ctx);
                    ui.close();
                }
            });

            ui.menu_button(lang.pick("Analysis", "Analiz"), |ui| {
                if ui
                    .button(format!("{} (F5)", tr(lang, "run_analysis_button")))
                    .clicked()
                {
                    self.recompute_analysis();
                    ui.close();
                }
                if ui
                    .add_enabled(
                        self.worker.is_none() && !self.study_spec.variables.is_empty(),
                        egui::Button::new(tr(lang, "study_run")),
                    )
                    .clicked()
                {
                    self.start_study_background(ctx);
                    ui.close();
                }
                ui.separator();
                ui.checkbox(
                    &mut self.auto_run,
                    lang.pick("Auto-run on edit", "Değişiklikte otomatik analiz"),
                );
            });

            ui.menu_button(lang.pick("View", "Görünüm"), |ui| {
                for tab in ResultsTab::ALL {
                    if ui
                        .selectable_label(self.results_tab == tab, tab.label(lang))
                        .clicked()
                    {
                        self.results_tab = tab;
                        ui.close();
                    }
                }
                ui.separator();
                if ui
                    .button(lang.pick("Reset plot view", "Grafik görünümünü sıfırla"))
                    .clicked()
                {
                    self.reset_plot_flag = true;
                    ui.close();
                }
                ui.separator();
                if ui.button(lang.switch_button_label()).clicked() {
                    self.toggle_language();
                    ui.close();
                }
            });

            ui.menu_button(lang.pick("Help", "Yardım"), |ui| {
                if ui
                    .button(lang.pick(
                        "About SlipSurfaceIQ Settle",
                        "SlipSurfaceIQ Settle Hakkında",
                    ))
                    .clicked()
                {
                    self.show_about = true;
                    ui.close();
                }
            });
        });

        ui.add_space(4.0);

        ui.horizontal(|ui| {
            if let Some(tex) = &self.brand_tex {
                ui.image((tex.id(), Vec2::splat(26.0)));
                ui.add_space(4.0);
            }
            ui.label(
                RichText::new(APP_NAME)
                    .font(theme::bold_font(15.5))
                    .color(TEXT_PRIMARY),
            );
            ui.label(
                RichText::new(format!("v{APP_VERSION}"))
                    .size(11.0)
                    .color(TEXT_MUTED),
            );
            ui.separator();

            let file_badge = self
                .project_path
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| {
                    if self.config.project_info.title.trim().is_empty() {
                        lang.pick("Untitled project", "Adsız proje").to_string()
                    } else {
                        self.config.project_info.title.clone()
                    }
                });
            let dirty_mark = if self.dirty { " ●" } else { "" };
            ui.label(
                RichText::new(format!("{file_badge}{dirty_mark}"))
                    .size(12.5)
                    .color(TEXT_SECONDARY),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if theme::secondary_button(ui, self.lang.switch_button_label()).clicked() {
                    self.toggle_language();
                }
                ui.add_enabled_ui(self.analysis.is_some(), |ui| {
                    if theme::secondary_button(ui, "HTML").clicked() {
                        self.export_html_dialog();
                    }
                });
                if theme::secondary_button(ui, lang.pick("Save", "Kaydet")).clicked() {
                    self.save_project(false);
                }
                if theme::accent_button(ui, tr(lang, "run_analysis_button")).clicked() {
                    self.recompute_analysis();
                }
            });
        });
    }

    fn show_status_bar(&self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if let Some(err) = &self.analysis_error {
                ui.label(RichText::new(err).size(12.0).color(BAD));
            } else if let Some(a) = &self.analysis {
                let headline = summary::headline(a, self.lang);
                let ok = a.results.as_ref().is_some_and(|r| {
                    r.checks.total.status != crate::core::engine::CheckStatus::NotOk
                });
                ui.label(
                    RichText::new(headline)
                        .size(12.0)
                        .color(if ok { OK } else { BAD }),
                );
            }

            if !self.status_msg.is_empty() {
                ui.separator();
                ui.label(RichText::new(&self.status_msg).size(11.5).color(ACCENT));
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!(
                        "{}  |  {}",
                        self.lang.code().to_ascii_uppercase(),
                        self.config.foundation.shape.label(self.lang)
                    ))
                    .size(11.5)
                    .color(TEXT_MUTED),
                );
            });
        });
    }

    fn show_confirm_modal(&mut self, ctx: &Context) {
        let Some(action) = self.pending_action.clone() else {
            return;
        };
        let lang = self.lang;
        let mut keep_open = true;
        Window::new(lang.pick("Unsaved changes", "Kaydedilmemiş değişiklikler"))
            .open(&mut keep_open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(lang.pick(
                    "Save changes to the current project before continuing?",
                    "Devam etmeden önce mevcut projedeki değişiklikler kaydedilsin mi?",
                ));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if theme::accent_button(ui, lang.pick("Save & continue", "Kaydet ve devam et"))
                        .clicked()
                        && self.save_project(false)
                    {
                        self.pending_action = None;
                        self.apply_action(action.clone(), ctx);
                    }
                    if theme::secondary_button(ui, lang.pick("Discard", "Kaydetme")).clicked() {
                        self.pending_action = None;
                        self.apply_action(action.clone(), ctx);
                    }
                    if theme::secondary_button(ui, tr(lang, "study_cancel")).clicked() {
                        self.pending_action = None;
                    }
                });
            });
        if !keep_open {
            self.pending_action = None;
        }
        let _ = CornerRadius::same(5);
    }
}

impl eframe::App for SettleApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.ui_contents(ui);
    }
}

//! Command-line interface for GUI launch, batch analysis, parametric studies, and example generation.

use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};

use crate::core::config::{example_study_variables, ProjectConfig, ProjectFile};
use crate::core::engine::SettlementAnalysis;
use crate::core::study::{self, Study};
use crate::core::summary;
use crate::i18n::Lang;
use crate::report;
use crate::ui::{theme, ScreenshotRequest, SettleApp};
use crate::APP_NAME;

#[derive(Debug, Parser)]
#[command(
    name = "slipsurface-settle",
    version,
    about = "SlipSurfaceIQ Settle — Standalone Rust / egui geotechnical settlement workbench"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Launch the interactive native desktop workbench (default).
    Gui {
        /// Optional path to a `.settle` or `.json` project file to open on startup.
        #[arg(short, long)]
        project: Option<PathBuf>,
        /// Initial UI language (`tr` or `en`).
        #[arg(long, default_value = "tr")]
        lang: String,
        /// Automatically capture multi-view PNG screenshots into DIR and exit.
        #[arg(long)]
        capture_screenshots: Option<PathBuf>,
    },
    /// Run a headless settlement analysis on a project file.
    Run {
        /// Input `.settle` or `.json` project file.
        project: PathBuf,
        /// Output language (`tr` or `en`).
        #[arg(long, default_value = "en")]
        lang: String,
        /// Optional path to write a self-contained HTML calculation report.
        #[arg(long)]
        html: Option<PathBuf>,
        /// Optional path to write a plain-text calculation report.
        #[arg(long)]
        txt: Option<PathBuf>,
    },
    /// Run a parametric / reliability study from a project file.
    Study {
        /// Input `.settle` or `.json` project file.
        project: PathBuf,
        /// Output language (`tr` or `en`).
        #[arg(long, default_value = "en")]
        lang: String,
        /// Optional path to write sample results as CSV.
        #[arg(long)]
        csv: Option<PathBuf>,
        /// Optional path to write a self-contained HTML calculation report with study results.
        #[arg(long)]
        html: Option<PathBuf>,
    },
    /// Write a complete example `.settle` project file.
    Example {
        /// Output `.settle` file path.
        output: PathBuf,
    },
}

pub fn run_cli() -> Result<(), String> {
    let cli = Cli::parse();
    match cli.command {
        None => launch_gui(None, Lang::Tr, None),
        Some(Command::Gui {
            project,
            lang,
            capture_screenshots,
        }) => launch_gui(
            project,
            Lang::from_code(&lang),
            capture_screenshots.map(|output_dir| ScreenshotRequest { output_dir }),
        ),
        Some(Command::Run {
            project,
            lang,
            html,
            txt,
        }) => {
            let out = execute_run(
                &project,
                Lang::from_code(&lang),
                html.as_deref(),
                txt.as_deref(),
            )?;
            println!("{out}");
            Ok(())
        }
        Some(Command::Study {
            project,
            lang,
            csv,
            html,
        }) => {
            let out = execute_study(
                &project,
                Lang::from_code(&lang),
                csv.as_deref(),
                html.as_deref(),
            )?;
            println!("{out}");
            Ok(())
        }
        Some(Command::Example { output }) => execute_example(&output),
    }
}

pub fn execute_example(output: &Path) -> Result<(), String> {
    let cfg = ProjectConfig::default();
    let mut pf = ProjectFile::new(
        cfg.clone(),
        crate::core::config::StudySpec {
            variables: example_study_variables(&cfg),
            ..Default::default()
        },
    );
    pf.save_to_path(output)?;
    let _ = &mut pf;
    Ok(())
}

pub fn execute_run(
    project: &Path,
    lang: Lang,
    html: Option<&Path>,
    txt: Option<&Path>,
) -> Result<String, String> {
    let pf = ProjectFile::load_from_path(project)?;
    let mut analysis = SettlementAnalysis::from_config(pf.config).map_err(|e| e.explain(lang))?;
    analysis.run().map_err(|e| e.explain(lang))?;
    if let Some(p) = html {
        report::export_html(p, &mut analysis, lang, None)?;
    }
    if let Some(p) = txt {
        report::export_txt(p, &analysis, lang, None)?;
    }
    Ok(summary::results_text(&analysis, lang))
}

pub fn execute_study(
    project: &Path,
    lang: Lang,
    csv: Option<&Path>,
    html: Option<&Path>,
) -> Result<String, String> {
    let pf = ProjectFile::load_from_path(project)?;
    let mut spec = pf.study;
    if spec.variables.is_empty() {
        spec.variables = example_study_variables(&pf.config);
    }
    let mut analysis =
        SettlementAnalysis::from_config(pf.config.clone()).map_err(|e| e.explain(lang))?;
    analysis.run().map_err(|e| e.explain(lang))?;

    let mut st = Study::new(pf.config, &spec, lang)?;
    st.run(lang);

    if let Some(p) = csv {
        study::export_csv(&st, p)?;
    }
    if let Some(p) = html {
        report::export_html(p, &mut analysis, lang, Some(&st))?;
    }
    Ok(study::summary_text(&st, lang))
}

fn launch_gui(
    initial_project: Option<PathBuf>,
    lang: Lang,
    screenshot_req: Option<ScreenshotRequest>,
) -> Result<(), String> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(APP_NAME)
        .with_inner_size([1440.0, 900.0])
        .with_min_inner_size([1080.0, 700.0]);
    if let Some(icon) = theme::app_icon_data() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };

    eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |cc| {
            theme::configure_context(&cc.egui_ctx);
            Ok(Box::new(SettleApp::new(
                lang,
                initial_project,
                screenshot_req,
            )))
        }),
    )
    .map_err(|e| format!("Failed to start GUI: {e}"))
}

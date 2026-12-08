use tempfile::tempdir;

use slipsurface_settle::cli::{execute_example, execute_run, execute_study};
use slipsurface_settle::core::config::{
    example_study_variables, ProjectConfig, ProjectFile, SamplingMethod, StudySpec,
    StudyVariableSpec, VarMode,
};
use slipsurface_settle::core::engine::SettlementAnalysis;
use slipsurface_settle::core::study::{export_csv, summary_text, Study, StudyOutput};
use slipsurface_settle::i18n::Lang;
use slipsurface_settle::report;

#[test]
fn settle_project_roundtrip_and_partial_json_compat() {
    let mut cfg = ProjectConfig::default();
    cfg.project_info.title = "Test Quay Wall".to_string();
    let spec = StudySpec {
        variables: example_study_variables(&cfg),
        ..Default::default()
    };
    let pf = ProjectFile::new(cfg.clone(), spec);
    let json = pf.to_pretty_json().expect("serialize");
    let loaded = ProjectFile::load_from_str(&json).expect("deserialize");
    assert_eq!(loaded.format, "slipsurface-settle");
    assert_eq!(loaded.version, "0.1");
    assert_eq!(loaded.config.project_info.title, "Test Quay Wall");
    assert_eq!(loaded.config.soil_profile.len(), 4);

    // Partial legacy/minimal JSON without format/soil_profile falls back to defaults
    let partial = r#"{"foundation": {"B": 5.5, "L": 12.0}}"#;
    let compat = ProjectFile::load_from_str(partial).expect("partial load");
    assert!((compat.config.foundation.b - 5.5).abs() < 1e-12);
    assert!((compat.config.foundation.l - 12.0).abs() < 1e-12);
    assert_eq!(compat.config.soil_profile.len(), 4);
}

#[test]
fn study_lhs_oat_mc_determinism_statistics_and_csv() {
    let cfg = ProjectConfig::default();

    // OAT deterministic test
    let oat_spec = StudySpec {
        method: SamplingMethod::Oat,
        n: 0,
        seed: 0,
        variables: vec![StudyVariableSpec {
            path: "foundation.q".to_string(),
            label: "q".to_string(),
            mode: VarMode::Range,
            min: 60.0,
            max: 140.0,
            n_points: 5,
            ..Default::default()
        }],
    };
    let mut oat = Study::new(cfg.clone(), &oat_spec, Lang::En).unwrap();
    oat.run(Lang::En);
    assert_eq!(oat.rows.len(), 5);
    let totals: Vec<f64> = oat.rows.iter().filter_map(|r| r.s_total).collect();
    assert!(totals.windows(2).all(|w| w[1] > w[0]));

    // LHS determinism + monotonicity + reliability CI bounds
    let lhs_spec = StudySpec {
        method: SamplingMethod::Lhs,
        n: 80,
        seed: 7,
        variables: example_study_variables(&cfg),
    };
    let mut st1 = Study::new(cfg.clone(), &lhs_spec, Lang::En).unwrap();
    let mut st2 = Study::new(cfg.clone(), &lhs_spec, Lang::En).unwrap();
    st1.run(Lang::En);
    st2.run(Lang::En);
    assert_eq!(st1.rows.len(), 80);
    assert_eq!(st1.rows[0].s_total, st2.rows[0].s_total);
    assert_eq!(st1.rows[79].s_total, st2.rows[79].s_total);

    let rho_q = st1.summary.spearman[&StudyOutput::STotal]["foundation.q"];
    assert!(rho_q > 0.3, "expected positive rho for q, got {rho_q}");

    for rel in &st1.summary.reliability {
        assert!(rel.pf_lo <= rel.pf && rel.pf <= rel.pf_hi);
    }

    let summary_str = summary_text(&st1, Lang::Tr);
    assert!(summary_str.contains("ÇALIŞMA SONUÇLARI"));

    let dir = tempdir().unwrap();
    let csv_path = dir.path().join("out.csv");
    export_csv(&st1, &csv_path).unwrap();
    let csv_text = std::fs::read_to_string(&csv_path).unwrap();
    assert!(csv_text.lines().count() >= 81);
    assert!(csv_text.contains("foundation.q,"));
    assert!(csv_text.contains(",s_total,"));
}

#[test]
fn html_and_txt_reports_and_cli_commands() {
    let mut cfg = ProjectConfig::default();
    cfg.project_info.title = "Dock <North> & Pier".to_string();
    let mut analysis = SettlementAnalysis::from_config(cfg.clone()).unwrap();
    analysis.run().unwrap();

    let mut st = Study::new(
        cfg.clone(),
        &StudySpec {
            method: SamplingMethod::Mc,
            n: 30,
            seed: 11,
            variables: example_study_variables(&cfg),
        },
        Lang::Tr,
    )
    .unwrap();
    st.run(Lang::Tr);

    let html_tr = report::build_html(&mut analysis, Lang::Tr, Some(&st));
    assert!(html_tr.contains("<svg"));
    assert!(html_tr.contains("@media print"));
    assert!(html_tr.contains("Dock &lt;North&gt; &amp; Pier"));

    let html_en = report::build_html(&mut analysis, Lang::En, None);
    assert!(html_en.contains("Calculation Report"));
    assert!(html_en.contains("3. Settlement"));

    let dir = tempdir().unwrap();
    let proj_path = dir.path().join("sample.settle");
    let html_path = dir.path().join("report.html");
    let txt_path = dir.path().join("report.txt");
    let csv_path = dir.path().join("study.csv");

    execute_example(&proj_path).unwrap();
    let run_out = execute_run(&proj_path, Lang::En, Some(&html_path), Some(&txt_path)).unwrap();
    assert!(run_out.contains("SETTLEMENT ANALYSIS RESULTS"));
    assert!(html_path.exists());
    assert!(txt_path.exists());

    let study_out = execute_study(&proj_path, Lang::Tr, Some(&csv_path), Some(&html_path)).unwrap();
    assert!(study_out.contains("ÇALIŞMA SONUÇLARI"));
    assert!(csv_path.exists());
}

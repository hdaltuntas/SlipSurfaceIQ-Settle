"""End-to-end tests for parametric/reliability studies, reports (PDF/HTML/DOCX), and CLI."""
from __future__ import annotations

import json

import pytest

from settle_app.cli import main as cli_main
from settle_app.core import forms, render, report, study_plots
from settle_app.core import study as study_mod
from settle_app.core.engine import SettlementAnalysis
from settle_app.core.i18n import TRANSLATIONS
from settle_app.core.plotting import PLOT_KEYS
from settle_app.core.study import Study, StudyVariable


def test_all_analysis_figures_render_to_png():
    analysis = SettlementAnalysis(forms.to_config(forms.defaults("tr")))
    analysis.run()
    for key in PLOT_KEYS:
        fig = render.analysis_figure(analysis, key, lang="tr", theme="dark")
        png = render.figure_to_png(fig)
        assert png[:8] == b"\x89PNG\r\n\x1a\n"
        assert len(png) > 4000


def test_lhs_study_exports_csv_xlsx_and_figures(tmp_path):
    cfg = forms.to_config(forms.defaults("en"))
    variables = [
        StudyVariable("foundation.q", mode="dist", dist="normal", mean=100.0, cov=0.10, label="q"),
        StudyVariable(
            "soil_profile.2.Cc", mode="dist", dist="lognormal", mean=0.32, cov=0.20, label="Cc"
        ),
    ]
    st = Study(cfg, variables, method="lhs", n=25, seed=42)
    st.run()
    assert len(st.rows) == 25
    text = study_plots.summary_text(st, TRANSLATIONS["tr"])
    assert "ÇALIŞMA SONUÇLARI" in text

    for view in render.available_study_views(st):
        fig = render.study_figure(st, view, "s_total", lang="tr", theme="dark")
        png = render.figure_to_png(fig)
        assert png[:8] == b"\x89PNG\r\n\x1a\n"

    csv_path = tmp_path / "study.csv"
    xlsx_path = tmp_path / "study.xlsx"
    study_mod.to_csv(st, str(csv_path))
    study_mod.to_xlsx(st, str(xlsx_path))
    assert csv_path.exists() and csv_path.stat().st_size > 100
    assert xlsx_path.exists() and xlsx_path.stat().st_size > 1000


@pytest.mark.parametrize("fmt", ["html", "pdf", "docx"])
def test_report_export_formats(tmp_path, fmt):
    cfg = forms.to_config(forms.defaults("tr"))
    analysis = SettlementAnalysis(cfg)
    analysis.run()
    out = tmp_path / f"report.{fmt}"
    report.export_report(str(out), analysis, lang="tr")
    assert out.exists() and out.stat().st_size > 2000


def test_cli_example_run_and_study(tmp_path):
    proj = tmp_path / "demo.settle"
    assert cli_main(["example", "-o", str(proj)]) == 0
    assert proj.exists()
    data = json.loads(proj.read_text(encoding="utf-8"))
    data["study"]["n"] = 12
    proj.write_text(json.dumps(data), encoding="utf-8")

    pdf_out = tmp_path / "demo.pdf"
    assert cli_main(["--lang", "tr", "run", str(proj), "-o", str(pdf_out)]) == 0
    assert pdf_out.exists() and pdf_out.stat().st_size > 2000

    csv_out = tmp_path / "demo.csv"
    assert cli_main(["--lang", "en", "study", str(proj), "-o", str(csv_out)]) == 0
    assert csv_out.exists() and csv_out.stat().st_size > 100

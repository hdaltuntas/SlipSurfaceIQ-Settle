"""Headless PySide6 UI tests for standalone SlipSurfaceIQ Settle."""
from __future__ import annotations

import os

os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")

import pytest
from PySide6.QtCore import Qt
from PySide6.QtWidgets import QApplication

from settle_app.core.plotting import PLOT_KEYS
from settle_app.ui.about import AboutDialog
from settle_app.ui.main_window import SettleMainWindow
from settle_app.ui.theme import stylesheet


@pytest.fixture(scope="session")
def qapp():
    app = QApplication.instance() or QApplication([])
    app.setStyleSheet(stylesheet())
    return app


@pytest.fixture
def window(qapp):
    win = SettleMainWindow(lang="tr")
    win.show()
    qapp.processEvents()
    yield win
    win.dirty = False
    win.close()
    qapp.processEvents()


def test_startup_runs_default_analysis_and_populates_summary(window):
    assert window.analysis is not None
    assert window.analysis.results["total"] > 0
    assert window.results_panel.cards[0].value_label.text().endswith("mm")
    assert window.results_panel.points_table.rowCount() == 4
    assert window.results_panel.layers_table.rowCount() >= 3
    assert "OTURMA ANALİZİ SONUÇLARI" in window.results_panel.report_text.toPlainText()
    assert not window.dirty


def test_dynamic_shape_visibility_for_embankment_and_circle(window, qapp):
    ip = window.input_panel
    # Switch to embankment
    idx = ip.cb_shape.findData("embankment")
    ip.cb_shape.setCurrentIndex(idx)
    qapp.processEvents()
    assert ip.grp_embankment.isVisible()
    assert not ip.sp_B.isVisible()
    assert not ip.cb_rigidity.isVisible()
    assert window.run_analysis(show_errors=False)
    assert window.analysis.embankment is not None

    # Switch to circle
    idx = ip.cb_shape.findData("circle")
    ip.cb_shape.setCurrentIndex(idx)
    qapp.processEvents()
    assert not ip.grp_embankment.isVisible()
    assert ip.sp_B.isVisible()
    assert not ip.sp_L.isVisible()
    assert window.run_analysis(show_errors=False)
    assert window.analysis.shape == "circle"


def test_smart_soil_editor_cohesive_cells_presets_and_reordering(window, qapp):
    se = window.input_panel.soil_editor
    initial_count = se.table.rowCount()
    assert initial_count == 4

    # Row 0 is granular: Cc column should NOT be editable
    cc_col = se._col_index("Cc")
    assert not (se.table.item(0, cc_col).flags() & Qt.ItemFlag.ItemIsEditable)
    # Row 2 is Soft clay (cohesive): Cc column SHOULD be editable
    assert bool(se.table.item(2, cc_col).flags() & Qt.ItemFlag.ItemIsEditable)

    # Add cohesive preset
    se._add_preset("cohesive")
    assert se.table.rowCount() == initial_count + 1
    assert bool(se.table.item(initial_count, cc_col).flags() & Qt.ItemFlag.ItemIsEditable)

    # Move newly added row up
    se.table.selectRow(initial_count)
    added_name = se.get_rows()[initial_count]["name"]
    se.move_selected(-1)
    assert se.get_rows()[initial_count - 1]["name"] == added_name

    # Remove row
    se.remove_selected()
    assert se.table.rowCount() == initial_count


def test_interactive_charts_draw_all_seven_figures(window, qapp):
    window.results_panel.tabs.setCurrentIndex(1)
    plot_widget = window.results_panel.analysis_plot
    for key in PLOT_KEYS:
        plot_widget._select_view(key)
        qapp.processEvents()
        assert plot_widget.current_view() == key
        assert len(plot_widget.figure.axes) >= 1


def test_bilingual_switch_preserves_inputs_and_retranslates(window, qapp):
    window.input_panel.sp_B.setValue(11.5)
    window.run_analysis(show_errors=False)
    before_total = window.analysis.results["total"]

    window.toggle_language()
    qapp.processEvents()
    assert window.lang == "en"
    assert window.input_panel.sp_B.value() == pytest.approx(11.5)
    assert "SETTLEMENT ANALYSIS RESULTS" in window.results_panel.report_text.toPlainText()
    assert window.analysis.results["total"] == pytest.approx(before_total)

    window.toggle_language()
    qapp.processEvents()
    assert window.lang == "tr"
    assert "OTURMA ANALİZİ SONUÇLARI" in window.results_panel.report_text.toPlainText()


def test_project_save_and_open_round_trip(window, tmp_path):
    window.input_panel.sp_B.setValue(9.25)
    window.input_panel.sp_q.setValue(140.0)
    proj_file = tmp_path / "roundtrip.settle"
    assert window._write_project(proj_file)
    assert not window.dirty

    # Change inputs, then reload saved file
    window.input_panel.sp_B.setValue(4.0)
    assert window.dirty
    assert window.open_project_file(str(proj_file))
    assert not window.dirty
    assert window.input_panel.sp_B.value() == pytest.approx(9.25)
    assert window.input_panel.sp_q.value() == pytest.approx(140.0)


def test_parametric_study_runs_in_background_and_populates_study_tab(window, qapp):
    window.load_example_project()
    window.input_panel.sp_study_n.setValue(16)
    window.start_study()
    assert window._study_worker is not None
    assert window._study_worker.wait(10000)
    qapp.processEvents()

    assert window.study is not None
    assert len(window.study.rows) == 16
    assert window.results_panel.btn_export_csv.isEnabled()
    assert window.results_panel.btn_export_xlsx.isEnabled()
    assert window.results_panel.study_table.rowCount() == 16
    assert len(window.results_panel.study_plot.figure.axes) >= 1


def test_about_dialog_renders_in_both_languages(qapp):
    for lang in ("tr", "en"):
        dlg = AboutDialog(lang=lang)
        assert dlg.library_table.rowCount() >= 5
        assert "AGPL-3.0-only" in dlg.overview.toPlainText()
        dlg.close()

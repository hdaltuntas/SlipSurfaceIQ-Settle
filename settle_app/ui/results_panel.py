"""Right-hand engineering results workspace for SlipSurfaceIQ Settle.

Four dedicated tabs:
  1. Summary      — 8 KPI MetricCards, warnings banner, stress summary strip,
                    evaluation points table, layer breakdown & consolidation time table
  2. Charts       — Embedded interactive Matplotlib canvas for all 7 analysis figures
  3. Study        — Parametric / reliability runner bar (Run / Cancel / Progress / CSV / XLSX),
                    interactive study plots (OAT / Hist / Scatter / Tornado), summary stats,
                    and sampled data preview table
  4. Report Text  — Full formatted calculation text with PDF / HTML / DOCX export buttons
"""
from __future__ import annotations

import math

from PySide6.QtCore import Qt, Signal
from PySide6.QtWidgets import (
    QAbstractItemView,
    QComboBox,
    QFrame,
    QGridLayout,
    QHBoxLayout,
    QHeaderView,
    QLabel,
    QPlainTextEdit,
    QProgressBar,
    QPushButton,
    QScrollArea,
    QTableWidget,
    QTableWidgetItem,
    QTabWidget,
    QVBoxLayout,
    QWidget,
)

from ..core import render, study_plots, summary
from ..core import study as study_mod
from ..core.i18n import TRANSLATIONS
from ..core.plotting import PLOT_KEYS, Plotter
from .plot_canvas import InteractivePlotWidget
from .widgets import MetricCard, WarningBanner, say


def _format_cell(value) -> str:
    if value is None or value == "":
        return ""
    if isinstance(value, bool):
        return "1" if value else "0"
    if isinstance(value, (int, float)):
        num = float(value)
        return "" if not math.isfinite(num) else f"{num:.4g}"
    return str(value)


def _readonly_table() -> QTableWidget:
    table = QTableWidget()
    table.setAlternatingRowColors(True)
    table.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
    table.setSelectionBehavior(QAbstractItemView.SelectionBehavior.SelectRows)
    table.verticalHeader().setVisible(False)
    table.verticalHeader().setDefaultSectionSize(28)
    header = table.horizontalHeader()
    header.setSectionResizeMode(QHeaderView.ResizeMode.Stretch)
    return table


class ResultsPanel(QWidget):
    """Structured results viewer with interactive Matplotlib charts and study runner."""

    studyRunRequested = Signal()
    studyCancelRequested = Signal()
    exportCsvRequested = Signal()
    exportXlsxRequested = Signal()
    exportPdfRequested = Signal()
    exportHtmlRequested = Signal()
    exportDocxRequested = Signal()

    STUDY_TABLE_LIMIT = 500

    def __init__(self, lang: str = "tr", parent=None):
        super().__init__(parent)
        self.lang = lang
        self._analysis = None
        self._study = None

        layout = QVBoxLayout(self)
        layout.setContentsMargins(0, 0, 0, 0)
        layout.setSpacing(6)

        self.tabs = QTabWidget()
        layout.addWidget(self.tabs, 1)

        self._build_summary_tab()
        self._build_charts_tab()
        self._build_study_tab()
        self._build_report_tab()

        self.retranslate(lang)

    # ------------------------------------------------------------------ Tab 1: Summary
    def _build_summary_tab(self) -> None:
        container = QWidget()
        vbox = QVBoxLayout(container)
        vbox.setContentsMargins(10, 10, 10, 10)
        vbox.setSpacing(10)

        self.warning_banner = WarningBanner()
        vbox.addWidget(self.warning_banner)

        # 8 KPI Metric Cards in a 4x2 grid
        self.kpi_grid = QGridLayout()
        self.kpi_grid.setSpacing(8)
        self.cards: list[MetricCard] = []
        for idx in range(8):
            card = MetricCard()
            self.cards.append(card)
            self.kpi_grid.addWidget(card, idx // 4, idx % 4)
        vbox.addLayout(self.kpi_grid)

        # Stress & influence depth info strip
        self.stress_strip = QFrame()
        self.stress_strip.setObjectName("settleInfoStrip")
        strip_layout = QHBoxLayout(self.stress_strip)
        strip_layout.setContentsMargins(12, 8, 12, 8)
        self.lbl_stress_strip = QLabel("—")
        self.lbl_stress_strip.setWordWrap(True)
        strip_layout.addWidget(self.lbl_stress_strip)
        vbox.addWidget(self.stress_strip)

        # Evaluation Points panel
        pts_panel = QFrame()
        pts_panel.setObjectName("settleSectionPanel")
        pts_layout = QVBoxLayout(pts_panel)
        pts_layout.setContentsMargins(10, 8, 10, 10)
        pts_layout.setSpacing(6)
        self.lbl_points_heading = QLabel()
        self.lbl_points_heading.setObjectName("settleSectionHeading")
        self.points_table = _readonly_table()
        self.points_table.setColumnCount(5)
        self.points_table.setMinimumHeight(145)
        pts_layout.addWidget(self.lbl_points_heading)
        pts_layout.addWidget(self.points_table)
        vbox.addWidget(pts_panel)

        # Layer-by-layer breakdown panel
        lay_panel = QFrame()
        lay_panel.setObjectName("settleSectionPanel")
        lay_layout = QVBoxLayout(lay_panel)
        lay_layout.setContentsMargins(10, 8, 10, 10)
        lay_layout.setSpacing(6)
        self.lbl_layers_heading = QLabel()
        self.lbl_layers_heading.setObjectName("settleSectionHeading")
        self.layers_table = _readonly_table()
        self.layers_table.setColumnCount(9)
        self.layers_table.setMinimumHeight(165)
        self.layers_table.horizontalHeader().setSectionResizeMode(QHeaderView.ResizeMode.Interactive)
        self.layers_table.horizontalHeader().setStretchLastSection(True)
        lay_layout.addWidget(self.lbl_layers_heading)
        lay_layout.addWidget(self.layers_table)
        vbox.addWidget(lay_panel)

        vbox.addStretch(1)

        scroll = QScrollArea()
        scroll.setWidgetResizable(True)
        scroll.setFrameShape(QFrame.Shape.NoFrame)
        scroll.setWidget(container)
        self.tabs.addTab(scroll, "")

    # ------------------------------------------------------------------ Tab 2: Charts
    def _build_charts_tab(self) -> None:
        self.analysis_plot = InteractivePlotWidget(self.lang, self)
        self.analysis_plot.viewSelected.connect(self._draw_analysis_plot)
        self.tabs.addTab(self.analysis_plot, "")

    # ------------------------------------------------------------------ Tab 3: Study
    def _build_study_tab(self) -> None:
        page = QWidget()
        vbox = QVBoxLayout(page)
        vbox.setContentsMargins(10, 10, 10, 10)
        vbox.setSpacing(8)

        # Top study control bar
        ctrl = QHBoxLayout()
        ctrl.setSpacing(8)
        self.btn_study_run = QPushButton()
        self.btn_study_run.setObjectName("settlePrimaryBtn")
        self.btn_study_cancel = QPushButton()
        self.btn_study_cancel.setObjectName("settleDangerBtn")
        self.btn_study_cancel.setEnabled(False)
        self.study_progress = QProgressBar()
        self.study_progress.setRange(0, 100)
        self.study_progress.setValue(0)
        self.study_progress.setMinimumWidth(140)
        self.btn_export_csv = QPushButton()
        self.btn_export_csv.setEnabled(False)
        self.btn_export_xlsx = QPushButton()
        self.btn_export_xlsx.setEnabled(False)

        self.btn_study_run.clicked.connect(self.studyRunRequested.emit)
        self.btn_study_cancel.clicked.connect(self.studyCancelRequested.emit)
        self.btn_export_csv.clicked.connect(self.exportCsvRequested.emit)
        self.btn_export_xlsx.clicked.connect(self.exportXlsxRequested.emit)

        ctrl.addWidget(self.btn_study_run)
        ctrl.addWidget(self.btn_study_cancel)
        ctrl.addWidget(self.study_progress, 1)
        ctrl.addWidget(self.btn_export_csv)
        ctrl.addWidget(self.btn_export_xlsx)
        vbox.addLayout(ctrl)

        self.lbl_study_status = QLabel()
        self.lbl_study_status.setObjectName("settleHintLabel")
        vbox.addWidget(self.lbl_study_status)

        # Sub-tabs for study outputs
        self.study_subtabs = QTabWidget()

        # Sub-tab 1: Study Plot + Output Selector
        plot_tab = QWidget()
        pt_layout = QVBoxLayout(plot_tab)
        pt_layout.setContentsMargins(6, 6, 6, 6)
        pt_layout.setSpacing(6)
        out_row = QHBoxLayout()
        self.lbl_study_output = QLabel()
        self.cb_study_output = QComboBox()
        self.cb_study_output.setMinimumWidth(230)
        self.cb_study_output.currentIndexChanged.connect(lambda _i: self._draw_study_plot())
        out_row.addWidget(self.lbl_study_output)
        out_row.addWidget(self.cb_study_output)
        out_row.addStretch(1)
        pt_layout.addLayout(out_row)

        self.study_plot = InteractivePlotWidget(self.lang, self)
        self.study_plot.viewSelected.connect(lambda _k: self._draw_study_plot())
        pt_layout.addWidget(self.study_plot, 1)
        self.study_subtabs.addTab(plot_tab, "")

        # Sub-tab 2: Study Summary Text
        self.study_summary_text = QPlainTextEdit()
        self.study_summary_text.setObjectName("settleReportText")
        self.study_summary_text.setReadOnly(True)
        self.study_subtabs.addTab(self.study_summary_text, "")

        # Sub-tab 3: Sampled Data Table
        tbl_tab = QWidget()
        tbl_layout = QVBoxLayout(tbl_tab)
        tbl_layout.setContentsMargins(6, 6, 6, 6)
        tbl_layout.setSpacing(6)
        self.lbl_study_table_note = QLabel()
        self.lbl_study_table_note.setObjectName("settleHintLabel")
        self.lbl_study_table_note.setVisible(False)
        self.study_table = _readonly_table()
        self.study_table.horizontalHeader().setSectionResizeMode(QHeaderView.ResizeMode.Interactive)
        tbl_layout.addWidget(self.lbl_study_table_note)
        tbl_layout.addWidget(self.study_table, 1)
        self.study_subtabs.addTab(tbl_tab, "")

        vbox.addWidget(self.study_subtabs, 1)
        self.tabs.addTab(page, "")

    # ------------------------------------------------------------------ Tab 4: Calculation Report
    def _build_report_tab(self) -> None:
        page = QWidget()
        vbox = QVBoxLayout(page)
        vbox.setContentsMargins(10, 10, 10, 10)
        vbox.setSpacing(8)

        bar = QHBoxLayout()
        bar.setSpacing(8)
        self.lbl_export_title = QLabel()
        self.lbl_export_title.setObjectName("settleSectionHeading")
        self.btn_rep_pdf = QPushButton("PDF")
        self.btn_rep_pdf.setObjectName("settlePrimaryBtn")
        self.btn_rep_html = QPushButton("HTML")
        self.btn_rep_html.setObjectName("settleSecondaryBtn")
        self.btn_rep_docx = QPushButton("DOCX")
        self.btn_rep_docx.setObjectName("settleSecondaryBtn")

        self.btn_rep_pdf.clicked.connect(self.exportPdfRequested.emit)
        self.btn_rep_html.clicked.connect(self.exportHtmlRequested.emit)
        self.btn_rep_docx.clicked.connect(self.exportDocxRequested.emit)

        bar.addWidget(self.lbl_export_title)
        bar.addStretch(1)
        bar.addWidget(self.btn_rep_pdf)
        bar.addWidget(self.btn_rep_html)
        bar.addWidget(self.btn_rep_docx)
        vbox.addLayout(bar)

        self.report_text = QPlainTextEdit()
        self.report_text.setObjectName("settleReportText")
        self.report_text.setReadOnly(True)
        vbox.addWidget(self.report_text, 1)

        self.tabs.addTab(page, "")

    # ------------------------------------------------------------------ Retranslate
    def retranslate(self, lang: str) -> None:
        self.lang = lang
        L = TRANSLATIONS.get(lang, TRANSLATIONS["en"])

        self.tabs.setTabText(0, say(lang, "Summary", "Özet"))
        self.tabs.setTabText(1, say(lang, "Charts", "Grafikler"))
        self.tabs.setTabText(2, say(lang, "Study Results", "Parametrik Çalışma"))
        self.tabs.setTabText(3, say(lang, "Calculation Report", "Hesap Raporu"))

        self.lbl_points_heading.setText(L["res_points_title"])
        self.points_table.setHorizontalHeaderLabels(
            [
                L["head_point"],
                f"{L['head_immediate']} (mm)",
                f"{L['head_consolidation']} (mm)",
                f"{L['head_secondary']} (mm)",
                f"{L['head_total']} (mm)",
            ]
        )

        self.layers_table.setHorizontalHeaderLabels(
            [
                L["head_layer"],
                say(lang, "Method", "Yöntem"),
                f"{L['head_immediate']} (mm)",
                f"{L['head_consolidation']} (mm)",
                f"{L['head_secondary']} (mm)",
                f"{L['head_total']} (mm)",
                "H_dr (m)",
                "t50",
                "t90",
            ]
        )

        # Analysis chart pills
        active_fig = self.analysis_plot.current_view() or PLOT_KEYS[0]
        self.analysis_plot.retranslate(lang)
        self.analysis_plot.set_views([(k, L[f"fig_{k}"]) for k in PLOT_KEYS], active_key=active_fig)

        # Study controls
        self.btn_study_run.setText(L["study_run"])
        self.btn_study_cancel.setText(L["study_cancel"])
        self.btn_export_csv.setText(L["study_export_csv"])
        self.btn_export_xlsx.setText(L["study_export_xlsx"])
        self.lbl_study_output.setText(say(lang, "Output quantity:", "Çıktı büyüklüğü:"))
        self.lbl_study_table_note.setText(L["study_table_note"])
        self.study_subtabs.setTabText(0, say(lang, "Study Plots", "Çalışma Grafikleri"))
        self.study_subtabs.setTabText(
            1, say(lang, "Statistics / Reliability", "İstatistik / Güvenilirlik")
        )
        self.study_subtabs.setTabText(2, say(lang, "Sampled Table", "Örnek Tablosu"))
        self.study_plot.retranslate(lang)

        self.lbl_export_title.setText(
            say(lang, "Export full calculation report:", "Tam hesap raporunu dışa aktar:")
        )

        if self._analysis is not None:
            self.set_analysis(self._analysis)
        else:
            self.analysis_plot.clear_plot(
                say(
                    lang,
                    "Run analysis to view figures.",
                    "Grafikleri görmek için analizi çalıştırın.",
                )
            )

        if self._study is not None and self._study.rows:
            self.set_study(self._study)
        else:
            self.lbl_study_status.setText(L["study_no_data"])
            self.study_plot.clear_plot(L["study_no_data"])

    # ------------------------------------------------------------------ Populate Analysis Results
    def set_analysis(self, analysis) -> None:
        self._analysis = analysis
        L = TRANSLATIONS.get(self.lang, TRANSLATIONS["en"])
        res = analysis.results

        # Warnings
        self.warning_banner.set_warnings(summary.warnings(analysis, self.lang), self.lang)

        # KPI Cards
        card_data = summary.cards(analysis, self.lang)
        for widget, data in zip(self.cards, card_data):
            widget.set_data(data["title"], data["value"], data.get("sub", ""), data.get("state", ""))

        # Stress strip
        if analysis.embankment:
            strip_text = (
                f"{L['res_emb_load'].format(q=res['q'])}   ·   "
                f"{L['res_limit'].format(z=res['z_limit'], zb=res['z_limit'] - analysis.Df)}"
            )
        else:
            strip_text = (
                f"{L['res_pressure'].format(q=res['q'], s=res['sigma_base'], qn=res['q_net'])}   ·   "
                f"{L['res_limit'].format(z=res['z_limit'], zb=res['z_limit'] - analysis.Df)}"
            )
        self.lbl_stress_strip.setText(strip_text)

        # Evaluation points table
        pts = list(res["points"].items())
        self.points_table.setRowCount(len(pts))
        for r, (key, p) in enumerate(pts):
            name = L["point_" + key]
            if key == res["governing"]:
                name = f"★ {name}"
            vals = [
                name,
                f"{p['immediate']:.2f}",
                f"{p['consolidation']:.2f}",
                f"{p['secondary']:.2f}",
                f"{p['total']:.2f}",
            ]
            for c, txt in enumerate(vals):
                item = QTableWidgetItem(txt)
                if c > 0:
                    item.setTextAlignment(Qt.AlignmentFlag.AlignRight | Qt.AlignmentFlag.AlignVCenter)
                self.points_table.setItem(r, c, item)

        # Layer breakdown table
        gov_label = L["point_" + res["governing"]].lower()
        self.lbl_layers_heading.setText(L["res_layers_title"].format(point=gov_label))
        layers = res["layers"]
        self.layers_table.setRowCount(len(layers))
        for r, info in enumerate(layers):
            tot = info["immediate"] + info["consolidation"] + info["secondary"]
            h_dr = f"{info['h_dr']:.2f}" if math.isfinite(info["h_dr"]) else "—"
            t50 = summary.duration(L, info["t50"])
            t90 = summary.duration(L, info["t90"])
            method_txt = L.get("method_" + info["method"], info["method"])
            vals = [
                info["name"],
                method_txt,
                f"{info['immediate']:.2f}",
                f"{info['consolidation']:.2f}",
                f"{info['secondary']:.2f}",
                f"{tot:.2f}",
                h_dr,
                t50,
                t90,
            ]
            for c, txt in enumerate(vals):
                item = QTableWidgetItem(txt)
                if c >= 2:
                    item.setTextAlignment(Qt.AlignmentFlag.AlignRight | Qt.AlignmentFlag.AlignVCenter)
                self.layers_table.setItem(r, c, item)
        self.layers_table.resizeColumnsToContents()
        min_widths = [130, 160, 88, 98, 96, 100, 78, 72, 72]
        hdr = self.layers_table.horizontalHeader()
        for i, min_w in enumerate(min_widths):
            hdr.resizeSection(i, max(min_w, hdr.sectionSize(i) + 14))

        # Full report text
        self.report_text.setPlainText(summary.results_text(analysis, self.lang))

        # Redraw active analysis chart
        self._draw_analysis_plot(self.analysis_plot.current_view() or PLOT_KEYS[0])

    def _draw_analysis_plot(self, key: str) -> None:
        if self._analysis is None or key not in PLOT_KEYS:
            return
        self.analysis_plot.draw_with(
            lambda fig: Plotter(self._analysis, self.lang, "dark").draw(key, fig)
        )

    # ------------------------------------------------------------------ Study Results & State
    def set_study_running(self, running: bool, status_text: str = "") -> None:
        self.btn_study_run.setEnabled(not running)
        self.btn_study_cancel.setEnabled(running)
        if running:
            self.study_progress.setRange(0, 100)
            self.study_progress.setValue(0)
            self.btn_export_csv.setEnabled(False)
            self.btn_export_xlsx.setEnabled(False)
        if status_text:
            self.lbl_study_status.setText(status_text)

    def set_study_progress(self, done: int, total: int) -> None:
        L = TRANSLATIONS.get(self.lang, TRANSLATIONS["en"])
        if total > 0:
            self.study_progress.setRange(0, total)
            self.study_progress.setValue(done)
        self.lbl_study_status.setText(L["study_progress"].format(done=done, total=total))

    def clear_study(self) -> None:
        self._study = None
        L = TRANSLATIONS.get(self.lang, TRANSLATIONS["en"])
        self.study_progress.setValue(0)
        self.btn_export_csv.setEnabled(False)
        self.btn_export_xlsx.setEnabled(False)
        self.lbl_study_status.setText(L["study_no_data"])
        self.study_summary_text.clear()
        self.study_table.setRowCount(0)
        self.study_table.setColumnCount(0)
        self.study_plot.set_views([])
        self.study_plot.clear_plot(L["study_no_data"])

    def set_study(self, study, note: str = "") -> None:
        self._study = study
        L = TRANSLATIONS.get(self.lang, TRANSLATIONS["en"])
        if study is None or not study.rows:
            self.clear_study()
            return

        self.btn_export_csv.setEnabled(True)
        self.btn_export_xlsx.setEnabled(True)
        self.study_progress.setRange(0, len(study.rows))
        self.study_progress.setValue(len(study.rows))
        self.lbl_study_status.setText(note or L["study_done"].format(n=len(study.rows)))

        # Summary text
        self.study_summary_text.setPlainText(study_plots.summary_text(study, L))

        # Output selector
        outputs = study_plots.default_outputs(study)
        prev_out = self.cb_study_output.currentData()
        self.cb_study_output.blockSignals(True)
        self.cb_study_output.clear()
        for key in outputs:
            self.cb_study_output.addItem(L.get(f"out_{key}", key), key)
        idx = self.cb_study_output.findData(prev_out)
        self.cb_study_output.setCurrentIndex(idx if idx >= 0 else 0)
        self.cb_study_output.blockSignals(False)

        # Study views
        views = render.available_study_views(study)
        prev_view = self.study_plot.current_view()
        self.study_plot.set_views(
            [(v, L[f"study_fig_{v}"]) for v in views],
            active_key=prev_view if prev_view in views else (views[0] if views else None),
        )
        self._draw_study_plot()

        # Sampled data table (capped at STUDY_TABLE_LIMIT)
        by_path = {var.path: var.label for var in study.variables}
        cols = study_mod.table_columns(study)
        headers = [L.get(f"out_{c}", by_path.get(c, c)) for c in cols]
        shown_rows = study.rows[: self.STUDY_TABLE_LIMIT]
        self.lbl_study_table_note.setVisible(len(study.rows) > len(shown_rows))
        self.study_table.setColumnCount(len(cols))
        self.study_table.setHorizontalHeaderLabels(headers)
        self.study_table.setRowCount(len(shown_rows))
        for r, row in enumerate(shown_rows):
            for c, col_key in enumerate(cols):
                item = QTableWidgetItem(_format_cell(row.get(col_key)))
                item.setTextAlignment(Qt.AlignmentFlag.AlignRight | Qt.AlignmentFlag.AlignVCenter)
                self.study_table.setItem(r, c, item)
        for c in range(len(cols)):
            self.study_table.horizontalHeader().resizeSection(c, 115)

    def _draw_study_plot(self) -> None:
        if self._study is None or not self._study.rows:
            return
        view = self.study_plot.current_view()
        output = self.cb_study_output.currentData() or "s_total"
        L = TRANSLATIONS.get(self.lang, TRANSLATIONS["en"])
        drawer_map = {
            "oat": study_plots.plot_oat,
            "hist": study_plots.plot_hist,
            "scatter": study_plots.plot_scatter,
            "tornado": study_plots.plot_tornado,
        }
        fn = drawer_map.get(view)
        if fn is None:
            return
        self.study_plot.draw_with(lambda fig: fn(fig, self._study, L, output, theme="dark"))

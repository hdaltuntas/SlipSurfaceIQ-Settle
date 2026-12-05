"""Left-hand engineering input workbench for SlipSurfaceIQ Settle.

Organizes all Settle inputs cleanly across four focused tabs:
  1. Foundation & Project (with dynamic Rectangle / Strip / Circle / Embankment forms + Groundwater)
  2. Soil Profile (smart granular/cohesive SoilProfileEditor)
  3. Analysis Options & Criteria
  4. Parametric / Reliability Study setup (with live project variable picker)
"""
from __future__ import annotations

from PySide6.QtCore import Qt, Signal
from PySide6.QtGui import QBrush, QColor
from PySide6.QtWidgets import (
    QCheckBox,
    QComboBox,
    QFormLayout,
    QFrame,
    QGroupBox,
    QHBoxLayout,
    QHeaderView,
    QLabel,
    QLineEdit,
    QPushButton,
    QScrollArea,
    QSpinBox,
    QTableWidget,
    QTableWidgetItem,
    QTabWidget,
    QVBoxLayout,
    QWidget,
)

from ..core import forms
from ..core.config import (
    DEFAULT_CONFIG,
    IMMEDIATE_METHODS,
    RIGIDITY,
    SHAPES,
    STRESS_METHODS,
)
from ..core.i18n import TRANSLATIONS
from ..core.study import DISTRIBUTIONS, METHODS
from .soil_editor import SoilProfileEditor
from .widgets import NumericField, parse_number, say


def _scrollable(widget: QWidget) -> QScrollArea:
    scroll = QScrollArea()
    scroll.setWidgetResizable(True)
    scroll.setFrameShape(QFrame.Shape.NoFrame)
    scroll.setWidget(widget)
    return scroll


def _combo_set_data(combo: QComboBox, value) -> None:
    combo.blockSignals(True)
    idx = combo.findData(value)
    if idx >= 0:
        combo.setCurrentIndex(idx)
    combo.blockSignals(False)


class StudyVariablesEditor(QWidget):
    """Smart study variable editor populated dynamically from the live project config."""

    changed = Signal()

    def __init__(self, lang: str = "tr", parent=None):
        super().__init__(parent)
        self.lang = lang
        self._choices: list[dict] = []
        self._building = False

        layout = QVBoxLayout(self)
        layout.setContentsMargins(0, 0, 0, 0)
        layout.setSpacing(6)

        bar = QHBoxLayout()
        bar.setSpacing(6)
        self.btn_add = QPushButton()
        self.btn_example = QPushButton()
        self.btn_example.setObjectName("settleSecondaryBtn")
        self.btn_remove = QPushButton()
        self.btn_remove.setObjectName("settleDangerBtn")

        self.btn_add.clicked.connect(self.add_variable)
        self.btn_example.clicked.connect(self.load_example_variables)
        self.btn_remove.clicked.connect(self.remove_selected)

        bar.addWidget(self.btn_add)
        bar.addWidget(self.btn_example)
        bar.addWidget(self.btn_remove)
        bar.addStretch(1)
        layout.addLayout(bar)

        self.table = QTableWidget(0, 8, self)
        self.table.setAlternatingRowColors(True)
        self.table.setWordWrap(False)
        self.table.setHorizontalScrollMode(QTableWidget.ScrollMode.ScrollPerPixel)
        self.table.verticalHeader().setDefaultSectionSize(34)
        self.table.setMinimumHeight(200)
        self.table.itemChanged.connect(self._on_item_changed)
        header = self.table.horizontalHeader()
        header.setSectionResizeMode(QHeaderView.ResizeMode.Interactive)
        header.setMinimumSectionSize(55)
        layout.addWidget(self.table, 1)

        self.retranslate(lang)

    def _apply_headers(self) -> None:
        L = TRANSLATIONS.get(self.lang, TRANSLATIONS["en"])
        headers = [
            L["col_param"],
            L["col_mode"],
            L["col_min"],
            L["col_max"],
            L["col_dist"],
            L["col_mean"],
            L["col_cov"],
            L["col_points"],
        ]
        self.table.setHorizontalHeaderLabels(headers)
        widths = [180, 105, 68, 68, 95, 70, 58, 58]
        header = self.table.horizontalHeader()
        for i, w in enumerate(widths):
            header.resizeSection(i, w)

    def retranslate(self, lang: str) -> None:
        current = self.get_rows() if self.table.rowCount() > 0 else None
        self.lang = lang
        self._apply_headers()
        self.btn_add.setText(say(lang, "+ Variable", "+ Değişken"))
        self.btn_example.setText(say(lang, "Load Example", "Örnek Değişkenler"))
        self.btn_remove.setText(say(lang, "Remove", "Sil"))
        if current is not None:
            self.set_rows(current, emit=False)

    def set_choices(self, choices: list[dict]) -> None:
        """Refresh available project variable choices without dropping existing rows."""
        self._choices = list(choices)
        existing = self.get_rows()
        if existing:
            self.set_rows(existing, emit=False)

    def set_rows(self, rows: list[dict], emit: bool = False) -> None:
        self._building = True
        try:
            self.table.setRowCount(0)
            for row in rows:
                self._append_row(row)
        finally:
            self._building = False
        if emit:
            self.changed.emit()

    def _append_row(self, row: dict) -> None:
        r = self.table.rowCount()
        self.table.insertRow(r)
        L = TRANSLATIONS.get(self.lang, TRANSLATIONS["en"])

        # Col 0: parameter path
        cb_path = QComboBox()
        for ch in self._choices:
            cb_path.addItem(ch["label"], ch["value"])
        path = row.get("path", "")
        idx = cb_path.findData(path)
        if idx >= 0:
            cb_path.setCurrentIndex(idx)
        elif path:
            cb_path.addItem(row.get("label") or path, path)
            cb_path.setCurrentIndex(cb_path.count() - 1)
        cb_path.currentIndexChanged.connect(lambda _i, cb=cb_path: self._on_param_changed(cb))
        self.table.setCellWidget(r, 0, cb_path)

        # Col 1: mode (range | dist)
        cb_mode = QComboBox()
        cb_mode.addItem(L["mode_range"], "range")
        cb_mode.addItem(L["mode_dist"], "dist")
        mode = row.get("mode", "dist")
        _combo_set_data(cb_mode, mode if mode in ("range", "dist") else "dist")
        cb_mode.currentIndexChanged.connect(lambda _i, cb=cb_mode: self._on_mode_changed(cb))
        self.table.setCellWidget(r, 1, cb_mode)

        # Col 2, 3: min, max
        self._set_num_item(r, 2, row.get("min", 0.0))
        self._set_num_item(r, 3, row.get("max", 0.0))

        # Col 4: dist
        cb_dist = QComboBox()
        for d in DISTRIBUTIONS:
            cb_dist.addItem(L[f"dist_{d}"], d)
        _combo_set_data(cb_dist, row.get("dist", "normal"))
        cb_dist.currentIndexChanged.connect(lambda _i: self._emit_change())
        self.table.setCellWidget(r, 4, cb_dist)

        # Col 5, 6, 7: mean, cov, n_points
        self._set_num_item(r, 5, row.get("mean", 0.0))
        self._set_num_item(r, 6, row.get("cov", 0.15))
        self._set_num_item(r, 7, row.get("n_points", 5))

        self._style_row_for_mode(r, cb_mode.currentData())

    def _set_num_item(self, r: int, c: int, val) -> None:
        if val is None:
            txt = ""
        elif isinstance(val, (int, float)):
            txt = f"{val:g}"
        else:
            txt = str(val)
        item = QTableWidgetItem(txt)
        item.setTextAlignment(Qt.AlignmentFlag.AlignRight | Qt.AlignmentFlag.AlignVCenter)
        self.table.setItem(r, c, item)

    def _row_for_widget(self, widget: QWidget) -> int:
        for r in range(self.table.rowCount()):
            for c in range(self.table.columnCount()):
                if self.table.cellWidget(r, c) is widget:
                    return r
        return -1

    def _on_param_changed(self, combo: QComboBox) -> None:
        if self._building:
            return
        r = self._row_for_widget(combo)
        if r < 0:
            return
        path = combo.currentData()
        base = next((ch["base"] for ch in self._choices if ch["value"] == path), None)
        if base is not None and base != 0:
            self._building = True
            try:
                self._set_num_item(r, 2, round(base * 0.8, 4))
                self._set_num_item(r, 3, round(base * 1.2, 4))
                self._set_num_item(r, 5, round(base, 4))
                cb_mode = self.table.cellWidget(r, 1)
                if isinstance(cb_mode, QComboBox):
                    self._style_row_for_mode(r, cb_mode.currentData())
            finally:
                self._building = False
        self.changed.emit()

    def _on_mode_changed(self, combo: QComboBox) -> None:
        if self._building:
            return
        r = self._row_for_widget(combo)
        if r < 0:
            return
        self._building = True
        try:
            self._style_row_for_mode(r, combo.currentData())
        finally:
            self._building = False
        self.changed.emit()

    def _style_row_for_mode(self, r: int, mode: str) -> None:
        is_range = mode == "range"
        dim_fg = QBrush(QColor("#6E7B8C"))
        normal_fg = QBrush(QColor("#EDF1F7"))
        dim_bg = QBrush(QColor("#272D38"))
        active_bg = QBrush(QColor("#2F3B47"))

        col_states = (
            (2, is_range),
            (3, is_range),
            (5, not is_range),
            (6, not is_range),
            (7, is_range),
        )
        for col, active in col_states:
            item = self.table.item(r, col)
            if item is None:
                continue
            if active:
                item.setFlags(item.flags() | Qt.ItemFlag.ItemIsEditable)
                item.setForeground(normal_fg)
                item.setBackground(active_bg)
            else:
                item.setFlags(item.flags() & ~Qt.ItemFlag.ItemIsEditable)
                item.setForeground(dim_fg)
                item.setBackground(dim_bg)

        cb_dist = self.table.cellWidget(r, 4)
        if cb_dist is not None:
            cb_dist.setEnabled(not is_range)

    def _on_item_changed(self, _item: QTableWidgetItem) -> None:
        if not self._building:
            self.changed.emit()

    def _emit_change(self) -> None:
        if not self._building:
            self.changed.emit()

    def add_variable(self) -> None:
        used = {row.get("path") for row in self.get_rows()}
        chosen = next((ch for ch in self._choices if ch["value"] not in used), None)
        if chosen is None and self._choices:
            chosen = self._choices[0]
        base = chosen["base"] if chosen else 100.0
        spec = {
            "path": chosen["value"] if chosen else "foundation.q",
            "label": chosen["label"] if chosen else "q",
            "mode": "dist",
            "min": round(base * 0.8, 4),
            "max": round(base * 1.2, 4),
            "dist": "normal",
            "mean": round(base, 4),
            "cov": 0.15,
            "n_points": 5,
        }
        self._building = True
        try:
            self._append_row(spec)
        finally:
            self._building = False
        self.changed.emit()

    def load_example_variables(self) -> None:
        """Populate two representative geotechnical study variables from current project."""
        by_path = {ch["value"]: ch for ch in self._choices}
        rows = []
        # First variable: bearing pressure q or embankment height
        first_key = "foundation.q" if "foundation.q" in by_path else (
            "embankment.height" if "embankment.height" in by_path else None
        )
        if first_key:
            base = by_path[first_key]["base"]
            rows.append(
                {
                    "path": first_key,
                    "label": by_path[first_key]["label"],
                    "mode": "dist",
                    "min": round(base * 0.8, 3),
                    "max": round(base * 1.2, 3),
                    "dist": "normal",
                    "mean": round(base, 3),
                    "cov": 0.10,
                    "n_points": 5,
                }
            )
        # Second variable: first cohesive Cc, or first layer E
        cc_choice = next(
            (ch for ch in self._choices if ch["value"].endswith(".Cc") and ch["base"] > 0),
            None,
        )
        e_choice = next(
            (ch for ch in self._choices if ch["value"].endswith(".E") and ch["base"] > 0),
            None,
        )
        second = cc_choice or e_choice
        if second:
            base = second["base"]
            rows.append(
                {
                    "path": second["value"],
                    "label": second["label"],
                    "mode": "dist",
                    "min": round(base * 0.75, 4),
                    "max": round(base * 1.25, 4),
                    "dist": "lognormal",
                    "mean": round(base, 4),
                    "cov": 0.25,
                    "n_points": 5,
                }
            )
        if rows:
            self.set_rows(rows, emit=True)

    def remove_selected(self) -> None:
        if self.table.rowCount() == 0:
            return
        idx = self.table.currentRow()
        if idx < 0:
            idx = self.table.rowCount() - 1
        self.table.removeRow(idx)
        self.changed.emit()

    def get_rows(self) -> list[dict]:
        rows: list[dict] = []
        for r in range(self.table.rowCount()):
            cb_path = self.table.cellWidget(r, 0)
            cb_mode = self.table.cellWidget(r, 1)
            cb_dist = self.table.cellWidget(r, 4)
            path = cb_path.currentData() if isinstance(cb_path, QComboBox) else ""
            label = cb_path.currentText() if isinstance(cb_path, QComboBox) else path
            mode = cb_mode.currentData() if isinstance(cb_mode, QComboBox) else "dist"
            dist = cb_dist.currentData() if isinstance(cb_dist, QComboBox) else "normal"

            def _read_num(col: int, default: float) -> float:
                item = self.table.item(r, col)
                if item is None or not item.text().strip():
                    return default
                try:
                    return parse_number(item.text())
                except ValueError:
                    return default

            rows.append(
                {
                    "path": path,
                    "label": label,
                    "mode": mode,
                    "min": _read_num(2, 0.0),
                    "max": _read_num(3, 0.0),
                    "dist": dist,
                    "mean": _read_num(5, 0.0),
                    "cov": _read_num(6, 0.15),
                    "n_points": int(max(2, round(_read_num(7, 5)))),
                }
            )
        return rows


class InputPanel(QWidget):
    """Left workbench containing all project, foundation, soil, options, and study editors."""

    inputsChanged = Signal()
    studyRunRequested = Signal()

    def __init__(self, lang: str = "tr", parent=None):
        super().__init__(parent)
        self.lang = lang
        self._syncing = False

        layout = QVBoxLayout(self)
        layout.setContentsMargins(0, 0, 0, 0)
        layout.setSpacing(6)

        self.tabs = QTabWidget()
        layout.addWidget(self.tabs, 1)

        self._build_foundation_tab()
        self._build_soil_tab()
        self._build_options_tab()
        self._build_study_tab()

        self.retranslate(lang)
        self.set_values(forms.defaults(lang))

    # ------------------------------------------------------------------ Tab 1: Foundation & Project
    def _build_foundation_tab(self) -> None:
        page = QWidget()
        vbox = QVBoxLayout(page)
        vbox.setContentsMargins(10, 10, 10, 10)
        vbox.setSpacing(10)

        # Project Info
        self.grp_project = QGroupBox()
        proj_form = QFormLayout(self.grp_project)
        proj_form.setSpacing(8)
        self.lbl_title = QLabel()
        self.ed_title = QLineEdit()
        self.lbl_analyst = QLabel()
        self.ed_analyst = QLineEdit()
        proj_form.addRow(self.lbl_title, self.ed_title)
        proj_form.addRow(self.lbl_analyst, self.ed_analyst)
        vbox.addWidget(self.grp_project)

        # Foundation
        self.grp_foundation = QGroupBox()
        f_form = QFormLayout(self.grp_foundation)
        f_form.setSpacing(8)
        self.lbl_shape = QLabel()
        self.cb_shape = QComboBox()
        self.lbl_B = QLabel()
        self.sp_B = NumericField(0.1, 500.0, 2, 0.25, "m")
        self.lbl_L = QLabel()
        self.sp_L = NumericField(0.1, 500.0, 2, 0.5, "m")
        self.lbl_Df = QLabel()
        self.sp_Df = NumericField(0.0, 50.0, 2, 0.25, "m")
        self.lbl_q = QLabel()
        self.sp_q = NumericField(0.0, 5000.0, 1, 5.0, "kPa")
        self.chk_net = QCheckBox()

        f_form.addRow(self.lbl_shape, self.cb_shape)
        f_form.addRow(self.lbl_B, self.sp_B)
        f_form.addRow(self.lbl_L, self.sp_L)
        f_form.addRow(self.lbl_Df, self.sp_Df)
        f_form.addRow(self.lbl_q, self.sp_q)
        f_form.addRow("", self.chk_net)
        vbox.addWidget(self.grp_foundation)

        # Embankment (shown only when shape == "embankment")
        self.grp_embankment = QGroupBox()
        e_form = QFormLayout(self.grp_embankment)
        e_form.setSpacing(8)
        self.lbl_emb_crest = QLabel()
        self.sp_emb_crest = NumericField(0.0, 500.0, 2, 0.5, "m")
        self.lbl_emb_height = QLabel()
        self.sp_emb_height = NumericField(0.1, 100.0, 2, 0.25, "m")
        self.lbl_emb_sl = QLabel()
        self.sp_emb_sl = NumericField(1.0, 90.0, 2, 0.5, "°")
        self.lbl_emb_sr = QLabel()
        self.sp_emb_sr = NumericField(1.0, 90.0, 2, 0.5, "°")
        self.lbl_emb_gamma = QLabel()
        self.sp_emb_gamma = NumericField(1.0, 35.0, 1, 0.5, "kN/m³")
        self.lbl_emb_note = QLabel()
        self.lbl_emb_note.setObjectName("settleHintLabel")
        self.lbl_emb_note.setWordWrap(True)

        e_form.addRow(self.lbl_emb_crest, self.sp_emb_crest)
        e_form.addRow(self.lbl_emb_height, self.sp_emb_height)
        e_form.addRow(self.lbl_emb_sl, self.sp_emb_sl)
        e_form.addRow(self.lbl_emb_sr, self.sp_emb_sr)
        e_form.addRow(self.lbl_emb_gamma, self.sp_emb_gamma)
        e_form.addRow(self.lbl_emb_note)
        vbox.addWidget(self.grp_embankment)

        # Groundwater
        self.grp_water = QGroupBox()
        w_form = QFormLayout(self.grp_water)
        w_form.setSpacing(8)
        self.lbl_water_depth = QLabel()
        self.sp_water_depth = NumericField(0.0, 500.0, 2, 0.25, "m")
        self.lbl_gamma_w = QLabel()
        self.sp_gamma_w = NumericField(9.0, 11.0, 2, 0.01, "kN/m³")
        w_form.addRow(self.lbl_water_depth, self.sp_water_depth)
        w_form.addRow(self.lbl_gamma_w, self.sp_gamma_w)
        vbox.addWidget(self.grp_water)

        vbox.addStretch(1)
        self.tabs.addTab(_scrollable(page), "")

        # Signals
        self.ed_title.textChanged.connect(self._notify_change)
        self.ed_analyst.textChanged.connect(self._notify_change)
        self.cb_shape.currentIndexChanged.connect(self._on_shape_changed)
        for fld in (
            self.sp_B,
            self.sp_L,
            self.sp_Df,
            self.sp_q,
            self.sp_emb_crest,
            self.sp_emb_height,
            self.sp_emb_sl,
            self.sp_emb_sr,
            self.sp_emb_gamma,
            self.sp_water_depth,
            self.sp_gamma_w,
        ):
            fld.valueChanged.connect(self._notify_change)
        self.chk_net.stateChanged.connect(self._notify_change)

    # ------------------------------------------------------------------ Tab 2: Soil Profile
    def _build_soil_tab(self) -> None:
        self.soil_editor = SoilProfileEditor(self.lang, self)
        self.soil_editor.changed.connect(self._on_soil_changed)
        self.tabs.addTab(self.soil_editor, "")

    # ------------------------------------------------------------------ Tab 3: Options & Criteria
    def _build_options_tab(self) -> None:
        page = QWidget()
        vbox = QVBoxLayout(page)
        vbox.setContentsMargins(10, 10, 10, 10)
        vbox.setSpacing(10)

        self.grp_options = QGroupBox()
        o_form = QFormLayout(self.grp_options)
        o_form.setSpacing(8)

        self.lbl_stress = QLabel()
        self.cb_stress = QComboBox()
        self.lbl_imm = QLabel()
        self.cb_imm = QComboBox()
        self.lbl_rigidity = QLabel()
        self.cb_rigidity = QComboBox()
        self.lbl_sublayer = QLabel()
        self.sp_sublayer = NumericField(0.05, 5.0, 2, 0.05, "m")
        self.lbl_depth_ratio = QLabel()
        self.sp_depth_ratio = NumericField(0.0, 1.0, 2, 0.05, "")
        self.lbl_design_life = QLabel()
        self.sp_design_life = NumericField(0.1, 500.0, 1, 5.0, "yıl")
        self.chk_creep = QCheckBox()
        self.lbl_options_note = QLabel()
        self.lbl_options_note.setObjectName("settleHintLabel")
        self.lbl_options_note.setWordWrap(True)

        o_form.addRow(self.lbl_stress, self.cb_stress)
        o_form.addRow(self.lbl_imm, self.cb_imm)
        o_form.addRow(self.lbl_rigidity, self.cb_rigidity)
        o_form.addRow(self.lbl_sublayer, self.sp_sublayer)
        o_form.addRow(self.lbl_depth_ratio, self.sp_depth_ratio)
        o_form.addRow(self.lbl_design_life, self.sp_design_life)
        o_form.addRow("", self.chk_creep)
        o_form.addRow(self.lbl_options_note)
        vbox.addWidget(self.grp_options)

        self.grp_criteria = QGroupBox()
        c_form = QFormLayout(self.grp_criteria)
        c_form.setSpacing(8)
        self.lbl_s_allow = QLabel()
        self.sp_s_allow = NumericField(0.0, 2000.0, 1, 5.0, "mm")
        self.lbl_dist_allow = QLabel()
        self.sp_dist_allow = NumericField(0.0, 5000.0, 0, 50.0, "")
        self.lbl_criteria_note = QLabel()
        self.lbl_criteria_note.setObjectName("settleHintLabel")
        self.lbl_criteria_note.setWordWrap(True)

        c_form.addRow(self.lbl_s_allow, self.sp_s_allow)
        c_form.addRow(self.lbl_dist_allow, self.sp_dist_allow)
        c_form.addRow(self.lbl_criteria_note)
        vbox.addWidget(self.grp_criteria)

        vbox.addStretch(1)
        self.tabs.addTab(_scrollable(page), "")

        self.cb_stress.currentIndexChanged.connect(self._notify_change)
        self.cb_imm.currentIndexChanged.connect(self._on_imm_changed)
        self.cb_rigidity.currentIndexChanged.connect(self._notify_change)
        for fld in (
            self.sp_sublayer,
            self.sp_depth_ratio,
            self.sp_design_life,
            self.sp_s_allow,
            self.sp_dist_allow,
        ):
            fld.valueChanged.connect(self._notify_change)
        self.chk_creep.stateChanged.connect(self._notify_change)

    # ------------------------------------------------------------------ Tab 4: Study Setup
    def _build_study_tab(self) -> None:
        page = QWidget()
        vbox = QVBoxLayout(page)
        vbox.setContentsMargins(10, 10, 10, 10)
        vbox.setSpacing(10)

        self.grp_study_opts = QGroupBox()
        s_form = QFormLayout(self.grp_study_opts)
        s_form.setSpacing(8)

        self.lbl_study_method = QLabel()
        self.cb_study_method = QComboBox()
        self.lbl_study_n = QLabel()
        self.sp_study_n = QSpinBox()
        self.sp_study_n.setRange(3, 100000)
        self.sp_study_n.setSingleStep(50)
        self.sp_study_n.setValue(500)
        self.lbl_study_seed = QLabel()
        self.sp_study_seed = QSpinBox()
        self.sp_study_seed.setRange(0, 1000000)
        self.sp_study_seed.setValue(0)
        self.lbl_study_note = QLabel()
        self.lbl_study_note.setObjectName("settleHintLabel")
        self.lbl_study_note.setWordWrap(True)

        s_form.addRow(self.lbl_study_method, self.cb_study_method)
        s_form.addRow(self.lbl_study_n, self.sp_study_n)
        s_form.addRow(self.lbl_study_seed, self.sp_study_seed)
        s_form.addRow(self.lbl_study_note)
        vbox.addWidget(self.grp_study_opts)

        self.grp_study_vars = QGroupBox()
        sv_layout = QVBoxLayout(self.grp_study_vars)
        sv_layout.setContentsMargins(8, 10, 8, 8)
        self.study_vars_editor = StudyVariablesEditor(self.lang, self)
        self.study_vars_editor.changed.connect(self._notify_change)
        sv_layout.addWidget(self.study_vars_editor)
        vbox.addWidget(self.grp_study_vars, 1)

        run_row = QHBoxLayout()
        run_row.addStretch(1)
        self.btn_run_study = QPushButton()
        self.btn_run_study.setObjectName("settlePrimaryBtn")
        self.btn_run_study.clicked.connect(self.studyRunRequested.emit)
        run_row.addWidget(self.btn_run_study)
        vbox.addLayout(run_row)

        self.tabs.addTab(page, "")

        self.cb_study_method.currentIndexChanged.connect(self._on_study_method_changed)
        self.sp_study_n.valueChanged.connect(self._notify_change)
        self.sp_study_seed.valueChanged.connect(self._notify_change)

    # ------------------------------------------------------------------ Dynamic visibility
    def _on_shape_changed(self) -> None:
        self._update_dynamic_visibility()
        if not self._syncing:
            self.refresh_study_choices()
            self._notify_change()

    def _on_imm_changed(self) -> None:
        self._update_dynamic_visibility()
        self._notify_change()

    def _on_study_method_changed(self) -> None:
        is_oat = self.cb_study_method.currentData() == "oat"
        self.sp_study_n.setEnabled(not is_oat)
        self._notify_change()

    def _on_soil_changed(self) -> None:
        self.refresh_study_choices()
        self._notify_change()

    def _update_dynamic_visibility(self) -> None:
        shape = self.cb_shape.currentData() or "rectangle"
        is_emb = shape == "embankment"
        is_rect = shape == "rectangle"

        for w in (self.lbl_B, self.sp_B, self.lbl_Df, self.sp_Df, self.lbl_q, self.sp_q, self.chk_net):
            w.setVisible(not is_emb)
        self.lbl_L.setVisible(is_rect)
        self.sp_L.setVisible(is_rect)
        self.grp_embankment.setVisible(is_emb)

        self.lbl_rigidity.setVisible(not is_emb)
        self.cb_rigidity.setVisible(not is_emb)

        is_schm = (self.cb_imm.currentData() == "schmertmann") and not is_emb
        self.chk_creep.setEnabled(is_schm)
        self.cb_imm.setEnabled(not is_emb)

    def _notify_change(self, *_args) -> None:
        if not self._syncing:
            self.inputsChanged.emit()

    def refresh_study_choices(self) -> None:
        try:
            choices = forms.variable_choices(self.get_values(), self.lang)
        except Exception:
            choices = []
        self.study_vars_editor.set_choices(choices)

    # ------------------------------------------------------------------ Retranslate
    def retranslate(self, lang: str) -> None:
        self.lang = lang
        L = TRANSLATIONS.get(lang, TRANSLATIONS["en"])

        self.tabs.setTabText(0, say(lang, "Foundation", "Temel / Proje"))
        self.tabs.setTabText(1, say(lang, "Soil Profile", "Zemin Profili"))
        self.tabs.setTabText(2, say(lang, "Options / Criteria", "Analiz / Ölçütler"))
        self.tabs.setTabText(3, say(lang, "Parametric Study", "Parametrik Çalışma"))

        self.grp_project.setTitle(L["group_project"])
        self.lbl_title.setText(L["title_label"])
        self.lbl_analyst.setText(L["analyst_label"])

        self.grp_foundation.setTitle(L["group_foundation"])
        self.lbl_shape.setText(L["shape_label"])
        self._repopulate_combo(self.cb_shape, [(s, L[f"shape_{s}"]) for s in SHAPES])
        self.lbl_B.setText(L["B_label"])
        self.lbl_L.setText(L["L_label"])
        self.lbl_Df.setText(L["Df_label"])
        self.lbl_q.setText(L["q_label"])
        self.chk_net.setText(L["net_label"])

        self.grp_embankment.setTitle(L["group_embankment"])
        self.lbl_emb_crest.setText(L["emb_crest_label"])
        self.lbl_emb_height.setText(L["emb_height_label"])
        self.lbl_emb_sl.setText(L["emb_slope_left_label"])
        self.lbl_emb_sr.setText(L["emb_slope_right_label"])
        self.lbl_emb_gamma.setText(L["emb_gamma_label"])
        self.lbl_emb_note.setText(L["emb_note"])

        self.grp_water.setTitle(L["group_water"])
        self.lbl_water_depth.setText(L["water_depth_label"])
        self.lbl_gamma_w.setText(L["gamma_w_label"])

        self.grp_options.setTitle(L["group_options"])
        self.lbl_stress.setText(L["stress_method_label"])
        self._repopulate_combo(self.cb_stress, [(m, L[f"stress_{m}"]) for m in STRESS_METHODS])
        self.lbl_imm.setText(L["immediate_method_label"])
        self._repopulate_combo(self.cb_imm, [(m, L[f"immediate_{m}"]) for m in IMMEDIATE_METHODS])
        self.lbl_rigidity.setText(L["rigidity_label"])
        self._repopulate_combo(self.cb_rigidity, [(r, L[f"rigidity_{r}"]) for r in RIGIDITY])
        self.lbl_sublayer.setText(L["sublayer_label"])
        self.lbl_depth_ratio.setText(L["depth_ratio_label"])
        self.lbl_design_life.setText(L["design_life_label"])
        self.sp_design_life.set_unit("yr" if lang == "en" else "yıl")
        self.chk_creep.setText(L["creep_label"])
        self.lbl_options_note.setText(L["options_note"])

        self.grp_criteria.setTitle(L["group_criteria"])
        self.lbl_s_allow.setText(L["s_allow_label"])
        self.lbl_dist_allow.setText(L["distortion_label"])
        self.lbl_criteria_note.setText(L["criteria_note"])

        self.grp_study_opts.setTitle(L["group_study"])
        self.lbl_study_method.setText(L["study_method"])
        self._repopulate_combo(self.cb_study_method, [(m, L[f"method_{m}"]) for m in METHODS])
        self.lbl_study_n.setText(L["study_n"])
        self.lbl_study_seed.setText(L["study_seed"])
        self.lbl_study_note.setText(L["study_note"])
        self.grp_study_vars.setTitle(L["study_vars_group"])
        self.btn_run_study.setText(L["study_run"])

        self.soil_editor.retranslate(lang)
        self.study_vars_editor.retranslate(lang)
        self.refresh_study_choices()
        self._update_dynamic_visibility()

    def _repopulate_combo(self, combo: QComboBox, items: list[tuple[str, str]]) -> None:
        current = combo.currentData()
        combo.blockSignals(True)
        combo.clear()
        for value, label in items:
            combo.addItem(label, value)
        idx = combo.findData(current)
        combo.setCurrentIndex(idx if idx >= 0 else 0)
        combo.blockSignals(False)

    # ------------------------------------------------------------------ Values API
    def set_values(self, values: dict) -> None:
        d = forms.defaults(self.lang)
        v = {**d, **values}
        self._syncing = True
        try:
            self.ed_title.setText(str(v.get("title", "")))
            self.ed_analyst.setText(str(v.get("analyst", "")))

            _combo_set_data(self.cb_shape, v.get("shape", DEFAULT_CONFIG["foundation"]["shape"]))
            self.sp_B.setValue(float(v.get("B", 8.0)))
            self.sp_L.setValue(float(v.get("L", 16.0)))
            self.sp_Df.setValue(float(v.get("Df", 1.5)))
            self.sp_q.setValue(float(v.get("q", 100.0)))
            self.chk_net.setChecked(bool(v.get("net_pressure", True)))

            self.sp_emb_crest.setValue(float(v.get("emb_crest", 12.0)))
            self.sp_emb_height.setValue(float(v.get("emb_height", 4.0)))
            self.sp_emb_sl.setValue(float(v.get("emb_slope_left", 26.57)))
            self.sp_emb_sr.setValue(float(v.get("emb_slope_right", 26.57)))
            self.sp_emb_gamma.setValue(float(v.get("emb_gamma", 20.0)))

            self.sp_water_depth.setValue(float(v.get("water_depth", 2.0)))
            self.sp_gamma_w.setValue(float(v.get("gamma_water", 9.81)))

            self.soil_editor.set_rows(v.get("soil_profile") or forms.default_soil_rows(), emit=False)

            _combo_set_data(self.cb_stress, v.get("stress_method", "boussinesq"))
            _combo_set_data(self.cb_imm, v.get("immediate_method", "elastic"))
            _combo_set_data(self.cb_rigidity, v.get("rigidity", "flexible"))
            self.sp_sublayer.setValue(float(v.get("sublayer", 0.25)))
            self.sp_depth_ratio.setValue(float(v.get("depth_ratio", 0.10)))
            self.sp_design_life.setValue(float(v.get("design_life", 50.0)))
            self.chk_creep.setChecked(bool(v.get("creep", True)))

            self.sp_s_allow.setValue(float(v.get("s_allow", 150.0)))
            self.sp_dist_allow.setValue(float(v.get("distortion_allow", 500.0)))

            _combo_set_data(self.cb_study_method, v.get("study_method", "lhs"))
            self.sp_study_n.setValue(int(v.get("study_n", 500)))
            self.sp_study_seed.setValue(int(v.get("study_seed", 0)))

            self._update_dynamic_visibility()
            self._on_study_method_changed()
            self.refresh_study_choices()
            self.study_vars_editor.set_rows(v.get("study_variables") or [], emit=False)
        finally:
            self._syncing = False

    def get_values(self) -> dict:
        return {
            "title": self.ed_title.text().strip(),
            "analyst": self.ed_analyst.text().strip(),
            "shape": self.cb_shape.currentData() or "rectangle",
            "B": self.sp_B.value(),
            "L": self.sp_L.value(),
            "Df": self.sp_Df.value(),
            "q": self.sp_q.value(),
            "net_pressure": self.chk_net.isChecked(),
            "emb_crest": self.sp_emb_crest.value(),
            "emb_height": self.sp_emb_height.value(),
            "emb_slope_left": self.sp_emb_sl.value(),
            "emb_slope_right": self.sp_emb_sr.value(),
            "emb_gamma": self.sp_emb_gamma.value(),
            "water_depth": self.sp_water_depth.value(),
            "gamma_water": self.sp_gamma_w.value(),
            "soil_profile": self.soil_editor.get_rows(),
            "stress_method": self.cb_stress.currentData() or "boussinesq",
            "immediate_method": self.cb_imm.currentData() or "elastic",
            "rigidity": self.cb_rigidity.currentData() or "flexible",
            "sublayer": self.sp_sublayer.value(),
            "depth_ratio": self.sp_depth_ratio.value(),
            "design_life": self.sp_design_life.value(),
            "creep": self.chk_creep.isChecked(),
            "s_allow": self.sp_s_allow.value(),
            "distortion_allow": self.sp_dist_allow.value(),
            "study_method": self.cb_study_method.currentData() or "lhs",
            "study_n": self.sp_study_n.value(),
            "study_seed": self.sp_study_seed.value(),
            "study_variables": self.study_vars_editor.get_rows(),
        }

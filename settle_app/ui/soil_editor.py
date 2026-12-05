"""Smart Soil Profile Editor for SlipSurfaceIQ Settle.

Provides granular/cohesive-aware cell styling, live elevation intervals,
layer reordering (up/down), duplicate, preset quick-add buttons, and
Turkish/English decimal tolerance.
"""
from __future__ import annotations

from PySide6.QtCore import Qt, Signal
from PySide6.QtGui import QBrush, QColor
from PySide6.QtWidgets import (
    QComboBox,
    QHBoxLayout,
    QHeaderView,
    QLabel,
    QPushButton,
    QTableWidget,
    QTableWidgetItem,
    QVBoxLayout,
    QWidget,
)

from ..core import forms
from ..core.config import BEHAVIOURS, DEFAULT_CONFIG, DRAINAGE
from ..core.i18n import TRANSLATIONS
from .widgets import parse_number, say

#: Columns that only apply to cohesive (clay) layers
COHESIVE_ONLY_KEYS = {"Cc", "Cr", "e0", "OCR", "cv", "Calpha", "drainage"}

GRANULAR_PRESET = {
    "name": "Sand",
    "thickness": 3.0,
    "behaviour": "granular",
    "gamma": 18.5,
    "gamma_sat": 20.0,
    "E": 25.0,
    "nu": 0.30,
    "Cc": 0.0,
    "Cr": 0.0,
    "e0": 0.60,
    "OCR": 1.0,
    "cv": 0.0,
    "Calpha": 0.0,
    "drainage": "double",
}

COHESIVE_PRESET = {
    "name": "Clay",
    "thickness": 4.0,
    "behaviour": "cohesive",
    "gamma": 17.5,
    "gamma_sat": 18.0,
    "E": 8.0,
    "nu": 0.50,
    "Cc": 0.30,
    "Cr": 0.05,
    "e0": 1.00,
    "OCR": 1.2,
    "cv": 1.5,
    "Calpha": 0.008,
    "drainage": "double",
}


class SoilProfileEditor(QWidget):
    """Interactive soil stratum table with granular/cohesive smart cell activation."""

    changed = Signal()

    def __init__(self, lang: str = "tr", parent=None):
        super().__init__(parent)
        self.lang = lang
        self._columns = forms.soil_columns(lang)
        self._building = False

        layout = QVBoxLayout(self)
        layout.setContentsMargins(8, 8, 8, 8)
        layout.setSpacing(8)

        # Top header bar with depth summary badge
        status_row = QHBoxLayout()
        status_row.setSpacing(6)
        self.depth_badge = QLabel()
        self.depth_badge.setObjectName("settleDepthBadge")
        status_row.addWidget(self.depth_badge)
        status_row.addStretch(1)
        layout.addLayout(status_row)

        # Action toolbar
        top_bar = QHBoxLayout()
        top_bar.setSpacing(6)

        self.btn_add_gran = QPushButton()
        self.btn_add_coh = QPushButton()
        self.btn_add_coh.setObjectName("settleSecondaryBtn")
        self.btn_dup = QPushButton()
        self.btn_up = QPushButton("↑")
        self.btn_up.setFixedWidth(34)
        self.btn_down = QPushButton("↓")
        self.btn_down.setFixedWidth(34)
        self.btn_del = QPushButton()
        self.btn_del.setObjectName("settleDangerBtn")

        self.btn_add_gran.clicked.connect(lambda: self._add_preset("granular"))
        self.btn_add_coh.clicked.connect(lambda: self._add_preset("cohesive"))
        self.btn_dup.clicked.connect(self.duplicate_selected)
        self.btn_up.clicked.connect(lambda: self.move_selected(-1))
        self.btn_down.clicked.connect(lambda: self.move_selected(1))
        self.btn_del.clicked.connect(self.remove_selected)

        for widget in (
            self.btn_add_gran,
            self.btn_add_coh,
            self.btn_dup,
            self.btn_up,
            self.btn_down,
            self.btn_del,
        ):
            top_bar.addWidget(widget)
        top_bar.addStretch(1)
        layout.addLayout(top_bar)

        # Table
        self.table = QTableWidget(self)
        self.table.setColumnCount(len(self._columns))
        self.table.setAlternatingRowColors(True)
        self.table.setWordWrap(False)
        self.table.setHorizontalScrollMode(QTableWidget.ScrollMode.ScrollPerPixel)
        self.table.verticalHeader().setDefaultSectionSize(34)
        self.table.itemChanged.connect(self._on_item_changed)

        header = self.table.horizontalHeader()
        header.setSectionResizeMode(QHeaderView.ResizeMode.Interactive)
        header.setStretchLastSection(False)
        header.setMinimumSectionSize(62)

        layout.addWidget(self.table, 1)

        self.note_label = QLabel()
        self.note_label.setObjectName("settleHintLabel")
        self.note_label.setWordWrap(True)
        layout.addWidget(self.note_label)

        self._apply_headers()
        self.retranslate(lang)
        self.set_rows(forms.default_soil_rows())

    def _apply_headers(self) -> None:
        self._columns = forms.soil_columns(self.lang)
        self.table.setHorizontalHeaderLabels([c["label"] for c in self._columns])
        header = self.table.horizontalHeader()
        widths = {
            "name": 145,
            "thickness": 68,
            "behaviour": 115,
            "gamma": 86,
            "gamma_sat": 92,
            "E": 78,
            "nu": 58,
            "Cc": 62,
            "Cr": 62,
            "e0": 62,
            "OCR": 62,
            "cv": 88,
            "Calpha": 64,
            "drainage": 106,
        }
        for i, col in enumerate(self._columns):
            header.resizeSection(i, widths.get(col["key"], 80))
            item = self.table.horizontalHeaderItem(i)
            if item is not None:
                item.setToolTip(col["label"])

    def retranslate(self, lang: str) -> None:
        rows = self.get_rows() if self.table.rowCount() > 0 else None
        self.lang = lang
        self._apply_headers()
        L = TRANSLATIONS.get(lang, TRANSLATIONS["en"])
        self.btn_add_gran.setText(say(lang, "+ Granular", "+ Granüler"))
        self.btn_add_coh.setText(say(lang, "+ Cohesive", "+ Kohezyonlu"))
        self.btn_dup.setText(say(lang, "Duplicate", "Çoğalt"))
        self.btn_up.setToolTip(say(lang, "Move layer up", "Tabakayı yukarı taşı"))
        self.btn_down.setToolTip(say(lang, "Move layer down", "Tabakayı aşağı taşı"))
        self.btn_del.setText(say(lang, "Remove", "Sil"))
        self.note_label.setText(L["soil_note"])
        if rows is not None:
            self.set_rows(rows, emit=False)

    def _col_index(self, key: str) -> int:
        for idx, col in enumerate(self._columns):
            if col["key"] == key:
                return idx
        return -1

    def set_rows(self, rows: list[dict], emit: bool = False) -> None:
        self._building = True
        try:
            self.table.setRowCount(0)
            for row in rows:
                self._append_row(row)
            self._refresh_depth_labels()
        finally:
            self._building = False
        if emit:
            self.changed.emit()

    def _append_row(self, row: dict) -> None:
        r = self.table.rowCount()
        self.table.insertRow(r)
        behaviour = row.get("behaviour", "granular")
        if behaviour not in BEHAVIOURS:
            behaviour = "granular"

        for c, spec in enumerate(self._columns):
            key = spec["key"]
            kind = spec["kind"]
            val = row.get(key, DEFAULT_CONFIG["soil_profile"][0].get(key, ""))
            if kind == "select":
                combo = QComboBox()
                for opt in spec["options"]:
                    combo.addItem(str(opt["label"]), opt["value"])
                found = combo.findData(val)
                combo.setCurrentIndex(found if found >= 0 else 0)
                if key == "behaviour":
                    combo.currentIndexChanged.connect(
                        lambda _idx, cb=combo: self._on_behaviour_changed(cb)
                    )
                else:
                    combo.currentIndexChanged.connect(lambda _idx: self._emit_change())
                self.table.setCellWidget(r, c, combo)
            else:
                text = "" if val is None else str(val)
                item = QTableWidgetItem(text)
                if kind == "number":
                    item.setTextAlignment(Qt.AlignmentFlag.AlignRight | Qt.AlignmentFlag.AlignVCenter)
                self.table.setItem(r, c, item)

        self._style_row_for_behaviour(r, behaviour)

    def _row_for_widget(self, widget: QWidget) -> int:
        for r in range(self.table.rowCount()):
            for c in range(self.table.columnCount()):
                if self.table.cellWidget(r, c) is widget:
                    return r
        return -1

    def _on_behaviour_changed(self, combo: QComboBox) -> None:
        if self._building:
            return
        r = self._row_for_widget(combo)
        if r < 0:
            return
        behaviour = str(combo.currentData())
        self._building = True
        try:
            # Suggest sensible defaults if user switches granular -> cohesive and Cc/e0 are zero
            if behaviour == "cohesive":
                for key, default_val in (
                    ("nu", "0.5"),
                    ("Cc", "0.3"),
                    ("Cr", "0.05"),
                    ("e0", "1.0"),
                    ("OCR", "1.0"),
                    ("cv", "1.5"),
                ):
                    c = self._col_index(key)
                    item = self.table.item(r, c)
                    if item is not None:
                        try:
                            cur = parse_number(item.text())
                        except ValueError:
                            cur = 0.0
                        if key == "nu" and cur < 0.4:
                            item.setText(default_val)
                        elif key != "nu" and cur <= 0:
                            item.setText(default_val)
            self._style_row_for_behaviour(r, behaviour)
        finally:
            self._building = False
        self.changed.emit()

    def _style_row_for_behaviour(self, row: int, behaviour: str) -> None:
        is_cohesive = behaviour == "cohesive"
        dim_fg = QBrush(QColor("#6E7B8C"))
        normal_fg = QBrush(QColor("#EDF1F7"))
        coh_bg = QBrush(QColor("#2F3B47"))
        gran_dim_bg = QBrush(QColor("#272D38"))

        for c, spec in enumerate(self._columns):
            key = spec["key"]
            if key not in COHESIVE_ONLY_KEYS:
                continue
            widget = self.table.cellWidget(row, c)
            if widget is not None:
                widget.setEnabled(is_cohesive)
                continue
            item = self.table.item(row, c)
            if item is None:
                continue
            if is_cohesive:
                item.setFlags(item.flags() | Qt.ItemFlag.ItemIsEditable)
                item.setForeground(normal_fg)
                item.setBackground(coh_bg)
            else:
                item.setFlags(item.flags() & ~Qt.ItemFlag.ItemIsEditable)
                item.setForeground(dim_fg)
                item.setBackground(gran_dim_bg)

    def _on_item_changed(self, item: QTableWidgetItem) -> None:
        if self._building:
            return
        if item.column() == self._col_index("thickness"):
            self._refresh_depth_labels()
        self.changed.emit()

    def _emit_change(self) -> None:
        if not self._building:
            self.changed.emit()

    def _refresh_depth_labels(self) -> None:
        z_top = 0.0
        t_col = self._col_index("thickness")
        labels = []
        for r in range(self.table.rowCount()):
            item = self.table.item(r, t_col)
            try:
                thick = max(0.0, parse_number(item.text())) if item else 0.0
            except ValueError:
                thick = 0.0
            z_bot = z_top + thick
            labels.append(f"#{r + 1} ({z_top:.1f}–{z_bot:.1f} m)")
            z_top = z_bot
        self.table.setVerticalHeaderLabels(labels)
        count = self.table.rowCount()
        self.depth_badge.setText(
            say(
                self.lang,
                f"{count} layers · Total depth: {z_top:.1f} m",
                f"{count} tabaka · Toplam derinlik: {z_top:.1f} m",
            )
        )

    def get_rows(self) -> list[dict]:
        rows: list[dict] = []
        for r in range(self.table.rowCount()):
            entry: dict = {}
            for c, spec in enumerate(self._columns):
                key = spec["key"]
                kind = spec["kind"]
                if kind == "select":
                    combo = self.table.cellWidget(r, c)
                    val = combo.currentData() if isinstance(combo, QComboBox) else ""
                    entry[key] = val if val in (BEHAVIOURS if key == "behaviour" else DRAINAGE) else val
                elif kind == "number":
                    item = self.table.item(r, c)
                    raw = item.text().strip() if item else ""
                    if raw == "":
                        entry[key] = 0.0
                    else:
                        try:
                            entry[key] = parse_number(raw)
                        except ValueError:
                            entry[key] = raw
                else:
                    item = self.table.item(r, c)
                    entry[key] = item.text().strip() if item else ""
            rows.append(entry)
        return rows

    def _add_preset(self, kind: str) -> None:
        preset = dict(COHESIVE_PRESET if kind == "cohesive" else GRANULAR_PRESET)
        n = self.table.rowCount() + 1
        preset["name"] = (
            say(self.lang, f"Clay {n}", f"Kil {n}")
            if kind == "cohesive"
            else say(self.lang, f"Sand {n}", f"Kum {n}")
        )
        self._building = True
        try:
            self._append_row(preset)
            self._refresh_depth_labels()
        finally:
            self._building = False
        self.table.selectRow(self.table.rowCount() - 1)
        self.changed.emit()

    def duplicate_selected(self) -> None:
        rows = self.get_rows()
        if not rows:
            return
        idx = self.table.currentRow()
        if idx < 0 or idx >= len(rows):
            idx = len(rows) - 1
        copy_row = dict(rows[idx])
        copy_row["name"] = f"{copy_row.get('name', 'Layer')} (2)"
        rows.insert(idx + 1, copy_row)
        self.set_rows(rows, emit=True)
        self.table.selectRow(idx + 1)

    def move_selected(self, delta: int) -> None:
        rows = self.get_rows()
        idx = self.table.currentRow()
        target = idx + delta
        if idx < 0 or target < 0 or target >= len(rows):
            return
        rows[idx], rows[target] = rows[target], rows[idx]
        self.set_rows(rows, emit=True)
        self.table.selectRow(target)

    def remove_selected(self) -> None:
        if self.table.rowCount() <= 1:
            return
        idx = self.table.currentRow()
        if idx < 0:
            idx = self.table.rowCount() - 1
        self.table.removeRow(idx)
        self._refresh_depth_labels()
        self.changed.emit()

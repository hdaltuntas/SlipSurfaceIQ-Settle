"""Nordic Dark design system and SVG asset loaders for SlipSurfaceIQ Settle.

Strictly Nordic Dark — consistent with the SlipSurfaceIQ visual identity.
Printed/exported engineering reports use their own light paper renderer.
"""
from __future__ import annotations

from pathlib import Path

from PySide6.QtGui import QIcon

THEME_NAME = "Nordic Dark"
ASSETS_DIR = Path(__file__).resolve().parent / "assets"

COLORS = {
    "canvas": "#2B303B",
    "sidebar": "#303744",
    "surface": "#363E4D",
    "raised": "#414B5D",
    "input": "#262D39",
    "text": "#EDF1F7",
    "secondary": "#C2CCD9",
    "muted": "#9AA8B8",
    "border": "#586676",
    "accent": "#8FC9C3",
    "accent_hover": "#A9DEDA",
    "accent_text": "#17292E",
    "selected": "#385960",
    "ok": "#A3BE8C",
    "warning": "#EBCB8B",
    "error": "#E6949D",
}


def app_icon() -> QIcon:
    return QIcon(str(ASSETS_DIR / "app_icon.svg"))


def symbol_icon() -> QIcon:
    return QIcon(str(ASSETS_DIR / "symbol.svg"))


def settle_icon() -> QIcon:
    return QIcon(str(ASSETS_DIR / "settle.svg"))


NORDIC_DARK_QSS = """
QWidget {
    background: #2B303B;
    color: #EDF1F7;
    font-family: "Segoe UI", "Inter", "DejaVu Sans", sans-serif;
    font-size: 12px;
}
QMainWindow, QSplitter, QScrollArea, QStackedWidget, QTabWidget::pane {
    background: #2B303B;
}
QMenuBar {
    background: #303744;
    color: #EDF1F7;
    padding: 2px 6px;
    border-bottom: 1px solid #465463;
}
QMenuBar::item {
    padding: 5px 11px;
    border-radius: 5px;
}
QMenuBar::item:selected, QMenuBar::item:pressed {
    background: #414B5D;
    color: #EDF1F7;
}
QMenu {
    background: #363E4D;
    color: #EDF1F7;
    border: 1px solid #586676;
    padding: 4px 0px;
}
QMenu::item {
    padding: 7px 26px 7px 16px;
}
QMenu::item:selected {
    color: #EDF1F7;
    background: #385960;
}
QMenu::separator {
    height: 1px;
    background: #586676;
    margin: 4px 10px;
}
QStatusBar {
    background: #303744;
    color: #C2CCD9;
    border-top: 1px solid #586676;
    padding: 2px 8px;
}
QToolTip {
    color: #EDF1F7;
    background: #414B5D;
    border: 1px solid #8FC9C3;
    padding: 6px 8px;
    border-radius: 5px;
}
QPushButton {
    color: #EDF1F7;
    background: #414B5D;
    border: 1px solid #586676;
    border-radius: 8px;
    min-height: 26px;
    padding: 5px 12px;
}
QPushButton:hover {
    background: #4F5D72;
    border-color: #8FC9C3;
}
QPushButton:pressed {
    background: #385960;
}
QPushButton:focus {
    border: 1px solid #8FC9C3;
}
QPushButton:disabled {
    color: #8E9CAD;
    background: #333B48;
    border-color: #465263;
}
QLineEdit, QDoubleSpinBox, QSpinBox, QComboBox, QTextEdit, QPlainTextEdit {
    color: #EDF1F7;
    background: #262D39;
    border: 1px solid #586676;
    border-radius: 7px;
    selection-background-color: #385960;
    selection-color: #FFFFFF;
    padding: 4px 8px;
    min-height: 24px;
}
QLineEdit:focus, QDoubleSpinBox:focus, QSpinBox:focus, QComboBox:focus,
QTextEdit:focus, QPlainTextEdit:focus {
    border: 1px solid #8FC9C3;
}
QDoubleSpinBox:disabled, QSpinBox:disabled, QComboBox:disabled, QLineEdit:disabled {
    color: #7E8C9E;
    background: #2B313D;
    border-color: #424E5E;
}
QComboBox QAbstractItemView {
    color: #EDF1F7;
    background: #303744;
    selection-background-color: #385960;
    selection-color: #FFFFFF;
    border: 1px solid #586676;
    outline: none;
}
QComboBox::drop-down {
    background: #363E4D;
    border: 0px;
    border-top-right-radius: 6px;
    border-bottom-right-radius: 6px;
    width: 22px;
}
QTabWidget::pane {
    border: 1px solid #586676;
    border-radius: 8px;
    background: #303744;
    top: -1px;
}
QTabBar::tab {
    color: #C2CCD9;
    background: #303744;
    padding: 8px 14px;
    border: 1px solid #495769;
    border-bottom: 0px;
    border-top-left-radius: 7px;
    border-top-right-radius: 7px;
    margin-right: 3px;
    font-weight: 500;
}
QTabBar::tab:hover:!selected {
    color: #EDF1F7;
    background: #414B5D;
}
QTabBar::tab:selected {
    color: #D9FAF5;
    background: #385960;
    border-color: #8FC9C3;
    font-weight: 600;
}
QGroupBox {
    color: #EDF1F7;
    font-weight: 600;
    background: #363E4D;
    border: 1px solid #586676;
    border-radius: 9px;
    margin-top: 16px;
    padding: 12px 10px 10px 10px;
}
QGroupBox::title {
    subcontrol-origin: margin;
    left: 12px;
    padding: 0px 7px;
    color: #8FC9C3;
}
QGroupBox QLabel {
    background: transparent;
}
QTableWidget, QTableView {
    color: #EDF1F7;
    background: #2B323F;
    alternate-background-color: #333B4B;
    selection-background-color: #385960;
    selection-color: #FFFFFF;
    gridline-color: #4B5969;
    border: 1px solid #586676;
    border-radius: 7px;
}
QHeaderView::section {
    background: #414B5D;
    color: #EDF1F7;
    border: 0px;
    border-right: 1px solid #586676;
    border-bottom: 1px solid #586676;
    padding: 6px 8px;
    font-weight: 600;
}
QTableCornerButton::section {
    background: #414B5D;
    border: 1px solid #586676;
}
QScrollBar:vertical {
    background: #2B303B;
    width: 11px;
    margin: 0px;
}
QScrollBar::handle:vertical {
    background: #586676;
    border-radius: 5px;
    min-height: 28px;
}
QScrollBar::handle:vertical:hover {
    background: #738498;
}
QScrollBar:horizontal {
    background: #2B303B;
    height: 11px;
    margin: 0px;
}
QScrollBar::handle:horizontal {
    background: #586676;
    border-radius: 5px;
    min-width: 28px;
}
QScrollBar::add-line, QScrollBar::sub-line {
    height: 0px;
    width: 0px;
}
QScrollBar::add-page, QScrollBar::sub-page {
    background: none;
}
QCheckBox {
    color: #EDF1F7;
    spacing: 8px;
    background: transparent;
}
QCheckBox::indicator {
    width: 15px;
    height: 15px;
    border-radius: 3px;
}
QCheckBox::indicator:checked {
    background: #8FC9C3;
    border: 1px solid #8FC9C3;
}
QCheckBox::indicator:unchecked {
    background: #262D39;
    border: 1px solid #8D9BA9;
}
QProgressBar {
    color: #EDF1F7;
    background: #262D39;
    border: 1px solid #586676;
    border-radius: 6px;
    text-align: center;
    min-height: 20px;
}
QProgressBar::chunk {
    background: #8FC9C3;
    border-radius: 5px;
}
QSplitter::handle:horizontal {
    background: #465463;
    width: 6px;
    margin: 4px 1px;
    border-radius: 3px;
}
QSplitter::handle:horizontal:hover {
    background: #8FC9C3;
}
QSplitter::handle:vertical {
    background: #465463;
    height: 6px;
    margin: 1px 4px;
    border-radius: 3px;
}
QSplitter::handle:vertical:hover {
    background: #8FC9C3;
}

/* Header / Toolbar */
QFrame#settleHeaderBar {
    background: #303744;
    border: 1px solid #586676;
    border-left: 4px solid #8FC9C3;
    border-radius: 11px;
}
QFrame#settleHeaderBar QLabel {
    background: transparent;
    border: none;
}
QLabel#settleBrandTitle {
    color: #EDF1F7;
    font-size: 16px;
    font-weight: 800;
}
QLabel#settleBrandSubtitle {
    color: #C2CCD9;
    font-size: 11px;
}
QLabel#settleIconBadge {
    background: #363E4D;
    border: 1px solid #586676;
    border-radius: 9px;
}
QPushButton#settlePrimaryBtn {
    background: #8FC9C3;
    color: #17292E;
    border: 1px solid #8FC9C3;
    font-weight: 700;
    padding: 6px 16px;
    min-height: 28px;
}
QPushButton#settlePrimaryBtn:hover {
    background: #A9DEDA;
    border-color: #A9DEDA;
}
QPushButton#settlePrimaryBtn:pressed {
    background: #77B7B0;
}
QPushButton#settleSecondaryBtn {
    color: #D9FAF5;
    background: #385960;
    border: 1px solid #649E9B;
    font-weight: 600;
}
QPushButton#settleSecondaryBtn:hover {
    background: #456D75;
    border-color: #8FC9C3;
}
QPushButton#settleDangerBtn {
    background: #493C43;
    border: 1px solid #996977;
    color: #F5DDE1;
}
QPushButton#settleDangerBtn:hover {
    background: #5C4953;
    border-color: #E6949D;
}
QPushButton#settleLangBtn {
    background: #363E4D;
    border: 1px solid #586676;
    color: #EDF1F7;
    font-weight: 600;
}
QPushButton#settleLangBtn:hover {
    background: #385960;
    border-color: #8FC9C3;
}

/* Pill buttons for chart & study views */
QPushButton#settlePillBtn {
    background: #303744;
    color: #C2CCD9;
    border: 1px solid #4F5D6E;
    border-radius: 14px;
    padding: 4px 12px;
    min-height: 22px;
    font-size: 11px;
}
QPushButton#settlePillBtn:hover {
    background: #414B5D;
    color: #EDF1F7;
    border-color: #8FC9C3;
}
QPushButton#settlePillBtn:checked {
    background: #385960;
    color: #D9FAF5;
    border: 1px solid #8FC9C3;
    font-weight: 700;
}

/* Plot toolbar buttons */
QFrame#settlePlotToolbar {
    background: #303744;
    border: 1px solid #4F5D6E;
    border-radius: 8px;
}
QFrame#settlePlotToolbar QLabel {
    background: transparent;
    color: #C2CCD9;
    font-size: 11px;
}
QPushButton#settlePlotToolBtn {
    background: #363E4D;
    color: #EDF1F7;
    border: 1px solid #586676;
    border-radius: 6px;
    padding: 3px 9px;
    min-height: 22px;
    font-size: 11px;
}
QPushButton#settlePlotToolBtn:hover {
    background: #475468;
    border-color: #8FC9C3;
}
QPushButton#settlePlotToolBtn:checked {
    background: #385960;
    color: #D9FAF5;
    border-color: #8FC9C3;
}

/* KPI Metric Cards */
QFrame#settleMetricCard {
    background: #363E4D;
    border: 1px solid #586676;
    border-left: 4px solid #8FC9C3;
    border-radius: 9px;
}
QFrame#settleMetricCard[checkState="ok"] {
    border-left: 4px solid #A3BE8C;
}
QFrame#settleMetricCard[checkState="bad"] {
    border-left: 4px solid #E6949D;
}
QFrame#settleMetricCard[checkState="warn"] {
    border-left: 4px solid #EBCB8B;
}
QFrame#settleMetricCard[checkState="na"] {
    border-left: 4px solid #748294;
}
QFrame#settleMetricCard QLabel {
    background: transparent;
    border: none;
}
QLabel#settleMetricTitle {
    color: #C2CCD9;
    font-size: 11px;
    font-weight: 500;
}
QLabel#settleMetricValue {
    color: #EDF1F7;
    font-size: 19px;
    font-weight: 750;
}
QLabel#settleMetricValue[checkState="ok"] {
    color: #A3BE8C;
}
QLabel#settleMetricValue[checkState="bad"] {
    color: #E6949D;
}
QLabel#settleMetricSub {
    color: #9AA8B8;
    font-size: 11px;
}

/* Stress summary strip & info badges */
QFrame#settleInfoStrip {
    background: #303744;
    border: 1px solid #4F5D6E;
    border-radius: 8px;
}
QFrame#settleInfoStrip QLabel {
    background: transparent;
    color: #C2CCD9;
}
QLabel#settleHintLabel {
    color: #C2CCD9;
    background: #303744;
    border: 1px solid #4B5969;
    border-radius: 7px;
    padding: 7px 10px;
}
QLabel#settleDepthBadge {
    color: #D9FAF5;
    background: #385960;
    border: 1px solid #649E9B;
    border-radius: 7px;
    padding: 4px 10px;
    font-weight: 600;
}
QLabel#settleFieldUnit {
    color: #C2CCD9;
    background: transparent;
    min-width: 34px;
}

/* Warning banner */
QFrame#settleWarningBanner {
    background: #4D423A;
    border: 1px solid #EBCB8B;
    border-left: 4px solid #EBCB8B;
    border-radius: 8px;
}
QFrame#settleWarningBanner QLabel {
    background: transparent;
    color: #F6DFB3;
}

/* Tables & Report Text */
QFrame#settleSectionPanel {
    background: #363E4D;
    border: 1px solid #586676;
    border-radius: 9px;
}
QFrame#settleSectionPanel QLabel {
    background: transparent;
}
QLabel#settleSectionHeading {
    color: #8FC9C3;
    font-size: 12px;
    font-weight: 700;
}
QTextEdit#settleReportText, QPlainTextEdit#settleReportText {
    background: #262D39;
    color: #EDF1F7;
    border: 1px solid #586676;
    border-radius: 8px;
    padding: 10px;
    font-family: "JetBrains Mono", "Cascadia Mono", "DejaVu Sans Mono", monospace;
    font-size: 11px;
}

/* About Dialog */
QDialog#settleAboutDialog {
    background: #2B303B;
}
QFrame#settleAboutHero {
    background: #303744;
    border: 1px solid #586676;
    border-radius: 12px;
}
QFrame#settleAboutHero QLabel {
    background: transparent;
    border: none;
}
QLabel#settleAboutTitle {
    color: #EDF1F7;
    font-size: 21px;
    font-weight: 750;
}
QLabel#settleAboutDescriptor {
    color: #C2CCD9;
}
QLabel#settleAboutEdition {
    color: #8FC9C3;
    font-weight: 600;
}
"""


def stylesheet() -> str:
    """Return the sole Nordic Dark QSS stylesheet."""
    return NORDIC_DARK_QSS

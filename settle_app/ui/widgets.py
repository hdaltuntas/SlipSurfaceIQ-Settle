"""Reusable native PySide6 widgets for SlipSurfaceIQ Settle."""
from __future__ import annotations

from PySide6.QtCore import Qt, Signal
from PySide6.QtWidgets import (
    QDoubleSpinBox,
    QFrame,
    QHBoxLayout,
    QLabel,
    QPushButton,
    QSizePolicy,
    QVBoxLayout,
    QWidget,
)

from .. import APP_NAME, __version__
from .theme import settle_icon, symbol_icon


def say(lang: str, en: str, tr: str) -> str:
    return tr if lang == "tr" else en


def parse_number(text: str) -> float:
    """Parse a user-typed decimal number, accepting Turkish decimal commas."""
    cleaned = text.strip().replace("\u00a0", "").replace(" ", "")
    if "," in cleaned and "." in cleaned:
        if cleaned.rfind(",") > cleaned.rfind("."):
            cleaned = cleaned.replace(".", "").replace(",", ".")
        else:
            cleaned = cleaned.replace(",", "")
    else:
        cleaned = cleaned.replace(",", ".")
    return float(cleaned)


class MetricCard(QFrame):
    """KPI summary card with semantic check-state accent bar."""

    def __init__(self, title: str = "", value: str = "—", sub: str = "", state: str = "", parent=None):
        super().__init__(parent)
        self.setObjectName("settleMetricCard")
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Fixed)
        self.setMinimumHeight(82)

        layout = QVBoxLayout(self)
        layout.setContentsMargins(12, 9, 12, 9)
        layout.setSpacing(2)

        self.title_label = QLabel(title)
        self.title_label.setObjectName("settleMetricTitle")
        self.title_label.setWordWrap(True)

        self.value_label = QLabel(value)
        self.value_label.setObjectName("settleMetricValue")

        self.sub_label = QLabel(sub)
        self.sub_label.setObjectName("settleMetricSub")
        self.sub_label.setWordWrap(True)

        layout.addWidget(self.title_label)
        layout.addWidget(self.value_label)
        layout.addWidget(self.sub_label)
        layout.addStretch(1)

        self.set_data(title, value, sub, state)

    def set_data(self, title: str, value: str, sub: str = "", state: str = "") -> None:
        self.title_label.setText(title)
        self.value_label.setText(value)
        self.sub_label.setText(sub)
        self.sub_label.setVisible(bool(sub))
        self.setProperty("checkState", state)
        self.value_label.setProperty("checkState", state)
        for widget in (self, self.value_label):
            widget.style().unpolish(widget)
            widget.style().polish(widget)


class WarningBanner(QFrame):
    """Auto-hiding Nordic Dark amber banner for engineering warnings."""

    def __init__(self, parent=None):
        super().__init__(parent)
        self.setObjectName("settleWarningBanner")
        layout = QVBoxLayout(self)
        layout.setContentsMargins(12, 8, 12, 8)
        layout.setSpacing(4)

        self.heading = QLabel()
        self.heading.setStyleSheet("font-weight: 700; color: #EBCB8B;")
        self.body = QLabel()
        self.body.setWordWrap(True)
        layout.addWidget(self.heading)
        layout.addWidget(self.body)
        self.setVisible(False)

    def set_warnings(self, warnings: list[str], lang: str = "tr") -> None:
        if not warnings:
            self.setVisible(False)
            return
        self.heading.setText(
            say(lang, f"Warnings ({len(warnings)})", f"Uyarılar ({len(warnings)})")
        )
        self.body.setText("\n".join(f"• {w}" for w in warnings))
        self.setVisible(True)


class NumericField(QWidget):
    """Double spinbox paired with an optional unit label."""

    valueChanged = Signal(float)

    def __init__(
        self,
        minimum: float = -1e9,
        maximum: float = 1e9,
        decimals: int = 2,
        step: float = 0.1,
        unit: str = "",
        parent=None,
    ):
        super().__init__(parent)
        layout = QHBoxLayout(self)
        layout.setContentsMargins(0, 0, 0, 0)
        layout.setSpacing(6)

        self.spin = QDoubleSpinBox()
        self.spin.setDecimals(decimals)
        self.spin.setRange(minimum, maximum)
        self.spin.setSingleStep(step)
        self.spin.setKeyboardTracking(False)
        self.spin.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Fixed)
        self.spin.valueChanged.connect(self.valueChanged.emit)
        layout.addWidget(self.spin, 1)

        self.unit_label = QLabel(unit)
        self.unit_label.setObjectName("settleFieldUnit")
        self.unit_label.setVisible(bool(unit))
        layout.addWidget(self.unit_label)

    def value(self) -> float:
        return float(self.spin.value())

    def setValue(self, val: float) -> None:
        self.spin.setValue(float(val))

    def set_unit(self, unit: str) -> None:
        self.unit_label.setText(unit)
        self.unit_label.setVisible(bool(unit))


class HeaderBar(QFrame):
    """Top application bar with brand mark, quick actions, report export, and Calculate CTA."""

    newRequested = Signal()
    openRequested = Signal()
    saveRequested = Signal()
    exportPdfRequested = Signal()
    exportHtmlRequested = Signal()
    exportDocxRequested = Signal()
    languageToggled = Signal()
    calculateRequested = Signal()

    def __init__(self, lang: str = "tr", parent=None):
        super().__init__(parent)
        self.setObjectName("settleHeaderBar")
        self.lang = lang

        layout = QHBoxLayout(self)
        layout.setContentsMargins(14, 10, 14, 10)
        layout.setSpacing(10)

        # Brand S mark + Settle badge
        brand_mark = QLabel()
        brand_mark.setFixedSize(26, 32)
        brand_mark.setPixmap(symbol_icon().pixmap(26, 32))
        layout.addWidget(brand_mark)

        icon_badge = QLabel()
        icon_badge.setObjectName("settleIconBadge")
        icon_badge.setFixedSize(36, 36)
        icon_badge.setAlignment(Qt.AlignmentFlag.AlignCenter)
        icon_badge.setPixmap(settle_icon().pixmap(22, 22))
        layout.addWidget(icon_badge)

        title_col = QVBoxLayout()
        title_col.setSpacing(1)
        title_col.setContentsMargins(0, 0, 0, 0)
        self.title_label = QLabel(APP_NAME)
        self.title_label.setObjectName("settleBrandTitle")
        self.subtitle_label = QLabel()
        self.subtitle_label.setObjectName("settleBrandSubtitle")
        title_col.addWidget(self.title_label)
        title_col.addWidget(self.subtitle_label)
        layout.addLayout(title_col)

        layout.addStretch(1)

        # Document buttons
        self.btn_new = QPushButton()
        self.btn_open = QPushButton()
        self.btn_save = QPushButton()
        self.btn_pdf = QPushButton("PDF")
        self.btn_pdf.setObjectName("settleSecondaryBtn")
        self.btn_lang = QPushButton()
        self.btn_lang.setObjectName("settleLangBtn")
        self.btn_calc = QPushButton()
        self.btn_calc.setObjectName("settlePrimaryBtn")

        self.btn_new.clicked.connect(self.newRequested.emit)
        self.btn_open.clicked.connect(self.openRequested.emit)
        self.btn_save.clicked.connect(self.saveRequested.emit)
        self.btn_pdf.clicked.connect(self.exportPdfRequested.emit)
        self.btn_lang.clicked.connect(self.languageToggled.emit)
        self.btn_calc.clicked.connect(self.calculateRequested.emit)

        for btn in (
            self.btn_new,
            self.btn_open,
            self.btn_save,
            self.btn_pdf,
            self.btn_lang,
            self.btn_calc,
        ):
            layout.addWidget(btn)

        self.retranslate(lang)

    def retranslate(self, lang: str) -> None:
        self.lang = lang
        self.subtitle_label.setText(
            say(
                lang,
                f"Immediate, consolidation & time-dependent settlement · v{__version__}",
                f"Ani oturma, konsolidasyon ve zamana bağlı oturma · v{__version__}",
            )
        )
        self.btn_new.setText(say(lang, "New", "Yeni"))
        self.btn_open.setText(say(lang, "Open", "Aç"))
        self.btn_save.setText(say(lang, "Save", "Kaydet"))
        self.btn_pdf.setText("PDF")
        self.btn_pdf.setToolTip(
            say(lang, "Export PDF calculation report", "PDF hesap raporu dışa aktar")
        )
        self.btn_lang.setText("EN · English" if lang == "tr" else "TR · Türkçe")
        self.btn_calc.setText(say(lang, "Run Analysis", "Hesapla"))
        self.btn_calc.setToolTip(
            say(lang, "Run settlement analysis (F5)", "Oturma analizini çalıştır (F5)")
        )

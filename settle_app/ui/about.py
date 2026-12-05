"""Bilingual About & dependency license dialog for SlipSurfaceIQ Settle."""
from __future__ import annotations

from PySide6.QtCore import Qt
from PySide6.QtWidgets import (
    QAbstractItemView,
    QDialog,
    QDialogButtonBox,
    QFrame,
    QHBoxLayout,
    QHeaderView,
    QLabel,
    QTableWidget,
    QTableWidgetItem,
    QTabWidget,
    QTextBrowser,
    QVBoxLayout,
    QWidget,
)

from .. import APP_NAME, __version__
from .theme import COLORS, symbol_icon
from .third_party import DEPENDENCIES, dependency_version, python_version


def _t(lang: str, tr: str, en: str) -> str:
    return tr if lang == "tr" else en


class AboutDialog(QDialog):
    """Standalone identity, engineering scope, AGPL-3.0 license and dependencies."""

    def __init__(self, lang: str = "tr", parent: QWidget | None = None):
        super().__init__(parent)
        self.lang = lang
        self.link_color = COLORS["accent"]
        self.setObjectName("settleAboutDialog")
        self.setWindowTitle(_t(lang, f"{APP_NAME} Hakkında", f"About {APP_NAME}"))
        self.resize(760, 560)
        self.setMinimumSize(620, 440)

        outer = QVBoxLayout(self)
        outer.setContentsMargins(20, 18, 20, 16)
        outer.setSpacing(14)

        hero = QFrame()
        hero.setObjectName("settleAboutHero")
        head = QHBoxLayout(hero)
        head.setContentsMargins(18, 14, 18, 14)
        head.setSpacing(16)

        mark = QLabel()
        mark.setFixedSize(58, 72)
        mark.setPixmap(symbol_icon().pixmap(58, 72))
        head.addWidget(mark)

        brand = QVBoxLayout()
        brand.setSpacing(3)
        title = QLabel(APP_NAME)
        title.setObjectName("settleAboutTitle")
        brand.addWidget(title)

        descriptor = QLabel("GEOTECHNICAL SETTLEMENT ANALYSIS")
        descriptor.setObjectName("settleAboutDescriptor")
        brand.addWidget(descriptor)

        edition = QLabel(
            _t(
                lang,
                f"Bağımsız PySide6 Masaüstü Uygulaması · v{__version__}",
                f"Standalone PySide6 Desktop Application · v{__version__}",
            )
        )
        edition.setObjectName("settleAboutEdition")
        brand.addWidget(edition)
        head.addLayout(brand, 1)
        outer.addWidget(hero)

        self.tabs = QTabWidget()

        overview = QTextBrowser()
        overview.setOpenExternalLinks(True)
        overview.document().setDefaultStyleSheet(
            f"a {{ color: {self.link_color}; text-decoration: underline; }}"
        )
        overview.setHtml(self._overview_html())
        self.overview = overview
        self.tabs.addTab(overview, _t(lang, "Hakkında", "About"))

        deps_widget = QWidget()
        deps_layout = QVBoxLayout(deps_widget)
        deps_layout.setContentsMargins(8, 8, 8, 8)
        self.library_table = QTableWidget(len(DEPENDENCIES) + 1, 4)
        self.library_table.setHorizontalHeaderLabels(
            [
                _t(lang, "Kütüphane", "Library"),
                _t(lang, "Kurulu Sürüm", "Installed"),
                _t(lang, "Lisans", "License"),
                _t(lang, "Kullanım", "Purpose"),
            ]
        )
        self.library_table.setAlternatingRowColors(True)
        self.library_table.setSelectionBehavior(QAbstractItemView.SelectionBehavior.SelectRows)
        self.library_table.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)

        self._put(0, 0, "Python")
        self._put(0, 1, python_version())
        self._put(0, 2, "PSF License 2.0")
        self._put(0, 3, _t(lang, "Çalışma ortamı", "Runtime"))
        for idx, item in enumerate(DEPENDENCIES, 1):
            self._put(idx, 0, item.name)
            self._put(idx, 1, dependency_version(item))
            self._put(idx, 2, item.license)
            self._put(idx, 3, item.purpose_tr if lang == "tr" else item.purpose_en)
            for col in range(4):
                cell = self.library_table.item(idx, col)
                if cell is not None:
                    cell.setToolTip(item.license_url)
        header = self.library_table.horizontalHeader()
        header.setSectionResizeMode(QHeaderView.ResizeMode.ResizeToContents)
        header.setStretchLastSection(True)
        deps_layout.addWidget(self.library_table)

        notice_link = QLabel(
            f'<a style="color: {self.link_color};" '
            'href="https://github.com/hdaltuntas/SlipSurfaceIQ-Settle/blob/main/THIRD_PARTY_NOTICES.md">'
            + _t(lang, "Üçüncü taraf lisans bildirimleri", "Third-party license notices")
            + "</a>"
        )
        notice_link.setOpenExternalLinks(True)
        notice_link.setTextFormat(Qt.TextFormat.RichText)
        deps_layout.addWidget(notice_link)
        self.tabs.addTab(deps_widget, _t(lang, "Kütüphaneler", "Libraries"))

        outer.addWidget(self.tabs, 1)

        buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Close)
        close_btn = buttons.button(QDialogButtonBox.StandardButton.Close)
        if close_btn is not None:
            close_btn.setText(_t(lang, "Kapat", "Close"))
        buttons.rejected.connect(self.reject)
        outer.addWidget(buttons)

    def _put(self, row: int, col: int, text: str) -> None:
        self.library_table.setItem(row, col, QTableWidgetItem(str(text)))

    def _overview_html(self) -> str:
        tr = self.lang == "tr"
        desc = (
            "Tabakalı zemin profilleri üzerinde yüzeysel temeller ve şevli dolgular için "
            "ani oturma (elastik Steinbrenner / Schmertmann 1978), birincil konsolidasyon, "
            "ikincil sıkışma (sünme), Terzaghi zaman–oturma analizi ve parametrik / güvenilirlik "
            "çalışmaları yapan bağımsız PySide6 masaüstü mühendislik uygulaması."
            if tr
            else "Standalone PySide6 geotechnical desktop application for shallow foundation and "
            "embankment settlement analysis: immediate settlement (elastic Steinbrenner / "
            "Schmertmann 1978), primary consolidation, secondary compression, Terzaghi "
            "time–settlement curves, and parametric / reliability studies."
        )
        disclaimer = (
            "Mühendislik sonuçları, tasarım kararları öncesinde bağımsız olarak doğrulanmalıdır."
            if tr
            else "Engineering results must be independently validated before making design decisions."
        )
        return (
            f"<h3>{APP_NAME} — v{__version__}</h3>"
            f"<p>{desc}</p>"
            f"<p><b>{'Geliştirici' if tr else 'Developer'}:</b> Hasan Deniz Altuntaş<br>"
            f"<b>Copyright:</b> © 2026 Hasan Deniz Altuntaş<br>"
            f"<b>{'Lisans' if tr else 'License'}:</b> GNU Affero General Public License, "
            "Version 3 only (AGPL-3.0-only)</p>"
            '<p><a href="https://github.com/hdaltuntas/SlipSurfaceIQ-Settle">'
            f"{'Kaynak kod' if tr else 'Source code'}</a> · "
            '<a href="https://github.com/hdaltuntas/SlipSurfaceIQ-Settle/blob/main/LICENSE">'
            "AGPL v3</a> · "
            '<a href="https://github.com/hdaltuntas/SlipSurfaceIQ-Settle/blob/main/'
            'THIRD_PARTY_NOTICES.md">Third-party notices</a></p>'
            f"<p><i>{disclaimer}</i></p>"
        )

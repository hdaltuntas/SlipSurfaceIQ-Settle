"""Interactive Matplotlib canvas widget for SlipSurfaceIQ Settle.

Embeds `FigureCanvasQTAgg` directly inside PySide6 with a custom Nordic Dark
toolbar wired to Matplotlib's native NavigationToolbar2QT actions (Home, Back,
Forward, Pan, Zoom, Save PNG) and live cursor coordinate readout.
"""
from __future__ import annotations

from matplotlib.backends.backend_qtagg import FigureCanvasQTAgg, NavigationToolbar2QT
from matplotlib.figure import Figure
from PySide6.QtCore import Qt, Signal
from PySide6.QtWidgets import (
    QButtonGroup,
    QFileDialog,
    QFrame,
    QGridLayout,
    QHBoxLayout,
    QLabel,
    QPushButton,
    QSizePolicy,
    QVBoxLayout,
    QWidget,
)

from .widgets import say


class InteractivePlotWidget(QWidget):
    """Nordic Dark Matplotlib canvas with view pills, zoom/pan controls and PNG export."""

    viewSelected = Signal(str)

    def __init__(self, lang: str = "tr", parent=None):
        super().__init__(parent)
        self.lang = lang
        self._current_key = ""
        self._pill_buttons: dict[str, QPushButton] = {}

        layout = QVBoxLayout(self)
        layout.setContentsMargins(6, 6, 6, 6)
        layout.setSpacing(6)

        # Row 1: Wrapping multi-row view selector pills (up to 4 per row)
        self.pill_grid = QGridLayout()
        self.pill_grid.setContentsMargins(0, 0, 0, 0)
        self.pill_grid.setHorizontalSpacing(6)
        self.pill_grid.setVerticalSpacing(5)
        self.pill_group = QButtonGroup(self)
        self.pill_group.setExclusive(True)
        self.pill_container = QWidget()
        self.pill_container.setLayout(self.pill_grid)
        layout.addWidget(self.pill_container)

        # Row 2: Nordic Dark interactive navigation bar
        nav_frame = QFrame()
        nav_frame.setObjectName("settlePlotToolbar")
        nav_layout = QHBoxLayout(nav_frame)
        nav_layout.setContentsMargins(8, 5, 8, 5)
        nav_layout.setSpacing(6)

        self.btn_home = self._tool_btn()
        self.btn_back = self._tool_btn("←")
        self.btn_fwd = self._tool_btn("→")
        self.btn_pan = self._tool_btn(checkable=True)
        self.btn_zoom = self._tool_btn(checkable=True)
        self.btn_save = self._tool_btn()

        self.coord_label = QLabel("")
        self.coord_label.setAlignment(Qt.AlignmentFlag.AlignRight | Qt.AlignmentFlag.AlignVCenter)

        for btn in (
            self.btn_home,
            self.btn_back,
            self.btn_fwd,
            self.btn_pan,
            self.btn_zoom,
            self.btn_save,
        ):
            nav_layout.addWidget(btn)
        nav_layout.addStretch(1)
        nav_layout.addWidget(self.coord_label)
        layout.addWidget(nav_frame)

        # Matplotlib Figure + QtAgg Canvas
        self.figure = Figure(figsize=(8.6, 5.8), dpi=105)
        self.figure.patch.set_facecolor("#2B303B")
        self.canvas = FigureCanvasQTAgg(self.figure)
        self.canvas.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        self.canvas.setMinimumHeight(320)
        layout.addWidget(self.canvas, 1)

        # Hidden native Matplotlib toolbar powers genuine pan/zoom/history stack
        self._mpl_toolbar = NavigationToolbar2QT(self.canvas, self)
        self._mpl_toolbar.hide()

        self.btn_home.clicked.connect(self._mpl_toolbar.home)
        self.btn_back.clicked.connect(self._mpl_toolbar.back)
        self.btn_fwd.clicked.connect(self._mpl_toolbar.forward)
        self.btn_pan.clicked.connect(self._toggle_pan)
        self.btn_zoom.clicked.connect(self._toggle_zoom)
        self.btn_save.clicked.connect(self.save_png)

        self.canvas.mpl_connect("motion_notify_event", self._on_mouse_move)
        self.retranslate(lang)

    def _tool_btn(self, text: str = "", checkable: bool = False) -> QPushButton:
        btn = QPushButton(text)
        btn.setObjectName("settlePlotToolBtn")
        btn.setCheckable(checkable)
        return btn

    def _toggle_pan(self) -> None:
        if self.btn_zoom.isChecked():
            self.btn_zoom.setChecked(False)
        self._mpl_toolbar.pan()

    def _toggle_zoom(self) -> None:
        if self.btn_pan.isChecked():
            self.btn_pan.setChecked(False)
        self._mpl_toolbar.zoom()

    def _on_mouse_move(self, event) -> None:
        if event.inaxes is not None and event.xdata is not None and event.ydata is not None:
            self.coord_label.setText(f"x = {event.xdata:.2f}   y = {event.ydata:.2f}")
        else:
            self.coord_label.setText("")

    def retranslate(self, lang: str) -> None:
        self.lang = lang
        self.btn_home.setText(say(lang, "Reset", "Sıfırla"))
        self.btn_home.setToolTip(say(lang, "Reset zoom & pan", "Görünümü sıfırla"))
        self.btn_back.setToolTip(say(lang, "Previous view", "Önceki görünüm"))
        self.btn_fwd.setToolTip(say(lang, "Next view", "Sonraki görünüm"))
        self.btn_pan.setText(say(lang, "Pan", "Kaydır"))
        self.btn_zoom.setText(say(lang, "Zoom", "Yakınlaştır"))
        self.btn_save.setText(say(lang, "Save PNG", "PNG Kaydet"))

    def set_views(self, views: list[tuple[str, str]], active_key: str | None = None) -> None:
        """Populate pill buttons as [(key, label), ...] in a wrapping grid."""
        for btn in self._pill_buttons.values():
            self.pill_group.removeButton(btn)
            btn.deleteLater()
        self._pill_buttons.clear()
        while self.pill_grid.count():
            item = self.pill_grid.takeAt(0)
            if item.widget() is not None:
                item.widget().deleteLater()

        per_row = 4
        for idx, (key, label) in enumerate(views):
            btn = QPushButton(label)
            btn.setObjectName("settlePillBtn")
            btn.setCheckable(True)
            btn.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Fixed)
            btn.clicked.connect(lambda _checked=False, k=key: self._select_view(k))
            self.pill_group.addButton(btn)
            self.pill_grid.addWidget(btn, idx // per_row, idx % per_row)
            self._pill_buttons[key] = btn

        if views:
            chosen = active_key if active_key in self._pill_buttons else views[0][0]
            self._current_key = chosen
            self._pill_buttons[chosen].setChecked(True)
        else:
            self._current_key = ""

    def current_view(self) -> str:
        return self._current_key

    def _select_view(self, key: str) -> None:
        self._current_key = key
        if key in self._pill_buttons:
            self._pill_buttons[key].setChecked(True)
        self.viewSelected.emit(key)

    def clear_plot(self, message: str = "") -> None:
        self.figure.clear()
        self.figure.patch.set_facecolor("#2B303B")
        if message:
            ax = self.figure.add_subplot(111)
            ax.set_facecolor("#303744")
            ax.set_xticks([])
            ax.set_yticks([])
            for spine in ax.spines.values():
                spine.set_color("#586676")
            ax.text(
                0.5,
                0.5,
                message,
                color="#C2CCD9",
                ha="center",
                va="center",
                fontsize=11,
                transform=ax.transAxes,
            )
        self.canvas.draw_idle()

    def draw_with(self, drawer) -> None:
        """Clear the Figure and let `drawer(fig)` populate it, then refresh canvas."""
        # Reset interactive zoom/pan mode before redraw
        if self.btn_pan.isChecked():
            self.btn_pan.setChecked(False)
            self._mpl_toolbar.pan()
        if self.btn_zoom.isChecked():
            self.btn_zoom.setChecked(False)
            self._mpl_toolbar.zoom()
        self.figure.clear()
        drawer(self.figure)
        self._mpl_toolbar.update()
        self.canvas.draw_idle()

    def save_png(self) -> None:
        default_name = f"settle_{self._current_key or 'figure'}.png"
        path, _ = QFileDialog.getSaveFileName(
            self,
            say(self.lang, "Save Figure as PNG", "Grafiği PNG Olarak Kaydet"),
            default_name,
            "PNG (*.png)",
        )
        if not path:
            return
        if not path.lower().endswith(".png"):
            path += ".png"
        self.figure.savefig(
            path,
            dpi=180,
            bbox_inches="tight",
            facecolor=self.figure.get_facecolor(),
        )

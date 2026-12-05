"""Capture verified Nordic Dark PySide6 screenshots of standalone SlipSurfaceIQ Settle."""
from __future__ import annotations

import os
import sys
from pathlib import Path

os.environ["QT_QPA_PLATFORM"] = "offscreen"

ROOT = Path(__file__).resolve().parents[1]
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

from PySide6.QtWidgets import QApplication  # noqa: E402

from settle_app.ui.main_window import SettleMainWindow  # noqa: E402
from settle_app.ui.theme import stylesheet  # noqa: E402


def main() -> int:
    out_dir = ROOT / "docs" / "screenshots"
    out_dir.mkdir(parents=True, exist_ok=True)

    app = QApplication.instance() or QApplication([])
    app.setStyleSheet(stylesheet())

    win = SettleMainWindow(lang="tr")
    win.resize(1420, 860)
    win.show()
    app.processEvents()

    # 1. Main summary view (Foundation + Summary KPIs & tables)
    win.grab().save(str(out_dir / "settle-summary-dark.png"))

    # 2. Soil profile editor + Interactive Schematic chart
    win.input_panel.tabs.setCurrentIndex(1)
    win.results_panel.tabs.setCurrentIndex(1)
    win.results_panel.analysis_plot._select_view("schematic")
    app.processEvents()
    win.grab().save(str(out_dir / "settle-soil-schematic-dark.png"))

    # 3. Time-settlement chart + Options tab
    win.input_panel.tabs.setCurrentIndex(2)
    win.results_panel.analysis_plot._select_view("time")
    app.processEvents()
    win.grab().save(str(out_dir / "settle-time-chart-dark.png"))

    # 4. Parametric study (run 40 LHS samples and capture Tornado sensitivity plot)
    win.load_example_project()
    win.input_panel.tabs.setCurrentIndex(3)
    win.input_panel.sp_study_n.setValue(40)
    win.start_study()
    if win._study_worker is not None:
        win._study_worker.wait(15000)
    app.processEvents()
    win.results_panel.study_plot._select_view("tornado")
    app.processEvents()
    win.grab().save(str(out_dir / "settle-study-dark.png"))

    win.dirty = False
    win.close()
    print("Captured 4 screenshots in", out_dir)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

"""Main PySide6 window for standalone SlipSurfaceIQ Settle."""
from __future__ import annotations

import json
import os
import threading
from pathlib import Path
from typing import Optional

from PySide6.QtCore import Qt, QThread, Signal
from PySide6.QtGui import QAction, QCloseEvent, QKeySequence
from PySide6.QtWidgets import (
    QApplication,
    QFileDialog,
    QMainWindow,
    QMessageBox,
    QSplitter,
    QVBoxLayout,
    QWidget,
)

from .. import APP_NAME, __version__
from ..core import forms, report, summary
from ..core import study as study_mod
from ..core.engine import SettleError, SettlementAnalysis
from ..core.i18n import TRANSLATIONS
from ..core.study import Study
from .about import AboutDialog
from .input_panel import InputPanel
from .results_panel import ResultsPanel
from .theme import app_icon, stylesheet
from .widgets import HeaderBar, say


class StudyWorker(QThread):
    """Runs a parametric or reliability Study off the Qt GUI thread."""

    progress = Signal(int, int)
    completed = Signal(object, bool)
    failed = Signal(str)

    def __init__(self, study: Study, parent=None):
        super().__init__(parent)
        self._study = study
        self._cancel_event = threading.Event()

    def request_cancel(self) -> None:
        self._cancel_event.set()

    def run(self) -> None:
        try:
            self._study.run(
                progress=lambda done, total: self.progress.emit(done, total),
                is_cancelled=self._cancel_event.is_set,
            )
            self.completed.emit(self._study, self._cancel_event.is_set())
        except Exception as exc:
            self.failed.emit(str(exc))


class SettleMainWindow(QMainWindow):
    """Dedicated single-window PySide6 geotechnical settlement workbench."""

    def __init__(self, lang: str = "tr", project_path: Optional[str] = None, parent=None):
        super().__init__(parent)
        self.lang = lang if lang in ("tr", "en") else "tr"
        self.project_path: Optional[Path] = None
        self.dirty = False
        self.analysis: Optional[SettlementAnalysis] = None
        self.study: Optional[Study] = None
        self._study_worker: Optional[StudyWorker] = None

        self.setWindowIcon(app_icon())
        self.resize(1420, 880)
        self.setMinimumSize(1040, 680)

        self._build_menus()
        self._build_body()
        self.retranslate(self.lang)

        if project_path:
            self.open_project_file(project_path)
        else:
            # Run initial default analysis so the user sees live results on startup
            self.run_analysis(show_errors=False)
            self._set_dirty(False)

    # ------------------------------------------------------------------ UI Construction
    def _build_menus(self) -> None:
        bar = self.menuBar()

        self.menu_file = bar.addMenu("")
        self.act_new = QAction(self)
        self.act_new.setShortcut(QKeySequence.StandardKey.New)
        self.act_new.triggered.connect(self.new_project)

        self.act_example = QAction(self)
        self.act_example.triggered.connect(self.load_example_project)

        self.act_open = QAction(self)
        self.act_open.setShortcut(QKeySequence.StandardKey.Open)
        self.act_open.triggered.connect(self.open_project_dialog)

        self.act_save = QAction(self)
        self.act_save.setShortcut(QKeySequence.StandardKey.Save)
        self.act_save.triggered.connect(self.save_project)

        self.act_save_as = QAction(self)
        self.act_save_as.setShortcut(QKeySequence.StandardKey.SaveAs)
        self.act_save_as.triggered.connect(self.save_project_as)

        self.menu_export = self.menu_file.addMenu("")
        self.act_export_pdf = QAction("PDF (.pdf)", self)
        self.act_export_pdf.triggered.connect(lambda: self.export_report("pdf"))
        self.act_export_html = QAction("HTML (.html)", self)
        self.act_export_html.triggered.connect(lambda: self.export_report("html"))
        self.act_export_docx = QAction("Word (.docx)", self)
        self.act_export_docx.triggered.connect(lambda: self.export_report("docx"))
        self.menu_export.addAction(self.act_export_pdf)
        self.menu_export.addAction(self.act_export_html)
        self.menu_export.addAction(self.act_export_docx)

        self.act_quit = QAction(self)
        self.act_quit.setShortcut(QKeySequence.StandardKey.Quit)
        self.act_quit.triggered.connect(self.close)

        self.menu_file.addAction(self.act_new)
        self.menu_file.addAction(self.act_example)
        self.menu_file.addAction(self.act_open)
        self.menu_file.addSeparator()
        self.menu_file.addAction(self.act_save)
        self.menu_file.addAction(self.act_save_as)
        self.menu_file.addSeparator()
        self.menu_file.addMenu(self.menu_export)
        self.menu_file.addSeparator()
        self.menu_file.addAction(self.act_quit)

        self.menu_analysis = bar.addMenu("")
        self.act_run = QAction(self)
        self.act_run.setShortcuts([QKeySequence("F5"), QKeySequence("Ctrl+Return")])
        self.act_run.triggered.connect(self.run_analysis)

        self.act_study_run = QAction(self)
        self.act_study_run.triggered.connect(self.start_study)

        self.act_study_cancel = QAction(self)
        self.act_study_cancel.setEnabled(False)
        self.act_study_cancel.triggered.connect(self.cancel_study)

        self.menu_analysis.addAction(self.act_run)
        self.menu_analysis.addSeparator()
        self.menu_analysis.addAction(self.act_study_run)
        self.menu_analysis.addAction(self.act_study_cancel)

        self.menu_view = bar.addMenu("")
        self.act_lang_tr = QAction("Türkçe", self)
        self.act_lang_tr.setCheckable(True)
        self.act_lang_tr.triggered.connect(lambda: self.set_language("tr"))

        self.act_lang_en = QAction("English", self)
        self.act_lang_en.setCheckable(True)
        self.act_lang_en.triggered.connect(lambda: self.set_language("en"))

        self.menu_view.addAction(self.act_lang_tr)
        self.menu_view.addAction(self.act_lang_en)

        self.menu_help = bar.addMenu("")
        self.act_about = QAction(self)
        self.act_about.triggered.connect(self.show_about)
        self.menu_help.addAction(self.act_about)

    def _build_body(self) -> None:
        central = QWidget()
        root = QVBoxLayout(central)
        root.setContentsMargins(10, 8, 10, 8)
        root.setSpacing(8)

        self.header_bar = HeaderBar(self.lang, self)
        self.header_bar.newRequested.connect(self.new_project)
        self.header_bar.openRequested.connect(self.open_project_dialog)
        self.header_bar.saveRequested.connect(self.save_project)
        self.header_bar.exportPdfRequested.connect(lambda: self.export_report("pdf"))
        self.header_bar.exportHtmlRequested.connect(lambda: self.export_report("html"))
        self.header_bar.exportDocxRequested.connect(lambda: self.export_report("docx"))
        self.header_bar.languageToggled.connect(self.toggle_language)
        self.header_bar.calculateRequested.connect(self.run_analysis)
        root.addWidget(self.header_bar)

        self.splitter = QSplitter(Qt.Orientation.Horizontal)
        self.input_panel = InputPanel(self.lang, self)
        self.results_panel = ResultsPanel(self.lang, self)

        self.input_panel.setMinimumWidth(420)
        self.results_panel.setMinimumWidth(520)

        self.input_panel.inputsChanged.connect(self._on_inputs_changed)
        self.input_panel.studyRunRequested.connect(self.start_study)

        self.results_panel.studyRunRequested.connect(self.start_study)
        self.results_panel.studyCancelRequested.connect(self.cancel_study)
        self.results_panel.exportCsvRequested.connect(lambda: self.export_study("csv"))
        self.results_panel.exportXlsxRequested.connect(lambda: self.export_study("xlsx"))
        self.results_panel.exportPdfRequested.connect(lambda: self.export_report("pdf"))
        self.results_panel.exportHtmlRequested.connect(lambda: self.export_report("html"))
        self.results_panel.exportDocxRequested.connect(lambda: self.export_report("docx"))

        self.splitter.addWidget(self.input_panel)
        self.splitter.addWidget(self.results_panel)
        self.splitter.setSizes([540, 860])
        self.splitter.setStretchFactor(0, 4)
        self.splitter.setStretchFactor(1, 6)
        root.addWidget(self.splitter, 1)

        self.setCentralWidget(central)
        self.statusBar().showMessage(say(self.lang, "Ready.", "Hazır."))

    # ------------------------------------------------------------------ Language & Title
    def toggle_language(self) -> None:
        self.set_language("en" if self.lang == "tr" else "tr")

    def set_language(self, lang: str) -> None:
        if lang not in ("tr", "en"):
            return
        self.lang = lang
        self.retranslate(lang)

    def retranslate(self, lang: str) -> None:
        L = TRANSLATIONS.get(lang, TRANSLATIONS["en"])
        self.menu_file.setTitle(say(lang, "&File", "&Dosya"))
        self.act_new.setText(say(lang, "&New Project", "&Yeni Proje"))
        self.act_example.setText(say(lang, "Load &Example Project", "&Örnek Projeyi Yükle"))
        self.act_open.setText(say(lang, "&Open…", "&Aç…"))
        self.act_save.setText(say(lang, "&Save", "&Kaydet"))
        self.act_save_as.setText(say(lang, "Save &As…", "&Farklı Kaydet…"))
        self.menu_export.setTitle(say(lang, "Export Report", "Raporu Dışa Aktar"))
        self.act_quit.setText(say(lang, "&Exit", "&Çıkış"))

        self.menu_analysis.setTitle(say(lang, "&Analysis", "&Analiz"))
        self.act_run.setText(L["run_analysis_button"])
        self.act_study_run.setText(L["study_run"])
        self.act_study_cancel.setText(L["study_cancel"])

        self.menu_view.setTitle(say(lang, "&View", "&Görünüm"))
        self.act_lang_tr.setChecked(lang == "tr")
        self.act_lang_en.setChecked(lang == "en")

        self.menu_help.setTitle(say(lang, "&Help", "&Yardım"))
        self.act_about.setText(say(lang, f"About {APP_NAME}", f"{APP_NAME} Hakkında"))

        self.header_bar.retranslate(lang)
        self.input_panel.retranslate(lang)
        self.results_panel.retranslate(lang)
        self._update_window_title()

        if self.analysis is not None:
            self.statusBar().showMessage(summary.headline(self.analysis, lang))

    def _update_window_title(self) -> None:
        name = self.project_path.name if self.project_path else say(self.lang, "Untitled", "Adsız Proje")
        star = " *" if self.dirty else ""
        self.setWindowTitle(f"{name}{star} — {APP_NAME} v{__version__}")

    def _set_dirty(self, dirty: bool) -> None:
        self.dirty = dirty
        self._update_window_title()

    def _on_inputs_changed(self) -> None:
        self._set_dirty(True)

    # ------------------------------------------------------------------ Error formatting
    def _explain_error(self, exc: Exception) -> str:
        L = TRANSLATIONS.get(self.lang, TRANSLATIONS["en"])
        if isinstance(exc, SettleError):
            return L.get(exc.key, exc.key).format(**exc.params)
        return str(exc)

    # ------------------------------------------------------------------ Analysis
    def run_analysis(self, show_errors: bool = True) -> bool:
        L = TRANSLATIONS.get(self.lang, TRANSLATIONS["en"])
        values = self.input_panel.get_values()
        try:
            cfg = forms.to_config(values)
            analysis = SettlementAnalysis(cfg)
            analysis.run()
        except Exception as exc:
            msg = self._explain_error(exc)
            self.statusBar().showMessage(msg)
            if show_errors:
                QMessageBox.warning(
                    self,
                    say(self.lang, "Input Validation Error", "Girdi Doğrulama Hatası"),
                    msg,
                )
            return False

        # Invalidate previous study if engineering model changed
        if self.analysis is not None and analysis.config != self.analysis.config:
            self.study = None
            self.results_panel.clear_study()

        self.analysis = analysis
        self.results_panel.set_analysis(analysis)
        self.statusBar().showMessage(
            f"{L['analysis_complete']}  {summary.headline(analysis, self.lang)}"
        )
        return True

    # ------------------------------------------------------------------ Parametric / Reliability Study
    def start_study(self) -> None:
        if self._study_worker is not None and self._study_worker.isRunning():
            return
        L = TRANSLATIONS.get(self.lang, TRANSLATIONS["en"])
        values = self.input_panel.get_values()
        spec = forms.study_spec(values)
        if not spec["variables"]:
            QMessageBox.information(
                self,
                say(self.lang, "Parametric Study", "Parametrik Çalışma"),
                L["study_no_vars"],
            )
            self.input_panel.tabs.setCurrentIndex(3)
            return

        if not self.run_analysis(show_errors=True):
            return

        try:
            cfg = forms.to_config(values)
            variables = forms.study_variables(values)
            study_obj = Study(cfg, variables, spec["method"], spec["n"], spec["seed"])
        except Exception as exc:
            QMessageBox.warning(
                self,
                say(self.lang, "Study Error", "Çalışma Hatası"),
                L["study_failed"].format(e=self._explain_error(exc)),
            )
            return

        self.results_panel.tabs.setCurrentIndex(2)
        self.results_panel.set_study_running(
            True, say(self.lang, "Running study…", "Çalışma çalıştırılıyor…")
        )
        self.act_study_run.setEnabled(False)
        self.act_study_cancel.setEnabled(True)
        self.input_panel.btn_run_study.setEnabled(False)

        worker = StudyWorker(study_obj, self)
        worker.progress.connect(self.results_panel.set_study_progress)
        worker.completed.connect(self._on_study_completed)
        worker.failed.connect(self._on_study_failed)
        self._study_worker = worker
        worker.start()

    def cancel_study(self) -> None:
        if self._study_worker is not None and self._study_worker.isRunning():
            self._study_worker.request_cancel()
            self.statusBar().showMessage(
                say(self.lang, "Cancelling study…", "Çalışma iptal ediliyor…")
            )

    def _on_study_completed(self, study_obj: Study, cancelled: bool) -> None:
        L = TRANSLATIONS.get(self.lang, TRANSLATIONS["en"])
        self.study = study_obj
        note = L["study_done"].format(n=len(study_obj.rows))
        if cancelled:
            note = f"{note} {L['study_cancelled']}"
        self.results_panel.set_study_running(False)
        self.results_panel.set_study(study_obj, note=note)
        self.act_study_run.setEnabled(True)
        self.act_study_cancel.setEnabled(False)
        self.input_panel.btn_run_study.setEnabled(True)
        self.statusBar().showMessage(note)

    def _on_study_failed(self, err: str) -> None:
        L = TRANSLATIONS.get(self.lang, TRANSLATIONS["en"])
        self.results_panel.set_study_running(False, err)
        self.act_study_run.setEnabled(True)
        self.act_study_cancel.setEnabled(False)
        self.input_panel.btn_run_study.setEnabled(True)
        QMessageBox.warning(
            self,
            say(self.lang, "Study Failed", "Çalışma Hatası"),
            L["study_failed"].format(e=err),
        )

    # ------------------------------------------------------------------ Export Report & Study
    def export_report(self, fmt: str) -> None:
        if self.analysis is None:
            if not self.run_analysis(show_errors=True):
                return
        ext = fmt.lower()
        filters = {
            "pdf": "PDF (*.pdf)",
            "html": "HTML (*.html *.htm)",
            "docx": "Word (*.docx)",
        }
        default_stem = self.project_path.stem if self.project_path else "settle_report"
        path, _ = QFileDialog.getSaveFileName(
            self,
            say(self.lang, f"Export {ext.upper()} Report", f"{ext.upper()} Raporu Dışa Aktar"),
            f"{default_stem}.{ext}",
            filters.get(ext, "All Files (*)"),
        )
        if not path:
            return
        if not path.lower().endswith(f".{ext}"):
            path += f".{ext}"

        QApplication.setOverrideCursor(Qt.CursorShape.WaitCursor)
        try:
            active_study = self.study if self.study is not None and self.study.rows else None
            writer = {
                "pdf": report.export_pdf,
                "html": report.export_html,
                "docx": report.export_docx,
            }[ext]
            writer(path, self.analysis, self.lang, active_study)
            self.statusBar().showMessage(
                say(self.lang, f"Report saved: {path}", f"Rapor kaydedildi: {path}")
            )
        except Exception as exc:
            QMessageBox.critical(
                self,
                say(self.lang, "Report Export Error", "Rapor Dışa Aktarma Hatası"),
                str(exc),
            )
        finally:
            QApplication.restoreOverrideCursor()

    def export_study(self, kind: str) -> None:
        if self.study is None or not self.study.rows:
            return
        ext = "xlsx" if kind == "xlsx" else "csv"
        filt = "Excel (*.xlsx)" if ext == "xlsx" else "CSV (*.csv)"
        path, _ = QFileDialog.getSaveFileName(
            self,
            say(
                self.lang,
                f"Export Study ({ext.upper()})",
                f"Çalışma Sonuçlarını Dışa Aktar ({ext.upper()})",
            ),
            f"settle_study.{ext}",
            filt,
        )
        if not path:
            return
        if not path.lower().endswith(f".{ext}"):
            path += f".{ext}"
        try:
            (study_mod.to_xlsx if ext == "xlsx" else study_mod.to_csv)(self.study, path)
            self.statusBar().showMessage(
                say(self.lang, f"Study exported: {path}", f"Çalışma dışa aktarıldı: {path}")
            )
        except Exception as exc:
            QMessageBox.critical(
                self,
                say(self.lang, "Export Error", "Dışa Aktarma Hatası"),
                str(exc),
            )

    # ------------------------------------------------------------------ Project Files
    def _confirm_discard_changes(self) -> bool:
        if not self.dirty:
            return True
        reply = QMessageBox.question(
            self,
            say(self.lang, "Unsaved Changes", "Kaydedilmemiş Değişiklikler"),
            say(
                self.lang,
                "Save changes to the current project before continuing?",
                "Devam etmeden önce mevcut projedeki değişiklikler kaydedilsin mi?",
            ),
            QMessageBox.StandardButton.Save
            | QMessageBox.StandardButton.Discard
            | QMessageBox.StandardButton.Cancel,
        )
        if reply == QMessageBox.StandardButton.Save:
            return self.save_project()
        return reply == QMessageBox.StandardButton.Discard

    def new_project(self) -> None:
        if not self._confirm_discard_changes():
            return
        self.project_path = None
        self.study = None
        self.results_panel.clear_study()
        self.input_panel.set_values(forms.defaults(self.lang))
        self.run_analysis(show_errors=False)
        self._set_dirty(False)

    def load_example_project(self) -> None:
        if not self._confirm_discard_changes():
            return
        values = forms.defaults(self.lang)
        values["study_variables"] = [
            {
                "path": "foundation.q",
                "label": "Foundation · q",
                "mode": "dist",
                "dist": "normal",
                "mean": values["q"],
                "cov": 0.10,
                "min": values["q"] * 0.8,
                "max": values["q"] * 1.2,
                "n_points": 5,
            },
            {
                "path": "soil_profile.2.Cc",
                "label": "Soft clay · Cc",
                "mode": "dist",
                "dist": "lognormal",
                "mean": values["soil_profile"][2]["Cc"],
                "cov": 0.25,
                "min": values["soil_profile"][2]["Cc"] * 0.75,
                "max": values["soil_profile"][2]["Cc"] * 1.25,
                "n_points": 5,
            },
        ]
        self.project_path = None
        self.study = None
        self.results_panel.clear_study()
        self.input_panel.set_values(values)
        self.run_analysis(show_errors=False)
        self._set_dirty(False)
        self.statusBar().showMessage(
            say(self.lang, "Example project loaded.", "Örnek proje yüklendi.")
        )

    def open_project_dialog(self) -> None:
        if not self._confirm_discard_changes():
            return
        path, _ = QFileDialog.getOpenFileName(
            self,
            say(self.lang, "Open Settle Project", "Oturma Projesi Aç"),
            "",
            say(self.lang, "Settle Projects (*.settle *.json);;All Files (*)",
                "Oturma Projeleri (*.settle *.json);;Tüm Dosyalar (*)"),
        )
        if path:
            self.open_project_file(path)

    def open_project_file(self, path: str) -> bool:
        try:
            with open(path, encoding="utf-8") as fh:
                data = json.load(fh)
            if not isinstance(data, dict) or data.get("format") not in (None, *forms.READ_FORMATS):
                raise ValueError(
                    say(
                        self.lang,
                        "Not a valid .settle project file.",
                        "Geçerli bir .settle proje dosyası değil.",
                    )
                )
            values = forms.from_config(data, forms.defaults(self.lang))
        except Exception as exc:
            QMessageBox.critical(
                self,
                say(self.lang, "Open Error", "Açma Hatası"),
                str(exc),
            )
            return False

        self.project_path = Path(path)
        self.study = None
        self.results_panel.clear_study()
        self.input_panel.set_values(values)
        self.run_analysis(show_errors=False)
        self._set_dirty(False)
        self.statusBar().showMessage(
            say(self.lang, f"Opened: {path}", f"Açıldı: {path}")
        )
        return True

    def save_project(self) -> bool:
        if self.project_path is None:
            return self.save_project_as()
        return self._write_project(self.project_path)

    def save_project_as(self) -> bool:
        default_name = str(self.project_path) if self.project_path else "project.settle"
        path, _ = QFileDialog.getSaveFileName(
            self,
            say(self.lang, "Save Settle Project", "Oturma Projesini Kaydet"),
            default_name,
            "Settle Project (*.settle);;JSON (*.json)",
        )
        if not path:
            return False
        if not (path.lower().endswith(".settle") or path.lower().endswith(".json")):
            path += ".settle"
        return self._write_project(Path(path))

    def _write_project(self, path: Path) -> bool:
        try:
            payload = forms.project_file(self.input_panel.get_values())
            with open(path, "w", encoding="utf-8") as fh:
                json.dump(payload, fh, indent=2, ensure_ascii=False)
            self.project_path = path
            self._set_dirty(False)
            self.statusBar().showMessage(
                say(self.lang, f"Saved: {path}", f"Kaydedildi: {path}")
            )
            return True
        except Exception as exc:
            QMessageBox.critical(
                self,
                say(self.lang, "Save Error", "Kaydetme Hatası"),
                str(exc),
            )
            return False

    # ------------------------------------------------------------------ About & Close
    def show_about(self) -> None:
        dlg = AboutDialog(self.lang, self)
        dlg.exec()

    def closeEvent(self, event: QCloseEvent) -> None:
        if self._study_worker is not None and self._study_worker.isRunning():
            self._study_worker.request_cancel()
            self._study_worker.wait(2000)
        if not self._confirm_discard_changes():
            event.ignore()
            return
        event.accept()


def launch_gui(lang: str = "tr", project_path: Optional[str] = None) -> int:
    """Create the QApplication, apply Nordic Dark QSS, and show SettleMainWindow."""
    if os.environ.get("QT_QPA_PLATFORM") == "":
        os.environ.pop("QT_QPA_PLATFORM", None)
    app = QApplication.instance() or QApplication([])
    app.setApplicationName(APP_NAME)
    app.setApplicationVersion(__version__)
    app.setWindowIcon(app_icon())
    app.setStyleSheet(stylesheet())

    window = SettleMainWindow(lang=lang, project_path=project_path)
    window.show()
    return app.exec()

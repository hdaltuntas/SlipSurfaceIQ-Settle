"""
Figure production for SlipSurfaceIQ Settle.

Every figure is drawn on a Matplotlib `Figure` using the object-oriented API so
the exact same drawing routines power both the interactive PySide6 Qt canvas
and headless PNG/PDF/HTML/DOCX report export without mutating global pyplot state.
"""

from __future__ import annotations

import io

from matplotlib.backends.backend_agg import FigureCanvasAgg
from matplotlib.figure import Figure

from . import study_plots
from .i18n import TRANSLATIONS
from .plotting import PLOT_KEYS, Plotter

#: Resolution of the PNGs (enough for the screen, and used by the report)
DPI = 130

#: The study figures
STUDY_VIEWS = ["oat", "hist", "scatter", "tornado"]

__all__ = [
    "DPI",
    "PLOT_KEYS",
    "STUDY_VIEWS",
    "figure_to_png",
    "analysis_figure",
    "study_figure",
    "available_figures",
    "available_study_views",
]


def figure_to_png(fig: Figure, dpi: int = DPI) -> bytes:
    """Render any Matplotlib Figure to PNG bytes via Agg without changing backend."""
    FigureCanvasAgg(fig)
    buf = io.BytesIO()
    fig.savefig(
        buf,
        format="png",
        dpi=dpi,
        bbox_inches="tight",
        facecolor=fig.get_facecolor(),
    )
    return buf.getvalue()


def analysis_figure(
    analysis,
    key: str,
    lang: str = "en",
    theme: str = "dark",
    size=(10.0, 6.8),
) -> Figure:
    """One analysis figure."""
    if key not in PLOT_KEYS:
        raise ValueError(f"unknown figure: {key}")
    fig = Figure(figsize=size, dpi=DPI)
    Plotter(analysis, lang, theme).draw(key, fig)
    return fig


def study_figure(
    study,
    view: str,
    output: str,
    lang: str = "en",
    theme: str = "dark",
    size=(10.0, 6.8),
) -> Figure:
    """One study figure: sweep, histogram, scatter or tornado."""
    if view not in STUDY_VIEWS:
        raise ValueError(f"unknown study view: {view}")
    L = TRANSLATIONS.get(lang, TRANSLATIONS["en"])
    fig = Figure(figsize=size, dpi=DPI)
    {
        "oat": study_plots.plot_oat,
        "hist": study_plots.plot_hist,
        "scatter": study_plots.plot_scatter,
        "tornado": study_plots.plot_tornado,
    }[view](fig, study, L, output, theme=theme)
    return fig


def available_figures(analysis=None) -> list:
    """The figures that can be drawn for the analysis just run."""
    return list(PLOT_KEYS)


def available_study_views(study) -> list:
    """The study figures that apply to the sampling method used."""
    if study is None or not study.rows:
        return []
    if study.method == "oat":
        return ["oat", "hist"]
    return ["hist", "scatter", "tornado"]

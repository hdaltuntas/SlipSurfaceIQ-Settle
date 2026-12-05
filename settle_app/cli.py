"""Command line interface and desktop launcher for SlipSurfaceIQ Settle."""
from __future__ import annotations

import argparse
import json
import sys

from . import APP_NAME, __version__


def _example_study(values: dict) -> list:
    return [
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


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(
        prog="slipsurface-settle",
        description=(
            "SlipSurfaceIQ Settle — standalone PySide6 geotechnical settlement analysis "
            "(immediate, consolidation, secondary compression, time curves, and "
            "parametric / reliability studies)."
        ),
    )
    parser.add_argument("--version", action="version", version=f"{APP_NAME} {__version__}")
    parser.add_argument(
        "--lang",
        default="tr",
        choices=["tr", "en"],
        help="interface or output language (default: tr)",
    )
    sub = parser.add_subparsers(dest="command")

    gui_cmd = sub.add_parser("gui", help="launch the native PySide6 desktop interface (default)")
    gui_cmd.add_argument("project", nargs="?", default=None, help="optional .settle project to open")
    gui_cmd.add_argument("--lang", default=None, choices=["tr", "en"])

    run_cmd = sub.add_parser("run", help="analyse a project file from the command line")
    run_cmd.add_argument("project", help="path to a .settle / .json project file")
    run_cmd.add_argument("-o", "--out", default=None, help="write a report (.pdf / .html / .docx)")
    run_cmd.add_argument("--lang", default=None, choices=["tr", "en"])

    study_cmd = sub.add_parser("study", help="run the parametric/reliability study in a project file")
    study_cmd.add_argument("project", help="path to a .settle / .json project file")
    study_cmd.add_argument("-o", "--out", default=None, help="write samples (.csv / .xlsx)")
    study_cmd.add_argument("--lang", default=None, choices=["tr", "en"])

    ex_cmd = sub.add_parser("example", help="write a starter .settle project file")
    ex_cmd.add_argument("-o", "--out", default="project.settle")

    args = parser.parse_args(argv)
    command = args.command or "gui"
    lang = getattr(args, "lang", None) or "tr"

    try:
        return _dispatch(command, args, lang)
    except (ValueError, RuntimeError, OSError) as exc:
        print(f"{APP_NAME}: {exc}", file=sys.stderr)
        return 1


def _dispatch(command: str, args, lang: str) -> int:
    if command == "gui":
        from .ui.main_window import launch_gui

        return launch_gui(lang=lang, project_path=getattr(args, "project", None))

    from .core import forms, report, study_plots, summary
    from .core import study as study_mod
    from .core.engine import SettleError, SettlementAnalysis
    from .core.i18n import TRANSLATIONS
    from .core.study import Study

    if command == "example":
        values = forms.defaults(lang)
        values["study_variables"] = _example_study(values)
        with open(args.out, "w", encoding="utf-8") as fh:
            json.dump(forms.project_file(values), fh, indent=2, ensure_ascii=False)
        print(args.out)
        return 0

    with open(args.project, encoding="utf-8") as fh:
        data = json.load(fh)
    if not isinstance(data, dict) or data.get("format") not in (None, *forms.READ_FORMATS):
        raise ValueError("Not a valid .settle project file.")

    values = forms.from_config(data, forms.defaults(lang))
    cfg = forms.to_config(values)
    try:
        analysis = SettlementAnalysis(cfg)
        analysis.run()
    except SettleError as exc:
        L = TRANSLATIONS.get(lang, TRANSLATIONS["en"])
        raise ValueError(L.get(exc.key, exc.key).format(**exc.params)) from exc

    if command == "run":
        print(summary.results_text(analysis, lang))
        if args.out:
            report.export_report(args.out, analysis, lang)
            print(args.out)
        return 0

    # study
    spec = forms.study_spec(values)
    if not spec["variables"]:
        raise ValueError(TRANSLATIONS.get(lang, TRANSLATIONS["en"])["study_no_vars"])
    variables = forms.study_variables(values)
    study_obj = Study(cfg, variables, spec["method"], spec["n"], spec["seed"])
    study_obj.run()
    print(study_plots.summary_text(study_obj, TRANSLATIONS.get(lang, TRANSLATIONS["en"])))
    if args.out:
        if args.out.lower().endswith(".xlsx"):
            study_mod.to_xlsx(study_obj, args.out)
        else:
            study_mod.to_csv(study_obj, args.out)
        print(args.out)
    return 0

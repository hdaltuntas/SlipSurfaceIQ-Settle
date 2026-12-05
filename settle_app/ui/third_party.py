"""Declared direct Python dependencies and their upstream license notices."""
from __future__ import annotations

import sys
from dataclasses import dataclass
from importlib.metadata import PackageNotFoundError, version


@dataclass(frozen=True)
class Dependency:
    name: str
    distribution: str
    license: str
    purpose_tr: str
    purpose_en: str
    license_url: str
    development_only: bool = False


DEPENDENCIES = (
    Dependency(
        "NumPy",
        "numpy",
        "BSD-3-Clause",
        "Sayısal diziler ve vektör işlemleri",
        "Numerical arrays and vectors",
        "https://numpy.org/doc/stable/license.html",
    ),
    Dependency(
        "SciPy",
        "scipy",
        "BSD-3-Clause",
        "Bilimsel hesaplama ve optimizasyon",
        "Scientific computing and optimization",
        "https://github.com/scipy/scipy/blob/main/LICENSE.txt",
    ),
    Dependency(
        "Matplotlib",
        "matplotlib",
        "Matplotlib License (PSF-derived)",
        "İnteraktif mühendislik grafikleri",
        "Interactive engineering plots and figures",
        "https://matplotlib.org/stable/project/license.html",
    ),
    Dependency(
        "ReportLab",
        "reportlab",
        "BSD-style (ReportLab License)",
        "PDF hesap raporları",
        "PDF calculation reports",
        "https://pypi.org/project/reportlab/",
    ),
    Dependency(
        "PySide6 Essentials",
        "PySide6_Essentials",
        "LGPLv3 / GPLv2 / GPLv3 / Commercial",
        "Yerel Qt masaüstü arayüzü",
        "Native Qt desktop user interface",
        "https://doc.qt.io/qtforpython-6/",
    ),
    Dependency(
        "Shiboken6",
        "shiboken6",
        "LGPLv3 / GPLv3 / Commercial",
        "Qt/Python bağlama altyapısı",
        "Qt/Python binding infrastructure",
        "https://doc.qt.io/qtforpython-6/",
    ),
    Dependency(
        "python-docx",
        "python-docx",
        "MIT",
        "DOCX hesap raporları",
        "DOCX calculation reports",
        "https://github.com/python-openxml/python-docx/blob/master/LICENSE",
    ),
    Dependency(
        "openpyxl",
        "openpyxl",
        "MIT",
        "XLSX çalışma çıktıları",
        "XLSX study exports",
        "https://pypi.org/project/openpyxl/",
    ),
)


def dependency_version(item: Dependency) -> str:
    try:
        return version(item.distribution)
    except PackageNotFoundError:
        return "—"


def python_version() -> str:
    return f"{sys.version_info.major}.{sys.version_info.minor}.{sys.version_info.micro}"

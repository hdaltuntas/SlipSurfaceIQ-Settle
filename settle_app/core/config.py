"""
Configuration for SlipSurface IQ Settle: the default project, the choice lists, and
the theme and plot palette shared by the page and the figures.

The app name and version live in the package's ``__init__`` so that there is
one copy of each; the translations live in `settle_app.core.i18n`.
"""

from . import APP_NAME
from . import __version__ as APP_VERSION

__all__ = ["APP_NAME", "APP_VERSION", "DEFAULT_CONFIG", "THEMES", "PLOT_PALETTE",
           "SOIL_FILL", "SHAPES", "STRESS_METHODS", "IMMEDIATE_METHODS", "RIGIDITY",
           "BEHAVIOURS", "DRAINAGE", "ACCENT"]

MM_PER_M = 1000.0

# --- Choice lists (the first entry is the default where one is needed) -----
SHAPES = ["rectangle", "strip", "circle", "embankment"]
STRESS_METHODS = ["boussinesq", "two_to_one"]
IMMEDIATE_METHODS = ["elastic", "schmertmann"]
RIGIDITY = ["flexible", "rigid"]
BEHAVIOURS = ["granular", "cohesive"]
DRAINAGE = ["double", "single"]

# --- Interface theme (web/static/style.css) and plot palette ---------------
# --- kept together so the figures always match the page they are shown on. -
ACCENT = "#5B7A3A"  # the colour of its group in the suite (foundations)

THEMES = {
    "dark": dict(bg="#2B303B", panel="#303744", input_bg="#262D39", fg="#EDF1F7",
                 fg_dim="#C2CCD9", border="#586676", hover="#414B5D", btn="#414B5D",
                 muted="#7B8898", accent="#8FC9C3", accent_hover="#A9DEDA"),
    "light": dict(bg="#F5F4ED", panel="#FAF9F5", input_bg="#FFFFFF", fg="#141413",
                  fg_dim="#73726C", border="#E3E0D5", hover="#F0EEE6", btn="#F0EEE6",
                  muted="#B7B4AA", accent=ACCENT, accent_hover="#4A6630"),
}
# The report's figures: the light palette on white paper.
THEMES["paper"] = dict(THEMES["light"], bg="#FFFFFF", panel="#FFFFFF")

# Semantic colours: the same quantity is the same colour in every figure. Warm and
# muted, to sit on the paper-coloured page; terracotta marks the total.
PLOT_PALETTE = dict(
    immediate="#6EA8D6", consolidation="#A588CC", secondary="#EBCB8B",
    total="#E07A5F", stress="#8FC9C3", overburden="#A3B1C2", preconsolidation="#A3BE8C",
    limit="#EBCB8B", water="#6FA8DC", footing="#9AA5B4",
    center="#E07A5F", char="#A588CC", edge="#EBCB8B", corner="#8FC9C3",
    shoulder="#A588CC", midslope="#EBCB8B", toe="#8FC9C3", fill="#C9A876",
    allowable="#E6949D",
)

# Fill colours of the two soil behaviours in the schematic (theme-dependent,
# since a light sandy tone reads poorly on a dark background).
SOIL_FILL = {
    "light": {"granular": "#E3C98F", "cohesive": "#A7B8A0"},
    "dark": {"granular": "#9A8258", "cohesive": "#5B7A66"},
}
SOIL_FILL["paper"] = SOIL_FILL["light"]

DEFAULT_CONFIG = {
    "project_info": {
        "title": "Project: Raft on soft clay",
        "analyst": "",
    },
    "foundation": {
        "shape": "rectangle",
        "B": 8.0,                  # width, or diameter of a circle [m]
        "L": 16.0,                 # length of a rectangle [m]
        "Df": 1.5,                 # depth of the foundation base [m]
        "q": 100.0,                # applied (gross) bearing pressure [kPa]
        "net_pressure": True,      # deduct the overburden removed by the excavation
    },
    # An embankment (shape "embankment"): a long trapezoidal fill on the ground
    # surface, loading it with γ·H under the crest and less under the slopes.
    "embankment": {
        "crest": 12.0,             # crest width [m]
        "height": 4.0,             # [m]
        "slope_left": 26.57,       # slope angles from the horizontal [°] (1V:2H)
        "slope_right": 26.57,
        "gamma": 20.0,             # unit weight of the fill [kN/m³]
    },
    "groundwater": {
        "depth": 2.0,              # below ground surface [m]
        "gamma_water": 9.81,       # [kN/m³]
    },
    # Layers from the ground surface down. E [MPa] is the drained modulus of
    # a granular layer and the undrained modulus of a cohesive one; cv in
    # m²/year; OCR = σ'p / σ'v0.
    "soil_profile": [
        {"name": "Fill", "thickness": 1.5, "behaviour": "granular", "gamma": 18.0,
         "gamma_sat": 19.0, "E": 10.0, "nu": 0.30, "Cc": 0.0, "Cr": 0.0, "e0": 0.6,
         "OCR": 1.0, "cv": 0.0, "Calpha": 0.0, "drainage": "double"},
        {"name": "Medium dense sand", "thickness": 3.5, "behaviour": "granular",
         "gamma": 18.5, "gamma_sat": 20.0, "E": 25.0, "nu": 0.30, "Cc": 0.0, "Cr": 0.0,
         "e0": 0.6, "OCR": 1.0, "cv": 0.0, "Calpha": 0.0, "drainage": "double"},
        {"name": "Soft clay", "thickness": 6.0, "behaviour": "cohesive", "gamma": 17.0,
         "gamma_sat": 17.5, "E": 6.0, "nu": 0.50, "Cc": 0.32, "Cr": 0.05, "e0": 1.05,
         "OCR": 1.3, "cv": 1.5, "Calpha": 0.010, "drainage": "double"},
        {"name": "Dense sand", "thickness": 10.0, "behaviour": "granular", "gamma": 19.5,
         "gamma_sat": 21.0, "E": 60.0, "nu": 0.30, "Cc": 0.0, "Cr": 0.0, "e0": 0.5,
         "OCR": 1.0, "cv": 0.0, "Calpha": 0.0, "drainage": "double"},
    ],
    "options": {
        "stress_method": "boussinesq",
        "immediate_method": "elastic",
        "rigidity": "flexible",
        "sublayer": 0.25,          # thickness of the calculation sublayers [m]
        "depth_ratio": 0.10,       # influence depth where Δσ = ratio · σ'v0 (0: whole profile)
        "design_life": 50.0,       # years, for secondary compression and creep
        "creep": True,             # Schmertmann's time factor C2
    },
    "criteria": {
        "s_allow": 150.0,          # allowable total settlement [mm] (0: no check)
        "distortion_allow": 500.0,  # allowable angular distortion 1 / x (0: no check)
    },
}

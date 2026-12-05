"""`python -m settle_app` launches the PySide6 desktop application."""
from __future__ import annotations

import sys

from .cli import main

sys.exit(main())

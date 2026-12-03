# Copyright (c) 2026 Kevin J. Rice
"""Pure-Python ctypes bindings for the C library of ricemath-arch-geom."""

from __future__ import annotations

from typing import TYPE_CHECKING

from ._errors import (
    ArchGeomError,
    InvalidInputError,
    NotFiniteError,
    NullPointerError,
    PanicError,
    UnknownError,
)
from ._functions import (
    FUNCTIONS,
    ArcSegment,
    CurvedRampSlopes,
    FiniteOverhang,
    HipValley,
    PolygonProps,
    RampCheck,
    RampLayout,
    ShadowAngles,
    SpiralStairLayout,
    StairCheck,
    StairLayout,
    StairLimits,
)
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_archgeom_version().decode()
globals().update(FUNCTIONS)

__all__ = [
    "ArcSegment",
    "ArchGeomError",
    "CurvedRampSlopes",
    "FiniteOverhang",
    "HipValley",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NotFiniteError",
    "NullPointerError",
    "PanicError",
    "PolygonProps",
    "RampCheck",
    "RampLayout",
    "ShadowAngles",
    "SpiralStairLayout",
    "StairCheck",
    "StairLayout",
    "StairLimits",
    "UnknownError",
]
if not TYPE_CHECKING:
    __all__ += list(FUNCTIONS)

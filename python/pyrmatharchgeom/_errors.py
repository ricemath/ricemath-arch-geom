# Copyright (c) 2026 Kevin J. Rice
"""Error classes for the status codes of the C library."""

from __future__ import annotations

from typing import TYPE_CHECKING

from . import _native

if TYPE_CHECKING:
    from ._native import Detail

_ONE_BYTE = 256
_FIELDS = (
    (1, "expected"),
    (2, "found"),
    (4, "index"),
    (8, "expected_value"),
    (16, "found_value"),
)


class ArchGeomError(Exception):
    """A call failed; the attributes carry the C code and detail of that call."""

    kind_value = 0

    def __init__(self, status: int, detail: Detail) -> None:
        """Read the code and the detail struct of one call."""
        self.status = status
        self.kind = _native.LIB.rm_archgeom_error_kind(status)
        self.kind_name = _native.LIB.rm_archgeom_error_kind_name(status).decode()
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= _ONE_BYTE else None
        for bit, field in _FIELDS:
            setattr(self, field, getattr(detail, field) if detail.set & bit else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(ArchGeomError, ValueError):
    """An input is invalid (kind 1)."""

    kind_value = 1


class NotFiniteError(ArchGeomError, ArithmeticError):
    """A result is not finite (kind 2)."""

    kind_value = 2


class NullPointerError(ArchGeomError):
    """A pointer is null (kind 3)."""

    kind_value = 3


class PanicError(ArchGeomError):
    """The library caught a panic (kind 4)."""

    kind_value = 4


class UnknownError(ArchGeomError):
    """An error unknown to this version (kind 5)."""

    kind_value = 5


_BY_KIND = {
    cls.kind_value: cls
    for cls in (
        InvalidInputError,
        NotFiniteError,
        NullPointerError,
        PanicError,
        UnknownError,
    )
}


def check(code: int, detail: Detail) -> None:
    """Raise the error class of a non-zero status code."""
    if code == 0:
        return
    kind = _native.LIB.rm_archgeom_error_kind(code)
    raise _BY_KIND.get(kind, UnknownError)(code, detail)

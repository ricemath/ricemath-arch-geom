# Copyright (c) 2026 Kevin J. Rice
"""Number forms dispatch, table coverage and exact input boundaries."""

from fractions import Fraction

import pyrmatharchgeom as ag
import pytest


def test_exact_result() -> None:
    """Given exact inputs, when an exact form runs, then it returns a Fraction."""
    result = ag.gable_end_area(8, Fraction(1, 2))
    assert isinstance(result, Fraction)
    assert result == Fraction(8)


def test_unrepresentable_integer() -> None:
    """Given 2^53 + 1, when rounded or mixed inputs run, then no rounding is silent."""
    with pytest.raises((ValueError, OverflowError)):
        ag.rafter_length(2**53 + 1, 1)
    with pytest.raises((ValueError, OverflowError)):
        ag.rafter_length(2**53 + 1, 1.0)


def test_bool_refused() -> None:
    """Given a bool real input, when dispatched, then it is refused."""
    with pytest.raises(TypeError):
        ag.pitch_angle(rise=True, run=2.0)


def test_zero_denominator() -> None:
    """Given denominator zero, when a Fraction is constructed for a call, then it fails."""
    with pytest.raises(ZeroDivisionError):
        ag.gable_end_area(8, Fraction(1, 0))


def test_exact_large_integer_and_mixed_fraction() -> None:
    """Given exact and mixed inputs, when dispatched, then their result types follow the form."""
    assert ag.average_end_area_volume(2**53 + 1, 1, 1) == Fraction(2**53 + 2, 2)
    assert isinstance(ag.gable_end_area(8.0, Fraction(1, 2)), float)
    assert ag.gable_end_area(8.0, Fraction(1, 2)) == 8.0
    with pytest.raises(OverflowError):
        ag.gable_end_area(2**64, 1)


def test_float32_dispatch_and_overflow() -> None:
    """Given numpy scalars, when dispatched, then single bits and overflow match the suffix."""
    numpy = pytest.importorskip("numpy")
    assert ag.rafter_length(numpy.float32(12), numpy.float32(0.5)) == ag.rafter_length_f32(12, 0.5)
    with pytest.raises(ag.ArchGeomError):
        ag.rafter_length_f32(1e40, 0.5)
    with numpy.errstate(over="ignore"), pytest.raises(ag.ArchGeomError):
        ag.rafter_length(numpy.float32(1e40), numpy.float32(0.5))


def test_import_does_not_load_numpy() -> None:
    """Given a fresh interpreter, when the package loads, then numpy stays unloaded."""
    import subprocess
    import sys

    subprocess.run(
        [
            sys.executable,
            "-c",
            'import sys; import pyrmatharchgeom; assert "numpy" not in sys.modules',
        ],
        check=True,
        timeout=10,
    )


def test_keywords_and_explicit_single_validation() -> None:
    """Given keyword inputs and existing suffixes, when used, then dispatch and checks agree."""
    assert ag.gable_end_area(pitch=Fraction(1, 2), span=8) == Fraction(8)
    with pytest.raises(TypeError):
        ag.pitch_angle_f32(rise=True, run=2.0)
    with pytest.raises(ValueError, match="represented exactly"):
        ag.rafter_length_f32(2**53 + 1, 1)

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

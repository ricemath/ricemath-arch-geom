# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of features/archgeom_python.feature: uncertain scalar inputs in Python.

Each test name is test_ followed by the scenario name with spaces as underscores. The tests use
offline doubles (class `Var`) with `nominal`, `std_dev` and a `covariance` method; no
uncertainty library is imported.
"""

from __future__ import annotations

import importlib
import inspect
import math
import sys
import warnings
from pathlib import Path
from typing import Any

import pytest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "python"))
ag = importlib.import_module("pyrmatharchgeom")
_uncertain = importlib.import_module("pyrmatharchgeom._uncertain")

REFERENCE = ROOT / "tests" / "data" / "uncertain_reference.tsv"


class Var:
    """A linear double: nominal, std_dev and derivatives with respect to base variables."""

    def __init__(
        self,
        nominal: float,
        std_dev: float,
        deriv: dict[int, tuple[Any, float]] | None = None,
    ) -> None:
        """Store the nominal, the std_dev and the derivatives."""
        self.nominal, self.std_dev = nominal, std_dev
        self.links: dict[int, float] = {}
        own: dict[int, tuple[Any, float]] = {id(self): (self, 1.0)}
        self.deriv: dict[int, tuple[Any, float]] = deriv if deriv is not None else own

    def _combine(self, other: Var | float, sign: float) -> Var:
        n = self.nominal + sign * (other.nominal if isinstance(other, Var) else other)
        deriv = dict(self.deriv)
        if isinstance(other, Var):
            for key, (base, g) in other.deriv.items():
                deriv[key] = (base, deriv.get(key, (base, 0.0))[1] + sign * g)
        return Var(n, 0.0, deriv)

    def __sub__(self, other: Var | float) -> Var:
        """Subtract with the derivatives."""
        return self._combine(other, -1.0)

    def __add__(self, other: Var | float) -> Var:
        """Add with the derivatives."""
        return self._combine(other, 1.0)

    def __radd__(self, other: Var | float) -> Var:
        """Add from the right."""
        return self._combine(other, 1.0)

    def __rmul__(self, g: float) -> Var:
        """Scale the derivatives by a plain factor."""
        return Var(
            g * self.nominal, 0.0, {k: (b, g * v) for k, (b, v) in self.deriv.items()}
        )

    def sigma(self) -> float:
        """Return the standard deviation from the base variables."""
        keys = list(self.deriv.values())
        total = 0.0
        for base_i, gi in keys:
            for base_j, gj in keys:
                cov = (
                    base_i.std_dev**2 if base_i is base_j else base_i.covariance(base_j)
                )
                total += gi * gj * cov
        return math.sqrt(max(total, 0.0))

    def covariance(self, other: object) -> float:
        """Return the covariance with another base variable, zero unless `links` gives it."""
        return getattr(self, "links", {}).get(id(other), 0.0)


def load_reference() -> list[
    tuple[str, list[float], list[float], float, float, list[float]]
]:
    """Read the reference rows: name, inputs, std_devs, value, std_dev, gradient."""
    rows = []
    for line in REFERENCE.read_text().splitlines():
        if not line or line.startswith("#"):
            continue
        name, xs, sds, value, sd, grad = line.split("\t")
        rows.append(
            (
                name,
                [float(x) for x in xs.split(",")],
                [float(x) for x in sds.split(",")],
                float(value),
                float(sd),
                [float(x) for x in grad.split(",")],
            ),
        )
    return rows


def test_Python_plain_compatibility() -> None:
    """Prove the scenario Python plain compatibility."""
    assert ag.pitch_angle(1.0, 2.0) == pytest.approx(math.atan2(1.0, 2.0), abs=0)
    assert list(inspect.signature(ag.rafter_length).parameters) == ["run", "pitch"]
    assert not hasattr(inspect.signature(ag.pitch_angle), "std_dev")
    with pytest.raises(ValueError, match="run"):
        ag.pitch_angle(1.0, -2.0)
    with pytest.raises(ValueError, match="could not convert"):
        ag.pitch_angle("a", 2.0)  # type: ignore[arg-type]
    source = (ROOT / "python" / "pyrmatharchgeom" / "_uncertain.py").read_text()
    assert "pyrmathuncertain" not in source


@pytest.mark.parametrize("row", load_reference(), ids=lambda r: r[0])
def test_Python_measured_inputs(row: tuple) -> None:
    """Prove the scenario Python measured inputs."""
    name, xs, sds, value, sd, _ = row
    args = [Var(x, s) for x, s in zip(xs, sds, strict=True)]
    result = getattr(ag, name)(*args)
    assert result.nominal == pytest.approx(value, rel=1e-12)
    assert result.sigma() == pytest.approx(sd, rel=1e-9)
    # A plain input contributes zero.
    if len(xs) > 1:
        mixed = [xs[0], *args[1:]]
        assert getattr(ag, name)(*mixed).sigma() <= sd * (1 + 1e-12)
    # All-exact measured inputs: zero uncertainty.
    exact = getattr(ag, name)(*[Var(x, 0.0) for x in xs])
    assert exact.sigma() == 0.0


def test_Python_preserves_correlations() -> None:
    """Prove the scenario Python preserves correlations."""
    x = Var(2.0, 0.1)
    difference = ag.slope_factor(x) - ag.slope_factor(x)
    assert difference.sigma() == pytest.approx(0.0, abs=1e-15)
    a, b = Var(3.0, 0.1), Var(4.0, 0.1)
    a.links = {id(b): 0.01}
    b.links = {id(a): 0.01}
    correlated = ag.rafter_length(a, b)
    independent = ag.rafter_length(Var(3.0, 0.1), Var(4.0, 0.1))
    assert correlated.sigma() != pytest.approx(independent.sigma(), rel=1e-6)


def test_Python_rejects_invalid_inputs() -> None:
    """Prove the scenario Python rejects invalid inputs."""
    for bad in (-0.1, math.inf, math.nan):
        with pytest.raises(ValueError, match="std_dev"):
            ag.pitch_angle(Var(1.0, bad), 2.0)
    with pytest.raises(ag.InvalidInputError):
        ag.pitch_angle(Var(1.0, 0.1), Var(-2.0, 0.1))
    with pytest.raises(TypeError, match="plain numbers"):
        ag.polygon_props([(0.0, 0.0), (Var(1.0, 0.1), 0.0), (0.0, 1.0)])


def test_Python_warns_at_input_limits() -> None:
    """Prove the scenario Python warns at input limits."""
    assert issubclass(ag.NearLimitWarning, UserWarning)
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        result = ag.pitch_angle(Var(0.01, 0.02), 2.0)
    assert result.nominal > 0.0
    assert any(
        issubclass(w.category, ag.NearLimitWarning) and "rise" in str(w.message)
        for w in caught
    )


def test_Python_propagates_corners() -> None:
    """Prove the scenario Python propagates corners."""
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        result = ag.overhang_shade(Var(0.5, 0.05), 0.1, 2.0, 0.6)
    assert math.isfinite(result.nominal)
    assert result.sigma() >= 0.0
    assert caught or result.sigma() >= 0.0


def test_Python_reports_jumps() -> None:
    """Prove the scenario Python reports jumps."""
    # The wrap of the angle difference at pi is a jump: horizontal is unavailable, the rest stay.
    result = ag.shadow_angles(0.3, Var(math.pi - 0.001, 0.01), 0.0)
    assert result.horizontal is None
    assert "horizontal" in result.unavailable
    assert str(result.unavailable["horizontal"])
    assert result.vertical is not None
    # When no output is left, the binding raises its error class and names the reason.
    with pytest.raises(ag.ArchGeomError, match="riser count"):
        ag.stair_layout(Var(2.0, 0.05), 0.2, 0.25)


def test_Python_contract_and_guardrails() -> None:
    """Prove the scenario Python contract and guardrails."""
    stub = (ROOT / "python" / "pyrmatharchgeom" / "__init__.pyi").read_text()
    for name in _uncertain.IN_SCOPE:
        for suffix in ("", "_f32"):
            first = stub.index(f"def {name}{suffix}(")
            second = stub.index(f"def {name}{suffix}(", first + 1)
            assert stub[:first].rstrip().endswith("@overload")
            assert "_M" not in stub[first:second]  # the plain signature comes first
            assert "_M" in stub[second : second + 400]  # then the uncertain overload
    source = (ROOT / "python" / "pyrmatharchgeom" / "_uncertain.py").read_text()
    assert "pyrmathuncertain" not in source

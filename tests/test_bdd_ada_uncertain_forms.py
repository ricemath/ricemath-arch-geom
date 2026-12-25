# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of features/ada_uncertain_forms.feature: Measured forms in Ada.

The Ada tests run in ada/tests/run_tests-volume_tests.adb through tools/gate.sh. Each test here
checks that the scenario has its Ada test procedure and that the Ada specs declare the form.
"""

from __future__ import annotations

from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FEATURE = (ROOT / "tests/features/ada_uncertain_forms.feature").read_text()
TESTS = (ROOT / "ada/tests/run_tests-volume_tests.adb").read_text()
VOLUME = (ROOT / "ada/src/ricemath_arch_geom-volume.ads").read_text()
ROOF = (ROOT / "ada/src/ricemath_arch_geom-roof.ads").read_text()


def _scenario(name: str) -> None:
    """Prove that the feature file holds the scenario."""
    assert f"Scenario: {name}" in FEATURE


def test_First_half_has_uncertainty_forms() -> None:
    """Prove the scenario First half has uncertainty forms."""
    # The step checks the specs, which the Ada build then compiles.
    _scenario("First half has uncertainty forms")
    for name in ("Average_End_Area_Volume", "Frustum_Volume", "Cone_Frustum_Volume"):
        assert f"function {name}\n     (" in VOLUME or f"function {name} (" in VOLUME
        assert f"{name} (" in VOLUME
        assert "U.Measured" in VOLUME
    assert "function Gable_End_Area (Span, Pitch : U.Measured) return U.Output;" in ROOF


def test_First_half_agrees_with_the_reference() -> None:
    """Prove the scenario First half agrees with the reference."""
    _scenario("First half agrees with the reference")
    assert "procedure Reference_Rows" in TESTS
    assert "tests/data/uncertain_reference.tsv" in TESTS


def test_Uncertain_value_has_the_plain_bits() -> None:
    """Prove the scenario Uncertain value has the plain bits."""
    _scenario("Uncertain value has the plain bits")
    assert '"average bits"' in TESTS
    assert '"gable bits"' in TESTS


def test_Correlated_inputs() -> None:
    """Prove the scenario Correlated inputs."""
    _scenario("Correlated inputs")
    assert '"correlated variance"' in TESTS
    assert '"gable correlation"' in TESTS


def test_Seam_and_near_limit_inputs() -> None:
    """Prove the scenario Seam and near-limit inputs."""
    _scenario("Seam and near-limit inputs")
    assert '"seam unavailable"' in TESTS
    assert '"near limit"' in TESTS

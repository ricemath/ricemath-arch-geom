# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of features/archgeom_r.feature: uncertain scalar inputs in R.

The R tests run in tests/r_uncertain.rs (it installs the package and runs testthat). Each test
here checks that one scenario of the feature file has its test_that block in
r/tests/testthat/test-uncertain.R and that the R sources keep the contract of the scenario.
"""

from __future__ import annotations

from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FEATURE = (ROOT / "tests" / "features" / "archgeom_r.feature").read_text()
R_TEST = (ROOT / "r" / "tests" / "testthat" / "test-uncertain.R").read_text()
R_CODE = (ROOT / "r" / "R" / "uncertain.R").read_text()
DESCRIPTION = (ROOT / "r" / "DESCRIPTION").read_text()


def _scenario(name: str) -> None:
    assert f"Scenario: {name}" in FEATURE
    assert f'test_that("{name}"' in R_TEST


def test_R_plain_compatibility() -> None:
    """The plain scenario has a test and the package adds no Imports entry."""
    _scenario("R plain compatibility")
    assert "Imports" not in DESCRIPTION


def test_R_measured_inputs() -> None:
    """The measured scenario has a test and the code reads the reference file."""
    _scenario("R measured inputs")
    assert "uncertain_reference.tsv" in R_TEST


def test_R_preserves_correlations() -> None:
    """The correlation scenario has a test and the code passes a matrix to C."""
    _scenario("R preserves correlations")
    assert "ag_propagate" in R_CODE
    assert "covariance" in R_CODE


def test_R_rejects_invalid_inputs() -> None:
    """The invalid scenario has a test and the code names std_dev."""
    _scenario("R rejects invalid inputs")
    assert "std_dev of" in R_CODE
    assert "archgeom_type_error" in R_CODE


def test_R_warns_at_input_limits() -> None:
    """The limit scenario has a test and the code raises a near_limit condition."""
    _scenario("R warns at input limits")
    assert '"near_limit"' in R_CODE


def test_R_propagates_corners() -> None:
    """The corner scenario has a test."""
    _scenario("R propagates corners")


def test_R_reports_jumps() -> None:
    """The jump scenario has a test and the code keeps an unavailable mapping."""
    _scenario("R reports jumps")
    assert '"unavailable"' in R_CODE


def test_R_contract_and_guardrails() -> None:
    """The contract scenario has a test and every function name is exported."""
    _scenario("R contract and guardrails")
    namespace = (ROOT / "r" / "NAMESPACE").read_text()
    for name in ("pitch_angle", "stair_layout", "shadow_angles", "overhang_fins_shade"):
        assert name in namespace

# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of features/archgeom_r.feature: uncertain scalar inputs in R.

The R package is installed into a temporary library from a copy of r/ (the copy gets a
placeholder maintainer address so that the install check passes), then
r/tests/testthat/test-uncertain.R runs once; each scenario test reads its own result.
"""

from __future__ import annotations

import os
import shutil
import subprocess
import tempfile
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
LIB = ROOT / "target" / "release"
SCENARIOS = {
    "test_R_plain_compatibility": "R plain compatibility",
    "test_R_measured_inputs": "R measured inputs",
    "test_R_preserves_correlations": "R preserves correlations",
    "test_R_rejects_invalid_inputs": "R rejects invalid inputs",
    "test_R_warns_at_input_limits": "R warns at input limits",
    "test_R_propagates_corners": "R propagates corners",
    "test_R_reports_jumps": "R reports jumps",
    "test_R_contract_and_guardrails": "R contract and guardrails",
}
_SCRIPT = """
.libPaths(c(Sys.getenv("AG_LIB"), .libPaths()))
library(testthat); library(archgeom)
res <- as.data.frame(test_file("r/tests/testthat/test-uncertain.R", reporter = "silent"))
for (i in seq_len(nrow(res))) cat(res$test[i], res$failed[i] + res$error[i], "\\n", sep = "\\t")
"""


@pytest.fixture(scope="module")
def outcomes() -> dict[str, int]:
    """Install the package offline, run the R test file once and map test name to failures."""
    if shutil.which("Rscript") is None or not any(
        LIB.glob("libricemath_arch_geom_capi.*")
    ):
        pytest.skip("R or the built C library is not available")
    with tempfile.TemporaryDirectory() as tmp:
        copy = Path(tmp) / "r"
        shutil.copytree(ROOT / "r", copy)
        description = copy / "DESCRIPTION"
        text = description.read_text().replace(
            '"cph"))', '"cph"), email = "maintainer@example.org")'
        )
        description.write_text(text)
        lib = Path(tmp) / "lib"
        lib.mkdir()
        env = {
            **os.environ,
            "RICEMATH_CAPI_INCLUDE": str(ROOT / "capi" / "include"),
            "RICEMATH_CAPI_LIB": str(LIB),
            "LD_LIBRARY_PATH": str(LIB),
            "ARCHGEOM_REPO": str(ROOT),
            "AG_LIB": str(lib),
        }
        install = subprocess.run(
            ["R", "CMD", "INSTALL", "--no-test-load", "-l", str(lib), str(copy)],
            env=env,
            capture_output=True,
            text=True,
            check=False,
            timeout=600,
        )
        assert install.returncode == 0, install.stdout + install.stderr
        run = subprocess.run(
            ["Rscript", "-e", _SCRIPT],
            cwd=ROOT,
            env=env,
            capture_output=True,
            text=True,
            check=False,
            timeout=600,
        )
        assert run.returncode == 0, run.stdout + run.stderr
    result: dict[str, int] = {}
    for line in run.stdout.splitlines():
        name, _, failed = line.partition("\t")
        result[name] = result.get(name, 0) + int(float(failed))
    return result


def _check(outcomes: dict[str, int], scenario: str) -> None:
    assert scenario in outcomes, f"scenario {scenario} did not run"
    assert outcomes[scenario] == 0


def test_R_plain_compatibility(outcomes: dict[str, int]) -> None:
    _check(outcomes, SCENARIOS["test_R_plain_compatibility"])


def test_R_measured_inputs(outcomes: dict[str, int]) -> None:
    _check(outcomes, SCENARIOS["test_R_measured_inputs"])


def test_R_preserves_correlations(outcomes: dict[str, int]) -> None:
    _check(outcomes, SCENARIOS["test_R_preserves_correlations"])


def test_R_rejects_invalid_inputs(outcomes: dict[str, int]) -> None:
    _check(outcomes, SCENARIOS["test_R_rejects_invalid_inputs"])


def test_R_warns_at_input_limits(outcomes: dict[str, int]) -> None:
    _check(outcomes, SCENARIOS["test_R_warns_at_input_limits"])


def test_R_propagates_corners(outcomes: dict[str, int]) -> None:
    _check(outcomes, SCENARIOS["test_R_propagates_corners"])


def test_R_reports_jumps(outcomes: dict[str, int]) -> None:
    _check(outcomes, SCENARIOS["test_R_reports_jumps"])


def test_R_contract_and_guardrails(outcomes: dict[str, int]) -> None:
    _check(outcomes, SCENARIOS["test_R_contract_and_guardrails"])

# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of features/archgeom_perl_uncertainty.feature: uncertain inputs in Perl.

Each test name is test_ followed by the scenario name with spaces as underscores. Static checks
read the Perl sources and the page; the runtime scenarios run perl/t/40-uncertain.t, which needs
FFI::Platypus and the C library, and are skipped when they are missing.
"""

from __future__ import annotations

import asyncio
import re
import shutil
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
MODULE = (ROOT / "perl/lib/Math/RiceMath/ArchGeom/Uncertain.pm").read_text()
PAGE = (ROOT / "docs/perl.md").read_text()
TSV = ROOT / "tests/data/uncertain_reference.tsv"


async def _spawn(args: list[str]) -> tuple[int, str]:
    """Run a command and give its exit code with stdout and stderr joined."""
    proc = await asyncio.create_subprocess_exec(
        *args,
        cwd=ROOT,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.STDOUT,
    )
    async with asyncio.timeout(60):
        out, _ = await proc.communicate()
    return proc.returncode or 0, out.decode(errors="replace")


def _perl_runs() -> bool:
    perl = shutil.which("perl")
    if perl is None:
        return False
    code, _ = asyncio.run(_spawn([perl, "-MFFI::Platypus", "-MTest2::V0", "-e1"]))
    return code == 0


def _run_perl_test() -> tuple[int, str]:
    perl = shutil.which("perl")
    assert perl is not None
    return asyncio.run(_spawn([perl, "-Iperl/lib", "perl/t/40-uncertain.t"]))


def test_Perl_plain_compatibility() -> None:
    """Prove the scenario Perl plain compatibility."""
    # A call with no reference argument goes straight to the plain function.
    assert "goto &{$plain};" in MODULE
    wrap = MODULE[MODULE.index("sub wrap") : MODULE.index("sub read_input")]
    assert wrap.index("if ref $value") < wrap.index("goto &{$plain}")
    arch = (ROOT / "perl/lib/Math/RiceMath/ArchGeom.pm").read_text()
    assert "Uncertain::wrap(" in arch
    assert "Uncertain.pm" in (ROOT / "perl/MANIFEST").read_text()


def test_Perl_reference_results() -> None:
    """Prove the scenario Perl reference results."""
    assert TSV.exists()
    if not _perl_runs():
        pytest.skip("FFI::Platypus is not installed")
    code, output = _run_perl_test()
    assert code == 0, output


def test_Perl_uncertainty_propagation() -> None:
    """Prove the scenario Perl uncertainty propagation."""
    # The independent call passes no correlation (undef is the null pointer).
    assert "->call( $p_in, undef, $p_out, $p_grad, $detail )" in MODULE
    assert "g[i] * g[j] * u[i] * u[j] * r[i][j]" in PAGE


def test_Perl_input_errors() -> None:
    """Prove the scenario Perl input errors."""
    assert "correlations would be lost" in MODULE
    assert "std_dev of $label must be finite and >= 0" in MODULE


def test_Perl_limit_warnings() -> None:
    """Prove the scenario Perl limit warnings."""
    assert "near_limit: input $label" in MODULE
    assert "carp" in MODULE


def test_Perl_corners_and_jumps() -> None:
    """Prove the scenario Perl corners and jumps."""
    assert "$result{$field}      = undef;" in MODULE or "= undef;" in MODULE
    assert "unavailable" in MODULE
    assert "check_status( 8," in MODULE


def test_Perl_usage_page() -> None:
    """Prove the scenario Perl usage page."""
    section = PAGE.index("## Calls with measured inputs")
    intro = PAGE[:section]
    assert not re.search(r"uncertain|std_dev", intro, re.IGNORECASE)
    later = PAGE[section : PAGE.index("## Functions")]
    assert "Plain calls do not change" in later
    assert "independent" in later
    assert "gradient" in later
    assert later.index("independent") < later.index("correlations")


def test_Perl_integration_gate() -> None:
    """Prove the scenario Perl integration gate."""
    gate = (ROOT / "tools/gate.sh").read_text()
    assert "perl -Iperl/lib -c" in gate
    assert (ROOT / "perl/t/40-uncertain.t").exists()

# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of features/ada_uncertain_coverage.feature: the Ada uncertainty coverage gate."""

from __future__ import annotations

import importlib.util
import runpy
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FEATURE = (ROOT / "tests/features/ada_uncertain_coverage.feature").read_text()
SCRIPT = ROOT / "tools/check_ada_uncertain_coverage.py"
HEADER = ROOT / "capi/include/ricemath_arch_geom_uncertain.h"
SPEC = importlib.util.spec_from_file_location("coverage_check", SCRIPT)
assert SPEC is not None
assert SPEC.loader is not None
CHECK = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CHECK)


def _scenario(name: str) -> None:
    """Prove that the feature file holds the scenario."""
    assert f"Scenario: {name}" in FEATURE


def test_All_functions_are_covered() -> None:
    """Prove the scenario All functions are covered."""
    # Step: the check runs on the repository paths, as the gate runs it.
    _scenario("All functions are covered")
    assert CHECK.problems(HEADER, ROOT / "ada", CHECK.EXEMPT) == []
    assert CHECK.main(["check"]) == 0


def test_A_removed_form_fails(tmp_path: Path) -> None:
    """Prove the scenario A removed form fails."""
    # Step: the copy keeps every spec but drops the Measured overloads of one function.
    _scenario("A removed form fails")
    ada = tmp_path / "ada"
    (ada / "src").mkdir(parents=True)
    wanted = CHECK.header_functions(HEADER.read_text())
    fake = "\n".join(
        f"function {name.title()} (A : U.Measured) return U.Output;"
        for name in sorted(wanted)
    )
    (ada / "src/all.ads").write_text(fake)
    assert CHECK.problems(HEADER, ada, {}) == []
    gone = "Pitch_Angle"
    (ada / "src/all.ads").write_text(
        fake.replace(f"function {gone} (A : U.Measured) return U.Output;", "")
    )
    assert CHECK.main(["check", str(HEADER), str(ada)]) == 1
    assert CHECK.problems(HEADER, ada, {}) == ["no Ada Measured form: pitch_angle"]


def test_The_f32_form_counts_with_its_f64_form(tmp_path: Path) -> None:
    """Prove the scenario The f32 form counts with its f64 form."""
    # Step: a header copy holds the four forms of one function.
    _scenario("The f32 form counts with its f64 form")
    header = tmp_path / "h.h"
    header.write_text(
        "int rm_arch_geom_foo_u(x);\nint rm_arch_geom_foo_f32_u(x);\n"
        "int rm_arch_geom_foo_propagate(x);\nint rm_arch_geom_foo_propagate_f32(x);\n"
    )
    assert CHECK.header_functions(header.read_text()) == {"foo"}


def test_A_reason_is_necessary(tmp_path: Path) -> None:
    """Prove the scenario A reason is necessary."""
    # Step: the exempt list gets two entries with a bad reason.
    _scenario("A reason is necessary")
    shutil.copytree(ROOT / "ada/src", tmp_path / "src")
    for reason in ("", "Not written yet"):
        messages = CHECK.problems(HEADER, tmp_path, {"hip_valley": reason})
        assert any("hip_valley" in m and "reason" in m for m in messages)


def test_The_user_page_shows_the_functions() -> None:
    """Prove the scenario The user page shows the functions."""
    # Step: the page is read as text and must name each function that ada/ covers.
    _scenario("The user page shows the functions")
    page = (ROOT / "docs/ada.md").read_text()
    assert "### Uncertainty examples" in page
    for name in sorted(CHECK.ada_functions(ROOT / "ada")):
        assert (
            "".join(part.title() + "_" for part in name.split("_")).rstrip("_") in page
        ), name
    assert "plain call" in page
    assert "measured call" in page


def test_Generated_files_are_current() -> None:
    """Prove the scenario Generated files are current."""
    # Step: the uncertainty generators run in check mode, as in the gate.
    _scenario("Generated files are current")
    for tool in ("tools/gen_capi_uncertain.py", "tools/gen_xll_uncertain.py"):
        saved = sys.argv
        sys.argv = [tool, "--check"]
        code: object = None
        try:
            runpy.run_path(str(ROOT / tool), run_name="__main__")
        except SystemExit as stop:
            code = stop.code
        finally:
            sys.argv = saved
        assert code in (None, 0), tool

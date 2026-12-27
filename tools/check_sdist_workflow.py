#!/usr/bin/env python3
"""Check that release workflows use the licence-safe source-package builder."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
WORKFLOWS = (".github/workflows/wheels.yml", ".github/workflows/platform-wheels.yml")


class WorkflowError(ValueError):
    """A workflow does not use the shared source-package builder."""

    def __init__(self, path: Path, reason: str) -> None:
        """Build a path-qualified workflow error."""
        super().__init__(f"{path}: {reason}")


def check(path: Path, text: str) -> None:
    """Reject direct sdist calls and require the shared builder for sdist jobs."""
    if "maturin sdist" in text:
        raise WorkflowError(path, "workflow runs maturin sdist directly")
    match = re.search(r"(?ms)^  sdist:\n(.*?)(?=^  [\w-]+:|\Z)", text)
    if match is not None:
        job = match.group(1)
        if "tools/python/build_sdist.sh" not in job:
            raise WorkflowError(
                path, "sdist job does not use tools/python/build_sdist.sh"
            )
        if re.search(r"\bcp\b.*\bLICENSE-(?:MIT|APACHE)\b|\bcp\b.*\bNOTICE\b", job):
            raise WorkflowError(path, "sdist job copies licence files into python/")


def self_test() -> None:
    """Check that direct calls fail and the script-based job passes."""
    try:
        check(Path("bad.yml"), "jobs:\n  sdist:\n    run: maturin sdist\n")
    except ValueError:
        pass
    else:
        raise AssertionError from None
    check(
        Path("good.yml"),
        "jobs:\n  sdist:\n    run: bash tools/python/build_sdist.sh out\n",
    )
    try:
        check(
            Path("bad-copy.yml"),
            "jobs:\n  sdist:\n    run: cp LICENSE-MIT python/\n"
            "      bash tools/python/build_sdist.sh out\n",
        )
    except ValueError:
        pass
    else:
        raise AssertionError from None


def main() -> None:
    """Run the self-test or inspect present release workflows."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        print("sdist workflow check self-test: OK")
        return
    if sys.argv[1:]:
        raise SystemExit(2)
    paths = [ROOT / name for name in WORKFLOWS if (ROOT / name).is_file()]
    for path in paths:
        check(path.relative_to(ROOT), path.read_text(encoding="utf-8"))
    print(f"sdist workflow check: {len(paths)} workflow(s) OK")


if __name__ == "__main__":
    main()

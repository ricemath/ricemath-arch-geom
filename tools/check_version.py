"""Gate check: the version of the Python package equals the version of the crate.

Compares [project] version in python/pyproject.toml with [package] version in the root
Cargo.toml. Run with --self-test to check that the rule rejects a difference and accepts
equal versions.
"""

import pathlib
import sys
import tomllib

CARGO = pathlib.Path("Cargo.toml")
PYPROJECT = pathlib.Path("python/pyproject.toml")


def check(cargo: str, pyproject: str) -> list[str]:
    """Return one error when the two TOML texts do not state the same version."""
    crate = tomllib.loads(cargo).get("package", {}).get("version")
    python = tomllib.loads(pyproject).get("project", {}).get("version")
    if crate is not None and crate == python:
        return []
    return [f"{PYPROJECT} version {python!r} differs from {CARGO} version {crate!r}"]


def self_test() -> list[str]:
    """Return the failures of the rule on known good and bad texts (empty when it works)."""
    cargo = '[package]\nversion = "1.2.3"\n'
    bad = ('[project]\nversion = "1.2.2"\n', '[project]\nname = "x"\n')
    good = '[project]\nversion = "1.2.3"\n'
    failures = [f"different version not rejected: {x!r}" for x in bad if not check(cargo, x)]
    if check(cargo, good):
        failures.append(f"equal version rejected: {good!r}")
    if not check("[package]\n", "[project]\n"):
        failures.append("two missing versions not rejected")
    return failures


def main() -> int:
    """Check the two files of the repository, or run the self-test with --self-test."""
    if "--self-test" in sys.argv[1:]:
        failures = self_test()
        for failure in failures:
            print(f"check_version self-test: {failure}", file=sys.stderr)
        if not failures:
            print("check_version self-test: differences rejected, equal versions accepted")
        return 1 if failures else 0
    errors = check(CARGO.read_text(encoding="utf-8"), PYPROJECT.read_text(encoding="utf-8"))
    for error in errors:
        print(f"gate: ERROR: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())

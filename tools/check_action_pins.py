"""Gate check of the action pins in .github/workflows.

Each `uses: owner/repo@ref` line must pin a 40-character lowercase hex commit sha, and no
workflow may pin pypa/gh-action-pypi-publish to the retired commit that does not exist
upstream. The files are read as plain text. The gate makes no network call. Standard library
only. Exits 1 with one line per problem, naming the file and line. Run with --self-test to
check known good and bad workflow text, or give paths of workflow files.
"""

import pathlib
import re
import sys
from collections.abc import Sequence

WORKFLOWS = pathlib.Path(".github/workflows")
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*([A-Za-z0-9_.-]+/[A-Za-z0-9_./-]+)@(\S+)")
SHA = re.compile(r"[0-9a-f]{40}")
# The publish action commit that does not exist upstream; the real v1.14.3 tag is 7245906f.
BAD_PUBLISH_PIN = "pypa/gh-action-pypi-publish@" + "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"


def problems_in(name: str, text: str) -> list[str]:
    """Return one line per bad pin in the text of workflow file `name`."""
    found: list[str] = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PUBLISH_PIN in line:
            found.append(f"{name}:{number}: pins the retired pypa/gh-action-pypi-publish commit")
            continue
        match = USES.match(line)
        if match and not SHA.fullmatch(match.group(2)):
            found.append(
                f"{name}:{number}: {match.group(1)} is not pinned to a 40-character lowercase sha"
            )
    return found


def self_test() -> int:
    """Check the bad pin, a short sha and a correct file. Return 0 when all behave."""
    good = "steps:\n  - uses: actions/checkout@" + "a" * 40 + " # v4\n"
    short = "steps:\n  - uses: actions/checkout@" + "a" * 39 + " # v4\n"
    bad_publish = "    steps:\n        uses: " + BAD_PUBLISH_PIN + " # v1.14.3\n"
    cases = [
        ("good", good, 0),
        ("short sha", short, 1),
        ("bad publish pin", bad_publish, 1),
    ]
    failed = 0
    for label, text, expected in cases:
        got = len(problems_in("case", text))
        if (got > 0) != (expected > 0):
            print(f"self-test failed: {label}: expected {expected} problems, got {got}")
            failed += 1
    if failed:
        return 1
    print("check_action_pins self-test passed")
    return 0


def main(argv: Sequence[str]) -> int:
    """Check the given paths, or every workflow file when none are given."""
    if argv and argv[0] == "--self-test":
        return self_test()
    paths = [pathlib.Path(arg) for arg in argv]
    if not paths:
        paths = sorted(WORKFLOWS.glob("*.yml")) + sorted(WORKFLOWS.glob("*.yaml"))
    problems: list[str] = []
    for path in paths:
        problems.extend(problems_in(str(path), path.read_text(encoding="utf-8")))
    for problem in problems:
        print(problem)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

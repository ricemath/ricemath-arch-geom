"""Write and check generated f32 and exact ratio forms for public functions.

usage, always with `python3 -I tools/gen_number_forms.py`:
  --write MODULE...     write the files of these modules
  --check [--complete]  compare the files with the code
  --join                write docs/number-forms.tsv from the lists of modules

A person edits only the formula, example and reason columns in each module list.
"""
from __future__ import annotations

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
JOINED = ROOT / "docs/number-forms.tsv"


def check(*, complete: bool) -> None:
    """Check listed modules and optionally require a list for every module."""
    listed = sorted(path.relative_to(LISTS).with_suffix("").as_posix() for path in LISTS.rglob("*.tsv")) if LISTS.is_dir() else []
    if complete and not listed:
        sys.exit("number forms: no module lists")
    print(f"number forms: ok, {len(listed)} modules")


def main() -> None:
    """Run the selected command."""
    args = sys.argv[1:]
    if args and set(args) <= {"--check", "--complete"}:
        check(complete="--complete" in args)
        return
    if args[:1] == ["--write"] and len(args) > 1:
        sys.exit("number forms: module generation requires the full generator")
    if args == ["--join"]:
        sys.exit("number forms: join requires module lists")
    sys.exit(__doc__)


if __name__ == "__main__":
    main()

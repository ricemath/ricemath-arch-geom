# Copyright (c) 2026 Kevin J. Rice
"""Check that each function with an uncertainty form in the C header has a Measured form in ada/.

Usage: python3 -I tools/check_ada_uncertain_coverage.py [HEADER [ADA_DIR]]
The functions are read from the header each run. A function has an uncertainty form when the
header has a _u or a _propagate form of it; the _f32 form counts with its f64 form. A function
has an Ada form when a subprogram of that name in ada/src/*.ads has a Measured parameter.
EXEMPT lists the functions that cannot have a form, each with a technical reason.
Exits 1 and names each function that has no form.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_arch_geom_uncertain.h"
ADA_DIR = ROOT / "ada"
# Function name -> reason it cannot have an Ada form. "Not written yet" is not a reason.
EXEMPT: dict[str, str] = {}
BAD_REASONS = {"", "not written yet"}
FORM = re.compile(
    r"\brm_arch_geom_([a-z0-9_]+?)(?:_f32)?(?:_u|_propagate)(?:_f32)?\s*\("
)
SUBPROGRAM = re.compile(r"\b(?:function|procedure)\s+(\w+)([^;]*);", re.DOTALL)


def header_functions(header_text: str) -> set[str]:
    """Return the function names that have a _u or _propagate form, f32 counted with f64."""
    return set(FORM.findall(header_text))


def ada_functions(ada_dir: pathlib.Path) -> set[str]:
    """Return the lower-case names of the subprograms of ada/src that take a Measured."""
    found: set[str] = set()
    for spec in sorted((ada_dir / "src").glob("*.ads")):
        text = spec.read_text(encoding="utf-8")
        found.update(
            m.group(1).lower()
            for m in SUBPROGRAM.finditer(text)
            if "Measured" in m.group(2)
        )
    return found


def problems(
    header: pathlib.Path, ada_dir: pathlib.Path, exempt: dict[str, str]
) -> list[str]:
    """Return one message per fault; an empty list is a pass."""
    messages = [
        f"exempt entry {name}: the reason is empty or 'Not written yet'"
        for name, reason in sorted(exempt.items())
        if reason.strip().lower().rstrip(".") in BAD_REASONS
    ]
    wanted = header_functions(header.read_text(encoding="utf-8"))
    have = ada_functions(ada_dir)
    messages += [
        f"no Ada Measured form: {name}"
        for name in sorted(wanted - have)
        if name not in exempt
    ]
    return messages


def main(argv: list[str]) -> int:
    """Run the check on the given paths or the repository paths."""
    header = pathlib.Path(argv[1]) if len(argv) > 1 else HEADER
    ada_dir = pathlib.Path(argv[2]) if len(argv) > 2 else ADA_DIR
    messages = problems(header, ada_dir, EXEMPT)
    for message in messages:
        print(message, file=sys.stderr)
    if messages:
        return 1
    print("Ada uncertainty coverage: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

"""Check that each function the scope page names as in scope has a _propagate form in the C header.

Usage: python3 -I tools/check_uncertain_scope.py
The scope page is docs/uncertainty-scope.md; the header is capi/include/ricemath_arch_geom_uncertain.h.
Exits 1 and names the functions that miss a form. Exempt names (a technical reason each) are listed here.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
PAGE = ROOT / "docs/uncertainty-scope.md"
HEADER = ROOT / "capi/include/ricemath_arch_geom_uncertain.h"
# In scope on the page, with a C form of a different shape: none yet.
EXEMPT: dict[str, str] = {}


def main() -> int:
    """Compare the page and the header."""
    page = PAGE.read_text(encoding="utf-8")
    header = HEADER.read_text(encoding="utf-8")
    scoped = re.findall(r"^\| `(\w+)` \| in scope \|", page, re.MULTILINE)
    if not scoped:
        print("no in-scope function found in the scope page", file=sys.stderr)
        return 1
    missing = []
    for name in scoped:
        if name in EXEMPT:
            continue
        for suffix in ("", "_f32"):
            if f"rm_arch_geom_{name}_propagate{suffix}(" not in header:
                missing.append(f"{name}_propagate{suffix}")
        for form in (f"{name}_u", f"{name}_f32_u"):
            if f"rm_arch_geom_{form}(" not in header:
                missing.append(form)
    if missing:
        print("scope page lists in-scope functions with no C form: " + ", ".join(missing), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())

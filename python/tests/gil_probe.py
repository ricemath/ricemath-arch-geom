# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, as JSON.

Run in a fresh process: the import must not turn the lock on again.
"""

import importlib
import json
import sys


def state() -> bool:
    """Return True when the GIL is on (or the Python cannot tell)."""
    probe = getattr(sys, "_is_gil_enabled", None)
    return True if probe is None else bool(probe())


def main() -> None:
    """Read sys._is_gil_enabled() before and after the import."""
    before = state()
    importlib.import_module("pyrmatharchgeom")

    after = state()
    print(json.dumps({"before": before, "after": after}))


if __name__ == "__main__":
    main()

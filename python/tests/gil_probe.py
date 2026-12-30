# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, as JSON.

Run in a fresh process: the import must not turn the lock on again.
"""

import json
import sys


def main() -> None:
    """Read sys._is_gil_enabled() before and after the import."""
    before = sys._is_gil_enabled() if hasattr(sys, "_is_gil_enabled") else True
    import pyrmatharchgeom  # noqa: F401

    after = sys._is_gil_enabled() if hasattr(sys, "_is_gil_enabled") else True
    print(json.dumps({"before": before, "after": after}))


if __name__ == "__main__":
    main()

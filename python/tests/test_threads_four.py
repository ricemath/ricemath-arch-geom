# Copyright (c) 2026 Kevin J. Rice
"""Four threads run the replay rows with the same bits as one thread; the GIL stays off."""

from __future__ import annotations

import os
import sys
from concurrent.futures import ThreadPoolExecutor

import pytest

from .test_replay import read_records
from .test_threads import outcome

THREADS = 4


def test_four_threads_match_one_thread() -> None:
    """Given 4 threads, when each runs all replay rows, then each result has the serial bits."""
    records, count = read_records()
    assert len(records) == count
    serial = [outcome(record) for record in records]
    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        runs = [
            pool.submit(lambda: [outcome(record) for record in records]) for _ in range(THREADS)
        ]
        for run in runs:
            assert run.result() == serial


@pytest.mark.skipif(not hasattr(sys, "_is_gil_enabled"), reason="this Python has no GIL switch")
def test_import_keeps_the_gil_off() -> None:
    """Given the GIL is off before the import, when the package loads, then it is still off."""
    code = (
        "import sys\n"
        "if sys._is_gil_enabled():\n"
        "    raise SystemExit(0)  # a GIL build: nothing to keep\n"
        "import pyrmatharchgeom\n"
        "raise SystemExit(0 if not sys._is_gil_enabled() else 1)\n"
    )
    pid = os.posix_spawn(sys.executable, [sys.executable, "-c", code], os.environ)
    _, status = os.waitpid(pid, 0)
    assert status == 0

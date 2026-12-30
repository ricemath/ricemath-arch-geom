# Copyright (c) 2026 Kevin J. Rice
"""Check that the import of the package does not turn the GIL on."""

from __future__ import annotations

import json
import os
import sys
import sysconfig
from pathlib import Path

import pyrmatharchgeom as ag

PROBE = Path(__file__).with_name("gil_probe.py")


def gil_problem(pair: tuple[bool, bool], *, free_threaded: bool) -> str:
    """Return the fault of a pair of GIL states, or an empty text."""
    before, after = pair
    if before != after:
        return f"the import changed the GIL from {before} to {after}"
    if free_threaded and after:
        return "a free-threaded Python has the GIL on after the import"
    return ""


def test_import_keeps_the_gil_state() -> None:
    """Given a fresh process, when the package is imported, then the GIL state stays."""
    package_dir = str(Path(ag.__file__).resolve().parent.parent)
    env = os.environ | {"PYTHONPATH": package_dir}
    reader, writer = os.pipe()
    try:
        pid = os.posix_spawn(
            sys.executable,
            [sys.executable, str(PROBE)],
            env,
            file_actions=[(os.POSIX_SPAWN_DUP2, writer, 1), (os.POSIX_SPAWN_DUP2, writer, 2)],
        )
    finally:
        os.close(writer)
    with os.fdopen(reader, encoding="utf-8") as output:
        text = output.read()
    _, status = os.waitpid(pid, 0)
    assert status == 0, f"probe failed:\n{text}"
    state = json.loads(text.strip().splitlines()[-1])
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert gil_problem((state["before"], state["after"]), free_threaded=free) == ""
    if free:
        assert state == {"before": False, "after": False}


def test_compare_finds_a_wrong_pair() -> None:
    """Given wrong pairs, when compared, then each is a fault."""
    assert gil_problem((False, True), free_threaded=True)
    assert gil_problem((True, True), free_threaded=True)
    assert gil_problem((True, True), free_threaded=False) == ""
    assert gil_problem((False, False), free_threaded=True) == ""

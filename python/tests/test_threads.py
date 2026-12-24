# Copyright (c) 2026 Kevin J. Rice
"""Compare concurrent public calls with serial results for every native R record."""

from __future__ import annotations

import dataclasses
from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import pyrmatharchgeom as ag

from .test_replay import FUNCTIONS, NAMES, Record, arguments, bits, decode, read_records


def outcome(record: Record) -> tuple[object, ...]:
    """Capture result bits and types, or the exception class and complete detail."""
    name = NAMES[record.identifier]
    function, integers = FUNCTIONS[name]
    values = decode(record.arguments)
    for position in integers:
        values[position] = int(values[position])
    if record.precision == "f32":
        function = getattr(ag, name + "_f32")
    try:
        result = function(*arguments(name, values))
    except ag.ArchGeomError as error:
        return type(error), vars(error)
    if isinstance(result, list):
        fields = tuple(
            value for group in result for value in dataclasses.astuple(group)
        )
    elif isinstance(result, ag.WindowGridShade):
        fields = (*result.cells, result.total)
    elif dataclasses.is_dataclass(result) and not isinstance(result, type):
        fields = dataclasses.astuple(result)
    else:
        assert isinstance(result, (float, int))
        fields = (result,)
    return (
        type(result),
        tuple(type(value) for value in fields),
        bits(list(map(float, fields))),
    )


def test_threads_match_serial_bits() -> None:
    """Given eight threads, when all rows run four times, then serial bits match in 20 s."""
    started = monotonic()
    records, count = read_records()
    assert len(records) == count
    assert {(row.precision, row.identifier) for row in records} == {
        (precision, identifier)
        for precision in ("f64", "f32")
        for identifier in range(len(NAMES))
    }
    serial = [outcome(record) for record in records]
    # The C library has no state; each call makes its own detail struct.
    # ctypes.CDLL releases the Python lock during the native call.
    with ThreadPoolExecutor(max_workers=8) as pool:
        for index, actual in enumerate(pool.map(outcome, records * 4)):
            assert actual == serial[index % count], records[index % count]
    assert monotonic() - started < 20, "thread replay exceeded 20 seconds"

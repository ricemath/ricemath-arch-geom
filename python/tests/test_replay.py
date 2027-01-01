# Copyright (c) 2026 Kevin J. Rice
"""Replay every native fixture record through the public Python package."""

from __future__ import annotations

import dataclasses
import os
import re
import struct
from pathlib import Path
from typing import TYPE_CHECKING, NamedTuple
from unittest.mock import patch

import pyrmatharchgeom as ag
import pytest

from .test_part1 import decode

if TYPE_CHECKING:
    from collections.abc import Callable

# In numbered Rust call order: public function and integer argument positions.
FUNCTIONS: dict[str, tuple[Callable[..., object], tuple[int, ...]]] = {
    "pitch_angle": (ag.pitch_angle, ()),
    "pitch_from_angle": (ag.pitch_from_angle, ()),
    "slope_factor": (ag.slope_factor, ()),
    "rafter_length": (ag.rafter_length, ()),
    "hip_valley": (ag.hip_valley, ()),
    "roof_surface_area": (ag.roof_surface_area, ()),
    "gable_end_area": (ag.gable_end_area, ()),
    "prismoidal_volume": (ag.prismoidal_volume, ()),
    "average_end_area_volume": (ag.average_end_area_volume, ()),
    "frustum_volume": (ag.frustum_volume, ()),
    "cone_frustum_volume": (ag.cone_frustum_volume, ()),
    "spherical_cap_volume": (ag.spherical_cap_volume, ()),
    "arc_from_chord_rise": (ag.arc_from_chord_rise, ()),
    "arc_from_radius_angle": (ag.arc_from_radius_angle, ()),
    "stair_layout": (ag.stair_layout, ()),
    "stair_check": (ag.stair_check, ()),
    "ramp_layout": (ag.ramp_layout, ()),
    "ramp_check": (ag.ramp_check, ()),
    "polygon_props": (ag.polygon_props, ()),
    "polygon_volume_under_plane": (ag.polygon_volume_under_plane, ()),
    "shadow_angles": (ag.shadow_angles, ()),
    "overhang_shade": (ag.overhang_shade, ()),
    "overhang_projection": (ag.overhang_projection, ()),
    "fin_shade": (ag.fin_shade, ()),
    "polygon_with_holes_props": (ag.polygon_with_holes_props, ()),
    "curved_ramp_slopes": (ag.curved_ramp_slopes, ()),
    "resultant_slope": (ag.resultant_slope, ()),
    "hip_valley_at_corner": (ag.hip_valley_at_corner, ()),
    "finite_overhang_shade": (ag.finite_overhang_shade, ()),
    "spiral_stair_layout": (ag.spiral_stair_layout, ()),
    "grid_volume": (ag.grid_volume, (0,)),
    "truncated_prism_volume": (ag.truncated_prism_volume, ()),
    "winder_tread": (ag.winder_tread, ()),
    "flight_clear_height": (ag.flight_clear_height, ()),
    "winder_clear_height": (ag.winder_clear_height, ()),
    "headroom_opening_start": (ag.headroom_opening_start, ()),
    "stair_landings": (ag.stair_landings, ()),
    "rafter_cuts": (ag.rafter_cuts, ()),
    "hip_roof_framing": (ag.hip_roof_framing, ()),
    "overhang_fins_shade": (ag.overhang_fins_shade, ()),
    "window_grid_shade": (ag.window_grid_shade, (9, 10)),
    "stair_design": (ag.stair_design, ()),
    "roof_areas": (ag.roof_areas, (0,)),
}
# The whole-task calls follow the polygon tools in the numbered order (ids 45 and 46).
WHOLE_TASK = ("stair_design", "roof_areas")
NAMES = tuple(name for name in FUNCTIONS if name not in WHOLE_TASK)
IDENTIFIERS = dict(enumerate(NAMES)) | {45: "stair_design", 46: "roof_areas"}
# The C polygon buffer APIs are implemented; their Python wrappers are still pending:
# offset, clipping (half-plane and convex) and triangulation.
WAITING_FOR_C_BINDINGS = frozenset(
    {"polygon_offset", "polygon_clip_half_plane", "polygon_clip_convex", "polygon_triangulate"}
)


class Record(NamedTuple):
    """One native R line; outputs retain their original hexadecimal words."""

    precision: str
    identifier: int
    label: str
    arguments: str
    expected: str
    status: int
    field: str


def bits(values: list[float]) -> str:
    """Encode widened results exactly, preserving signed zero and NaN payloads."""
    return ",".join(struct.pack(">d", value).hex() for value in values) or "-"


def read_records() -> tuple[list[Record], int]:
    """Load the required native results and validate the record framing."""
    location = os.environ.get("RICEMATH_ARCH_GEOM_RESULTS")
    assert location, "RICEMATH_ARCH_GEOM_RESULTS must name the native fixture results"
    lines = Path(location).read_text(encoding="utf-8").splitlines()
    assert lines, "missing END count"
    assert re.fullmatch(r"END [0-9]+", lines[-1]), "missing END count"
    count = int(lines.pop().split()[1])
    records = []
    for line in lines:
        fields = line.split("\t")
        assert len(fields) == 8, f"R record columns: {line}"
        tag, precision, identifier, label, arguments, expected, status, field = fields
        assert tag == "R", f"unexpected record: {tag}"
        assert precision in {"f64", "f32"}, f"unexpected precision: {precision}"
        assert re.fullmatch(r"0|[1-9][0-9]*", identifier), identifier
        assert arguments == "-" or re.fullmatch(r"[0-9a-f]{16}(,[0-9a-f]{16})*", arguments), (
            arguments
        )
        records.append(
            Record(precision, int(identifier), label, arguments, expected, int(status), field),
        )
    return records, count


def pairs(values: list[float]) -> list[tuple[float, float]]:
    """Turn interleaved coordinates into the public vertex representation."""
    return list(zip(values[::2], values[1::2], strict=True))


def rings(values: list[float]) -> list[list[tuple[float, float]]]:
    """Decode packed rings whose counts precede their coordinate pairs."""
    result = []
    while values:
        count = int(values[0])
        assert count == values[0], "invalid ring vertex count"
        assert count >= 0, "invalid ring vertex count"
        end = 1 + 2 * count
        assert end <= len(values), "short ring"
        result.append(pairs(values[1:end]))
        values = values[end:]
    assert result, "missing outer ring"
    return result


def whole_arguments(name: str, values: list[float]) -> list[object]:
    """Adapt numbered-call arguments of the whole-task functions."""
    if name == "stair_check":
        return [*values[:2], ag.StairLimits(*values[2:])]
    if name == "stair_design":
        return [*values[:3], ag.StairLimits(*values[3:9]), *values[9:]]
    return [ag.RoofKind(values[0]), *values[1:]]


def arguments(name: str, values: list[float]) -> list[object]:
    """Adapt numbered-call arguments to public functions and input dataclasses."""
    if name in {"polygon_props", "polygon_volume_under_plane"}:
        prefix = 3 if name == "polygon_volume_under_plane" else 0
        return [pairs(values[prefix:]), *values[:prefix]]
    if name == "polygon_with_holes_props":
        unpacked = rings(values)
        return [unpacked[0], unpacked[1:]]
    if name in {"finite_overhang_shade", "overhang_fins_shade"}:
        return [ag.FiniteOverhang(*values[:4]), *values[4:]]
    if name == "window_grid_shade":
        grid = ag.WindowGrid(
            values[5], values[6], values[7], values[8], int(values[9]), int(values[10])
        )
        return [ag.FiniteOverhang(*values[:4]), values[4], grid, *values[11:]]
    if name in {"stair_check", "stair_design", "roof_areas"}:
        return whole_arguments(name, values)
    if name == "grid_volume":
        values_out: list[object] = [values[4:], values[0], *values[1:4]]
    elif name == "truncated_prism_volume":
        values_out = [pairs(values[:6]), values[6:]]
    else:
        values_out = [*values]
    return values_out


def c_status(name: str, status: int) -> int:
    """Translate logical error positions to the documented C parameter positions."""
    # docs/c-api.md includes outer_len before holes and heights_len before columns.
    positions = {
        "polygon_with_holes_props": (0, 2),
        "grid_volume": (0, 2, 3, 4, 5),
        "overhang_fins_shade": (0, 0, 0, 0, 1, 2, 3, 4, 5),
        "window_grid_shade": (0, 0, 0, 0, 1, 2, 2, 2, 2, 2, 2, 3, 4),
    }
    if status < 256 or name not in positions:
        return status
    position = (status >> 8) - 1
    return (status & 255) + 256 * (positions[name][position] + 1)


def compare_call(record: Record) -> str | None:
    """Compare one public call; return a diagnostic on any status, field or bit difference."""
    name = IDENTIFIERS[record.identifier]
    function, integers = FUNCTIONS[name]
    values = decode(record.arguments)
    for position in integers:
        value = values[position]
        assert value.is_integer(), "invalid integer argument"
        values[position] = int(value)
    args = arguments(name, values)
    if record.precision == "f32":
        function = getattr(ag, name + "_f32")
    actual, status, field = "-", 0, "-"
    try:
        result = function(*args)
        if isinstance(result, list):
            outputs = [float(v) for group in result for v in vars(group).values()]
        elif isinstance(result, ag.WindowGridShade):
            outputs = [*map(float, result.cells), float(result.total)]
        elif isinstance(result, ag.StairDesign):
            # The numbered result has the three flags, the start (NaN when absent) and its flag.
            fields = vars(result)
            start = fields["opening_start"]
            outputs = [float(v) for k, v in fields.items() if k not in {"all_ok", "opening_start"}]
            assert fields["all_ok"] == all(outputs[7:10]), "incorrect all_ok flag"
            outputs += [float("nan") if start is None else start, float(start is not None)]
        elif dataclasses.is_dataclass(result) and not isinstance(result, type):
            outputs = [float(value) for value in vars(result).values()]
        else:
            assert isinstance(result, (float, int)), "unexpected result type"
            outputs = [float(result)]
        if name in {"stair_check", "ramp_check"}:
            # C/Python expose the derived flag in addition to the Rust struct fields.
            assert outputs.pop() == float(all(outputs)), "incorrect all_ok flag"
        actual = bits(outputs)
    except ag.ArchGeomError as error:
        status, field = error.status, error.name or "-"
    expected_status = c_status(name, record.status)
    if (actual, status, field) == (record.expected, expected_status, record.field):
        return None
    return (
        f"{record.precision} {name} {record.label}: "
        f"expected {expected_status}/{record.field}/{record.expected}; "
        f"got {status}/{field}/{actual}"
    )


def test_fixture_rows_replay() -> None:
    """Given native rows, when replayed, then status, field and every result bit match."""
    records, count = read_records()
    assert len(records) == count, "END count differs"
    differences = []
    total = 0
    for record in records:
        difference = compare_call(record)
        if difference is not None:
            total += 1
            if len(differences) < 10:
                differences.append(difference)
    assert total == 0, f"{total} fixture differences:\n" + "\n".join(differences)


def test_every_function_covered() -> None:
    """Given native rows, when counted, then every function and precision has an entry."""
    records, count = read_records()
    assert len(records) == count, "END count differs"
    root = Path(__file__).resolve().parents[2]
    header = (root / "capi/include/ricemath_archgeom.h").read_text(encoding="utf-8")
    c_names = {
        name
        for name in re.findall(r"^int32_t rm_archgeom_(\w+)\(", header, re.MULTILINE)
        if name != "error_kind"
    }
    python_names = {*NAMES, *WHOLE_TASK}
    # The pending polygon APIs include their existing single-precision forms.
    precision_forms = {
        name + "_f32" for name in c_names & (python_names | WAITING_FOR_C_BINDINGS)
    }
    # The number forms of this language come with their own task.
    deferred_forms = {
        name + suffix for name in c_names & python_names for suffix in ("_ratio", "_i64")
    }
    c_names -= precision_forms | deferred_forms
    source = root / "wasm/src/lib.rs"
    numbered = re.findall(
        r"^    ([0-9]+), (\w+),", source.read_text(encoding="utf-8"), re.MULTILINE
    )
    wasm_names = [name for _, name in numbered]
    assert {
        "polygon_offset",
        "polygon_clip_half_plane",
        "polygon_clip_convex",
        "polygon_triangulate",
    } == WAITING_FOR_C_BINDINGS, "waiting list changed for ARCHGEOM-POLYGON-TOOLS-C-BINDINGS"
    # Apart from the deferred forms, only the four pending polygon wrappers may
    # be absent, including exports without a numbered WebAssembly call.
    assert c_names - WAITING_FOR_C_BINDINGS == {*NAMES, *WHOLE_TASK}, (
        "C API and Python wrapper functions differ"
    )
    assert set(wasm_names) - c_names <= WAITING_FOR_C_BINDINGS, "unlisted function without C API"
    assert [(int(i), name) for i, name in numbered][: len(NAMES)] == list(enumerate(NAMES))
    seen = {(row.precision, row.identifier) for row in records}
    assert seen == {
        (precision, i) for precision in ("f64", "f32") for i in (*range(len(NAMES)), 45, 46)
    }
    for name, (function, _) in FUNCTIONS.items():
        assert function is getattr(ag, name)
        assert callable(getattr(ag, name + "_f32"))


@pytest.mark.parametrize(
    "waiting",
    [WAITING_FOR_C_BINDINGS - {"polygon_offset"}, WAITING_FOR_C_BINDINGS | {"unexpected"}],
)
def test_coverage_rejects_changed_waiting_list(waiting: frozenset[str]) -> None:
    """Given a changed waiting list, when coverage runs, then it rejects the change."""
    with (
        patch(__name__ + ".WAITING_FOR_C_BINDINGS", waiting),
        pytest.raises(AssertionError, match="waiting list changed"),
    ):
        test_every_function_covered()


def test_coverage_rejects_missing_python_wrapper() -> None:
    """Given an unlisted C function, when coverage runs, then it rejects the gap."""
    with (
        patch(__name__ + ".NAMES", NAMES[:-1]),
        pytest.raises(AssertionError, match="C API and Python wrapper functions differ"),
    ):
        test_every_function_covered()


@pytest.mark.parametrize(
    "name",
    [
        "unexpected",
        "unexpected_f32",
        "unexpected_ratio",
        "unexpected_i64",
        "polygon_offset_ratio",
        "polygon_offset_i64",
    ],
)
def test_coverage_rejects_unknown_export_or_unbound_form(name: str) -> None:
    """Given an unbound export, when coverage runs, then its name remains an error."""
    read_text = Path.read_text

    def with_export(path: Path, encoding: str | None = None, errors: str | None = None) -> str:
        text = read_text(path, encoding=encoding, errors=errors)
        if path.name == "ricemath_archgeom.h":
            text += f"\nint32_t rm_archgeom_{name}(void);\n"
        return text

    with (
        patch.object(Path, "read_text", with_export),
        pytest.raises(AssertionError, match="C API and Python wrapper functions differ"),
    ):
        test_every_function_covered()


def test_results_environment_required() -> None:
    """Given no results variable, when loading rows, then fail and name the variable."""
    with patch.dict(os.environ):
        os.environ.pop("RICEMATH_ARCH_GEOM_RESULTS", None)
        with pytest.raises(AssertionError, match="RICEMATH_ARCH_GEOM_RESULTS"):
            read_records()


def test_c_status_positions() -> None:
    """Given logical positions, when translated, then only C length slots shift them."""
    for name, positions in (
        ("polygon_with_holes_props", (0, 2)),
        ("grid_volume", (0, 2, 3, 4, 5)),
        ("stair_check", (0, 1, 2)),
        ("overhang_fins_shade", (0, 0, 0, 0, 1, 2, 3, 4, 5)),
        ("window_grid_shade", (0, 0, 0, 0, 1, 2, 2, 2, 2, 2, 2, 3, 4)),
    ):
        for logical, c_position in enumerate(positions):
            assert c_status(name, 1 + 256 * (logical + 1)) == 1 + 256 * (c_position + 1)
        for status in (0, 1, 2, 5):
            assert c_status(name, status) == status


def test_compare_call_detects_differences() -> None:
    """Given altered expectations, when compared, then bits, codes and names still fail."""
    records, _ = read_records()
    success = next(row for row in records if row.status == 0)
    error = next(
        row for row in records if c_status(IDENTIFIERS[row.identifier], row.status) != row.status
    )
    assert compare_call(success) is None
    assert compare_call(error) is None
    assert compare_call(success._replace(expected="-")) is not None
    assert compare_call(error._replace(status=1)) is not None
    assert compare_call(error._replace(field="unexpected")) is not None

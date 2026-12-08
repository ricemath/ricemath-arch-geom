# pyrmatharchgeom

This package calculates the geometry of buildings: roofs, stairs, ramps, arcs, areas, volumes and sun shading.
It is for engineers, architects and scientists who write Python.
The polygon functions use the shoelace formula.
The volume functions include the prismoidal and frustum formulas.
The package holds no limit, factor, table or clause of a building code or a design standard.

## Install

```sh
pip install pyrmatharchgeom
```

The package needs Python 3.11 or later.
Wheels are built for these platforms:

- Linux x86_64 and aarch64
- macOS x86_64 and arm64
- Windows AMD64

A wheel has no runtime dependency.
Read the [install guide](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/python-notes.md).
To build from source, see the
[install instructions](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/python.md#install).

## Example

This example calculates a rafter length and a stair layout.
It also shows an error.

```python
import pyrmatharchgeom as ag

# Rise 6 over run 12 gives a pitch (rise / run) of 0.5.
print(f"rafter: {ag.rafter_length(12.0, 0.5):.4f}")

# Total rise, largest riser and tread, all in one length unit.
stair = ag.stair_layout(108.0, 7.5, 11.0)
print(f"risers: {stair.risers}, riser: {stair.riser:.2f}, total run: {stair.total_run:.1f}")

try:
    ag.rafter_length(12.0, -0.5)
except ag.InvalidInputError as error:
    print(f"error: {error.name}: {error.reason}")
```

The example prints this output:

```text
rafter: 13.4164
risers: 15, riser: 7.20, total run: 154.0
error: pitch: must be finite and not negative
```

## What you can calculate

Angles are in radians.
A pitch or a slope is the ratio rise / run.
Give all lengths in one unit that you select.
Areas use the square of that unit, and volumes use its cube.
You give all limits.

- Roof pitch and rafters: `pitch_angle`, `pitch_from_angle`, `slope_factor`, `rafter_length`.
- Hips, valleys and roof areas: `hip_valley`, `hip_valley_at_corner`, `roof_surface_area`, `gable_end_area`.
- Stairs: `stair_layout`, `stair_check`, `spiral_stair_layout`.
- Ramps and slopes: `ramp_layout`, `ramp_check`, `curved_ramp_slopes`, `resultant_slope`.
- Polygons: `polygon_props`, `polygon_with_holes_props` (at most 64 holes), `polygon_volume_under_plane`.
- Volumes: `prismoidal_volume`, `average_end_area_volume`, `frustum_volume`, `cone_frustum_volume`.
- More volumes: `spherical_cap_volume`, `grid_volume`, `truncated_prism_volume`.
- Sun shading: `shadow_angles`, `overhang_shade`, `overhang_projection`, `finite_overhang_shade`, `fin_shade`.
- Circular arcs: `arc_from_chord_rise`, `arc_from_radius_angle`.

Each function also has an `_f32` form, for example `rafter_length_f32`.
The [API tables](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/python.md#api)
give the parameters and the result types.

## Errors and number types

A failed calculation raises a subclass of `ArchGeomError`:

- `InvalidInputError`: an input is invalid. It is also a `ValueError`.
- `NotFiniteError`: a result overflows. It is also an `ArithmeticError`.
- `NullPointerError`: a required pointer in the C library is null.
- `PanicError`: the library caught a panic.
- `UnknownError`: this version does not know the error.

Each of these errors has the attributes `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
It also has `expected`, `found`, `index`, `expected_value` and `found_value`, which can be `None`.
`LibraryNotFoundError` is an `OSError`.
The import raises it when the C library is missing.
Wrong arguments can also raise `TypeError`, `ValueError` or `OverflowError`.

Give numbers as `int` or `float`. `columns` is an `int`.
Functions without a suffix calculate in f64.
The `_f32` functions round the inputs to f32 and calculate in f32.
All floating results are Python `float` values.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/validation-report.json)
compares results of the Rust core with an mpmath reference at 60 digits.
It covers 24 of the 32 functions, with 731 f64 and 703 f32 test rows.
The largest error is 15.01 (f64) and 17.63 (f32), both for `shadow_angles`.
For the other functions in the report, the error is at most 1.582.
The unit is `EPSILON * scale` of each row.
These values are maxima over the test rows, not bounds for every input.
Counts and flags are exact.
Check every result that a design depends on.

## Rust core

The package calls the Rust crate [`ricemath-arch-geom`](https://crates.io/crates/ricemath-arch-geom).

## Licence

`MIT OR Apache-2.0`

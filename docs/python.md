# Python package (pyo3 module and ctypes layer)

## Install

```sh
pip install pyrmatharchgeom
```

```python
import pyrmatharchgeom
```

The package needs Python 3.11 or later. A wheel has no runtime dependency.
The wheel tag is `cp311-abi3-<platform>`. Wheels are built for these platforms:

- Linux x86_64 and aarch64
- macOS x86_64 and arm64
- Windows AMD64

`load()` of the ctypes layer searches for the C library in this sequence:

1. `RICEMATH_ARCH_GEOM_LIB`
2. `_lib/` next to `_native.py` (the installed wheel)
3. `target/release/` of the checkout

### Build from source

You need a checkout of the repository, a Rust toolchain and maturin.
Run these commands from the repository root.
They copy the C library into the package, then build a wheel in `target/wheels/`.
`python/.gitignore` keeps the copied library out of git.

```sh
cargo build --offline --locked --release -p ricemath-arch-geom-capi
mkdir -p python/pyrmatharchgeom/_lib
cp target/release/libricemath_arch_geom_capi.so python/pyrmatharchgeom/_lib/
(cd python && maturin build --release --locked --offline --out ../target/wheels)
```

The `cp` command is for Linux.
On macOS, copy `libricemath_arch_geom_capi.dylib`.
On Windows, copy `ricemath_arch_geom_capi.dll`.
The `--offline` option needs the Rust dependencies on your computer.
To let Cargo download them, remove `--offline`.

## Status

`pyrmatharchgeom` is the package in `python/`. The wheel uses the compiled module
`pyrmatharchgeom._native_pyo3` (pyo3, stable ABI `abi3`, Python 3.11 or later),
built by maturin from `python/pyo3/`. The wheel also holds the ctypes layer and
the C library in `pyrmatharchgeom/_lib/`. From a checkout, build the C library
before importing the package. The runtime uses only the Python standard library;
pytest, ruff and maturin are development tools.

`import pyrmatharchgeom` imports `pyrmatharchgeom._native_pyo3` when it is present.
Each public function that the compiled module has comes from it; the other
functions come from the ctypes layer. When the compiled module cannot be
imported (for example in a checkout with no build), every function comes from
the ctypes layer. The public names, signatures, results and error classes are
the same in both cases. `pyrmatharchgeom.NATIVE_PYO3` is the compiled module in
use, or `None`.

## Why ctypes

ctypes calls the existing C library without another compiled Python extension
or a second implementation of the mathematics. The C library computes the Rust
core results; Python adapts arrays, result structs and errors. No geometry
formula is reimplemented in Python. The compiled module calls the same Rust
core directly, so both layers give equal bits.

Call overhead, ctypes and pyo3: one `slope_factor(0.5)` call, best of 5 runs of
200000 calls (CPython 3.14, Linux x86_64, 2 cores, release wheel):

| Layer | Time per call |
|---|---|
| ctypes layer | about 7.5 µs |
| pyo3 module, through the public package name | about 0.46 µs |
| pyo3 module, `pyrmatharchgeom._native_pyo3` directly | about 0.21 µs |

The public name wraps the pyo3 function so that its errors are the error
classes of the package. The numbers depend on the computer; the ratio shows
that the call overhead of ctypes is much larger than that of pyo3.

## Setup

From the repository root, build the shared C library offline:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-arch-geom-capi
PYTHONPATH=python python3 python/examples/example.py
```

The default library is in `target/release/`: `libricemath_arch_geom_capi.so` on
Linux, `libricemath_arch_geom_capi.dylib` on macOS, or
`ricemath_arch_geom_capi.dll` on Windows. Set `RICEMATH_ARCH_GEOM_LIB` to the
full path of a different shared library before importing the package:

```sh
PYTHONPATH=python RICEMATH_ARCH_GEOM_LIB="$PWD/target/release/libricemath_arch_geom_capi.so" python3 python/examples/example.py
```

`PYTHONPATH` makes the source package importable; `RICEMATH_ARCH_GEOM_LIB`
selects the native library. An explicit missing path raises
`LibraryNotFoundError`; it does not fall back to another library.
`pyrmatharchgeom.__version__` comes from the loaded C library.

## API

Import with `import pyrmatharchgeom as ag`. Unsuffixed functions compute in
f64. Each `_f32` twin rounds inputs to f32, computes in f32, and widens floating
outputs exactly to Python `float`. Both precisions use the same Python result
classes. Counts are `int`; flags are `bool`. Angles are radians, pitch and slope
are rise/run ratios, and lengths share a caller-chosen unit (areas and volumes
use its square and cube). Limits are supplied by the caller.

The table lists every public computing function, its C export, and its return
type. Parameter order is the Python call order. Vertices are iterables of
`(x, y)` pairs; `holes` is an iterable of rings. Grid heights are row-major;
`columns` is an integer. A truncated prism takes exactly three vertex pairs
and three heights. `limits` and `overhang` take the input dataclasses below.

| Python call | C function | Result |
|---|---|---|
| `arc_from_chord_rise`(chord, rise) | `rm_archgeom_arc_from_chord_rise` | `ArcSegment` |
| `arc_from_chord_rise_f32`(chord, rise) | `rm_archgeom_arc_from_chord_rise_f32` | `ArcSegment` |
| `arc_from_radius_angle`(radius, angle) | `rm_archgeom_arc_from_radius_angle` | `ArcSegment` |
| `arc_from_radius_angle_f32`(radius, angle) | `rm_archgeom_arc_from_radius_angle_f32` | `ArcSegment` |
| `average_end_area_volume`(a1, a2, length) | `rm_archgeom_average_end_area_volume` | `float` |
| `average_end_area_volume_f32`(a1, a2, length) | `rm_archgeom_average_end_area_volume_f32` | `float` |
| `cone_frustum_volume`(r1, r2, height) | `rm_archgeom_cone_frustum_volume` | `float` |
| `cone_frustum_volume_f32`(r1, r2, height) | `rm_archgeom_cone_frustum_volume_f32` | `float` |
| `curved_ramp_slopes`(rise, turn, centre_radius, width) | `rm_archgeom_curved_ramp_slopes` | `CurvedRampSlopes` |
| `curved_ramp_slopes_f32`(rise, turn, centre_radius, width) | `rm_archgeom_curved_ramp_slopes_f32` | `CurvedRampSlopes` |
| `fin_shade`(projection, gap, width, horizontal_angle) | `rm_archgeom_fin_shade` | `float` |
| `fin_shade_f32`(projection, gap, width, horizontal_angle) | `rm_archgeom_fin_shade_f32` | `float` |
| `finite_overhang_shade`(overhang, width, height, vertical_angle, horizontal_angle) | `rm_archgeom_finite_overhang_shade` | `float` |
| `finite_overhang_shade_f32`(overhang, width, height, vertical_angle, horizontal_angle) | `rm_archgeom_finite_overhang_shade_f32` | `float` |
| `frustum_volume`(a1, a2, height) | `rm_archgeom_frustum_volume` | `float` |
| `frustum_volume_f32`(a1, a2, height) | `rm_archgeom_frustum_volume_f32` | `float` |
| `gable_end_area`(span, pitch) | `rm_archgeom_gable_end_area` | `float` |
| `gable_end_area_f32`(span, pitch) | `rm_archgeom_gable_end_area_f32` | `float` |
| `grid_volume`(heights, columns, dx, dy, datum) | `rm_archgeom_grid_volume` | `float` |
| `grid_volume_f32`(heights, columns, dx, dy, datum) | `rm_archgeom_grid_volume_f32` | `float` |
| `hip_valley`(rise, pitch_a, pitch_b) | `rm_archgeom_hip_valley` | `HipValley` |
| `hip_valley_at_corner`(rise, pitch_a, pitch_b, corner) | `rm_archgeom_hip_valley_at_corner` | `HipValley` |
| `hip_valley_at_corner_f32`(rise, pitch_a, pitch_b, corner) | `rm_archgeom_hip_valley_at_corner_f32` | `HipValley` |
| `hip_valley_f32`(rise, pitch_a, pitch_b) | `rm_archgeom_hip_valley_f32` | `HipValley` |
| `overhang_projection`(gap, height, vertical_angle, fraction) | `rm_archgeom_overhang_projection` | `float` |
| `overhang_projection_f32`(gap, height, vertical_angle, fraction) | `rm_archgeom_overhang_projection_f32` | `float` |
| `overhang_shade`(projection, gap, height, vertical_angle) | `rm_archgeom_overhang_shade` | `float` |
| `overhang_shade_f32`(projection, gap, height, vertical_angle) | `rm_archgeom_overhang_shade_f32` | `float` |
| `pitch_angle`(rise, run) | `rm_archgeom_pitch_angle` | `float` |
| `pitch_angle_f32`(rise, run) | `rm_archgeom_pitch_angle_f32` | `float` |
| `pitch_from_angle`(angle) | `rm_archgeom_pitch_from_angle` | `float` |
| `pitch_from_angle_f32`(angle) | `rm_archgeom_pitch_from_angle_f32` | `float` |
| `polygon_props`(vertices) | `rm_archgeom_polygon_props` | `PolygonProps` |
| `polygon_props_f32`(vertices) | `rm_archgeom_polygon_props_f32` | `PolygonProps` |
| `polygon_volume_under_plane`(vertices, z0, gx, gy) | `rm_archgeom_polygon_volume_under_plane` | `float` |
| `polygon_volume_under_plane_f32`(vertices, z0, gx, gy) | `rm_archgeom_polygon_volume_under_plane_f32` | `float` |
| `polygon_with_holes_props`(outer, holes) | `rm_archgeom_polygon_with_holes_props` | `PolygonProps` |
| `polygon_with_holes_props_f32`(outer, holes) | `rm_archgeom_polygon_with_holes_props_f32` | `PolygonProps` |
| `prismoidal_volume`(a1, am, a2, length) | `rm_archgeom_prismoidal_volume` | `float` |
| `prismoidal_volume_f32`(a1, am, a2, length) | `rm_archgeom_prismoidal_volume_f32` | `float` |
| `rafter_length`(run, pitch) | `rm_archgeom_rafter_length` | `float` |
| `rafter_length_f32`(run, pitch) | `rm_archgeom_rafter_length_f32` | `float` |
| `ramp_check`(rise, run, max_slope, max_run_rise) | `rm_archgeom_ramp_check` | `RampCheck` |
| `ramp_check_f32`(rise, run, max_slope, max_run_rise) | `rm_archgeom_ramp_check_f32` | `RampCheck` |
| `ramp_layout`(total_rise, max_slope, max_run_rise, landing) | `rm_archgeom_ramp_layout` | `RampLayout` |
| `ramp_layout_f32`(total_rise, max_slope, max_run_rise, landing) | `rm_archgeom_ramp_layout_f32` | `RampLayout` |
| `resultant_slope`(running, cross) | `rm_archgeom_resultant_slope` | `float` |
| `resultant_slope_f32`(running, cross) | `rm_archgeom_resultant_slope_f32` | `float` |
| `roof_surface_area`(plan_area, pitch) | `rm_archgeom_roof_surface_area` | `float` |
| `roof_surface_area_f32`(plan_area, pitch) | `rm_archgeom_roof_surface_area_f32` | `float` |
| `shadow_angles`(altitude, azimuth, wall_azimuth) | `rm_archgeom_shadow_angles` | `ShadowAngles` |
| `shadow_angles_f32`(altitude, azimuth, wall_azimuth) | `rm_archgeom_shadow_angles_f32` | `ShadowAngles` |
| `slope_factor`(pitch) | `rm_archgeom_slope_factor` | `float` |
| `slope_factor_f32`(pitch) | `rm_archgeom_slope_factor_f32` | `float` |
| `spherical_cap_volume`(radius, height) | `rm_archgeom_spherical_cap_volume` | `float` |
| `spherical_cap_volume_f32`(radius, height) | `rm_archgeom_spherical_cap_volume_f32` | `float` |
| `spiral_stair_layout`(total_rise, max_riser, turn, walkline_radius) | `rm_archgeom_spiral_stair_layout` | `SpiralStairLayout` |
| `spiral_stair_layout_f32`(total_rise, max_riser, turn, walkline_radius) | `rm_archgeom_spiral_stair_layout_f32` | `SpiralStairLayout` |
| `stair_check`(riser, tread, limits) | `rm_archgeom_stair_check` | `StairCheck` |
| `stair_check_f32`(riser, tread, limits) | `rm_archgeom_stair_check_f32` | `StairCheck` |
| `stair_layout`(total_rise, max_riser, tread) | `rm_archgeom_stair_layout` | `StairLayout` |
| `stair_layout_f32`(total_rise, max_riser, tread) | `rm_archgeom_stair_layout_f32` | `StairLayout` |
| `truncated_prism_volume`(vertices, heights) | `rm_archgeom_truncated_prism_volume` | `float` |
| `truncated_prism_volume_f32`(vertices, heights) | `rm_archgeom_truncated_prism_volume_f32` | `float` |

| `winder_tread`(angle, inner_distance, stair_width, walkline_distance) | `rm_archgeom_winder_tread` | Public type | Fields | Role |
|---|---|---|
| `WinderTread` |
| `winder_tread_f32`(angle, inner_distance, stair_width, walkline_distance) | `rm_archgeom_winder_tread_f32` | Public type | Fields | Role |
|---|---|---|
| `WinderTread` |
| `flight_clear_height`(total_rise, total_run, opening_start, opening_height) | `rm_archgeom_flight_clear_height` | `FlightClearance` |
| `flight_clear_height_f32`(total_rise, total_run, opening_start, opening_height) | `rm_archgeom_flight_clear_height_f32` | `FlightClearance` |
| `winder_clear_height`(turn, winder_rise, opening_angle, opening_height) | `rm_archgeom_winder_clear_height` | `float` |
| `winder_clear_height_f32`(turn, winder_rise, opening_angle, opening_height) | `rm_archgeom_winder_clear_height_f32` | `float` |
| `headroom_opening_start`(total_rise, total_run, opening_height, min_clear) | `rm_archgeom_headroom_opening_start` | `float` |
| `headroom_opening_start_f32`(total_rise, total_run, opening_height, min_clear) | `rm_archgeom_headroom_opening_start_f32` | `float` |
| `stair_landings`(total_rise, max_riser, max_flight_rise, tread_depth, landing_depth) | `rm_archgeom_stair_landings` | `LandingLayout` |
| `stair_landings_f32`(total_rise, max_riser, max_flight_rise, tread_depth, landing_depth) | `rm_archgeom_stair_landings_f32` | `LandingLayout` |
| `rafter_cuts`(pitch_a, pitch_b) | `rm_archgeom_rafter_cuts` | `RafterCuts` |
| `rafter_cuts_f32`(pitch_a, pitch_b) | `rm_archgeom_rafter_cuts_f32` | `RafterCuts` |
| `hip_roof_framing`(length, width, pitch, spacing) | `rm_archgeom_hip_roof_framing` | `list[RafterGroup]` |
| `hip_roof_framing_f32`(length, width, pitch, spacing) | `rm_archgeom_hip_roof_framing_f32` | `list[RafterGroup]` |
| `overhang_fins_shade`(overhang, fin_projection, width, height, vertical_angle, horizontal_angle) | `rm_archgeom_overhang_fins_shade` | `float` |
| `overhang_fins_shade_f32`(overhang, fin_projection, width, height, vertical_angle, horizontal_angle) | `rm_archgeom_overhang_fins_shade_f32` | `float` |
| `window_grid_shade`(overhang, fin_projection, grid, vertical_angle, horizontal_angle) | `rm_archgeom_window_grid_shade` | `WindowGridShade` |
| `window_grid_shade_f32`(overhang, fin_projection, grid, vertical_angle, horizontal_angle) | `rm_archgeom_window_grid_shade_f32` | `WindowGridShade` |

Result and input dataclasses are frozen. Fields appear in constructor order;
floating fields use `float` in both precisions.

| Public type | Fields and types | Role |
|---|---|---|
| `ArcSegment` | `radius`: `float`, `angle`: `float`, `chord`: `float`, `rise`: `float`, `arc_length`: `float`, `area`: `float` | Result |
| `CurvedRampSlopes` | `inner`: `float`, `centre`: `float`, `outer`: `float`, `centre_length`: `float` | Result |
| `FiniteOverhang` | `projection`: `float`, `gap`: `float`, `left`: `float`, `right`: `float` | Input |
| `HipValley` | `plan_length`: `float`, `length`: `float`, `pitch`: `float`, `plan_angle`: `float`, `dihedral`: `float` | Result |
| `PolygonProps` | `area`: `float`, `signed_area`: `float`, `perimeter`: `float`, `cx`: `float`, `cy`: `float` | Result |
| `RampCheck` | `slope_ok`: `bool`, `rise_ok`: `bool`, `all_ok`: `bool` | Result |
| `RampLayout` | `runs`: `int`, `run_rise`: `float`, `run_length`: `float`, `slope_length`: `float`, `total_length`: `float`, `angle`: `float` | Result |
| `ShadowAngles` | `horizontal`: `float`, `vertical`: `float`, `facing`: `bool` | Result |
| `SpiralStairLayout` | `risers`: `int`, `riser`: `float`, `treads`: `int`, `tread_angle`: `float`, `walkline_tread`: `float`, `walkline_angle`: `float`, `rise_per_turn`: `float` | Result |
| `StairCheck` | `riser_ok`: `bool`, `tread_ok`: `bool`, `step_sum_ok`: `bool`, `all_ok`: `bool` | Result |
| `StairLayout` | `risers`: `int`, `riser`: `float`, `treads`: `int`, `total_run`: `float`, `angle`: `float`, `nosing_line`: `float`, `step_sum`: `float` | Result |
| `StairLimits` | `riser_min`: `float`, `riser_max`: `float`, `tread_min`: `float`, `tread_max`: `float`, `step_sum_min`: `float`, `step_sum_max`: `float` | Input |

| Public type | Fields | Role |
|---|---|---|
| `WinderTread` | `narrow_width`, `walkline_width`, `wide_width`, `area` | Result |
| `FlightClearance` | `vertical`, `normal` | Result |
| `LandingLayout` | `risers`, `flights`, `landings`, `risers_longest`, `risers_shortest`, `riser`, `landing_height`, `total_run` | Result |
| `RafterCuts` | `backing_a`, `backing_b`, `side_cut_a`, `side_cut_b` | Result |
| `RafterGroup` | `kind`, `count`, `length` | Result |
| `WindowGrid` | `window_width`, `window_height`, `spacing_x`, `spacing_y`, `columns`, `rows` | Input |
| `WindowGridShade` | `cells`, `total` | Result |

Computing calls raise `ArchGeomError` subclasses when the C status is nonzero:

| Public error class | Meaning |
|---|---|
| `ArchGeomError` | Base for native call failures |
| `InvalidInputError` | Kind 1, invalid input; also a `ValueError` |
| `NotFiniteError` | Kind 2, result overflow; also an `ArithmeticError` |
| `NullPointerError` | Kind 3, required C pointer is null |
| `PanicError` | Kind 4, caught native panic |
| `UnknownError` | Kind 5 or an unrecognized native error kind |
| `LibraryNotFoundError` | Shared library missing at import; an `OSError` |

Each `ArchGeomError` carries `status` (full C code), `kind`, `kind_name`, `name`
(core field), `reason`, and `position` (zero-based C argument, or `None` for an
error without an argument). C array-length arguments occupy positions even
though Python derives them. Optional detail fields `expected`, `found`,
`index`, `expected_value`, and `found_value` are `None` unless the C detail marks
them present. The first three are integers; the last two are floating values.
The exception text combines kind, field and reason. `LibraryNotFoundError`
reports the library path and has no native detail fields.

Python call-shape and conversion failures can also raise ordinary `TypeError`,
`ValueError`, or `OverflowError` before reaching C. For example, truncated prism
arrays of the wrong length raise `ValueError`. These are not native statuses.

### `winder_tread`

- **Call:** `winder_tread(angle, inner_distance, stair_width, walkline_distance)`
- **f32 form:** `winder_tread_f32` takes the same inputs and computes in f32.
- **In plain words:** The widths and area of a wedge-shaped stair tread.
- **Inputs:** angle is in (0, pi) radians. inner_distance is nonnegative; stair_width is positive; walkline_distance is between zero and stair_width. Distances are L. All numeric inputs must be finite.
- **Result:** `WinderTread`. narrow_width, walkline_width and wide_width are L; area is L².
- **Errors:** `InvalidInputError` names an input outside these ranges. `NotFiniteError` means an intermediate value or result overflowed.
- **Example:**

```python
import pyrmatharchgeom as ag

print(ag.winder_tread(1.0, 1.0, 3.0, 1.5))
```

```text
WinderTread(narrow_width=1.092604979687581, walkline_width=2.731512449218952, wide_width=4.370419918750324, area=8.194537347656857)
```

- **Method:** Widths come from the half-angle tangent; area is the difference of two triangles.

### `flight_clear_height`

- **Call:** `flight_clear_height(total_rise, total_run, opening_start, opening_height)`
- **f32 form:** `flight_clear_height_f32` takes the same inputs and computes in f32.
- **In plain words:** Clear height above a straight flight at an opening edge.
- **Inputs:** total_rise and total_run are positive L. opening_start is in [0, total_run] L; opening_height is positive L. All numeric inputs must be finite.
- **Result:** `FlightClearance`. vertical and normal are clear heights in L; a negative value means the edge is below the nosing line.
- **Errors:** `InvalidInputError` names an input outside these ranges. `NotFiniteError` means an intermediate value or result overflowed.
- **Example:**

```python
import pyrmatharchgeom as ag

print(ag.flight_clear_height(3.0, 4.0, 2.0, 5.0))
```

```text
FlightClearance(vertical=3.5, normal=2.8)
```

- **Method:** Subtracts the nosing line height, then projects normal to that line.

### `winder_clear_height`

- **Call:** `winder_clear_height(turn, winder_rise, opening_angle, opening_height)`
- **f32 form:** `winder_clear_height_f32` takes the same inputs and computes in f32.
- **In plain words:** Clear height above a winder flight at an opening angle.
- **Inputs:** turn is positive radians; opening_angle is in [0, turn] radians. winder_rise and opening_height are positive L. All numeric inputs must be finite.
- **Result:** `float`. Vertical clear height in L.
- **Errors:** `InvalidInputError` names an input outside these ranges. `NotFiniteError` means an intermediate value or result overflowed.
- **Example:**

```python
import pyrmatharchgeom as ag

print(ag.winder_clear_height(2.0, 3.0, 1.0, 5.0))
```

```text
3.5
```

- **Method:** Subtracts the height gained at the opening angle.

### `headroom_opening_start`

- **Call:** `headroom_opening_start(total_rise, total_run, opening_height, min_clear)`
- **f32 form:** `headroom_opening_start_f32` takes the same inputs and computes in f32.
- **In plain words:** The latest opening edge that gives your requested clear height.
- **Inputs:** total_rise, total_run and opening_height are positive L; min_clear is positive L and must not exceed opening_height. All numeric inputs must be finite.
- **Result:** `float`. Distance from the first riser in L. It can exceed total_run when the whole flight has enough clear height.
- **Errors:** `InvalidInputError` names an input outside these ranges. `NotFiniteError` means an intermediate value or result overflowed.
- **Example:**

```python
import pyrmatharchgeom as ag

print(ag.headroom_opening_start(3.0, 4.0, 5.0, 2.0))
```

```text
4.0
```

- **Method:** Solves the straight nosing line height for the supplied clear height.

### `stair_landings`

- **Call:** `stair_landings(total_rise, max_riser, max_flight_rise, tread_depth, landing_depth)`
- **f32 form:** `stair_landings_f32` takes the same inputs and computes in f32.
- **In plain words:** Splits equal risers into flights with landings.
- **Inputs:** total_rise, max_riser, max_flight_rise and tread_depth are positive L. landing_depth is nonnegative L. max_flight_rise must hold at least one riser. All numeric inputs must be finite.
- **Result:** `LandingLayout`. risers, flights, landings, risers_longest and risers_shortest are integer counts. riser, landing_height and total_run are L. Longer flights come first.
- **Errors:** `InvalidInputError` names an input outside these ranges. `NotFiniteError` means an intermediate value or result overflowed.
- **Example:**

```python
import pyrmatharchgeom as ag

print(ag.stair_landings(3.0, 0.2, 1.6, 0.3, 1.0))
```

```text
LandingLayout(risers=15, flights=2, landings=1, risers_longest=8, risers_shortest=7, riser=0.2, landing_height=1.6, total_run=4.9)
```

- **Method:** Divides the rise into equal risers and balances them among flights.

### `rafter_cuts`

- **Call:** `rafter_cuts(pitch_a, pitch_b)`
- **f32 form:** `rafter_cuts_f32` takes the same inputs and computes in f32.
- **In plain words:** Backing and side-cut angles at a right-angle roof corner.
- **Inputs:** pitch_a and pitch_b are positive rise/run ratios. All numeric inputs must be finite.
- **Result:** `RafterCuts`. backing_a, backing_b, side_cut_a and side_cut_b are radians.
- **Errors:** `InvalidInputError` names an input outside these ranges. `NotFiniteError` means an intermediate value or result overflowed.
- **Example:**

```python
import pyrmatharchgeom as ag

print(ag.rafter_cuts(0.5, 0.75))
```

```text
RafterCuts(backing_a=0.25068692312303453, backing_b=0.522710087975713, side_cut_a=1.0331130737016903, side_cut_b=0.6947382761967031)
```

- **Method:** Projects the two roof planes onto sections through their shared rafter.

### `hip_roof_framing`

- **Call:** `hip_roof_framing(length, width, pitch, spacing)`
- **f32 form:** `hip_roof_framing_f32` takes the same inputs and computes in f32.
- **In plain words:** Lists common, hip and jack rafters for an equal-pitch rectangular roof.
- **Inputs:** length, width and spacing are positive L; length must be at least width. pitch is a positive rise/run ratio. All numeric inputs must be finite.
- **Result:** `list[RafterGroup]`. Each RafterGroup has integer kind (0 common, 1 hip, 2 jack), integer count and length in L. Common and hip groups precede the jack groups.
- **Errors:** `InvalidInputError` names an input outside these ranges. `NotFiniteError` means an intermediate value or result overflowed. The Python buffer holds at most 1024 groups; smaller spacing that needs more groups raises InvalidInputError.
- **Example:**

```python
import pyrmatharchgeom as ag

print(ag.hip_roof_framing(10.0, 6.0, 0.75, 2.0))
```

```text
[RafterGroup(kind=0, count=4, length=3.75), RafterGroup(kind=1, count=4, length=4.802343178074636), RafterGroup(kind=2, count=8, length=2.5)]
```

- **Method:** Counts rafters at the supplied spacing and computes their sloping lengths.

### `overhang_fins_shade`

- **Call:** `overhang_fins_shade(overhang, fin_projection, width, height, vertical_angle, horizontal_angle)`
- **f32 form:** `overhang_fins_shade_f32` takes the same inputs and computes in f32.
- **In plain words:** The fraction of a window shaded by an overhang and side fins.
- **Inputs:** overhang is FiniteOverhang(projection, gap, left, right), in L, with positive projection and nonnegative other fields. fin_projection is nonnegative L. width and height are positive L. vertical_angle is in [0, pi/2) radians; abs(horizontal_angle) is less than pi/2. All numeric inputs must be finite.
- **Result:** `float`. Shaded fraction in [0, 1], including overlap only once.
- **Errors:** `InvalidInputError` names an input outside these ranges. `NotFiniteError` means an intermediate value or result overflowed.
- **Example:**

```python
import pyrmatharchgeom as ag

print(ag.overhang_fins_shade(ag.FiniteOverhang(1.0, 0.0, 0.0, 0.0), 0.5, 2.0, 3.0, 0.5, 0.2))
```

```text
0.22124281829231593
```

- **Method:** Integrates the union of the overhang shadow and the fin strip.

### `window_grid_shade`

- **Call:** `window_grid_shade(overhang, fin_projection, grid, vertical_angle, horizontal_angle)`
- **f32 form:** `window_grid_shade_f32` takes the same inputs and computes in f32.
- **In plain words:** The shaded area of each window in a rectangular grid.
- **Inputs:** overhang and fin_projection have the same units and ranges as overhang_fins_shade. grid is WindowGrid(window_width, window_height, spacing_x, spacing_y, columns, rows): positive window dimensions in L, nonnegative gaps in L, positive integer counts. Angles have the ranges of overhang_fins_shade. All numeric inputs must be finite.
- **Result:** `WindowGridShade`. cells is a tuple of shaded areas in row-major order, in L². total is their sum in L².
- **Errors:** `InvalidInputError` names an input outside these ranges. `NotFiniteError` means an intermediate value or result overflowed. A grid with 2**24 or more cells raises ValueError before allocation.
- **Example:**

```python
import pyrmatharchgeom as ag

print(ag.window_grid_shade(ag.FiniteOverhang(1.0, 0.0, 0.0, 0.0), 0.5, ag.WindowGrid(2.0, 3.0, 0.2, 0.2, 2, 1), 0.5, 0.2))
```

```text
WindowGridShade(cells=(1.092604979687581, 1.3274569097538955), total=2.4200618894414765)
```

- **Method:** Applies the shared shade geometry at each window position.

## Threads

The C library has no state. Every Python call creates its own output and error
detail struct, and ctypes.CDLL releases the Python lock during the native call.
Independent calls may therefore execute concurrently. Keep caller-owned input
collections unchanged while calls consume them. The frozen result dataclasses
can be shared after a call returns.

`python/tests/test_threads.py::test_threads_match_serial_bits` uses eight workers
and runs every native R record four times, for all 41 functions in both
precisions. It compares every output bit and type with a serial call, and
compares exception classes and complete detail fields, including `status` and
`name`. The test enforces a 20-second elapsed-time bound.

## Equal bits

`python/tests/test_replay.py` compares every native fixture R row with the Rust
core result, status and field. Widening an f32 output to a Python float is exact;
no Python mathematics changes the native result. Bit comparisons retain signed
zero and floating payload bits rather than using a numerical tolerance. These
checks describe the fixture coverage, not an accuracy bound for every input.

Run the package tests with native reference results from the core:

```sh
mkdir -p target/python
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-arch-geom-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python RICEMATH_ARCH_GEOM_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
```

The gate builds the library, creates the reference results and runs these tests,
plus `ruff check --config tools/lint/ruff.toml python` and the format check.
It skips pytest or ruff when the respective development tool is unavailable.

## Example

[`python/examples/example.py`](../python/examples/example.py) imports only `sys`
and the package. It prints the same lines and formats as
[`capi/examples/example.c`](../capi/examples/example.c), including the error
status and detail. `python/tests/test_example.py` runs it in a subprocess and
compares its output with this nonempty block and the C document block. It also
checks that the API tables name every entry in `__all__`.

<!-- expected output of python/examples/example.py -->
```text
rafter_length: 13.4164078649987
stair_layout: 12 11 5.5
polygon_props: 11 15 1 2.75
arc_from_chord_rise: 2.5 4.63647609000806
rafter_length_f32: 13.4164
error: 513 1 invalid_input 1 pitch must be finite and not negative
```

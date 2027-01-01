# pyrmatharchgeom

**Languages:** [Rust](https://github.com/ricemath/ricemath-arch-geom/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-arch-geom/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-arch-geom/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-arch-geom/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-arch-geom/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-arch-geom/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-arch-geom/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-arch-geom/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-arch-geom/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-arch-geom/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-arch-geom/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-arch-geom/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-arch-geom/blob/main/cobol/README.md)

This library is a set of calculations for computer programs that work with building shapes.
It works out lengths, areas and volumes from numbers that you give.
Builders, designers and people who write calculation tools can use it.
For example, you can find the length of a sloping roof beam from its horizontal reach and roof steepness.
You can also find how much a roof shade covers a window.
You choose the units and the limits for each check.

`pyrmatharchgeom` brings these calculations to Python.
It is for engineers, architects and scientists who write Python.
You do not need to know Rust.
The calculations run in the Rust crate [`ricemath-arch-geom`](https://crates.io/crates/ricemath-arch-geom).
The package holds no limit, factor, table or clause of a building code or a design standard.
You give all limits.

## Install

```sh
pip install pyrmatharchgeom
```

- The package needs Python 3.11 or later.
- Wheels are built for Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (AMD64).
- A wheel has no runtime dependency.

| Platform | Package | State |
|---|---|---|
| Linux, macOS and Windows (Python 3.11 and later) | abi3 wheels | on PyPI |
| Other systems with a Rust toolchain (for example FreeBSD, riscv64 or ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t (Linux, macOS and Windows) | wheels for 3.14t | built by the release workflow, not on PyPI yet |

Use this import line in your programs:

```python
import pyrmatharchgeom as ag
```

Read the [install guide](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/python-notes.md).
To build from source, and for details of how the package works, read the [Python guide](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/python.md).

## Quick start

This program calculates a rafter length and a stair layout.
Rise 6 over run 12 gives a pitch (rise divided by run) of 0.5.
The stair inputs are the total rise, the largest riser and the tread, all in one length unit.

```python
import pyrmatharchgeom as ag

print(f"rafter: {ag.rafter_length(12.0, 0.5):.4f}")

stair = ag.stair_layout(108.0, 7.5, 11.0)
print(f"risers: {stair.risers}, riser: {stair.riser:.2f}, total run: {stair.total_run:.1f}")
```

```text
rafter: 13.4164
risers: 15, riser: 7.20, total run: 154.0
```

This program gives an invalid input.
The function raises an error, and the program prints its parts.

```python
import pyrmatharchgeom as ag

try:
    ag.rafter_length(12.0, -0.5)
except ag.InvalidInputError as error:
    print(f"error: {error.name}: {error.reason}")
```

```text
error: pitch: must be finite and not negative
```

## Functions

- Angles are in radians.
- A pitch or a slope is the ratio rise / run.
- Give all lengths in one unit that you select.
- In the tables, L means that length unit, L² its square (for areas) and L³ its cube (for volumes).
- Each function also has an `_f32` form, for example `rafter_length_f32`. It calculates in f32 and has the same arguments.
- A function that returns a result class gives a frozen dataclass. Read its fields by name, for example `stair.risers`.

- Roof pitch and rafters: [`pitch_angle`](#pitch_angle), [`pitch_from_angle`](#pitch_from_angle), [`slope_factor`](#slope_factor), [`rafter_length`](#rafter_length)
- Stairs: [`stair_layout`](#stair_layout), [`stair_check`](#stair_check), [`spiral_stair_layout`](#spiral_stair_layout), [`stair_design`](#stair_design), [`roof_areas`](#roof_areas)
- Ramps and slopes: [`ramp_layout`](#ramp_layout), [`ramp_check`](#ramp_check), [`curved_ramp_slopes`](#curved_ramp_slopes), [`resultant_slope`](#resultant_slope)
- Polygons and grids: [`polygon_props`](#polygon_props), [`polygon_volume_under_plane`](#polygon_volume_under_plane), [`polygon_with_holes_props`](#polygon_with_holes_props), [`grid_volume`](#grid_volume), [`truncated_prism_volume`](#truncated_prism_volume)
- Solid volumes: [`prismoidal_volume`](#prismoidal_volume), [`average_end_area_volume`](#average_end_area_volume), [`frustum_volume`](#frustum_volume), [`cone_frustum_volume`](#cone_frustum_volume), [`spherical_cap_volume`](#spherical_cap_volume)
- Roof surfaces and joins: [`hip_valley`](#hip_valley), [`hip_valley_at_corner`](#hip_valley_at_corner), [`roof_surface_area`](#roof_surface_area), [`gable_end_area`](#gable_end_area)
- Sun and window shade: [`shadow_angles`](#shadow_angles), [`overhang_shade`](#overhang_shade), [`overhang_projection`](#overhang_projection), [`fin_shade`](#fin_shade), [`finite_overhang_shade`](#finite_overhang_shade)
- Stair openings, framing and window grids: [`winder_tread`](#winder_tread), [`flight_clear_height`](#flight_clear_height), [`winder_clear_height`](#winder_clear_height), [`headroom_opening_start`](#headroom_opening_start), [`stair_landings`](#stair_landings), [`rafter_cuts`](#rafter_cuts), [`hip_roof_framing`](#hip_roof_framing), [`overhang_fins_shade`](#overhang_fins_shade), [`window_grid_shade`](#window_grid_shade)
- Circular arcs: [`arc_from_chord_rise`](#arc_from_chord_rise), [`arc_from_radius_angle`](#arc_from_radius_angle)

The result classes `StairCheck` and `RampCheck` have the field `all_ok`. It is a field, not a function.
The Rust number methods are inside the package and you do not call them.
The batch functions are in the Rust library only.
Not in this language: prismoidal_volume_batch, average_end_area_volume_batch, frustum_volume_batch, cone_frustum_volume_batch, spherical_cap_volume_batch, batch_kernel

Not in this language: StairCheck::all_ok, RampCheck::all_ok, Float::from_f64, Float::from_u32, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::hypot, Float::sin, Float::cos, Float::tan, Float::atan, Float::atan2, Float::floor, Float::ceil, Float::to_count, Float::is_nan, Float::is_finite

### `pitch_angle`

- **In plain words:** Tells you how steep a roof is as an angle. Use it when you know the height gained over a horizontal distance.

- **Call:** `def pitch_angle(rise: float, run: float) -> float`
- **f32 form:** `pitch_angle_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `rise` | `float` | L | height gained | nonnegative |
  | `run` | `float` | L | horizontal reach | positive |

- **Result:**

  Type `float`. Slope angle in radians.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or is outside its range. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(round(ag.pitch_angle(6.0, 12.0), 4))
```

```text
0.4636
```

- **Method:** Uses the two-input inverse tangent of rise and run.

### `pitch_from_angle`

- **In plain words:** Converts a roof angle to the height gained for each unit of horizontal distance. Use it when another tool gives you an angle.

- **Call:** `def pitch_from_angle(angle: float) -> float`
- **f32 form:** `pitch_from_angle_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `angle` | `float` | radians | slope above horizontal | at least 0 and less than pi/2 |

- **Result:**

  Type `float`. Pitch as a ratio with no unit.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): The angle is not finite or is outside its range. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(round(ag.pitch_from_angle(0.4636), 4))
```

```text
0.4999
```

- **Method:** Takes the tangent of the angle.

### `slope_factor`

- **In plain words:** Tells you how much longer a sloping line is than its horizontal reach. Use it to convert a horizontal length or area to one along the slope.

- **Call:** `def slope_factor(pitch: float) -> float`
- **f32 form:** `slope_factor_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `pitch` | `float` | ratio, no unit | rise per unit run | nonnegative |

- **Result:**

  Type `float`. Length multiplier with no unit.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): Pitch is not finite or is negative. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(round(ag.slope_factor(0.5), 4))
```

```text
1.118
```

- **Method:** Finds the length of a right triangle with sides one and pitch.

### `rafter_length`

- **In plain words:** Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. Add any overhang to the reach first. Make your own allowance for the ridge board.

- **Call:** `def rafter_length(run: float, pitch: float) -> float`
- **f32 form:** `rafter_length_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `run` | `float` | L | horizontal reach | positive |
  | `pitch` | `float` | ratio, no unit | roof steepness | nonnegative |

- **Result:**

  Type `float`. Length along the rafter (L).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or is outside its range. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(round(ag.rafter_length(12.0, 0.5), 4))
```

```text
13.4164
```

- **Method:** Multiplies the run by the slope factor.

### `stair_layout`

- **In plain words:** Splits a stair height into equal steps. Use it to find the number of steps and the floor space for a straight stair.

- **Call:** `def stair_layout(total_rise: float, max_riser: float, tread: float) -> StairLayout`
- **f32 form:** `stair_layout_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `total_rise` | `float` | L | floor-to-floor height | positive |
  | `max_riser` | `float` | L | your largest permitted step height | positive |
  | `tread` | `float` | L | depth of each tread | positive |

- **Result:**

  Type `StairLayout`. `StairLayout`: riser and tread counts; riser height, total horizontal run, nosing-line length and step sum (L); stair angle (radians). There is one fewer tread than risers. The upper floor is the last step.

  Fields of `StairLayout` (a frozen dataclass):

  - `risers` (`int`): number of risers.
  - `riser` (`float`): height of each riser (L).
  - `treads` (`int`): number of treads.
  - `total_run` (`float`): total horizontal run (L).
  - `angle` (`float`): stair angle (radians).
  - `nosing_line` (`float`): length of the nosing line (L).
  - `step_sum` (`float`): sum of one riser and one tread (L).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or is outside its range, more than 16,777,216 risers are needed. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(ag.stair_layout(108.0, 7.5, 11.0))
```

```text
StairLayout(risers=15, riser=7.2, treads=14, total_run=154.0, angle=0.5795639852933231, nosing_line=184.0560784109017, step_sum=25.4)
```

- **Method:** Rounds the required riser count up, then divides the height equally.

### `stair_design`

- **In plain words:** Gives a whole straight stair in one call: the steps, the three checks and where the floor opening can start. Use it when you want the complete answer and not several small results.

- **Call:** `def stair_design(total_rise: float, max_riser: float, tread: float, limits: StairLimits, opening_height: float, min_clear: float) -> StairDesign`
- **f32 form:** `stair_design_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `total_rise` | `float` | L | floor-to-floor height | positive |
  | `max_riser` | `float` | L | your largest permitted step height | positive |
  | `tread` | `float` | L | depth of each tread | positive |
  | `limits` | `StairLimits` | L | your riser, tread and step-sum limits | finite |
  | `opening_height` | `float` | L | height of the floor opening above the lower floor | positive |
  | `min_clear` | `float` | L | smallest clear height under the opening edge | positive |

  The inputs are plain numbers. A caller with measured inputs uses `stair_layout_u`.

- **Result:**

  Type `StairDesign`: the fields of `StairLayout`, the three checks, `all_ok` and `opening_start`.

  Fields of `StairDesign` (a frozen dataclass):

  - `risers` (`int`): number of risers.
  - `riser` (`float`): height of each riser (L).
  - `treads` (`int`): number of treads.
  - `total_run` (`float`): total horizontal run (L).
  - `angle` (`float`): stair angle (radians).
  - `nosing_line` (`float`): length of the nosing line (L).
  - `step_sum` (`float`): sum of one riser and one tread (L).
  - `riser_ok`, `tread_ok`, `step_sum_ok`, `all_ok` (`bool`): the checks against `limits`.
  - `opening_start` (`float | None`): smallest start of the opening (L), or `None` when it is absent.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or is outside its range. The message names the argument. Correct the input.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

limits = ag.StairLimits(150.0, 190.0, 250.0, 320.0, 590.0, 650.0)
print(ag.stair_design(2800.0, 175.0, 280.0, limits, 2500.0, 2000.0).risers)
```

```text
16
```

- **Method:** Calls the layout, the check and the opening start one after the other and joins the results.

### `roof_areas`

- **In plain words:** Gives the areas and the lengths of a gable or hip roof on a rectangle house in one call. Use it for takeoff of the roof surface, the eave, the ridge and the hips.

- **Call:** `def roof_areas(kind: RoofKind, length: float, width: float, pitch: float, overhang: float) -> RoofAreas`
- **f32 form:** `roof_areas_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `kind` | `RoofKind` | none | `RoofKind.GABLE` or `RoofKind.HIP` | one of the two |
  | `length` | `float` | L | house length | positive |
  | `width` | `float` | L | house width | positive |
  | `pitch` | `float` | ratio, no unit | rise over run | positive |
  | `overhang` | `float` | L | eave overhang | nonnegative |

  The inputs are plain numbers. A caller with measured inputs uses `roof_surface_area_u` and `gable_end_area_u`.

- **Result:**

  Type `RoofAreas` (a frozen dataclass) with `plan_area`, `roof_area`, `eave_length`, `ridge_length`, `rake_length`, `hip_length`, `gable_wall_area`, `rise` and `rafter_length`, all `float`. `rake_length` and `gable_wall_area` are 0 for a hip roof; `hip_length` is 0 for a gable roof.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or is outside its range. The message names the argument. Correct the input.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(ag.roof_areas(ag.RoofKind.GABLE, 10.0, 8.0, 0.5, 0.5).plan_area)
```

```text
99.0
```

- **Method:** Adds the overhang to the plan, then scales the plan area by the slope factor.

### `stair_check`

- **In plain words:** Checks a stair step against the limits you supply. Use it to see which of the height, depth and step-sum checks pass.

- **Call:** `def stair_check(riser: float, tread: float, limits: StairLimits) -> StairCheck`
- **f32 form:** `stair_check_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `riser` | `float` | L | step height | positive |
  | `tread` | `float` | L | step depth | positive |
  | `limits` | `StairLimits` | `StairLimits` | your six limits (see its fields) | all nonnegative with each minimum at most its maximum |

- **Result:**

  Type `StairCheck`. `StairCheck` with `riser_ok`, `tread_ok` and `step_sum_ok` flags. A value on a limit passes.

  Fields of `StairCheck` (a frozen dataclass):

  - `riser_ok` (`bool`): `True` when the riser is within its limits.
  - `tread_ok` (`bool`): `True` when the tread is within its limits.
  - `step_sum_ok` (`bool`): `True` when the step sum is within its limits.
  - `all_ok` (`bool`): `True` when all three checks pass.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input or limit is not finite or is outside its range, or a minimum exceeds its maximum. A failed comparison returns a false flag, not an error. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(ag.stair_check(7.2, 11.0, ag.StairLimits(5.0, 8.0, 9.0, 12.0, 16.0, 20.0)))
```

```text
StairCheck(riser_ok=True, tread_ok=True, step_sum_ok=False, all_ok=False)
```

- **Method:** Compares the riser, tread and step sum with inclusive limits.

### `spiral_stair_layout`

- **In plain words:** Splits a turning stair into equal steps. Use it to find tread sizes along the path where a person walks.

- **Call:** `def spiral_stair_layout(total_rise: float, max_riser: float, turn: float, walkline_radius: float) -> SpiralStairLayout`
- **f32 form:** `spiral_stair_layout_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `total_rise` | `float` | L | total height | positive |
  | `max_riser` | `float` | L | largest step height | positive |
  | `turn` | `float` | radians | total rotation | positive with no upper bound |
  | `walkline_radius` | `float` | L | distance from the centre to the walking path | positive |

- **Result:**

  Type `SpiralStairLayout`. `SpiralStairLayout`: riser and tread counts; riser height (L); tread angle (radians); tread length along the walkline (L); walkline slope angle (radians); height gained per full turn (L).

  Fields of `SpiralStairLayout` (a frozen dataclass):

  - `risers` (`int`): number of risers.
  - `riser` (`float`): height of each riser (L).
  - `treads` (`int`): number of treads.
  - `tread_angle` (`float`): angle of each tread (radians).
  - `walkline_tread` (`float`): tread length along the walkline (L).
  - `walkline_angle` (`float`): slope angle of the walkline (radians).
  - `rise_per_turn` (`float`): height gained in one full turn (L).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or positive, the count exceeds 16,777,216 risers, only one riser is needed. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import math

import pyrmatharchgeom as ag

print(ag.spiral_stair_layout(108.0, 7.5, math.tau, 30.0))
```

```text
SpiralStairLayout(risers=15, riser=7.2, treads=14, tread_angle=0.4487989505128276, walkline_tread=13.463968515384828, walkline_angle=0.4910678682590277, rise_per_turn=100.8)
```

- **Method:** Divides the height into equal risers and the turn among the treads.

### `ramp_layout`

- **In plain words:** Splits a ramp into equal sloping runs with level landings between them. Use it to find how much horizontal space the ramp needs.

- **Call:** `def ramp_layout(total_rise: float, max_slope: float, max_run_rise: float, landing: float) -> RampLayout`
- **f32 form:** `ramp_layout_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `total_rise` | `float` | L | total height | positive |
  | `max_slope` | `float` | ratio, no unit | your largest slope | positive |
  | `max_run_rise` | `float` | L | your largest height gain per run | positive |
  | `landing` | `float` | L | length of each intermediate landing | nonnegative |

- **Result:**

  Type `RampLayout`. `RampLayout`: run count; rise, horizontal length and sloping length per run (L); total horizontal length including intermediate landings (L); slope angle (radians). End landings are not included.

  Fields of `RampLayout` (a frozen dataclass):

  - `runs` (`int`): number of runs.
  - `run_rise` (`float`): height gain of each run (L).
  - `run_length` (`float`): horizontal length of each run (L).
  - `slope_length` (`float`): sloping length of each run (L).
  - `total_length` (`float`): total horizontal length with intermediate landings (L).
  - `angle` (`float`): slope angle (radians).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or is outside its range, more than 16,777,216 runs are needed. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(ag.ramp_layout(30.0, 0.1, 15.0, 60.0))
```

```text
RampLayout(runs=2, run_rise=15.0, run_length=150.0, slope_length=150.74813431681335, total_length=360.0, angle=0.09966865249116204)
```

- **Method:** Rounds the run count up and divides the rise equally at the supplied slope.

### `ramp_check`

- **In plain words:** Checks a ramp run against the slope and height limits you supply. Use it to see which limit a proposed run meets.

- **Call:** `def ramp_check(rise: float, run: float, max_slope: float, max_run_rise: float) -> RampCheck`
- **f32 form:** `ramp_check_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `rise` | `float` | L | run height gain | positive |
  | `run` | `float` | L | horizontal distance | positive |
  | `max_slope` | `float` | ratio, no unit | your largest slope | positive |
  | `max_run_rise` | `float` | L | your largest run height gain | positive |

- **Result:**

  Type `RampCheck`. `RampCheck` with `slope_ok` and `rise_ok` flags. A value on a limit passes.

  Fields of `RampCheck` (a frozen dataclass):

  - `slope_ok` (`bool`): `True` when the slope is within your limit.
  - `rise_ok` (`bool`): `True` when the height gain is within your limit.
  - `all_ok` (`bool`): `True` when both checks pass.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or positive. A failed comparison returns a false flag, not an error. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(ag.ramp_check(10.0, 100.0, 0.1, 15.0))
```

```text
RampCheck(slope_ok=True, rise_ok=True, all_ok=True)
```

- **Method:** Compares rise divided by run and rise with the supplied upper limits.

### `curved_ramp_slopes`

- **In plain words:** Tells you how steep a curved ramp is at its inner edge, centre and outer edge. Use it because the shorter inner path is steeper than the outer path.

- **Call:** `def curved_ramp_slopes(rise: float, turn: float, centre_radius: float, width: float) -> CurvedRampSlopes`
- **f32 form:** `curved_ramp_slopes_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `rise` | `float` | L | height gain | positive |
  | `turn` | `float` | radians | rotation along the ramp | positive with no upper bound |
  | `centre_radius` | `float` | L | radius of the centre path | positive |
  | `width` | `float` | L | ramp width | positive and less than twice the centre radius |

- **Result:**

  Type `CurvedRampSlopes`. `CurvedRampSlopes`: `inner`, `centre` and `outer` slopes (ratios, no unit), and sloping `centre_length` (L).

  Fields of `CurvedRampSlopes` (a frozen dataclass):

  - `inner` (`float`): slope on the inner edge (ratio, no unit).
  - `centre` (`float`): slope on the centre path (ratio, no unit).
  - `outer` (`float`): slope on the outer edge (ratio, no unit).
  - `centre_length` (`float`): sloping length of the centre path (L).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or is outside its range. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import math

import pyrmatharchgeom as ag

print(ag.curved_ramp_slopes(10.0, math.pi, 120.0, 48.0))
```

```text
CurvedRampSlopes(inner=0.033157279810811534, centre=0.026525823848649224, outer=0.02210485320720769, centre_length=377.1237242281195)
```

- **Method:** Divides rise by each horizontal arc length and finds the sloping centre length.

### `resultant_slope`

- **In plain words:** Combines steepness along a path with steepness across it. Use it to find the greatest slope on that surface.

- **Call:** `def resultant_slope(running: float, cross: float) -> float`
- **f32 form:** `resultant_slope_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `running` | `float` | ratio, no unit | slope along the path | - |
  | `cross` | `float` | ratio, no unit | slope across it | -; both finite, with either sign allowed |

- **Result:**

  Type `float`. Nonnegative combined slope (ratio, no unit).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(round(ag.resultant_slope(0.05, 0.02), 4))
```

```text
0.0539
```

- **Method:** Finds the length of a right triangle whose sides are the two slopes.

### `polygon_props`

- **In plain words:** Finds the area, edge length and balance point of a flat shape with straight sides. Use it for a floor outline or a site boundary.

- **Call:** `def polygon_props(vertices: Sequence[Sequence[float]]) -> PolygonProps`
- **f32 form:** `polygon_props_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `vertices` | `Sequence[Sequence[float]]` | pairs of x and y coordinates, L | at least three finite points in boundary order | with nonzero area. Either direction is allowed. Edges must not cross; the function does not check crossings |

- **Result:**

  Type `PolygonProps`. `PolygonProps`: positive `area` and `signed_area` (L²), `perimeter` (L), and centroid coordinates `cx`, `cy` (L). Counterclockwise order gives positive signed area.

  Fields of `PolygonProps` (a frozen dataclass):

  - `area` (`float`): area (L²).
  - `signed_area` (`float`): area with a sign for the boundary direction (L²).
  - `perimeter` (`float`): length of the boundary (L).
  - `cx` (`float`): x of the centroid (L).
  - `cy` (`float`): y of the centroid (L).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): There are fewer than three points, a coordinate is not finite, the calculated area is zero. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(ag.polygon_props([(0.0, 0.0), (10.0, 0.0), (10.0, 5.0), (0.0, 5.0)]))
```

```text
PolygonProps(area=50.0, signed_area=50.0, perimeter=30.0, cx=5.0, cy=2.5)
```

- **Method:** Adds edge contributions relative to the first vertex using the shoelace method.

### `polygon_volume_under_plane`

- **In plain words:** Finds how much space lies between a flat base shape and a sloping surface. Use it for a height that changes steadily across a site. Parts below zero height subtract from the volume.

- **Call:** `def polygon_volume_under_plane(vertices: Sequence[Sequence[float]], z0: float, gx: float, gy: float) -> float`
- **f32 form:** `polygon_volume_under_plane_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `vertices` | `Sequence[Sequence[float]]` | coordinate pairs, L | the same range as `polygon_props` | - |
  | `z0` | `float` | L | surface height at the coordinate origin | - |
  | `gx` | `float` | ratios, no unit | height changes per unit x and y distance | - |
  | `gy` | `float` | ratios, no unit | height changes per unit x and y distance | -; these three values must be finite and may have either sign |

- **Result:**

  Type `float`. Signed volume (L³).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): The boundary has fewer than three points, nonfinite coordinates or zero calculated area, another input is not finite. Crossings are not checked. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(
    round(
        ag.polygon_volume_under_plane(
            [(0.0, 0.0), (10.0, 0.0), (10.0, 5.0), (0.0, 5.0)], 2.0, 0.1, 0.0
        ),
        4,
    )
)
```

```text
125.0
```

- **Method:** Multiplies the polygon area by the plane height at its centroid.

### `polygon_with_holes_props`

- **In plain words:** Finds the usable area and balance point of a flat shape with openings. Use it for a floor with spaces to leave out. The edge length includes the edges of the openings.

- **Call:** `def polygon_with_holes_props(outer: Sequence[Sequence[float]], holes: Sequence[Sequence[Sequence[float]]]) -> PolygonProps`
- **f32 form:** `polygon_with_holes_props_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `outer` | `Sequence[Sequence[float]]` | coordinate pairs, L | the outer boundary | - |
  | `holes` | `Sequence[Sequence[Sequence[float]]]` | list of boundaries, coordinate pairs, L | possibly empty. Each boundary needs at least three finite points and nonzero area | in either direction. The remaining area must be positive. Supply holes inside the outer boundary with no overlap or crossing; containment and intersections are not checked |

- **Result:**

  Type `PolygonProps`. `PolygonProps`: net area and signed area (L²), total boundary perimeter (L), and net centroid coordinates (L). Signed area follows the outer boundary direction. The fields of `PolygonProps` are in the first section that uses it.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): A boundary has too few points, a coordinate is not finite, a boundary has zero area, the net area is not positive. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(
    ag.polygon_with_holes_props(
        [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)],
        [[(4.0, 4.0), (6.0, 4.0), (6.0, 6.0), (4.0, 6.0)]],
    )
)
```

```text
PolygonProps(area=96.0, signed_area=96.0, perimeter=48.0, cx=5.0, cy=5.0)
```

- **Method:** Subtracts hole areas and their area-weighted centre positions from the outer shape.

### `grid_volume`

- **In plain words:** Finds the volume above or below a chosen height from a grid of measured heights. Use it when site measurements are spaced equally in rows and columns. Heights below the chosen height subtract from the volume.

- **Call:** `def grid_volume(heights: Sequence[float], columns: int, dx: float, dy: float, datum: float) -> float`
- **f32 form:** `grid_volume_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `heights` | `Sequence[float]` | L | finite grid heights listed row by row | - |
  | `columns` | `int` | count | at least 2 | with an exact number of complete rows and at least 2 rows |
  | `dx` | `float` | L | positive column and row spacing | - |
  | `dy` | `float` | L | positive column and row spacing | - |
  | `datum` | `float` | L | finite reference height of either sign | - |

- **Result:**

  Type `float`. Signed volume (L³).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): Heights or datum are not finite, the grid shape is invalid, spacing is not finite or positive. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(round(ag.grid_volume([1.0, 2.0, 3.0, 4.0, 5.0, 6.0], 3, 2.0, 2.0, 0.0), 4))
```

```text
28.0
```

- **Method:** Adds each cell area times the mean of its four corner heights above the datum.

### `truncated_prism_volume`

- **In plain words:** Finds the volume over a triangular base with a height at each corner. Use it when a site surface is split into triangles. Negative heights subtract from the volume.

- **Call:** `def truncated_prism_volume(vertices: Sequence[Sequence[float]], heights: Sequence[float]) -> float`
- **f32 form:** `truncated_prism_volume_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `vertices` | `Sequence[Sequence[float]]` | exactly three x and y pairs, L | finite points forming a nonzero-area triangle | - |
  | `heights` | `Sequence[float]` | exactly three values, L | finite heights at the corresponding corners | with either sign allowed |

- **Result:**

  Type `float`. Signed volume (L³).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): A coordinate or height is not finite, the calculated triangle area is zero or NaN. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(round(ag.truncated_prism_volume([(0.0, 0.0), (4.0, 0.0), (0.0, 3.0)], [1.0, 2.0, 3.0]), 4))
```

```text
12.0
```

- **Method:** Multiplies the triangle area by the mean of its three corner heights.

### `prismoidal_volume`

- **In plain words:** Finds a solid's volume from slices at its two ends and middle. Use it when the middle size helps describe a changing shape.

- **Call:** `def prismoidal_volume(a1: float, am: float, a2: float, length: float) -> float`
- **f32 form:** `prismoidal_volume_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a1` | `float` | L² | first-end | middle and second-end cross-section areas, nonnegative |
  | `am` | `float` | L² | first-end | middle and second-end cross-section areas, nonnegative |
  | `a2` | `float` | L² | first-end | middle and second-end cross-section areas, nonnegative |
  | `length` | `float` | L | distance between ends | positive |

- **Result:**

  Type `float`. Volume (L³), exact for a prismoid.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or is outside its range. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(round(ag.prismoidal_volume(10.0, 14.0, 20.0, 6.0), 4))
```

```text
86.0
```

- **Method:** Uses the prismoidal weighted average of the end and middle areas.

### `average_end_area_volume`

- **In plain words:** Estimates volume from the areas at two ends. Use it when you have end measurements but no middle measurement.

- **Call:** `def average_end_area_volume(a1: float, a2: float, length: float) -> float`
- **f32 form:** `average_end_area_volume_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a1` | `float` | L² | end cross-section areas | nonnegative |
  | `a2` | `float` | L² | end cross-section areas | nonnegative |
  | `length` | `float` | L | distance between ends | positive |

- **Result:**

  Type `float`. Volume (L³), exact when cross-section area changes at a constant rate along the length.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or is outside its range. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(round(ag.average_end_area_volume(10.0, 20.0, 6.0), 4))
```

```text
90.0
```

- **Method:** Multiplies the mean of the end areas by the length.

### `frustum_volume`

- **In plain words:** Finds the volume of a pyramid with its tip cut off. Use it when the two parallel ends have the same shape at different sizes. One end may be a point.

- **Call:** `def frustum_volume(a1: float, a2: float, height: float) -> float`
- **f32 form:** `frustum_volume_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a1` | `float` | L² | areas of the similar parallel ends | nonnegative |
  | `a2` | `float` | L² | areas of the similar parallel ends | nonnegative |
  | `height` | `float` | L | perpendicular distance between ends | positive |

- **Result:**

  Type `float`. Volume (L³).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or is outside its range. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(round(ag.frustum_volume(100.0, 400.0, 6.0), 4))
```

```text
1400.0
```

- **Method:** Uses the pyramid-frustum formula with the geometric mean of the end areas.

### `cone_frustum_volume`

- **In plain words:** Finds the volume of a cone with its tip cut off. Use it for a solid with two circular parallel ends. One end may be a point.

- **Call:** `def cone_frustum_volume(r1: float, r2: float, height: float) -> float`
- **f32 form:** `cone_frustum_volume_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r1` | `float` | L | end radii | nonnegative |
  | `r2` | `float` | L | end radii | nonnegative |
  | `height` | `float` | L | perpendicular distance between ends | positive |

- **Result:**

  Type `float`. Volume (L³).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or is outside its range. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(round(ag.cone_frustum_volume(2.0, 4.0, 6.0), 4))
```

```text
175.9292
```

- **Method:** Uses the circular cone-frustum formula.

### `spherical_cap_volume`

- **In plain words:** Finds the volume of a rounded cap cut from a sphere. Use it when you know the sphere size and the cap height.

- **Call:** `def spherical_cap_volume(radius: float, height: float) -> float`
- **f32 form:** `spherical_cap_volume_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `radius` | `float` | L | sphere radius | positive |
  | `height` | `float` | L | distance from the cut plane to the cap top | from 0 through twice the radius, inclusive |

- **Result:**

  Type `float`. Volume (L³); zero height gives zero volume.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or is outside its range. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(round(ag.spherical_cap_volume(5.0, 2.0), 4))
```

```text
54.4543
```

- **Method:** Uses the spherical-cap formula.

### `hip_valley`

- **In plain words:** Finds the length and direction of a roof join above a right-angle corner. Use it for a hip or valley where two roof slopes meet.

- **Call:** `def hip_valley(rise: float, pitch_a: float, pitch_b: float) -> HipValley`
- **f32 form:** `hip_valley_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `rise` | `float` | L | height of the join | positive |
  | `pitch_a` | `float` | ratios, no unit | the two roof pitches | positive |
  | `pitch_b` | `float` | ratios, no unit | the two roof pitches | positive |

- **Result:**

  Type `HipValley`. `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

  Fields of `HipValley` (a frozen dataclass):

  - `plan_length` (`float`): length seen from above (L).
  - `length` (`float`): true length along the join (L).
  - `pitch` (`float`): pitch of the join (ratio, no unit).
  - `plan_angle` (`float`): plan angle from wall A (radians).
  - `dihedral` (`float`): angle between the two roof planes (radians).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or positive. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(ag.hip_valley(4.0, 0.5, 0.5))
```

```text
HipValley(plan_length=11.313708498984761, length=12.000000000000002, pitch=0.35355339059327373, plan_angle=0.7853981633974483, dihedral=0.6435011087932845)
```

- **Method:** Finds the intersection of two roof planes above a right-angle plan corner.

### `hip_valley_at_corner`

- **In plain words:** Finds a roof join above a corner that need not be a right angle. Use it for a hip or valley above an angled building corner.

- **Call:** `def hip_valley_at_corner(rise: float, pitch_a: float, pitch_b: float, corner: float) -> HipValley`
- **f32 form:** `hip_valley_at_corner_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `rise` | `float` | L | height of the join | positive |
  | `pitch_a` | `float` | ratios, no unit | roof pitches | positive |
  | `pitch_b` | `float` | ratios, no unit | roof pitches | positive |
  | `corner` | `float` | radians | interior plan corner angle | greater than 0 and less than pi |

- **Result:**

  Type `HipValley`. `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians). The fields of `HipValley` are in the first section that uses it.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or is outside its range. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import math

import pyrmatharchgeom as ag

print(ag.hip_valley_at_corner(4.0, 0.5, 0.75, math.pi / 2))
```

```text
HipValley(plan_length=9.614803401237305, length=10.413666234542205, pitch=0.41602514716892186, plan_angle=0.982793723247329, dihedral=0.7733970110987475)
```

- **Method:** Solves the roof-plane intersection at the supplied corner angle.

### `roof_surface_area`

- **In plain words:** Finds how much sloping roof surface covers a horizontal area. Use it to estimate the area of roofing material for one roof plane.

- **Call:** `def roof_surface_area(plan_area: float, pitch: float) -> float`
- **f32 form:** `roof_surface_area_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `plan_area` | `float` | L² | area seen from above | positive |
  | `pitch` | `float` | ratio, no unit | roof steepness | nonnegative |

- **Result:**

  Type `float`. Sloping surface area (L²).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or is outside its range. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(round(ag.roof_surface_area(1000.0, 0.5), 4))
```

```text
1118.034
```

- **Method:** Multiplies plan area by the slope factor.

### `gable_end_area`

- **In plain words:** Finds the triangular wall area below a roof with two equal slopes. Use it when you know the full roof width and steepness.

- **Call:** `def gable_end_area(span: float, pitch: float) -> float`
- **f32 form:** `gable_end_area_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `span` | `float` | L | full width between the roof supports | positive |
  | `pitch` | `float` | ratio, no unit | roof steepness | nonnegative |

- **Result:**

  Type `float`. Gable triangle area (L²).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or is outside its range. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(round(ag.gable_end_area(24.0, 0.5), 4))
```

```text
72.0
```

- **Method:** Uses the triangle area with the rise implied by half the span.

### `shadow_angles`

- **In plain words:** Tells you where the sun is relative to a wall. Use it before working out the shade from an overhang or fin. You supply the sun position.

- **Call:** `def shadow_angles(altitude: float, azimuth: float, wall_azimuth: float) -> ShadowAngles`
- **f32 form:** `shadow_angles_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `altitude` | `float` | radians | sun angle above the horizon | from -pi/2 through pi/2 |
  | `azimuth` | `float` | radians | sun direction | from -TAU through TAU |
  | `wall_azimuth` | `float` | radians | outward wall-normal direction in the same convention | from -TAU through TAU; all endpoints are included |

- **Result:**

  Type `ShadowAngles`. `ShadowAngles`: horizontal angle in (-pi, pi] and vertical angle (radians), plus `facing`, true when the sun is above the horizon and in front of the wall. Check the flag before using shade functions.

  Fields of `ShadowAngles` (a frozen dataclass):

  - `horizontal` (`float`): horizontal shadow angle (radians).
  - `vertical` (`float`): vertical shadow angle (radians).
  - `facing` (`bool`): `True` when the sun is above the horizon and in front of the wall.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or is outside its range. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(ag.shadow_angles(0.6, 0.3, 0.0))
```

```text
ShadowAngles(horizontal=0.3, vertical=0.6214638863392152, facing=True)
```

- **Method:** Wraps the direction difference and projects the sun direction onto the wall's vertical plane.

### `overhang_shade`

- **In plain words:** Finds the part of a window's height shaded by an overhang. Use it when the overhang extends far enough on both sides that its ends do not affect the shade.

- **Call:** `def overhang_shade(projection: float, gap: float, height: float, vertical_angle: float) -> float`
- **f32 form:** `overhang_shade_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `projection` | `float` | L | reach out from the wall | positive |
  | `gap` | `float` | L | vertical distance above the window | nonnegative |
  | `height` | `float` | L | window height | positive |
  | `vertical_angle` | `float` | radians | vertical shadow angle | at least 0 and less than pi/2 |

- **Result:**

  Type `float`. Shaded height fraction, from 0 through 1, with no unit.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or is outside its range. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(round(ag.overhang_shade(2.0, 0.5, 4.0, 0.8), 4))
```

```text
0.3898
```

- **Method:** Projects the overhang shadow down the wall and limits the covered height to the window.

### `overhang_projection`

- **In plain words:** Finds how far an overhang must reach to shade a chosen part of a window. Use it when you have a shade target for a given sun direction.

- **Call:** `def overhang_projection(gap: float, height: float, vertical_angle: float, fraction: float) -> float`
- **f32 form:** `overhang_projection_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gap` | `float` | L | vertical distance above the window | nonnegative |
  | `height` | `float` | L | window height | positive |
  | `vertical_angle` | `float` | radians | vertical shadow angle | greater than 0 and less than pi/2 |
  | `fraction` | `float` | no unit | wanted shaded height fraction | from 0 through 1, inclusive |

- **Result:**

  Type `float`. Required projection (L) for an overhang whose side ends do not affect shade.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or is outside its range. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(round(ag.overhang_projection(0.5, 4.0, 0.8, 0.5), 4))
```

```text
2.428
```

- **Method:** Divides the required shadow drop by the tangent of the vertical shadow angle.

### `fin_shade`

- **In plain words:** Finds the part of a window's width shaded by a side fin. Use it for a fin on the sun side that is tall enough for its top and bottom ends to have no effect.

- **Call:** `def fin_shade(projection: float, gap: float, width: float, horizontal_angle: float) -> float`
- **f32 form:** `fin_shade_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `projection` | `float` | L | reach out from the wall | positive |
  | `gap` | `float` | L | horizontal distance beside the window | nonnegative |
  | `width` | `float` | L | window width | positive |
  | `horizontal_angle` | `float` | radians | horizontal shadow angle | greater than -pi/2 and less than pi/2 |

- **Result:**

  Type `float`. Shaded width fraction, from 0 through 1, with no unit.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or is outside its range. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(round(ag.fin_shade(1.0, 0.5, 3.0, 0.4), 4))
```

```text
0.0
```

- **Method:** Projects the fin shadow across the wall and limits the covered width to the window.

### `finite_overhang_shade`

- **In plain words:** Finds the part of a window's area shaded by an overhang with a limited width. Use it when sunlight can pass around either end of the overhang.

- **Call:** `def finite_overhang_shade(overhang: FiniteOverhang, width: float, height: float, vertical_angle: float, horizontal_angle: float) -> float`
- **f32 form:** `finite_overhang_shade_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `overhang` | `FiniteOverhang` | `FiniteOverhang` | the overhang shape | with `projection` positive, `gap` nonnegative, and `left` and `right` nonnegative (all L) |
  | `width` | `float` | L | window sizes | positive |
  | `height` | `float` | L | window sizes | positive |
  | `vertical_angle` | `float` | radians | vertical shadow angle | at least 0 and less than pi/2 |
  | `horizontal_angle` | `float` | radians | horizontal shadow angle | greater than -pi/2 and less than pi/2. Positive angles use the right extension; negative angles use the left |

- **Result:**

  Type `float`. Shaded window area fraction, from 0 through 1, with no unit.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input or overhang field is not finite or is outside its range. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(round(ag.finite_overhang_shade(ag.FiniteOverhang(2.0, 0.5, 1.0, 1.0), 3.0, 4.0, 0.8, 0.2), 4))
```

```text
0.3898
```

- **Method:** Integrates the clipped shadow height across the window width.

### `arc_from_chord_rise`

- **In plain words:** Finds the circle size and curved length of an arch from its width and rise. Use it when you can measure the straight distance between the ends and the greatest height above that line.

- **Call:** `def arc_from_chord_rise(chord: float, rise: float) -> ArcSegment`
- **f32 form:** `arc_from_chord_rise_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `chord` | `float` | L | straight distance between arc ends | positive |
  | `rise` | `float` | L | greatest distance from chord to arc | positive. Rise may exceed half the chord for an arc larger than a semicircle |

- **Result:**

  Type `ArcSegment`. `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

  Fields of `ArcSegment` (a frozen dataclass):

  - `radius` (`float`): radius of the circle (L).
  - `angle` (`float`): central angle (radians).
  - `chord` (`float`): straight distance between the arc ends (L).
  - `rise` (`float`): greatest distance from chord to arc (L).
  - `arc_length` (`float`): length along the arc (L).
  - `area` (`float`): area of the circular segment (L²).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or positive. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(ag.arc_from_chord_rise(10.0, 2.0))
```

```text
ArcSegment(radius=7.25, angle=1.5220255084494596, chord=10.0, rise=2.0, arc_length=11.034684936258582, area=13.75073289393736)
```

- **Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

### `arc_from_radius_angle`

- **In plain words:** Finds the size of a circular arc when you know its circle radius and angle. Use it to find the curved length or the area between the arc and its straight chord.

- **Call:** `def arc_from_radius_angle(radius: float, angle: float) -> ArcSegment`
- **f32 form:** `arc_from_radius_angle_f32` has the same arguments and result. It rounds the inputs to f32 and calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `radius` | `float` | L | circle radius | positive |
  | `angle` | `float` | radians | central angle | greater than 0 and less than TAU |

- **Result:**

  Type `ArcSegment`. `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²). The fields of `ArcSegment` are in the first section that uses it.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or is outside its range. Correct the input: give finite numbers that meet the limits in the Inputs table.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for a `float`. Use smaller input values.

- **Example:**

```python
import pyrmatharchgeom as ag

print(ag.arc_from_radius_angle(5.0, 1.0))
```

```text
ArcSegment(radius=5.0, angle=1.0, chord=4.79425538604203, rise=0.6120871905481364, arc_length=5.0, area=1.9816126899012936)
```

- **Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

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

print(
    ag.window_grid_shade(
        ag.FiniteOverhang(1.0, 0.0, 0.0, 0.0),
        0.5,
        ag.WindowGrid(2.0, 3.0, 0.2, 0.2, 2, 1),
        0.5,
        0.2,
    )
)
```

```text
WindowGridShade(cells=(1.092604979687581, 1.3274569097538955), total=2.4200618894414765)
```

- **Method:** Applies the shared shade geometry at each window position.

## Errors

A failed calculation raises a subclass of `ArchGeomError`:

- `InvalidInputError`: an input is invalid. It is also a `ValueError`.
- `NotFiniteError`: a result is too large and overflows. It is also an `ArithmeticError`.
- `NullPointerError`: a required pointer in the C library is null.
- `PanicError`: the library caught a panic.
- `UnknownError`: this version does not know the error.

`LibraryNotFoundError` is an `OSError`.
The import raises it when the C library is missing.
Wrong arguments can also raise `TypeError`, `ValueError` or `OverflowError`.

Each `ArchGeomError` has these attributes:

- `status`: the status code of the C library.
- `kind` and `kind_name`: the number and the name of the error kind.
- `name`: the name of the input that failed.
- `reason`: the cause, in words.
- `position`: the zero-based place of the argument, or `None`.
- `expected`, `found`, `index`, `expected_value` and `found_value`: more detail. Each can be `None`.

Catch `InvalidInputError` to find bad input.
Catch `ValueError` to also catch other wrong arguments.

```python
import pyrmatharchgeom as ag

try:
    ag.rafter_length(-1.0, 0.5)
except ag.InvalidInputError as error:
    print(error.kind_name, error.name, error.reason, error.position, error.expected)
```

```text
invalid_input run must be finite and greater than 0 0 None
```

## Number types

Use the same function name for each input number type.
All `float` arguments use the existing double precision calculation with the same result bits.
All real arguments that are `numpy.float32` use the existing single precision form.
The package does not import numpy; import it yourself if you want that form.
The existing `_f32` names also remain available and return Python floats.

Integers and `fractions.Fraction` values select the ratio form where the table provides it.
Exact forms return a `Fraction`; rounded forms return the ordinary result type.
A float mixed with an integer or Fraction selects the plain form, after checking each integer.
An integer that cannot be represented exactly as a float raises an error in a rounded or mixed call.
Ratio inputs and exact results passed through C must fit its signed 64-bit numerator and denominator.
A zero denominator is rejected by `Fraction` before the call.
A boolean is refused as a real argument. Counts remain integers and result flags remain booleans.

```python
from fractions import Fraction
import pyrmatharchgeom as ag

print(ag.gable_end_area(8.0, 0.5))
print(ag.gable_end_area(8, 1))
print(ag.gable_end_area(8, Fraction(1, 2)))
```

```text
8.0
16
8
```

With numpy already imported, `ag.gable_end_area(numpy.float32(8), numpy.float32(0.5))`
returns `8.0`, the same as `ag.gable_end_area_f32(8.0, 0.5)`.

Bindings with list, array or structure inputs keep their existing plain and single precision forms.
They check integer conversion but do not promise exact list or structure arithmetic.
The ratio and integer forms are unavailable for `polygon_volume_under_plane`, `grid_volume`,
`finite_overhang_shade`, `overhang_fins_shade`, `stair_check` and `stair_design`:
the C binding has no ratio representation for their input arrays or records.
The table itself has no ratio or integer form for `polygon_props`, `polygon_with_holes_props`,
`truncated_prism_volume` or `window_grid_shade`.
The batch functions `prismoidal_volume_batch`, `average_end_area_volume_batch`, `frustum_volume_batch`,
`cone_frustum_volume_batch` and `spherical_cap_volume_batch`, and polygon buffer functions
`polygon_clip_half_plane`, `polygon_clip_convex`, `polygon_offset` and `polygon_triangulate`
have no Python forms because this binding exposes no caller-owned output buffer for them.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/validation-report.json) compares results of the Rust core with an mpmath reference at 60 digits.
It covers 24 of the 32 functions, with 731 f64 and 703 f32 test rows.
The largest error is 15.01 (f64) and 17.63 (f32), both for `shadow_angles`.
For the other functions in the report, the error is at most 1.582.
The unit is `EPSILON * scale` of each row.
These values are maxima over the test rows, not bounds for every input.
Counts and flags are exact.
Check every result that a design depends on.

## Release notes

### Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### Python 0.1.1 (2026-12-13)

- Install `pyrmatharchgeom` from PyPI to use the building geometry calculations in Python.
- Platform wheels use the native module first, with the ctypes interface as a fallback.
- Choose `f64` or `f32` calculations and receive named results and typed errors.

Read the full list in the [change log](https://github.com/ricemath/ricemath-arch-geom/blob/main/CHANGELOG.md).

## Measured inputs

Each in-scope function also takes a measured value (an object with `nominal` and `std_dev`) in place of a number. Here are the plain call and the measured call side by side, under the same name:

```python
import math
import pyrmatharchgeom as ag


class Measured:
    """A value with a standard deviation, as a sum of independent terms."""

    def __init__(self, nominal, terms):
        self.nominal = nominal
        self.terms = terms  # name -> (coefficient, std_dev of the base value)

    @classmethod
    def base(cls, nominal, std_dev, name):
        return cls(nominal, {name: (1.0, std_dev)})

    @property
    def std_dev(self):
        return math.sqrt(sum((c * s) ** 2 for c, s in self.terms.values()))

    def _mix(self, other, sign):
        terms = dict(self.terms)
        for key, (c, s) in other.terms.items():
            terms[key] = (terms.get(key, (0.0, s))[0] + sign * c, s)
        return Measured(self.nominal + sign * other.nominal, terms)

    def __sub__(self, other):
        if isinstance(other, Measured):
            return self._mix(other, -1.0)
        return Measured(self.nominal - other, self.terms)

    def __add__(self, other):
        if isinstance(other, Measured):
            return self._mix(other, 1.0)
        return Measured(self.nominal + other, self.terms)

    __radd__ = __add__

    def __rmul__(self, k):
        return Measured(k * self.nominal, {n: (k * c, s) for n, (c, s) in self.terms.items()})


plain = ag.pitch_angle(3.0, 12.0)
print(f"plain: {plain:.6f}")

rise = Measured.base(3.0, 0.1, "rise")
run = Measured.base(12.0, 0.2, "run")
angle = ag.pitch_angle(rise, run)
print(f"measured: {angle.nominal:.6f} std_dev={angle.std_dev:.6f}")
```

```text
plain: 0.244979
measured: 0.244979 std_dev=0.008769
```

The plain call and the measured call have the same name. Plain calls do not change: their results
have the same bits as before, and the measured code is not loaded for plain numbers. The in-scope
functions are listed in [uncertainty-scope.md](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/uncertainty-scope.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-arch-geom/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

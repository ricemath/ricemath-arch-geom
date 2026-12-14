# ricemath-arch-geom

**Languages:** [Rust](https://github.com/ricemath/ricemath-arch-geom/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-arch-geom/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-arch-geom/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-arch-geom/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#vb)

This library is a set of calculations for computer programs that work with building shapes.
It works out lengths, areas and volumes from numbers that you give.
Builders, designers and people who write calculation tools can use it.
For example, you can find the length of a sloping roof beam from its horizontal reach and roof steepness.
You can also find how much a roof shade covers a window.
You choose the units and the limits for each check.

This crate calculates the geometry of buildings: roof pitch and rafter length, stair and ramp
layouts, polygon area, volumes, sun shadow angles and circular arcs. It is for engineers,
architects and scientists who write Rust. The polygon functions use the shoelace formula, and the
volume functions use the prismoidal and frustum formulas. The crate is pure geometry. It holds no
limit, factor, table or clause of a building code or a design standard.

- Works with `f32` and `f64`.
- `no_std`: the `std` feature is optional.
- No allocation and no unsafe code.
- One dependency (`libm`), so results have the same bits on every platform.
- No fixed unit: give all lengths in one unit.

A check compares with the limits that you give. Check every result that a design depends on.

## Install

Run this command in your project:

```sh
cargo add ricemath-arch-geom
```

Or add this line to `Cargo.toml`:

```toml
[dependencies]
ricemath-arch-geom = "0.1"
```

- The crate is on crates.io. Release 0.1.0 is from 2026-12-07 and release 0.1.1 is from 2026-12-08.
- The minimum Rust version is 1.85.
- The crate works on every platform that Rust supports, because it is pure Rust.
- For `no_std`, turn off the default feature `std`:
  `ricemath-arch-geom = { version = "0.1", default-features = false }`.
- The import name is `ricemath_arch_geom`. Write `use ricemath_arch_geom::pitch_angle;` for example.

## Quick start

The first program calculates a roof pitch angle and a rafter length. The second program shows an error.

### Get a result

```rust
use ricemath_arch_geom::pitch::{pitch_angle, rafter_length};

fn main() {
    let angle = pitch_angle(6.0_f64, 12.0);
    let rafter = rafter_length(12.0_f64, 0.5);
    let result = (angle.map(f64::to_degrees), rafter);
    println!("{result:?}");
}
```

Printed result:

```text
(Ok(26.56505117707799), Ok(13.416407864998739))
```

### Show an error

```rust
use ricemath_arch_geom::pitch::rafter_length;

fn main() {
    let result = rafter_length(0.0_f64, 0.5);
    println!("{result:?}");
}
```

Printed result:

```text
Err(InvalidInput { name: "run", reason: "must be finite and greater than 0" })
```

## What you can calculate

- [Roof pitch angle, slope factor and rafter length](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/guide/roof-pitch-and-rafter-length.md)
- [Stair rise, run and tread layout, with the 2R + T step sum (Blondel)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/guide/stair-rise-run-and-tread-layout.md)
- [Ramp slope, run length and landings](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/guide/ramp-slope-and-landing-layout.md)
- [Polygon area, perimeter and centroid (shoelace formula), and volume under a sloped plane](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/guide/polygon-area-perimeter-and-centroid.md)
- [Volume of a prismoid, average end area, pyramid frustum, cone frustum and spherical cap](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/guide/volume-of-prismoid-frustum-and-spherical-cap.md)
- [Hip and valley length, roof surface area and gable end area](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/guide/hip-and-valley-length-and-roof-area.md)
- [Sun shadow angles, overhang shading and fin shading](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/guide/sun-shadow-angles-overhang-and-fin-shading.md)
- [Circular arc radius from chord and rise, arc length and segment area](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/guide/circular-arc-radius-from-chord-and-rise.md)

## Functions

The crate has no fixed unit. Give every length in one unit, written `L` below. Areas are `L^2`
and volumes are `L^3`. Angles are in radians (`rad`). A pitch or slope is the ratio rise / run (no
unit). Every geometry function returns `Result<_, Error>`. The index names the value inside `Ok`.
The geometry functions are in the modules `arc`, `pitch`, `polygon`, `ramp`, `roof`, `shade`,
`stair` and `volume`. The crate root also exports 24 of them and the result structs.
The root exports the `Error` type, the sealed `Float` trait and the `VERSION` string.

| Function | Returns | Main inputs | Note |
|---|---|---|---|
| [`pitch_angle`](#pitch_angle) | roof slope angle (rad) | rise (L), run (L) | `atan2(rise, run)`; rise >= 0, run > 0 |
| [`pitch_from_angle`](#pitch_from_angle) | pitch (ratio) | angle (rad) | `tan(angle)`; angle in [0, pi/2) |
| [`slope_factor`](#slope_factor) | slope factor (ratio) | pitch (ratio) | `sqrt(1 + p^2)`; pitch >= 0 |
| [`rafter_length`](#rafter_length) | common rafter length (L) | run (L), pitch (ratio) | overhang and ridge board are not included |
| [`stair_layout`](#stair_layout) | `StairLayout`: risers, treads (counts), riser, total run, nosing line, 2R + T (L), angle (rad) | total rise, largest riser, tread (L) | straight flight with equal risers; at most 2^24 risers |
| [`stair_check`](#stair_check) | `StairCheck`: riser, tread and 2R + T flags | riser, tread (L), `StairLimits` (L) | inclusive limits that you give |
| [`StairCheck::all_ok`](#staircheckall_ok) | see the section | see the section | Tells you whether all three stair checks pass |
| [`spiral_stair_layout`](#spiral_stair_layout) | see the section | see the section | Splits a turning stair into equal steps |
| [`ramp_layout`](#ramp_layout) | `RampLayout`: runs (count), run rise, run length, slope length, total length (L), angle (rad) | total rise (L), largest slope (ratio), largest run rise (L), landing (L) | equal runs, level landings between runs; at most 2^24 runs |
| [`ramp_check`](#ramp_check) | `RampCheck`: slope and rise flags | rise, run (L), largest slope (ratio), largest run rise (L) | a limit met exactly passes |
| [`RampCheck::all_ok`](#rampcheckall_ok) | see the section | see the section | Tells you whether both ramp checks pass |
| [`curved_ramp_slopes`](#curved_ramp_slopes) | see the section | see the section | Tells you how steep a curved ramp is at its inner edge, centre and outer edge |
| [`resultant_slope`](#resultant_slope) | see the section | see the section | Combines steepness along a path with steepness across it |
| [`polygon_props`](#polygon_props) | `PolygonProps`: area, signed area (L^2), perimeter, centroid x and y (L) | vertices `[x, y]` (L) | shoelace formula; simple polygon, either direction |
| [`polygon_volume_under_plane`](#polygon_volume_under_plane) | volume (L^3) | vertices (L), `z0` (L), `gx`, `gy` (ratio) | plane `z = z0 + gx x + gy y`; negative where the plane is below 0 |
| [`polygon_with_holes_props`](#polygon_with_holes_props) | see the section | see the section | Finds the usable area and balance point of a flat shape with openings |
| [`grid_volume`](#grid_volume) | see the section | see the section | Finds the volume above or below a chosen height from a grid of measured heights |
| [`truncated_prism_volume`](#truncated_prism_volume) | see the section | see the section | Finds the volume over a triangular base with a height at each corner |
| [`prismoidal_volume`](#prismoidal_volume) | volume (L^3) | end, mid and end areas (L^2), length (L) | prismoidal formula |
| [`average_end_area_volume`](#average_end_area_volume) | volume (L^3) | two end areas (L^2), length (L) | average end area method for earthwork |
| [`frustum_volume`](#frustum_volume) | volume (L^3) | two parallel areas (L^2), height (L) | pyramid frustum; one area 0 gives a pyramid |
| [`cone_frustum_volume`](#cone_frustum_volume) | volume (L^3) | two radii (L), height (L) | truncated cone; one radius 0 gives a cone |
| [`spherical_cap_volume`](#spherical_cap_volume) | volume (L^3) | sphere radius (L), cap height (L) | height in [0, 2 radius] |
| [`hip_valley`](#hip_valley) | `HipValley`: plan length, true length (L), pitch (ratio), plan angle, dihedral (rad) | rise (L), two pitches (ratio) | two roof planes over a square corner; dihedral is the angle between the plane normals |
| [`hip_valley_at_corner`](#hip_valley_at_corner) | see the section | see the section | Finds a roof join above a corner that need not be a right angle |
| [`roof_surface_area`](#roof_surface_area) | sloped roof area (L^2) | plan area (L^2), pitch (ratio) | plan area times the slope factor |
| [`gable_end_area`](#gable_end_area) | gable triangle area (L^2) | span (L), pitch (ratio) | symmetric roof |
| [`shadow_angles`](#shadow_angles) | `ShadowAngles`: horizontal and vertical shadow angle (rad), facing flag | sun altitude, sun azimuth, wall azimuth (rad) | you supply the sun position; the wall azimuth is of the outward normal |
| [`overhang_shade`](#overhang_shade) | shaded fraction of window height (0 to 1) | projection, gap, height (L), vertical shadow angle (rad) | infinitely long overhang |
| [`overhang_projection`](#overhang_projection) | overhang projection (L) | gap, height (L), vertical shadow angle (rad), fraction (0 to 1) | projection for a wanted shaded fraction |
| [`fin_shade`](#fin_shade) | shaded fraction of window width (0 to 1) | projection, gap, width (L), horizontal shadow angle (rad) | infinitely tall fin on the sun side |
| [`finite_overhang_shade`](#finite_overhang_shade) | see the section | see the section | Finds the part of a window's area shaded by an overhang with a limited width |
| [`arc_from_chord_rise`](#arc_from_chord_rise) | `ArcSegment`: radius, chord, rise, arc length (L), central angle (rad), segment area (L^2) | chord, rise (L) | minor and major arcs |
| [`arc_from_radius_angle`](#arc_from_radius_angle) | `ArcSegment`: the same six fields | radius (L), central angle (rad) | angle in (0, 2 pi) |

The `Float` methods are in the last sections: [`Float::from_f64`](#floatfrom_f64), [`Float::from_u32`](#floatfrom_u32), [`Float::to_f64`](#floatto_f64), [`Float::abs`](#floatabs), [`Float::min`](#floatmin), [`Float::max`](#floatmax), [`Float::sqrt`](#floatsqrt), [`Float::hypot`](#floathypot), [`Float::sin`](#floatsin), [`Float::cos`](#floatcos), [`Float::tan`](#floattan), [`Float::atan`](#floatatan), [`Float::atan2`](#floatatan2), [`Float::floor`](#floatfloor), [`Float::ceil`](#floatceil), [`Float::to_count`](#floatto_count), [`Float::is_nan`](#floatis_nan), [`Float::is_finite`](#floatis_finite).

### `pitch_angle`

**In plain words:** Tells you how steep a roof is as an angle. Use it when you know the height gained over a horizontal distance.

- **Call:**

```rust
// ricemath_arch_geom::pitch (also at the crate root)
pub fn pitch_angle<T: Float>(rise: T, run: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rise` | `T` | L | height gained | nonnegative |
| `run` | `T` | L | horizontal reach | positive |

- **Result:**

Type `Result<T, Error>`. Slope angle in radians.

- **Errors:**

An input is not finite or is outside its range.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::pitch::pitch_angle;
let result = pitch_angle(6.0_f64, 12.0);
println!("{result:?}");
```

Printed result:

```text
Ok(0.4636476090008061)
```

- **Method:** Uses the two-input inverse tangent of rise and run.

### `pitch_from_angle`

**In plain words:** Converts a roof angle to the height gained for each unit of horizontal distance. Use it when another tool gives you an angle.

- **Call:**

```rust
// ricemath_arch_geom::pitch (also at the crate root)
pub fn pitch_from_angle<T: Float>(angle: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `T` | radians | slope above horizontal | at least 0 and less than pi/2 |

- **Result:**

Type `Result<T, Error>`. Pitch as a ratio with no unit.

- **Errors:**

The angle is not finite or is outside its range, or the result overflows.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::pitch::pitch_from_angle;
let result = pitch_from_angle(0.5_f64);
println!("{result:?}");
```

Printed result:

```text
Ok(0.5463024898437905)
```

- **Method:** Takes the tangent of the angle.

### `slope_factor`

**In plain words:** Tells you how much longer a sloping line is than its horizontal reach. Use it to convert a horizontal length or area to one along the slope.

- **Call:**

```rust
// ricemath_arch_geom::pitch (also at the crate root)
pub fn slope_factor<T: Float>(pitch: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pitch` | `T` | ratio, no unit | rise per unit run | nonnegative |

- **Result:**

Type `Result<T, Error>`. Length multiplier with no unit.

- **Errors:**

Pitch is not finite or is negative, or the result overflows.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::pitch::slope_factor;
let result = slope_factor(0.75_f64);
println!("{result:?}");
```

Printed result:

```text
Ok(1.25)
```

- **Method:** Finds the length of a right triangle with sides one and pitch.

### `rafter_length`

**In plain words:** Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. Add any overhang to the reach first. Make your own allowance for the ridge board.

- **Call:**

```rust
// ricemath_arch_geom::pitch (also at the crate root)
pub fn rafter_length<T: Float>(run: T, pitch: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `run` | `T` | L | horizontal reach | positive |
| `pitch` | `T` | ratio, no unit | roof steepness | nonnegative |

- **Result:**

Type `Result<T, Error>`. Length along the rafter (L).

- **Errors:**

An input is not finite or is outside its range, or the length overflows.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::pitch::rafter_length;
let result = rafter_length(12.0_f64, 0.5);
println!("{result:?}");
```

Printed result:

```text
Ok(13.416407864998739)
```

- **Method:** Multiplies the run by the slope factor.

### `stair_layout`

**In plain words:** Splits a stair height into equal steps. Use it to find the number of steps and the floor space for a straight stair.

- **Call:**

```rust
// ricemath_arch_geom::stair (also at the crate root)
pub fn stair_layout<T: Float>(total_rise: T, max_riser: T, tread: T) -> Result<StairLayout<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `total_rise` | `T` | L | floor-to-floor height | positive |
| `max_riser` | `T` | L | your largest permitted step height | positive |
| `tread` | `T` | L | depth of each tread | positive |

- **Result:**

Type `Result<StairLayout<T>, Error>`. `StairLayout`: riser and tread counts; riser height, total horizontal run, nosing-line length and step sum (L); stair angle (radians). There is one fewer tread than risers. The upper floor is the last step.

Fields of `StairLayout`:

- `risers` (`u32`): Number of equal risers, including the rise to the upper floor.
- `riser` (`T`): Height of each riser.
- `treads` (`u32`): Number of treads, one fewer than the number of risers.
- `total_run` (`T`): Horizontal length of all treads.
- `angle` (`T`): Angle of the pitch line, in radians.
- `nosing_line` (`T`): Length along the nosings over the treads.
- `step_sum` (`T`): The value `2 * riser + tread`.

- **Errors:**

An input is not finite or is outside its range, more than 16,777,216 risers are needed, or a result overflows.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::stair::stair_layout;
let result = stair_layout(2800.0_f64, 175.0, 280.0);
println!("{result:?}");
```

Printed result:

```text
Ok(StairLayout { risers: 16, riser: 175.0, treads: 15, total_run: 4200.0, angle: 0.5585993153435624, nosing_line: 4952.8400943297165, step_sum: 630.0 })
```

- **Method:** Rounds the required riser count up, then divides the height equally.

### `stair_check`

**In plain words:** Checks a stair step against the limits you supply. Use it to see which of the height, depth and step-sum checks pass.

- **Call:**

```rust
// ricemath_arch_geom::stair (also at the crate root)
pub fn stair_check<T: Float>(riser: T, tread: T, limits: &StairLimits<T>) -> Result<StairCheck, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `riser` | `T` | L | step height | positive |
| `tread` | `T` | L | step depth | positive |
| `limits` | `&StairLimits<T>` | `StairLimits` | your `riser_min` | `riser_max`, `tread_min`, `tread_max`, `step_sum_min` and `step_sum_max` (L), all nonnegative with each minimum at most its maximum |

- **Result:**

Type `Result<StairCheck, Error>`. `StairCheck` with `riser_ok`, `tread_ok` and `step_sum_ok` flags. A value on a limit passes.

Fields of `StairLimits`:

- `riser_min` (`T`): Smallest permitted riser height.
- `riser_max` (`T`): Largest permitted riser height.
- `tread_min` (`T`): Smallest permitted tread length.
- `tread_max` (`T`): Largest permitted tread length.
- `step_sum_min` (`T`): Smallest permitted value of `2 * riser + tread`.
- `step_sum_max` (`T`): Largest permitted value of `2 * riser + tread`.

Fields of `StairCheck`:

- `riser_ok` (`bool`): Whether the riser lies in its supplied range.
- `tread_ok` (`bool`): Whether the tread lies in its supplied range.
- `step_sum_ok` (`bool`): Whether `2 * riser + tread` lies in its supplied range.

- **Errors:**

An input or limit is not finite or is outside its range, or a minimum exceeds its maximum. A failed comparison returns a false flag, not an error.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::stair::{StairLimits, stair_check};
let limits = StairLimits { riser_min: 100.0, riser_max: 180.0, tread_min: 250.0, tread_max: 350.0, step_sum_min: 600.0, step_sum_max: 650.0 };
let result = stair_check(175.0_f64, 280.0, &limits);
println!("{result:?}");
```

Printed result:

```text
Ok(StairCheck { riser_ok: true, tread_ok: true, step_sum_ok: true })
```

- **Method:** Compares the riser, tread and step sum with inclusive limits.

### `StairCheck::all_ok`

**In plain words:** Tells you whether all three stair checks pass. Use it when you need one answer for the whole step.

- **Call:**

```rust
// ricemath_arch_geom::stair (module path only)
pub fn all_ok(&self) -> bool
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | `StairCheck` | the three flags to combine; no unit or numeric range | none stated |

- **Result:**

Type `bool`. True if all three flags are true; otherwise false.

- **Errors:**

Never; every combination of flags is valid.

- **Example:**

```rust
use ricemath_arch_geom::stair::StairCheck;
let check = StairCheck { riser_ok: true, tread_ok: true, step_sum_ok: false };
let result = check.all_ok();
println!("{result:?}");
```

Printed result:

```text
false
```

- **Method:** Joins the three flags with logical AND.

### `spiral_stair_layout`

**In plain words:** Splits a turning stair into equal steps. Use it to find tread sizes along the path where a person walks.

- **Call:**

```rust
// ricemath_arch_geom::stair (module path only)
pub fn spiral_stair_layout<T: Float>(total_rise: T, max_riser: T, turn: T, walkline_radius: T) -> Result<SpiralStairLayout<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `total_rise` | `T` | L | total height | positive |
| `max_riser` | `T` | L | largest step height | positive |
| `turn` | `T` | radians | total rotation | positive with no upper bound |
| `walkline_radius` | `T` | L | distance from the centre to the walking path | positive |

- **Result:**

Type `Result<SpiralStairLayout<T>, Error>`. `SpiralStairLayout`: riser and tread counts; riser height (L); tread angle (radians); tread length along the walkline (L); walkline slope angle (radians); height gained per full turn (L).

Fields of `SpiralStairLayout`:

- `risers` (`u32`): Number of equal risers, including the rise to the upper floor.
- `riser` (`T`): Height of each riser.
- `treads` (`u32`): Number of treads, one fewer than the number of risers.
- `tread_angle` (`T`): Angle turned by each tread, in radians.
- `walkline_tread` (`T`): Arc length of one tread along the walkline.
- `walkline_angle` (`T`): Angle of the walkline chord over one tread, in radians.
- `rise_per_turn` (`T`): Height rise of one full turn, `riser * (TAU / tread_angle)`.

- **Errors:**

An input is not finite or positive, the count exceeds 16,777,216 risers, only one riser is needed, or a result overflows.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::stair::spiral_stair_layout;
let result = spiral_stair_layout(2800.0_f64, 175.0, core::f64::consts::TAU, 1000.0);
println!("{result:?}");
```

Printed result:

```text
Ok(SpiralStairLayout { risers: 16, riser: 175.0, treads: 15, tread_angle: 0.41887902047863906, walkline_tread: 418.87902047863906, walkline_angle: 0.3957408528355796, rise_per_turn: 2625.0 })
```

- **Method:** Divides the height into equal risers and the turn among the treads.

### `ramp_layout`

**In plain words:** Splits a ramp into equal sloping runs with level landings between them. Use it to find how much horizontal space the ramp needs.

- **Call:**

```rust
// ricemath_arch_geom::ramp (also at the crate root)
pub fn ramp_layout<T: Float>(total_rise: T, max_slope: T, max_run_rise: T, landing: T) -> Result<RampLayout<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `total_rise` | `T` | L | total height | positive |
| `max_slope` | `T` | ratio, no unit | your largest slope | positive |
| `max_run_rise` | `T` | L | your largest height gain per run | positive |
| `landing` | `T` | L | length of each intermediate landing | nonnegative |

- **Result:**

Type `Result<RampLayout<T>, Error>`. `RampLayout`: run count; rise, horizontal length and sloping length per run (L); total horizontal length including intermediate landings (L); slope angle (radians). End landings are not included.

Fields of `RampLayout`:

- `runs` (`u32`): The number of equal runs, `max(ceil(total_rise / max_run_rise), 1)`.
- `run_rise` (`T`): The rise of one run, `total_rise / runs`.
- `run_length` (`T`): The horizontal length of one run, `run_rise / max_slope`.
- `slope_length` (`T`): The length of one run along the slope, `hypot(run_length, run_rise)`.
- `total_length` (`T`): The horizontal length of the runs and of the landings between them.
- `angle` (`T`): The angle of the slope, in radians, `atan(max_slope)`.

- **Errors:**

An input is not finite or is outside its range, more than 16,777,216 runs are needed, or a result overflows.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::ramp::ramp_layout;
let result = ramp_layout(900.0_f64, 0.08, 300.0, 1500.0);
println!("{result:?}");
```

Printed result:

```text
Ok(RampLayout { runs: 3, run_rise: 300.0, run_length: 3750.0, slope_length: 3761.980861195336, total_length: 14250.0, angle: 0.07982998571223732 })
```

- **Method:** Rounds the run count up and divides the rise equally at the supplied slope.

### `ramp_check`

**In plain words:** Checks a ramp run against the slope and height limits you supply. Use it to see which limit a proposed run meets.

- **Call:**

```rust
// ricemath_arch_geom::ramp (also at the crate root)
pub fn ramp_check<T: Float>(rise: T, run: T, max_slope: T, max_run_rise: T) -> Result<RampCheck, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rise` | `T` | L | run height gain | positive |
| `run` | `T` | L | horizontal distance | positive |
| `max_slope` | `T` | ratio, no unit | your largest slope | positive |
| `max_run_rise` | `T` | L | your largest run height gain | positive |

- **Result:**

Type `Result<RampCheck, Error>`. `RampCheck` with `slope_ok` and `rise_ok` flags. A value on a limit passes.

Fields of `RampCheck`:

- `slope_ok` (`bool`): `rise / run <= max_slope`.
- `rise_ok` (`bool`): `rise <= max_run_rise`.

- **Errors:**

An input is not finite or positive. A failed comparison returns a false flag, not an error.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::ramp::ramp_check;
let result = ramp_check(300.0_f64, 3000.0, 0.1, 400.0);
println!("{result:?}");
```

Printed result:

```text
Ok(RampCheck { slope_ok: true, rise_ok: true })
```

- **Method:** Compares rise divided by run and rise with the supplied upper limits.

### `RampCheck::all_ok`

**In plain words:** Tells you whether both ramp checks pass. Use it when you need one answer for a ramp run.

- **Call:**

```rust
// ricemath_arch_geom::ramp (module path only)
pub fn all_ok(&self) -> bool
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | `RampCheck` | the two flags to combine; no unit or numeric range | none stated |

- **Result:**

Type `bool`. True if both flags are true; otherwise false.

- **Errors:**

Never; every combination of flags is valid.

- **Example:**

```rust
use ricemath_arch_geom::ramp::RampCheck;
let check = RampCheck { slope_ok: true, rise_ok: false };
let result = check.all_ok();
println!("{result:?}");
```

Printed result:

```text
false
```

- **Method:** Joins the two flags with logical AND.

### `curved_ramp_slopes`

**In plain words:** Tells you how steep a curved ramp is at its inner edge, centre and outer edge. Use it because the shorter inner path is steeper than the outer path.

- **Call:**

```rust
// ricemath_arch_geom::ramp (module path only)
pub fn curved_ramp_slopes<T: Float>(rise: T, turn: T, centre_radius: T, width: T) -> Result<CurvedRampSlopes<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rise` | `T` | L | height gain | positive |
| `turn` | `T` | radians | rotation along the ramp | positive with no upper bound |
| `centre_radius` | `T` | L | radius of the centre path | positive |
| `width` | `T` | L | ramp width | positive and less than twice the centre radius |

- **Result:**

Type `Result<CurvedRampSlopes<T>, Error>`. `CurvedRampSlopes`: `inner`, `centre` and `outer` slopes (ratios, no unit), and sloping `centre_length` (L).

Fields of `CurvedRampSlopes`:

- `inner` (`T`): Running slope at the inner edge.
- `centre` (`T`): Running slope at the centreline.
- `outer` (`T`): Running slope at the outer edge.
- `centre_length` (`T`): Helix length along the centreline.

- **Errors:**

An input is not finite or is outside its range, or a result overflows.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::ramp::curved_ramp_slopes;
let result = curved_ramp_slopes(600.0_f64, core::f64::consts::FRAC_PI_2, 5000.0, 1200.0);
println!("{result:?}");
```

Printed result:

```text
Ok(CurvedRampSlopes { inner: 0.08681178714103382, centre: 0.07639437268410976, outer: 0.068209261325098, centre_length: 7876.866604609252 })
```

- **Method:** Divides rise by each horizontal arc length and finds the sloping centre length.

### `resultant_slope`

**In plain words:** Combines steepness along a path with steepness across it. Use it to find the greatest slope on that surface.

- **Call:**

```rust
// ricemath_arch_geom::ramp (module path only)
pub fn resultant_slope<T: Float>(running: T, cross: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `running` | `T` | ratio, no unit | slope along the path | none stated |
| `cross` | `T` | ratio, no unit | slope across it; both finite | with either sign allowed |

- **Result:**

Type `Result<T, Error>`. Nonnegative combined slope (ratio, no unit).

- **Errors:**

An input is not finite or the result overflows.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::ramp::resultant_slope;
let result = resultant_slope(0.05_f64, 0.02);
println!("{result:?}");
```

Printed result:

```text
Ok(0.05385164807134504)
```

- **Method:** Finds the length of a right triangle whose sides are the two slopes.

### `polygon_props`

**In plain words:** Finds the area, edge length and balance point of a flat shape with straight sides. Use it for a floor outline or a site boundary.

- **Call:**

```rust
// ricemath_arch_geom::polygon (also at the crate root)
pub fn polygon_props<T: Float>(vertices: &[[T; 2]]) -> Result<PolygonProps<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vertices` | `&[[T; 2]]` | pairs of x and y coordinates, L | at least three finite points in boundary order | with nonzero area. Either direction is allowed. Edges must not cross; the function does not check crossings |

- **Result:**

Type `Result<PolygonProps<T>, Error>`. `PolygonProps`: positive `area` and `signed_area` (L²), `perimeter` (L), and centroid coordinates `cx`, `cy` (L). Counterclockwise order gives positive signed area.

Fields of `PolygonProps`:

- `area` (`T`): Absolute area. It does not depend on the direction of the vertices.
- `signed_area` (`T`): Signed area: positive counterclockwise, negative clockwise.
- `perimeter` (`T`): Sum of the edge lengths.
- `cx` (`T`): The x coordinate of the centroid.
- `cy` (`T`): The y coordinate of the centroid.

- **Errors:**

There are fewer than three points, a coordinate is not finite, the calculated area is zero, or a result is not finite.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::polygon::polygon_props;
let room = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
let result = polygon_props(&room);
println!("{result:?}");
```

Printed result:

```text
Ok(PolygonProps { area: 12.0, signed_area: 12.0, perimeter: 14.0, cx: 2.0, cy: 1.5 })
```

- **Method:** Adds edge contributions relative to the first vertex using the shoelace method.

### `polygon_volume_under_plane`

**In plain words:** Finds how much space lies between a flat base shape and a sloping surface. Use it for a height that changes steadily across a site. Parts below zero height subtract from the volume.

- **Call:**

```rust
// ricemath_arch_geom::polygon (also at the crate root)
pub fn polygon_volume_under_plane<T: Float>(vertices: &[[T; 2]], z0: T, gx: T, gy: T) -> Result<T, Error>
```

- **Inputs:**

`vertices` (coordinate pairs, L), the same range as `polygon_props`; `z0` (L), surface height at the coordinate origin; `gx`, `gy` (ratios, no unit), height changes per unit x and y distance; these three values must be finite and may have either sign.

- **Result:**

Type `Result<T, Error>`. Signed volume (L³).

- **Errors:**

The boundary has fewer than three points, nonfinite coordinates or zero calculated area, another input is not finite, or the volume is not finite. Crossings are not checked.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::polygon::polygon_volume_under_plane;
let room = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
let result = polygon_volume_under_plane(&room, 1.0, 0.1, 0.0);
println!("{result:?}");
```

Printed result:

```text
Ok(14.399999999999999)
```

- **Method:** Multiplies the polygon area by the plane height at its centroid.

### `polygon_with_holes_props`

**In plain words:** Finds the usable area and balance point of a flat shape with openings. Use it for a floor with spaces to leave out. The edge length includes the edges of the openings.

- **Call:**

```rust
// ricemath_arch_geom::polygon (module path only)
pub fn polygon_with_holes_props<T: Float>(outer: &[[T; 2]], holes: &[&[[T; 2]]]) -> Result<PolygonProps<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `outer` | `&[[T; 2]]` | coordinate pairs, L | the outer boundary | none stated |
| `holes` | `&[&[[T; 2]]]` | list of boundaries, coordinate pairs, L | possibly empty. Each boundary needs at least three finite points and nonzero area | in either direction. The remaining area must be positive. Supply holes inside the outer boundary with no overlap or crossing; containment and intersections are not checked |

- **Result:**

Type `Result<PolygonProps<T>, Error>`. `PolygonProps`: net area and signed area (L²), total boundary perimeter (L), and net centroid coordinates (L). Signed area follows the outer boundary direction.

- **Errors:**

A boundary has too few points, a coordinate is not finite, a boundary has zero area, the net area is not positive, or a checked calculation is not finite.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::polygon::polygon_with_holes_props;
let outer = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
let hole: &[[f64; 2]] = &[[1.0, 1.0], [2.0, 1.0], [2.0, 2.0], [1.0, 2.0]];
let result = polygon_with_holes_props(&outer, &[hole]);
println!("{result:?}");
```

Printed result:

```text
Ok(PolygonProps { area: 11.0, signed_area: 11.0, perimeter: 18.0, cx: 2.0454545454545454, cy: 1.5 })
```

- **Method:** Subtracts hole areas and their area-weighted centre positions from the outer shape.

### `grid_volume`

**In plain words:** Finds the volume above or below a chosen height from a grid of measured heights. Use it when site measurements are spaced equally in rows and columns. Heights below the chosen height subtract from the volume.

- **Call:**

```rust
// ricemath_arch_geom::volume (module path only)
pub fn grid_volume<T: Float>(heights: &[T], columns: usize, dx: T, dy: T, datum: T) -> Result<T, Error>
```

- **Inputs:**

`heights` (L), finite grid heights listed row by row; `columns` (count), at least 2, with an exact number of complete rows and at least 2 rows; `dx`, `dy` (L), positive column and row spacing; `datum` (L), finite reference height of either sign.

- **Result:**

Type `Result<T, Error>`. Signed volume (L³).

- **Errors:**

Heights or datum are not finite, the grid shape is invalid, spacing is not finite or positive, or the volume is not finite.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::volume::grid_volume;
let result = grid_volume(&[1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0], 3, 1.0, 1.0, 0.0);
println!("{result:?}");
```

Printed result:

```text
Ok(7.0)
```

- **Method:** Adds each cell area times the mean of its four corner heights above the datum.

### `truncated_prism_volume`

**In plain words:** Finds the volume over a triangular base with a height at each corner. Use it when a site surface is split into triangles. Negative heights subtract from the volume.

- **Call:**

```rust
// ricemath_arch_geom::volume (module path only)
pub fn truncated_prism_volume<T: Float>(vertices: &[[T; 2]; 3], heights: [T; 3]) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vertices` | `&[[T; 2]; 3]` | exactly three x and y pairs, L | finite points forming a nonzero-area triangle | none stated |
| `heights` | `[T; 3]` | exactly three values, L | finite heights at the corresponding corners | with either sign allowed |

- **Result:**

Type `Result<T, Error>`. Signed volume (L³).

- **Errors:**

A coordinate or height is not finite, the calculated triangle area is zero or NaN, or the volume is not finite.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::volume::truncated_prism_volume;
let result = truncated_prism_volume(&[[0.0_f64, 0.0], [4.0, 0.0], [0.0, 3.0]], [1.0, 2.0, 3.0]);
println!("{result:?}");
```

Printed result:

```text
Ok(12.0)
```

- **Method:** Multiplies the triangle area by the mean of its three corner heights.

### `prismoidal_volume`

**In plain words:** Finds a solid's volume from slices at its two ends and middle. Use it when the middle size helps describe a changing shape.

- **Call:**

```rust
// ricemath_arch_geom::volume (also at the crate root)
pub fn prismoidal_volume<T: Float>(a1: T, am: T, a2: T, length: T) -> Result<T, Error>
```

- **Inputs:**

`a1`, `am`, `a2` (L²), first-end, middle and second-end cross-section areas, nonnegative; `length` (L), distance between ends, positive.

- **Result:**

Type `Result<T, Error>`. Volume (L³), exact for a prismoid.

- **Errors:**

An input is not finite or is outside its range, or the volume is not finite.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::volume::prismoidal_volume;
let result = prismoidal_volume(4.0_f64, 4.0, 4.0, 3.0);
println!("{result:?}");
```

Printed result:

```text
Ok(12.0)
```

- **Method:** Uses the prismoidal weighted average of the end and middle areas.

### `average_end_area_volume`

**In plain words:** Estimates volume from the areas at two ends. Use it when you have end measurements but no middle measurement.

- **Call:**

```rust
// ricemath_arch_geom::volume (also at the crate root)
pub fn average_end_area_volume<T: Float>(a1: T, a2: T, length: T) -> Result<T, Error>
```

- **Inputs:**

`a1`, `a2` (L²), end cross-section areas, nonnegative; `length` (L), distance between ends, positive.

- **Result:**

Type `Result<T, Error>`. Volume (L³), exact when cross-section area changes at a constant rate along the length.

- **Errors:**

An input is not finite or is outside its range, or the volume is not finite.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::volume::average_end_area_volume;
let result = average_end_area_volume(10.0_f64, 16.0, 20.0);
println!("{result:?}");
```

Printed result:

```text
Ok(260.0)
```

- **Method:** Multiplies the mean of the end areas by the length.

### `frustum_volume`

**In plain words:** Finds the volume of a pyramid with its tip cut off. Use it when the two parallel ends have the same shape at different sizes. One end may be a point.

- **Call:**

```rust
// ricemath_arch_geom::volume (also at the crate root)
pub fn frustum_volume<T: Float>(a1: T, a2: T, height: T) -> Result<T, Error>
```

- **Inputs:**

`a1`, `a2` (L²), areas of the similar parallel ends, nonnegative; `height` (L), perpendicular distance between ends, positive.

- **Result:**

Type `Result<T, Error>`. Volume (L³).

- **Errors:**

An input is not finite or is outside its range, or the volume is not finite.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::volume::frustum_volume;
let result = frustum_volume(16.0_f64, 4.0, 3.0);
println!("{result:?}");
```

Printed result:

```text
Ok(28.0)
```

- **Method:** Uses the pyramid-frustum formula with the geometric mean of the end areas.

### `cone_frustum_volume`

**In plain words:** Finds the volume of a cone with its tip cut off. Use it for a solid with two circular parallel ends. One end may be a point.

- **Call:**

```rust
// ricemath_arch_geom::volume (also at the crate root)
pub fn cone_frustum_volume<T: Float>(r1: T, r2: T, height: T) -> Result<T, Error>
```

- **Inputs:**

`r1`, `r2` (L), end radii, nonnegative; `height` (L), perpendicular distance between ends, positive.

- **Result:**

Type `Result<T, Error>`. Volume (L³).

- **Errors:**

An input is not finite or is outside its range, or the volume is not finite.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::volume::cone_frustum_volume;
let result = cone_frustum_volume(2.0_f64, 0.0, 6.0);
println!("{result:?}");
```

Printed result:

```text
Ok(25.132741228718345)
```

- **Method:** Uses the circular cone-frustum formula.

### `spherical_cap_volume`

**In plain words:** Finds the volume of a rounded cap cut from a sphere. Use it when you know the sphere size and the cap height.

- **Call:**

```rust
// ricemath_arch_geom::volume (also at the crate root)
pub fn spherical_cap_volume<T: Float>(radius: T, height: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `radius` | `T` | L | sphere radius | positive |
| `height` | `T` | L | distance from the cut plane to the cap top | from 0 through twice the radius, inclusive |

- **Result:**

Type `Result<T, Error>`. Volume (L³); zero height gives zero volume.

- **Errors:**

An input is not finite or is outside its range, or the volume is not finite.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::volume::spherical_cap_volume;
let result = spherical_cap_volume(1.0_f64, 1.0);
println!("{result:?}");
```

Printed result:

```text
Ok(2.0943951023931957)
```

- **Method:** Uses the spherical-cap formula.

### `hip_valley`

**In plain words:** Finds the length and direction of a roof join above a right-angle corner. Use it for a hip or valley where two roof slopes meet.

- **Call:**

```rust
// ricemath_arch_geom::roof (also at the crate root)
pub fn hip_valley<T: Float>(rise: T, pitch_a: T, pitch_b: T) -> Result<HipValley<T>, Error>
```

- **Inputs:**

`rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), the two roof pitches, positive.

- **Result:**

Type `Result<HipValley<T>, Error>`. `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

Fields of `HipValley`:

- `plan_length` (`T`): The length of the intersection line in plan.
- `length` (`T`): The true length `hypot(plan_length, rise)`.
- `pitch` (`T`): The pitch of the line, `rise / plan_length`.
- `plan_angle` (`T`): The plan angle from wall A, in radians.
- `dihedral` (`T`): The angle between the plane normals, in radians.

- **Errors:**

An input is not finite or positive, or a result is not finite.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::roof::hip_valley;
let result = hip_valley(3.0_f64, 0.5, 0.5);
println!("{result:?}");
```

Printed result:

```text
Ok(HipValley { plan_length: 8.48528137423857, length: 9.0, pitch: 0.3535533905932738, plan_angle: 0.7853981633974483, dihedral: 0.6435011087932845 })
```

- **Method:** Finds the intersection of two roof planes above a right-angle plan corner.

### `hip_valley_at_corner`

**In plain words:** Finds a roof join above a corner that need not be a right angle. Use it for a hip or valley above an angled building corner.

- **Call:**

```rust
// ricemath_arch_geom::roof (module path only)
pub fn hip_valley_at_corner<T: Float>(rise: T, pitch_a: T, pitch_b: T, corner: T) -> Result<HipValley<T>, Error>
```

- **Inputs:**

`rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), roof pitches, positive; `corner` (radians), interior plan corner angle, greater than 0 and less than pi.

- **Result:**

Type `Result<HipValley<T>, Error>`. `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

- **Errors:**

An input is not finite or is outside its range, or a checked calculation is not finite.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::roof::hip_valley_at_corner;
let result = hip_valley_at_corner(3.0_f64, 0.5, 0.5, core::f64::consts::FRAC_PI_2);
println!("{result:?}");
```

Printed result:

```text
Ok(HipValley { plan_length: 8.48528137423857, length: 9.0, pitch: 0.3535533905932738, plan_angle: 0.7853981633974483, dihedral: 0.6435011087932845 })
```

- **Method:** Solves the roof-plane intersection at the supplied corner angle.

### `roof_surface_area`

**In plain words:** Finds how much sloping roof surface covers a horizontal area. Use it to estimate the area of roofing material for one roof plane.

- **Call:**

```rust
// ricemath_arch_geom::roof (also at the crate root)
pub fn roof_surface_area<T: Float>(plan_area: T, pitch: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plan_area` | `T` | L² | area seen from above | positive |
| `pitch` | `T` | ratio, no unit | roof steepness | nonnegative |

- **Result:**

Type `Result<T, Error>`. Sloping surface area (L²).

- **Errors:**

An input is not finite or is outside its range, or the area is not finite.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::roof::roof_surface_area;
let result = roof_surface_area(12.0_f64, 0.75);
println!("{result:?}");
```

Printed result:

```text
Ok(15.0)
```

- **Method:** Multiplies plan area by the slope factor.

### `gable_end_area`

**In plain words:** Finds the triangular wall area below a roof with two equal slopes. Use it when you know the full roof width and steepness.

- **Call:**

```rust
// ricemath_arch_geom::roof (also at the crate root)
pub fn gable_end_area<T: Float>(span: T, pitch: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `T` | L | full width between the roof supports | positive |
| `pitch` | `T` | ratio, no unit | roof steepness | nonnegative |

- **Result:**

Type `Result<T, Error>`. Gable triangle area (L²).

- **Errors:**

An input is not finite or is outside its range, or the area is not finite.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::roof::gable_end_area;
let result = gable_end_area(8.0_f64, 0.5);
println!("{result:?}");
```

Printed result:

```text
Ok(8.0)
```

- **Method:** Uses the triangle area with the rise implied by half the span.

### `shadow_angles`

**In plain words:** Tells you where the sun is relative to a wall. Use it before working out the shade from an overhang or fin. You supply the sun position.

- **Call:**

```rust
// ricemath_arch_geom::shade (also at the crate root)
pub fn shadow_angles<T: Float>(altitude: T, azimuth: T, wall_azimuth: T) -> Result<ShadowAngles<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | `T` | radians | sun angle above the horizon | from -pi/2 through pi/2 |
| `azimuth` | `T` | radians | sun direction | from -TAU through TAU |
| `wall_azimuth` | `T` | radians | outward wall-normal direction in the same convention | from -TAU through TAU; all endpoints are included |

- **Result:**

Type `Result<ShadowAngles<T>, Error>`. `ShadowAngles`: horizontal angle in (-pi, pi] and vertical angle (radians), plus `facing`, true when the sun is above the horizon and in front of the wall. Check the flag before using shade functions.

Fields of `ShadowAngles`:

- `horizontal` (`T`): Azimuth difference in radians, reduced to `(-pi, pi]`.
- `vertical` (`T`): Profile angle in radians, from the ray projected normal to the wall.
- `facing` (`bool`): True when the sun is above the horizon and in front of the wall.

- **Errors:**

An input is not finite or is outside its range, or a result is not finite.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::shade::shadow_angles;
let result = shadow_angles(core::f64::consts::FRAC_PI_4, 0.0, 0.0);
println!("{result:?}");
```

Printed result:

```text
Ok(ShadowAngles { horizontal: 0.0, vertical: 0.7853981633974483, facing: true })
```

- **Method:** Wraps the direction difference and projects the sun direction onto the wall's vertical plane.

### `overhang_shade`

**In plain words:** Finds the part of a window's height shaded by an overhang. Use it when the overhang extends far enough on both sides that its ends do not affect the shade.

- **Call:**

```rust
// ricemath_arch_geom::shade (also at the crate root)
pub fn overhang_shade<T: Float>(projection: T, gap: T, height: T, vertical_angle: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `projection` | `T` | L | reach out from the wall | positive |
| `gap` | `T` | L | vertical distance above the window | nonnegative |
| `height` | `T` | L | window height | positive |
| `vertical_angle` | `T` | radians | vertical shadow angle | at least 0 and less than pi/2 |

- **Result:**

Type `Result<T, Error>`. Shaded height fraction, from 0 through 1, with no unit.

- **Errors:**

An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::shade::overhang_shade;
let result = overhang_shade(1.0_f64, 0.0, 2.0, core::f64::consts::FRAC_PI_4);
println!("{result:?}");
```

Printed result:

```text
Ok(0.49999999999999994)
```

- **Method:** Projects the overhang shadow down the wall and limits the covered height to the window.

### `overhang_projection`

**In plain words:** Finds how far an overhang must reach to shade a chosen part of a window. Use it when you have a shade target for a given sun direction.

- **Call:**

```rust
// ricemath_arch_geom::shade (also at the crate root)
pub fn overhang_projection<T: Float>(gap: T, height: T, vertical_angle: T, fraction: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gap` | `T` | L | vertical distance above the window | nonnegative |
| `height` | `T` | L | window height | positive |
| `vertical_angle` | `T` | radians | vertical shadow angle | greater than 0 and less than pi/2 |
| `fraction` | `T` | no unit | wanted shaded height fraction | from 0 through 1, inclusive |

- **Result:**

Type `Result<T, Error>`. Required projection (L) for an overhang whose side ends do not affect shade.

- **Errors:**

An input is not finite or is outside its range, or the projection is not finite.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::shade::overhang_projection;
let result = overhang_projection(0.0_f64, 2.0, core::f64::consts::FRAC_PI_4, 0.5);
println!("{result:?}");
```

Printed result:

```text
Ok(1.0000000000000002)
```

- **Method:** Divides the required shadow drop by the tangent of the vertical shadow angle.

### `fin_shade`

**In plain words:** Finds the part of a window's width shaded by a side fin. Use it for a fin on the sun side that is tall enough for its top and bottom ends to have no effect.

- **Call:**

```rust
// ricemath_arch_geom::shade (also at the crate root)
pub fn fin_shade<T: Float>(projection: T, gap: T, width: T, horizontal_angle: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `projection` | `T` | L | reach out from the wall | positive |
| `gap` | `T` | L | horizontal distance beside the window | nonnegative |
| `width` | `T` | L | window width | positive |
| `horizontal_angle` | `T` | radians | horizontal shadow angle | greater than -pi/2 and less than pi/2 |

- **Result:**

Type `Result<T, Error>`. Shaded width fraction, from 0 through 1, with no unit.

- **Errors:**

An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::shade::fin_shade;
let result = fin_shade(1.0_f64, 0.0, 2.0, -core::f64::consts::FRAC_PI_4);
println!("{result:?}");
```

Printed result:

```text
Ok(0.49999999999999994)
```

- **Method:** Projects the fin shadow across the wall and limits the covered width to the window.

### `finite_overhang_shade`

**In plain words:** Finds the part of a window's area shaded by an overhang with a limited width. Use it when sunlight can pass around either end of the overhang.

- **Call:**

```rust
// ricemath_arch_geom::shade (module path only)
pub fn finite_overhang_shade<T: Float>(overhang: &FiniteOverhang<T>, width: T, height: T, vertical_angle: T, horizontal_angle: T) -> Result<T, Error>
```

- **Inputs:**

`overhang` (`FiniteOverhang`): `projection` (L), positive reach from the wall; `gap` (L), nonnegative height above the window; `left`, `right` (L), nonnegative extensions past the window edges. `width`, `height` (L), window sizes, positive; `vertical_angle` (radians), at least 0 and less than pi/2; `horizontal_angle` (radians), greater than -pi/2 and less than pi/2. Positive horizontal angles use the right extension; negative angles use the left.

- **Result:**

Type `Result<T, Error>`. Shaded window area fraction, from 0 through 1, with no unit.

Fields of `FiniteOverhang`:

- `projection` (`T`): Depth outward from the wall, strictly positive.
- `gap` (`T`): Vertical distance above the window, nonnegative.
- `left` (`T`): Extension past the left window edge, nonnegative.
- `right` (`T`): Extension past the right window edge, nonnegative.

- **Errors:**

An input or overhang field is not finite or is outside its range, or a checked calculation is not finite.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::shade::{FiniteOverhang, finite_overhang_shade};
let overhang = FiniteOverhang { projection: 1.0_f64, gap: 0.0, left: 0.5, right: 0.5 };
let result = finite_overhang_shade(&overhang, 2.0, 2.0, core::f64::consts::FRAC_PI_4, 0.0);
println!("{result:?}");
```

Printed result:

```text
Ok(0.49999999999999994)
```

- **Method:** Integrates the clipped shadow height across the window width.

### `arc_from_chord_rise`

**In plain words:** Finds the circle size and curved length of an arch from its width and rise. Use it when you can measure the straight distance between the ends and the greatest height above that line.

- **Call:**

```rust
// ricemath_arch_geom::arc (also at the crate root)
pub fn arc_from_chord_rise<T: Float>(chord: T, rise: T) -> Result<ArcSegment<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `chord` | `T` | L | straight distance between arc ends | positive |
| `rise` | `T` | L | greatest distance from chord to arc | positive. Rise may exceed half the chord for an arc larger than a semicircle |

- **Result:**

Type `Result<ArcSegment<T>, Error>`. `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

Fields of `ArcSegment`:

- `radius` (`T`): Radius of the circle, in the caller's length unit; finite and > 0. Example: 1.25 for a chord 2 and rise 0.5.
- `angle` (`T`): Central angle of the arc, in radians, in `(0, 2 pi)`. Example: `pi` for a half circle.
- `chord` (`T`): Straight distance between the arc's ends, in the length unit; >= 0. Example: 2 for a half circle of radius 1.
- `rise` (`T`): Largest distance from the chord to the arc, in the length unit; >= 0. Example: 1 for a half circle of radius 1.
- `arc_length` (`T`): Length along the arc, in the length unit; `radius * angle`. Example: `pi` for a half circle of radius 1.
- `area` (`T`): Area between the chord and the arc, in the length unit squared; >= 0. Example: `pi / 2` for a half circle of radius 1.

- **Errors:**

An input is not finite or positive, or a result is not finite.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::arc::arc_from_chord_rise;
let result = arc_from_chord_rise(2.0_f64, 1.0);
println!("{result:?}");
```

Printed result:

```text
Ok(ArcSegment { radius: 1.0, angle: 3.141592653589793, chord: 2.0, rise: 1.0, arc_length: 3.141592653589793, area: 1.5707963267948966 })
```

- **Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

### `arc_from_radius_angle`

**In plain words:** Finds the size of a circular arc when you know its circle radius and angle. Use it to find the curved length or the area between the arc and its straight chord.

- **Call:**

```rust
// ricemath_arch_geom::arc (also at the crate root)
pub fn arc_from_radius_angle<T: Float>(radius: T, angle: T) -> Result<ArcSegment<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `radius` | `T` | L | circle radius | positive |
| `angle` | `T` | radians | central angle | greater than 0 and less than TAU |

- **Result:**

Type `Result<ArcSegment<T>, Error>`. `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

- **Errors:**

An input is not finite or is outside its range, or a result is not finite.

To correct it, change the input that the error names (`name` in `Error::InvalidInput`), or use smaller values or `f64` for `Error::NotFinite`.

- **Example:**

```rust
use ricemath_arch_geom::arc::arc_from_radius_angle;
let result = arc_from_radius_angle(1.0_f64, core::f64::consts::PI);
println!("{result:?}");
```

Printed result:

```text
Ok(ArcSegment { radius: 1.0, angle: 3.141592653589793, chord: 2.0, rise: 0.9999999999999998, arc_length: 3.141592653589793, area: 1.5707963267948966 })
```

- **Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

### `Float::from_f64`

**In plain words:** Converts a 64-bit number to the number type used by your calculation. Use it to supply a constant in shared f32 and f64 code.

- **Call:**

```rust
fn from_f64(v: f64) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `f64` | same unit as the result | any f64 value | including infinity and NaN |

- **Result:**

Type `Self`. Nearest value in the chosen type; narrowing to f32 can round or overflow.

- **Errors:**

Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;
let result = <f32 as Float>::from_f64(0.1);
println!("{result:?}");
```

Printed result:

```text
0.1
```

- **Method:** Uses the conversion with rounding to the nearest value and ties to an even last bit.

### `Float::from_u32`

**In plain words:** Converts a whole-number count to the number type used by your calculation. Use it when a count must take part in a length or area calculation.

- **Call:**

```rust
fn from_u32(v: u32) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `u32` | count, no unit | any u32 from 0 through 4,294,967,295 | none stated |

- **Result:**

Type `Self`. Count as the chosen floating-point type; large counts can round in f32.

- **Errors:**

Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;
let result = <f64 as Float>::from_u32(7);
println!("{result:?}");
```

Printed result:

```text
7.0
```

- **Method:** Converts the unsigned integer to the chosen number type.

### `Float::to_f64`

**In plain words:** Converts a number to a 64-bit number. Use it when the next tool needs f64.

- **Call:**

```rust
fn to_f64(self) -> f64;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | same unit as the result | any f32 or f64 value | including infinity and NaN |

- **Result:**

Type `f64`. The value as f64, exact for finite inputs.

- **Errors:**

Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;
let result = Float::to_f64(0.5_f32);
println!("{result:?}");
```

Printed result:

```text
0.5
```

- **Method:** Widens f32 to f64 or keeps an f64 value.

### `Float::abs`

**In plain words:** Removes the sign from a number. Use it when you need a distance without a direction.

- **Call:**

```rust
fn abs(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | any unit | any value | including infinity and NaN |

- **Result:**

Type `Self`. Magnitude in the same unit; NaN stays NaN.

- **Errors:**

Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;
let result = Float::abs(-2.5_f64);
println!("{result:?}");
```

Printed result:

```text
2.5
```

- **Method:** Clears the sign bit.

### `Float::min`

**In plain words:** Chooses the smaller of two numbers. Use it to cap a value at an upper bound.

- **Call:**

```rust
fn min(self, other: Self) -> Self;
```

- **Inputs:**

`self`, `other` (matching units), any values, including infinity and NaN.

- **Result:**

Type `Self`. The smaller value in the same unit; returns `other` when `self` is NaN, and `self` when only `other` is NaN.

- **Errors:**

Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;
let result = Float::min(2.0_f64, 3.0);
println!("{result:?}");
```

Printed result:

```text
2.0
```

- **Method:** Uses the number type’s minimum operation.

### `Float::max`

**In plain words:** Chooses the larger of two numbers. Use it to keep a value above a lower bound.

- **Call:**

```rust
fn max(self, other: Self) -> Self;
```

- **Inputs:**

`self`, `other` (matching units), any values, including infinity and NaN.

- **Result:**

Type `Self`. The larger value in the same unit; returns `other` when `self` is NaN, and `self` when only `other` is NaN.

- **Errors:**

Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;
let result = Float::max(2.0_f64, 3.0);
println!("{result:?}");
```

Printed result:

```text
3.0
```

- **Method:** Uses the number type’s maximum operation.

### `Float::sqrt`

**In plain words:** Finds the side length of a square from its area. Use it when you need a square root in code that accepts either number type.

- **Call:**

```rust
fn sqrt(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | for example L² | any value; nonnegative values give real roots | none stated |

- **Result:**

Type `Self`. Square root (for example L); negative inputs give NaN, while positive infinity stays infinity.

- **Errors:**

Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;
let result = Float::sqrt(2.0_f64);
println!("{result:?}");
```

Printed result:

```text
1.4142135623730951
```

- **Method:** Calls the libm square-root function for the chosen type.

### `Float::hypot`

**In plain words:** Finds the straight distance across a right-angle corner. Use it for a diagonal when you know the two side lengths.

- **Call:**

```rust
fn hypot(self, y: Self) -> Self;
```

- **Inputs:**

`self`, `y` (matching units), any values; signs do not change the distance.

- **Result:**

Type `Self`. Nonnegative diagonal length in the input unit; it can be infinite or NaN.

- **Errors:**

Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;
let result = Float::hypot(3.0_f64, 4.0);
println!("{result:?}");
```

Printed result:

```text
5.0
```

- **Method:** Calls libm to find the diagonal without directly squaring the inputs.

### `Float::sin`

**In plain words:** Finds the vertical part of a unit-length line at a given angle. Use it to project a length in angle calculations.

- **Call:**

```rust
fn sin(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | radians | any value; finite angles give values from -1 through 1 | none stated |

- **Result:**

Type `Self`. Sine (ratio, no unit); infinity or NaN gives NaN.

- **Errors:**

Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;
let result = Float::sin(core::f64::consts::FRAC_PI_2);
println!("{result:?}");
```

Printed result:

```text
1.0
```

- **Method:** Calls the libm sine function for the chosen type.

### `Float::cos`

**In plain words:** Finds the horizontal part of a unit-length line at a given angle. Use it to project a length in angle calculations.

- **Call:**

```rust
fn cos(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | radians | any value; finite angles give values from -1 through 1 | none stated |

- **Result:**

Type `Self`. Cosine (ratio, no unit); infinity or NaN gives NaN.

- **Errors:**

Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;
let result = Float::cos(0.0_f64);
println!("{result:?}");
```

Printed result:

```text
1.0
```

- **Method:** Calls the libm cosine function for the chosen type.

### `Float::tan`

**In plain words:** Converts an angle to a signed slope. Use it in angle calculations that need rise per unit run.

- **Call:**

```rust
fn tan(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | radians | any value; the method does not restrict the angle | none stated |

- **Result:**

Type `Self`. Tangent (ratio, no unit); it can be very large near odd quarter turns, and nonfinite inputs give NaN.

- **Errors:**

Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;
let result = Float::tan(core::f64::consts::FRAC_PI_4);
println!("{result:?}");
```

Printed result:

```text
0.9999999999999999
```

- **Method:** Calls the libm tangent function for the chosen type.

### `Float::atan`

**In plain words:** Converts a signed slope to an angle. Use it when the horizontal direction is positive.

- **Call:**

```rust
fn atan(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | ratio, no unit | any value | including infinity and NaN |

- **Result:**

Type `Self`. Angle in radians from -pi/2 through pi/2; infinite slopes reach the endpoints, and NaN stays NaN.

- **Errors:**

Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;
let result = Float::atan(1.0_f64);
println!("{result:?}");
```

Printed result:

```text
0.7853981633974483
```

- **Method:** Calls the libm inverse-tangent function for the chosen type.

### `Float::atan2`

**In plain words:** Finds the direction of a point from its horizontal and vertical position. Use it when the point can lie on either side of the origin.

- **Call:**

```rust
fn atan2(self, x: Self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | vertical coordinate | `x` (horizontal coordinate) | matching units; any values are accepted |

- **Result:**

Type `Self`. Direction in radians from -pi through pi; NaN coordinates give NaN.

- **Errors:**

Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;
let result = Float::atan2(1.0_f64, 1.0);
println!("{result:?}");
```

Printed result:

```text
0.7853981633974483
```

- **Method:** Calls libm’s two-input inverse tangent with self as the vertical coordinate.

### `Float::floor`

**In plain words:** Rounds a number down to a whole number. Use it to find the whole amount that fits without exceeding a value.

- **Call:**

```rust
fn floor(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | any unit | any value | including infinity and NaN |

- **Result:**

Type `Self`. Largest whole value no greater than the input, in the same type and unit; infinity and NaN pass through.

- **Errors:**

Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;
let result = Float::floor(2.7_f64);
println!("{result:?}");
```

Printed result:

```text
2.0
```

- **Method:** Calls the libm floor function for the chosen type.

### `Float::ceil`

**In plain words:** Rounds a number up to a whole number. Use it to find how many equal parts you need to cover a total.

- **Call:**

```rust
fn ceil(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | any unit | any value | including infinity and NaN |

- **Result:**

Type `Self`. Smallest whole value no less than the input, in the same type and unit; infinity and NaN pass through.

- **Errors:**

Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;
let result = Float::ceil(2.1_f64);
println!("{result:?}");
```

Printed result:

```text
3.0
```

- **Method:** Calls the libm ceiling function for the chosen type.

### `Float::to_count`

**In plain words:** Turns a whole-valued number into a checked count. Use it for step and run counts that both number types can store exactly.

- **Call:**

```rust
fn to_count(self) -> Option<u32>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | count, no unit | any value; conversion succeeds only for whole numbers from 0 through 16,777,216 | none stated |

- **Result:**

Type `Option<u32>`. `Some(u32)` for a valid count, otherwise `None`.

- **Errors:**

Never returns an Error; a value outside the count range returns `None`.

- **Example:**

```rust
use ricemath_arch_geom::Float;
let result = Float::to_count(12.0_f64);
println!("{result:?}");
```

Printed result:

```text
Some(12)
```

- **Method:** Checks the range and the absence of a fractional part before conversion.

### `Float::is_nan`

**In plain words:** Tells you whether a number means that no numeric answer exists. Use it to detect NaN before you use a result.

- **Call:**

```rust
fn is_nan(self) -> bool;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | any unit | any value | including infinity and NaN |

- **Result:**

Type `bool`. True for NaN; false for every other value.

- **Errors:**

Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;
let result = Float::is_nan(f64::NAN);
println!("{result:?}");
```

Printed result:

```text
true
```

- **Method:** Uses the number type’s NaN test.

### `Float::is_finite`

**In plain words:** Tells you whether a number has a finite value. Use it to reject infinity and NaN.

- **Call:**

```rust
fn is_finite(self) -> bool;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | any unit | any value | including infinity and NaN |

- **Result:**

Type `bool`. True for finite values; false for infinity and NaN.

- **Errors:**

Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;
let result = Float::is_finite(f64::INFINITY);
println!("{result:?}");
```

Printed result:

```text
false
```

- **Method:** Uses the number type’s finite-value test. --- **[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library. Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-APACHE), at your option. <!-- user-page -->

## Errors

`Error::InvalidInput { name, reason }` means that an input is NaN, infinite or out of its range.
The crate checks the inputs first. `name` is the first input that fails. For a polygon outline,
`name` is `"vertices"` (fewer than 3 vertices, a value that is not finite, or zero area). A stair
or ramp count above 2^24 gives `"max_riser"` or `"max_run_rise"`. `Error::NotFinite` means that
the inputs are valid but a result overflows the type. `Error` is `#[non_exhaustive]`. The crate
does not find a self-crossing polygon.

## Number types

Each function takes `f32` or `f64` through the sealed `Float` trait. Only these two types
implement it. This example uses both and shows both kinds of error:

```rust
use ricemath_arch_geom::{Error, rafter_length, slope_factor};

let bad = rafter_length(0.0_f64, 0.5);
assert!(matches!(bad, Err(Error::InvalidInput { name: "run", .. })));
assert_eq!(rafter_length(1e30_f32, 1e10), Err(Error::NotFinite));
let factor = slope_factor(0.75_f32).unwrap();
assert!((factor - 1.25).abs() <= 2.0 * f32::EPSILON);
```

All transcendental math goes through `libm`, so results are bit-identical on every platform.

## Accuracy

The crate was compared with an independent calculation at 60 digits (the Python library mpmath).
A second, coarse comparison used numpy in 64-bit floats, and property tests checked rules that
must always hold.

- [`docs/validation-report.json`](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/validation-report.json) covers 24 functions with 731 `f64`
  and 703 `f32` test cases.
- The largest error against the 60-digit calculation is 15.01 (`f64`) and 17.63 (`f32`), both for
  `shadow_angles`. For the other functions it is at most 1.582. The unit is `EPSILON * scale` of
  each test case.
- These values are maxima over the test cases, not bounds for every input. Counts and flags are
  exact.

## Sources

The methods are textbook geometry and trigonometry. They are: the shoelace formula for polygons,
the prismoidal, frustum and cap formulas for volumes, the inverse tangent for pitch, plane
equations for hips and valleys, and the chord and rise relation for arcs. The Rust code was
written new from this mathematics. No text of a book or a program was read or copied.
The libraries mpmath and numpy gave reference values only. Their source was not read.
No limit, factor or clause of a building code is in this crate.
[PROVENANCE.md](https://github.com/ricemath/ricemath-arch-geom/blob/main/PROVENANCE.md) gives the details and the table of cited sources.
The file [NOTICE](https://github.com/ricemath/ricemath-arch-geom/blob/main/NOTICE) names the third-party material.

## Release notes

### Rust 0.1.1 — 2026-12-08

- Release 0.1.1 provides the building geometry calculations for `f32` and `f64`.
- The C interface provides calls in both number types and caller-owned error details.
  Build from a checkout with the steps in [the C guide](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/c-api.md).
- Go, Perl, MATLAB and Octave, and Excel support is available in this repository.
  Build from a checkout with the [Go](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/go.md), [Perl](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/perl.md),
  [MATLAB and Octave](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/matlab.md), or [Excel](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel.md) guide.
  Go has no released package yet, so `go get` is not available.

### Rust 0.1.0 — 2026-12-07

- First Rust release of `ricemath-arch-geom`.
- Find roof pitch angles, slope factors and common rafter lengths.
- Lay out straight stairs with equal step heights.
  Check step height, tread depth and step sum against limits you supply.
- Lay out equal ramp runs with level landings between them.
  Check slope and rise against limits you supply.
- Find polygon area, perimeter and balance point, or volume below a sloping plane.
- Find volumes from end and middle areas, or from cone, pyramid and sphere dimensions.
- Find hip and valley lengths above a right-angle corner, roof surface area and gable area.
- Find sun shadow angles, window shade from overhangs and fins, and required overhang reach.
- Find circular arc size from chord and rise, or from radius and angle.
- Choose `f32` or `f64` numbers and your own length unit.
  Angles use radians. The library supplies no building or design limits.
- Use the library without memory allocation.
  Disable default features for `no_std` use; `libm` is the only dependency.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-arch-geom/blob/main/CHANGELOG.md).

## Help

If something is wrong or unclear, open an issue at
[the issues page](https://github.com/ricemath/ricemath-arch-geom/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

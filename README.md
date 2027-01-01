# ricemath-arch-geom

**Languages:** [Rust](https://github.com/ricemath/ricemath-arch-geom/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-arch-geom/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-arch-geom/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-arch-geom/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-arch-geom/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-arch-geom/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-arch-geom/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-arch-geom/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-arch-geom/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-arch-geom/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-arch-geom/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-arch-geom/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-arch-geom/blob/main/cobol/README.md)

This library is a set of calculations for computer programs that work with building shapes.
It works out lengths, areas and volumes from numbers that you give.
Builders, designers and people who write calculation tools can use it.
For example, you can find the length of a sloping roof beam from its horizontal reach and roof steepness.
You can also find how much a roof shade covers a window.
You choose the units and the limits for each check.

- Works with `f32` and `f64`.
- `no_std`: the `std` feature is optional.
- No allocation. The default build forbids unsafe code.
- Two dependencies: `libm`, for the elementary functions, and `ricemath-core`, the shared crate for the measured-value types. Transcendental results come from `libm`, so they have the same bits on every platform.
- No fixed unit: give all lengths in one unit.

A check compares with the limits that you give. Check every result that a design depends on.

Perl users: run `cpanm Math::RiceMath::ArchGeom`. See [docs/perl.md](docs/perl.md).

Ada users: the library is not in the Alire index yet. See [docs/ada.md](docs/ada.md) for the steps to use it from the source.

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

- Supported Rust versions: 1.85 and newer.
- Supported platforms: every platform that Rust supports. The scalar path is portable.
- For `no_std`, turn off the default feature `std`:
  `ricemath-arch-geom = { version = "0.1", default-features = false }`.
- The import name is `ricemath_arch_geom`. Import a function like this:

```rust,ignore
use ricemath_arch_geom::pitch_angle;
```

## SIMD batch volumes

The optional `simd` feature is off by default. Enable it in `Cargo.toml`:

```toml
ricemath-arch-geom = { version = "0.1", features = ["simd"] }
```

It selects AVX2 on x86-64 with `std` when the processor supports it.
It selects NEON on AArch64. Other targets use the scalar kernel.
The five volume batch functions process input slices and write a result for each element.
Each result has the same bits as the scalar function, including when SIMD is on.
The SIMD kernels use unsafe intrinsics inside the library.
See [docs/benchmarks.md](docs/benchmarks.md) for measured times and the repeat command.
On x86-64 with AVX2, each batch function is faster than the scalar loop at 1000 elements.
NEON times are not measured.

## Quick start

This program gets a result. It finds a roof pitch angle and a rafter length.

```rust
use ricemath_arch_geom::{pitch_angle, rafter_length};

fn main() {
    let angle = pitch_angle(6.0_f64, 12.0).unwrap();
    println!("pitch angle: {:.4} degrees", angle.to_degrees());
    let rafter = rafter_length(12.0_f64, 0.5).unwrap();
    println!("rafter length: {rafter:.4}");
}
```

Printed result:

```text
pitch angle: 26.5651 degrees
rafter length: 13.4164
```

This program shows an error. The run is zero, so the function gives an error.

```rust
use ricemath_arch_geom::{Error, rafter_length};

fn main() {
    match rafter_length(0.0_f64, 0.5) {
        Ok(length) => println!("rafter length: {length}"),
        Err(Error::InvalidInput { name, reason }) => {
            println!("bad input {name}: {reason}");
        }
        Err(other) => println!("error: {other}"),
    }
}
```

Printed result:

```text
bad input run: must be finite and greater than 0
```

## Functions

The crate has no fixed unit. Give every length in one unit, written `L` below. Areas are `L^2`
and volumes are `L^3`. Angles are in radians (`rad`). A pitch or slope is the ratio rise / run (no
unit). Every geometry function returns `Result<_, Error>`. The table names the value inside `Ok`.
The first table lists all 24 public functions at the crate root.

Guides with more detail:

- [Roof pitch angle, slope factor and rafter length](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/guide/roof-pitch-and-rafter-length.md)
- [Stair rise, run and tread layout, with the 2R + T step sum (Blondel)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/guide/stair-rise-run-and-tread-layout.md)
- [Ramp slope, run length and landings](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/guide/ramp-slope-and-landing-layout.md)
- [Polygon area, perimeter and centroid (shoelace formula), and volume under a sloped plane](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/guide/polygon-area-perimeter-and-centroid.md)
- [Volume of a prismoid, average end area, pyramid frustum, cone frustum and spherical cap](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/guide/volume-of-prismoid-frustum-and-spherical-cap.md)
- [Hip and valley length, roof surface area and gable end area](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/guide/hip-and-valley-length-and-roof-area.md)
- [Sun shadow angles, overhang shading and fin shading](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/guide/sun-shadow-angles-overhang-and-fin-shading.md)
- [Circular arc radius from chord and rise, arc length and segment area](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/guide/circular-arc-radius-from-chord-and-rise.md)

- [`pitch_angle`](#pitch_angle): returns roof slope angle (rad); inputs rise (L), run (L). `atan2(rise, run)`; rise >= 0, run > 0.
- [`pitch_from_angle`](#pitch_from_angle): returns pitch (ratio); inputs angle (rad). `tan(angle)`; angle in [0, pi/2).
- [`slope_factor`](#slope_factor): returns slope factor (ratio); inputs pitch (ratio). `sqrt(1 + p^2)`; pitch >= 0.
- [`rafter_length`](#rafter_length): returns common rafter length (L); inputs run (L), pitch (ratio). Overhang and ridge board are not included.
- [`stair_layout`](#stair_layout): returns `StairLayout`: risers, treads (counts), riser, total run, nosing line, 2R + T (L), angle (rad); inputs total rise, largest riser, tread (L). Straight flight with equal risers; at most 2^24 risers.
- [`stair_check`](#stair_check): returns `StairCheck`: riser, tread and 2R + T flags; inputs riser, tread (L), `StairLimits` (L). Inclusive limits that you give.
- [`ramp_layout`](#ramp_layout): returns `RampLayout`: runs (count), run rise, run length, slope length, total length (L), angle (rad); inputs total rise (L), largest slope (ratio), largest run rise (L), landing (L). Equal runs, level landings between runs; at most 2^24 runs.
- [`ramp_check`](#ramp_check): returns `RampCheck`: slope and rise flags; inputs rise, run (L), largest slope (ratio), largest run rise (L). A limit met exactly passes.
- [`polygon_props`](#polygon_props): returns `PolygonProps`: area, signed area (L^2), perimeter, centroid x and y (L); inputs vertices `[x, y]` (L). Shoelace formula; simple polygon, either direction.
- [`polygon_volume_under_plane`](#polygon_volume_under_plane): returns volume (L^3); inputs vertices (L), `z0` (L), `gx`, `gy` (ratio). Plane `z = z0 + gx x + gy y`; negative where the plane is below 0.
- [`prismoidal_volume`](#prismoidal_volume): returns volume (L^3); inputs end, mid and end areas (L^2), length (L). Prismoidal formula.
- [`average_end_area_volume`](#average_end_area_volume): returns volume (L^3); inputs two end areas (L^2), length (L). Average end area method for earthwork.
- [`frustum_volume`](#frustum_volume): returns volume (L^3); inputs two parallel areas (L^2), height (L). Pyramid frustum; one area 0 gives a pyramid.
- [`cone_frustum_volume`](#cone_frustum_volume): returns volume (L^3); inputs two radii (L), height (L). Truncated cone; one radius 0 gives a cone.
- [`spherical_cap_volume`](#spherical_cap_volume): returns volume (L^3); inputs sphere radius (L), cap height (L). Height in [0, 2 radius].
- [`hip_valley`](#hip_valley): returns `HipValley`: plan length, true length (L), pitch (ratio), plan angle, dihedral (rad); inputs rise (L), two pitches (ratio). Two roof planes over a square corner; dihedral is the angle between the plane normals.
- [`roof_surface_area`](#roof_surface_area): returns sloped roof area (L^2); inputs plan area (L^2), pitch (ratio). Plan area times the slope factor.
- [`gable_end_area`](#gable_end_area): returns gable triangle area (L^2); inputs span (L), pitch (ratio). Symmetric roof.
- [`shadow_angles`](#shadow_angles): returns `ShadowAngles`: horizontal and vertical shadow angle (rad), facing flag; inputs sun altitude, sun azimuth, wall azimuth (rad). You supply the sun position; the wall azimuth is of the outward normal.
- [`overhang_shade`](#overhang_shade): returns shaded fraction of window height (0 to 1); inputs projection, gap, height (L), vertical shadow angle (rad). Infinitely long overhang.
- [`overhang_projection`](#overhang_projection): returns overhang projection (L); inputs gap, height (L), vertical shadow angle (rad), fraction (0 to 1). Projection for a wanted shaded fraction.
- [`fin_shade`](#fin_shade): returns shaded fraction of window width (0 to 1); inputs projection, gap, width (L), horizontal shadow angle (rad). Infinitely tall fin on the sun side.
- [`arc_from_chord_rise`](#arc_from_chord_rise): returns `ArcSegment`: radius, chord, rise, arc length (L), central angle (rad), segment area (L^2); inputs chord, rise (L). Minor and major arcs.
- [`arc_from_radius_angle`](#arc_from_radius_angle): returns `ArcSegment`: the same six fields; inputs radius (L), central angle (rad). Angle in (0, 2 pi).

These functions are in modules, not at the crate root:

| Function | Module | What it does |
|---|---|---|
| [`spiral_stair_layout`](#spiral_stair_layout) | `stair` | Splits a turning stair into equal steps. |
| [`winder_tread`](#winder_tread) | `stair_winder` | Gives the width of a wedge-shaped winder tread at its narrow end, at the walking line and at its wide end. |
| [`flight_clear_height`](#flight_clear_height) | `stair_headroom` | Gives the clear height between the nosing line of a straight flight and an opening or flight above. |
| [`winder_clear_height`](#winder_clear_height) | `stair_headroom` | Gives the clear height straight up under an opening above a winder flight. |
| [`headroom_opening_start`](#headroom_opening_start) | `stair_headroom` | Gives the smallest distance from the first riser at which an opening edge keeps the clear height that you need. |
| [`stair_landings`](#stair_landings) | `stair_headroom` | Splits a tall stair into equal risers and into flights with landings between them. |
| [`curved_ramp_slopes`](#curved_ramp_slopes) | `ramp` | Tells you how steep a curved ramp is at its inner edge, centre and outer edge. |
| [`resultant_slope`](#resultant_slope) | `ramp` | Combines steepness along a path with steepness across it. |
| [`polygon_with_holes_props`](#polygon_with_holes_props) | `polygon` | Finds the usable area and balance point of a flat shape with openings. |
| [`grid_volume`](#grid_volume) | `volume` | Finds the volume above or below a chosen height from a grid of measured heights. |
| [`grid_volume_u`](#grid_volume) | `volume` | Volume and standard deviation (L³) from independent measured heights, spacings and datum. |
| [`truncated_prism_volume`](#truncated_prism_volume) | `volume` | Finds the volume over a triangular base with a height at each corner. |
| [`hip_valley_at_corner`](#hip_valley_at_corner) | `roof` | Finds a roof join above a corner that need not be a right angle. |
| [`finite_overhang_shade`](#finite_overhang_shade) | `shade` | Finds the part of a window's area shaded by an overhang with a limited width. |

These methods belong to a type:

| Method | What it does |
|---|---|
| [`StairCheck::all_ok`](#staircheckall_ok) | Tells you whether all three stair checks pass. |
| [`RampCheck::all_ok`](#rampcheckall_ok) | Tells you whether both ramp checks pass. |

The `Float` trait has these methods. See [Number types](#number-types):

- [`Float::from_f64`](#floatfrom_f64)
- [`Float::from_u32`](#floatfrom_u32)
- [`Float::to_f64`](#floatto_f64)
- [`Float::abs`](#floatabs)
- [`Float::min`](#floatmin)
- [`Float::max`](#floatmax)
- [`Float::sqrt`](#floatsqrt)
- [`Float::hypot`](#floathypot)
- [`Float::sin`](#floatsin)
- [`Float::cos`](#floatcos)
- [`Float::tan`](#floattan)
- [`Float::atan`](#floatatan)
- [`Float::atan2`](#floatatan2)
- [`Float::floor`](#floatfloor)
- [`Float::ceil`](#floatceil)
- [`Float::to_count`](#floatto_count)
- [`Float::is_nan`](#floatis_nan)
- [`Float::is_finite`](#floatis_finite)

The root also exports the result and limit structs in the tables, the `Error` type, the sealed
`Float` trait and the `VERSION` string.

### `pitch_angle`

- **In plain words:** Tells you how steep a roof is as an angle. Use it when you know the height gained over a horizontal distance.

- **Call:**

```rust,ignore
pub fn pitch_angle<T: Float>(rise: T, run: T) -> Result<T, Error>
```

- **Inputs:**

- `rise` (`f32` or `f64`, unit L): height gained. Limits: nonnegative.
- `run` (`f32` or `f64`, unit L): horizontal reach. Limits: positive.

- **Result:** `Result<T, Error>` (T is `f32` or `f64`). Slope angle in radians.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::pitch_angle;

let angle = pitch_angle(6.0_f64, 12.0).unwrap();
println!("{:.4} degrees", angle.to_degrees());
```

Printed result:

```text
26.5651 degrees
```

- **Method:** Uses the two-input inverse tangent of rise and run.

### `pitch_from_angle`

- **In plain words:** Converts a roof angle to the height gained for each unit of horizontal distance. Use it when another tool gives you an angle.

- **Call:**

```rust,ignore
pub fn pitch_from_angle<T: Float>(angle: T) -> Result<T, Error>
```

- **Inputs:**

- `angle` (`f32` or `f64`, unit radians): slope above horizontal. Limits: at least 0 and less than pi/2.

- **Result:** `Result<T, Error>` (T is `f32` or `f64`). Pitch as a ratio with no unit.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: The angle is not finite or is outside its range, or the result overflows. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::pitch_from_angle;

let pitch = pitch_from_angle(0.463_647_609_000_806_1_f64).unwrap();
println!("{pitch:.6}");
```

Printed result:

```text
0.500000
```

- **Method:** Takes the tangent of the angle.

### `slope_factor`

- **In plain words:** Tells you how much longer a sloping line is than its horizontal reach. Use it to convert a horizontal length or area to one along the slope.

- **Call:**

```rust,ignore
pub fn slope_factor<T: Float>(pitch: T) -> Result<T, Error>
```

- **Inputs:**

- `pitch` (`f32` or `f64`, unit ratio, no unit): rise per unit run. Limits: nonnegative.

- **Result:** `Result<T, Error>` (T is `f32` or `f64`). Length multiplier with no unit.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: Pitch is not finite or is negative, or the result overflows. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::slope_factor;

let factor = slope_factor(0.75_f64).unwrap();
println!("{factor}");
```

Printed result:

```text
1.25
```

- **Method:** Finds the length of a right triangle with sides one and pitch.

### `rafter_length`

- **In plain words:** Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. Add any overhang to the reach first. Make your own allowance for the ridge board.

- **Call:**

```rust,ignore
pub fn rafter_length<T: Float>(run: T, pitch: T) -> Result<T, Error>
```

- **Inputs:**

- `run` (`f32` or `f64`, unit L): horizontal reach. Limits: positive.
- `pitch` (`f32` or `f64`, unit ratio, no unit): roof steepness. Limits: nonnegative.

- **Result:** `Result<T, Error>` (T is `f32` or `f64`). Length along the rafter (L).

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range, or the length overflows. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::rafter_length;

let rafter = rafter_length(12.0_f64, 0.5).unwrap();
println!("{rafter:.4}");
```

Printed result:

```text
13.4164
```

- **Method:** Multiplies the run by the slope factor.

### `stair_layout`

- **In plain words:** Splits a stair height into equal steps. Use it to find the number of steps and the floor space for a straight stair.

- **Call:**

```rust,ignore
pub fn stair_layout<T: Float>(
    total_rise: T,
    max_riser: T,
    tread: T,
) -> Result<StairLayout<T>, Error>
```

- **Inputs:**

- `total_rise` (`f32` or `f64`, unit L): floor-to-floor height. Limits: positive.
- `max_riser` (`f32` or `f64`, unit L): your largest permitted step height. Limits: positive.
- `tread` (`f32` or `f64`, unit L): depth of each tread. Limits: positive.

- **Result:** `Result<StairLayout<T>, Error>` (T is `f32` or `f64`). `StairLayout`: riser and tread counts; riser height, total horizontal run, nosing-line length and step sum (L); stair angle (radians). There is one fewer tread than risers. The upper floor is the last step.

Fields of `StairLayout`:

| Field | Type | Meaning |
|---|---|---|
| `risers` | `u32` | Number of equal risers, including the rise to the upper floor. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `riser` | `f32` or `f64` | Height of each riser. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `treads` | `u32` | Number of treads, one fewer than the number of risers. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `total_run` | `f32` or `f64` | Horizontal length of all treads. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `angle` | `f32` or `f64` | Angle of the pitch line, in radians. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `nosing_line` | `f32` or `f64` | Length along the nosings over the treads. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `step_sum` | `f32` or `f64` | The value `2 * riser + tread`. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range, more than 16,777,216 risers are needed, or a result overflows. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::stair_layout;

let flight = stair_layout(2800.0_f64, 175.0, 280.0).unwrap();
println!("{flight:?}");
```

Printed result:

```text
StairLayout { risers: 16, riser: 175.0, treads: 15, total_run: 4200.0, angle: 0.5585993153435624, nosing_line: 4952.8400943297165, step_sum: 630.0 }
```

- **Method:** Rounds the required riser count up, then divides the height equally.

### `stair_check`

- **In plain words:** Checks a stair step against the limits you supply. Use it to see which of the height, depth and step-sum checks pass.

- **Call:**

```rust,ignore
pub fn stair_check<T: Float>(
    riser: T,
    tread: T,
    limits: &StairLimits<T>,
) -> Result<StairCheck, Error>
```

- **Inputs:**

- `riser` (`f32` or `f64`, unit L): step height. Limits: positive.
- `tread` (`f32` or `f64`, unit L): step depth. Limits: positive.
- `limits` (`&StairLimits<f64>`, unit `StairLimits`): your `riser_min`. Limits: `riser_max`, `tread_min`, `tread_max`, `step_sum_min` and `step_sum_max` (L), all nonnegative with each minimum at most its maximum.

- **Result:** `Result<StairCheck, Error>` (T is `f32` or `f64`). `StairCheck` with `riser_ok`, `tread_ok` and `step_sum_ok` flags. A value on a limit passes.

Fields of `StairLimits`:

| Field | Type | Meaning |
|---|---|---|
| `riser_min` | `f32` or `f64` | Smallest permitted riser height. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `riser_max` | `f32` or `f64` | Largest permitted riser height. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `tread_min` | `f32` or `f64` | Smallest permitted tread length. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `tread_max` | `f32` or `f64` | Largest permitted tread length. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `step_sum_min` | `f32` or `f64` | Smallest permitted value of `2 * riser + tread`. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `step_sum_max` | `f32` or `f64` | Largest permitted value of `2 * riser + tread`. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |

Fields of `StairCheck`:

| Field | Type | Meaning |
|---|---|---|
| `riser_ok` | `bool` | Whether the riser lies in its supplied range. Units: caller's units; radians for angles. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `tread_ok` | `bool` | Whether the tread lies in its supplied range. Units: caller's units; radians for angles. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `step_sum_ok` | `bool` | Whether `2 * riser + tread` lies in its supplied range. Units: caller's units; radians for angles. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input or limit is not finite or is outside its range, or a minimum exceeds its maximum. A failed comparison returns a false flag, not an error. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::{StairLimits, stair_check};

let limits = StairLimits {
    riser_min: 150.0,
    riser_max: 180.0,
    tread_min: 250.0,
    tread_max: 300.0,
    step_sum_min: 600.0,
    step_sum_max: 650.0,
};
let check = stair_check(175.0_f64, 280.0, &limits).unwrap();
println!("{check:?}");
```

Printed result:

```text
StairCheck { riser_ok: true, tread_ok: true, step_sum_ok: true }
```

- **Method:** Compares the riser, tread and step sum with inclusive limits.

### `StairCheck::all_ok`

- **In plain words:** Tells you whether all three stair checks pass. Use it when you need one answer for the whole step.

- **Call:**

```rust,ignore
pub fn all_ok(&self) -> bool
```

- **Inputs:**

- `self` (`Self`, unit `StairCheck`): the three flags to combine; no unit or numeric range. Limits: no limit stated.

- **Result:** `bool`. True if all three flags are true; otherwise false.

- **Errors:** This function gives no `Error`. Never; every combination of flags is valid.

- **Example:**

```rust
use ricemath_arch_geom::{StairLimits, stair_check};

let limits = StairLimits {
    riser_min: 150.0,
    riser_max: 180.0,
    tread_min: 250.0,
    tread_max: 300.0,
    step_sum_min: 600.0,
    step_sum_max: 650.0,
};
let check = stair_check(175.0_f64, 280.0, &limits).unwrap();
println!("{}", check.all_ok());
```

Printed result:

```text
true
```

- **Method:** Joins the three flags with logical AND.

### `spiral_stair_layout`

- **In plain words:** Splits a turning stair into equal steps. Use it to find tread sizes along the path where a person walks.

- **Call:**

```rust,ignore
pub fn spiral_stair_layout<T: Float>(
    total_rise: T,
    max_riser: T,
    turn: T,
    walkline_radius: T,
) -> Result<SpiralStairLayout<T>, Error>
```

This function is in the module `ricemath_arch_geom::stair`.

- **Inputs:**

- `total_rise` (`f32` or `f64`, unit L): total height. Limits: positive.
- `max_riser` (`f32` or `f64`, unit L): largest step height. Limits: positive.
- `turn` (`f32` or `f64`, unit radians): total rotation. Limits: positive with no upper bound.
- `walkline_radius` (`f32` or `f64`, unit L): distance from the centre to the walking path. Limits: positive.

- **Result:** `Result<SpiralStairLayout<T>, Error>` (T is `f32` or `f64`). `SpiralStairLayout`: riser and tread counts; riser height (L); tread angle (radians); tread length along the walkline (L); walkline slope angle (radians); height gained per full turn (L).

Fields of `SpiralStairLayout`:

| Field | Type | Meaning |
|---|---|---|
| `risers` | `u32` | Number of equal risers, including the rise to the upper floor. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `riser` | `f32` or `f64` | Height of each riser. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `treads` | `u32` | Number of treads, one fewer than the number of risers. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `tread_angle` | `f32` or `f64` | Angle turned by each tread, in radians. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `walkline_tread` | `f32` or `f64` | Arc length of one tread along the walkline. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `walkline_angle` | `f32` or `f64` | Angle of the walkline chord over one tread, in radians. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `rise_per_turn` | `f32` or `f64` | Height rise of one full turn, `riser * (TAU / tread_angle)`. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or positive, the count exceeds 16,777,216 risers, only one riser is needed, or a result overflows. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::stair::spiral_stair_layout;

let spiral = spiral_stair_layout(
    3000.0_f64,
    200.0,
    core::f64::consts::TAU,
    600.0,
).unwrap();
println!("{spiral:?}");
```

Printed result:

```text
SpiralStairLayout { risers: 15, riser: 200.0, treads: 14, tread_angle: 0.4487989505128276, walkline_tread: 269.2793703076966, walkline_angle: 0.6388275817777762, rise_per_turn: 2800.0 }
```

- **Method:** Divides the height into equal risers and the turn among the treads.

### `winder_tread`

- **In plain words:** Gives the width of a wedge-shaped winder tread at its narrow end, at the walking line and at its wide end. Use it to compare tread widths with limits that you choose.

- **Call:**

```rust,ignore
pub fn winder_tread<T: Float>(
    angle: T,
    inner_distance: T,
    stair_width: T,
    walkline_distance: T,
) -> Result<WinderTread<T>, Error>
```

This function is in the module `ricemath_arch_geom::stair_winder`.

- **Inputs:**

- `angle` (`f32` or `f64`, unit radians): turn of the tread. Limits: above 0 and below PI.
- `inner_distance` (`f32` or `f64`, unit L): pivot to narrow end. Limits: not negative.
- `stair_width` (`f32` or `f64`, unit L): narrow end to wide end. Limits: positive.
- `walkline_distance` (`f32` or `f64`, unit L): narrow end to walking line. Limits: from 0 to `stair_width`.

- **Result:** `Result<WinderTread<T>, Error>` (T is `f32` or `f64`). `WinderTread`: narrow, walkline and wide widths (L); tread area (L squared).

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range, or a result overflows. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::stair_winder::winder_tread;

let tread = winder_tread(core::f64::consts::FRAC_PI_2, 1.0, 3.0, 1.5).unwrap();
println!("{tread:?}");
```

Printed result:

```text
WinderTread { narrow_width: 1.9999999999999998, walkline_width: 4.999999999999999, wide_width: 7.999999999999999, area: 14.999999999999998 }
```

- **Method:** The width at a distance d from the pivot is 2 d tan(angle / 2).

### `flight_clear_height`

- **In plain words:** Gives the clear height between the nosing line of a straight flight and an opening or flight above.

- **Call:**

```rust,ignore
pub fn flight_clear_height<T: Float>(
    total_rise: T,
    total_run: T,
    opening_start: T,
    opening_height: T,
) -> Result<FlightClearance<T>, Error>
```

This function is in the module `ricemath_arch_geom::stair_headroom`.

- **Inputs:**

- `total_rise` (`f32` or `f64`, unit L): Limits: positive.
- `total_run` (`f32` or `f64`, unit L): Limits: positive.
- `opening_start` (`f32` or `f64`, unit L): distance from the first riser to the opening edge. Limits: from 0 to `total_run`.
- `opening_height` (`f32` or `f64`, unit L): height of the edge above the lower floor. Limits: positive.

- **Result:** `Result<FlightClearance<T>, Error>` (T is `f32` or `f64`). `FlightClearance`: clear height straight up (L), and square to the nosing line (L).

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range, or a result overflows. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::stair_headroom::flight_clear_height;

let clear = flight_clear_height(3.0_f64, 4.0, 2.0, 5.0).unwrap();
println!("{clear:?}");
```

Printed result:

```text
FlightClearance { vertical: 3.5, normal: 2.8 }
```

- **Method:** Height of the edge minus the height of the nosing line at that distance.

### `winder_clear_height`

- **In plain words:** Gives the clear height straight up under an opening above a winder flight.

- **Call:**

```rust,ignore
pub fn winder_clear_height<T: Float>(
    turn: T,
    winder_rise: T,
    opening_angle: T,
    opening_height: T,
) -> Result<T, Error>
```

This function is in the module `ricemath_arch_geom::stair_headroom`.

- **Inputs:**

- `turn` (`f32` or `f64`, unit radians): Limits: positive.
- `winder_rise` (`f32` or `f64`, unit L): Limits: positive.
- `opening_angle` (`f32` or `f64`, unit radians): Limits: from 0 to `turn`.
- `opening_height` (`f32` or `f64`, unit L): Limits: positive.

- **Result:** `Result<T, Error>` (T is `f32` or `f64`). Clear height (L).

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range, or the result overflows. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::stair_headroom::winder_clear_height;

let clear = winder_clear_height(1.5_f64, 1.0, 0.75, 4.0).unwrap();
println!("{clear:?}");
```

Printed result:

```text
3.5
```

- **Method:** Nosing height is taken as proportional to the turn angle.

### `headroom_opening_start`

- **In plain words:** Gives the smallest distance from the first riser at which an opening edge keeps the clear height that you need.

- **Call:**

```rust,ignore
pub fn headroom_opening_start<T: Float>(
    total_rise: T,
    total_run: T,
    opening_height: T,
    min_clear: T,
) -> Result<T, Error>
```

This function is in the module `ricemath_arch_geom::stair_headroom`.

- **Inputs:**

- `total_rise` (`f32` or `f64`, unit L): Limits: positive.
- `total_run` (`f32` or `f64`, unit L): Limits: positive.
- `opening_height` (`f32` or `f64`, unit L): Limits: positive.
- `min_clear` (`f32` or `f64`, unit L): Limits: positive and not above `opening_height`.

- **Result:** `Result<T, Error>` (T is `f32` or `f64`). Distance (L). It can exceed `total_run`.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range, or the result overflows. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::stair_headroom::headroom_opening_start;

let start = headroom_opening_start(3.0_f64, 4.0, 5.0, 3.5).unwrap();
println!("{start:?}");
```

Printed result:

```text
2.0
```

- **Method:** Solves the clear-height line for the distance.

### `stair_landings`

- **In plain words:** Splits a tall stair into equal risers and into flights with landings between them.

- **Call:**

```rust,ignore
pub fn stair_landings<T: Float>(
    total_rise: T,
    max_riser: T,
    max_flight_rise: T,
    tread_depth: T,
    landing_depth: T,
) -> Result<LandingLayout<T>, Error>
```

This function is in the module `ricemath_arch_geom::stair_headroom`.

- **Inputs:**

- `total_rise` (`f32` or `f64`, unit L): Limits: positive.
- `max_riser` (`f32` or `f64`, unit L): Limits: positive.
- `max_flight_rise` (`f32` or `f64`, unit L): Limits: positive.
- `tread_depth` (`f32` or `f64`, unit L): Limits: positive.
- `landing_depth` (`f32` or `f64`, unit L): Limits: not negative.

- **Result:** `Result<LandingLayout<T>, Error>` (T is `f32` or `f64`). `LandingLayout`: counts of risers, flights, landings, risers of the longest and the shortest flight; riser height (L); height of the first landing (L); total horizontal length (L).

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range, a count exceeds 16,777,216, there are more flights than risers, or a result overflows. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::stair_headroom::stair_landings;

let stair = stair_landings(3.0_f64, 0.25, 1.5, 0.25, 1.0).unwrap();
println!("{stair:?}");
```

Printed result:

```text
LandingLayout { risers: 12, flights: 2, landings: 1, risers_longest: 6, risers_shortest: 6, riser: 0.25, landing_height: 1.5, total_run: 3.5 }
```

- **Method:** Rounds both counts up; each landing takes the place of the last tread of a flight.

### `ramp_layout`

- **In plain words:** Splits a ramp into equal sloping runs with level landings between them. Use it to find how much horizontal space the ramp needs.

- **Call:**

```rust,ignore
pub fn ramp_layout<T: Float>(
    total_rise: T,
    max_slope: T,
    max_run_rise: T,
    landing: T,
) -> Result<RampLayout<T>, Error>
```

- **Inputs:**

- `total_rise` (`f32` or `f64`, unit L): total height. Limits: positive.
- `max_slope` (`f32` or `f64`, unit ratio, no unit): your largest slope. Limits: positive.
- `max_run_rise` (`f32` or `f64`, unit L): your largest height gain per run. Limits: positive.
- `landing` (`f32` or `f64`, unit L): length of each intermediate landing. Limits: nonnegative.

- **Result:** `Result<RampLayout<T>, Error>` (T is `f32` or `f64`). `RampLayout`: run count; rise, horizontal length and sloping length per run (L); total horizontal length including intermediate landings (L); slope angle (radians). End landings are not included.

Fields of `RampLayout`:

| Field | Type | Meaning |
|---|---|---|
| `runs` | `u32` | The number of equal runs, `max(ceil(total_rise / max_run_rise), 1)`. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `run_rise` | `f32` or `f64` | The rise of one run, `total_rise / runs`. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `run_length` | `f32` or `f64` | The horizontal length of one run, `run_rise / max_slope`. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `slope_length` | `f32` or `f64` | The length of one run along the slope, `hypot(run_length, run_rise)`. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `total_length` | `f32` or `f64` | The horizontal length of the runs and of the landings between them.  `runs * run_length + (runs - 1) * landing`. There is no landing at the ends. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `angle` | `f32` or `f64` | The angle of the slope, in radians, `atan(max_slope)`. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range, more than 16,777,216 runs are needed, or a result overflows. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::ramp_layout;

let ramp = ramp_layout(1.5_f64, 0.08, 0.75, 1.5).unwrap();
println!("{ramp:?}");
```

Printed result:

```text
RampLayout { runs: 2, run_rise: 0.75, run_length: 9.375, slope_length: 9.40495215298834, total_length: 20.25, angle: 0.07982998571223732 }
```

- **Method:** Rounds the run count up and divides the rise equally at the supplied slope.

### `ramp_check`

- **In plain words:** Checks a ramp run against the slope and height limits you supply. Use it to see which limit a proposed run meets.

- **Call:**

```rust,ignore
pub fn ramp_check<T: Float>(
    rise: T,
    run: T,
    max_slope: T,
    max_run_rise: T,
) -> Result<RampCheck, Error>
```

- **Inputs:**

- `rise` (`f32` or `f64`, unit L): run height gain. Limits: positive.
- `run` (`f32` or `f64`, unit L): horizontal distance. Limits: positive.
- `max_slope` (`f32` or `f64`, unit ratio, no unit): your largest slope. Limits: positive.
- `max_run_rise` (`f32` or `f64`, unit L): your largest run height gain. Limits: positive.

- **Result:** `Result<RampCheck, Error>` (T is `f32` or `f64`). `RampCheck` with `slope_ok` and `rise_ok` flags. A value on a limit passes.

Fields of `RampCheck`:

| Field | Type | Meaning |
|---|---|---|
| `slope_ok` | `bool` | `rise / run <= max_slope`. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `rise_ok` | `bool` | `rise <= max_run_rise`. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or positive. A failed comparison returns a false flag, not an error. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::ramp_check;

let check = ramp_check(0.75_f64, 9.0, 0.1, 0.8).unwrap();
println!("{check:?}");
```

Printed result:

```text
RampCheck { slope_ok: true, rise_ok: true }
```

- **Method:** Compares rise divided by run and rise with the supplied upper limits.

### `RampCheck::all_ok`

- **In plain words:** Tells you whether both ramp checks pass. Use it when you need one answer for a ramp run.

- **Call:**

```rust,ignore
pub fn all_ok(&self) -> bool
```

- **Inputs:**

- `self` (`Self`, unit `RampCheck`): the two flags to combine; no unit or numeric range. Limits: no limit stated.

- **Result:** `bool`. True if both flags are true; otherwise false.

- **Errors:** This function gives no `Error`. Never; every combination of flags is valid.

- **Example:**

```rust
use ricemath_arch_geom::ramp_check;

let check = ramp_check(0.75_f64, 9.0, 0.1, 0.8).unwrap();
println!("{}", check.all_ok());
```

Printed result:

```text
true
```

- **Method:** Joins the two flags with logical AND.

### `curved_ramp_slopes`

- **In plain words:** Tells you how steep a curved ramp is at its inner edge, centre and outer edge. Use it because the shorter inner path is steeper than the outer path.

- **Call:**

```rust,ignore
pub fn curved_ramp_slopes<T: Float>(
    rise: T,
    turn: T,
    centre_radius: T,
    width: T,
) -> Result<CurvedRampSlopes<T>, Error>
```

This function is in the module `ricemath_arch_geom::ramp`.

- **Inputs:**

- `rise` (`f32` or `f64`, unit L): height gain. Limits: positive.
- `turn` (`f32` or `f64`, unit radians): rotation along the ramp. Limits: positive with no upper bound.
- `centre_radius` (`f32` or `f64`, unit L): radius of the centre path. Limits: positive.
- `width` (`f32` or `f64`, unit L): ramp width. Limits: positive and less than twice the centre radius.

- **Result:** `Result<CurvedRampSlopes<T>, Error>` (T is `f32` or `f64`). `CurvedRampSlopes`: `inner`, `centre` and `outer` slopes (ratios, no unit), and sloping `centre_length` (L).

Fields of `CurvedRampSlopes`:

| Field | Type | Meaning |
|---|---|---|
| `inner` | `f32` or `f64` | Running slope at the inner edge. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `centre` | `f32` or `f64` | Running slope at the centreline. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `outer` | `f32` or `f64` | Running slope at the outer edge. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `centre_length` | `f32` or `f64` | Helix length along the centreline. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range, or a result overflows. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::ramp::curved_ramp_slopes;

let slopes = curved_ramp_slopes(
    0.9_f64,
    core::f64::consts::PI,
    4.0,
    1.5,
).unwrap();
println!("{slopes:?}");
```

Printed result:

```text
CurvedRampSlopes { inner: 0.08814735309704973, centre: 0.0716197243913529, outer: 0.06031134685587613, centre_length: 12.598558267414163 }
```

- **Method:** Divides rise by each horizontal arc length and finds the sloping centre length.

### `resultant_slope`

- **In plain words:** Combines steepness along a path with steepness across it. Use it to find the greatest slope on that surface.

- **Call:**

```rust,ignore
pub fn resultant_slope<T: Float>(
    running: T,
    cross: T,
) -> Result<T, Error>
```

This function is in the module `ricemath_arch_geom::ramp`.

- **Inputs:**

- `running` (`f32` or `f64`, unit ratio, no unit): slope along the path. Limits: no limit stated.
- `cross` (`f32` or `f64`, unit ratio, no unit): slope across it; both finite. Limits: with either sign allowed.

- **Result:** `Result<T, Error>` (T is `f32` or `f64`). Nonnegative combined slope (ratio, no unit).

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or the result overflows. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::ramp::resultant_slope;

let slope = resultant_slope(0.08_f64, 0.02).unwrap();
println!("{slope:.6}");
```

Printed result:

```text
0.082462
```

- **Method:** Finds the length of a right triangle whose sides are the two slopes.

### `polygon_props`

- **In plain words:** Finds the area, edge length and balance point of a flat shape with straight sides. Use it for a floor outline or a site boundary.

- **Call:**

```rust,ignore
pub fn polygon_props<T: Float>(
    vertices: &[[T; 2]],
) -> Result<PolygonProps<T>, Error>
```

- **Inputs:**

- `vertices` (`&[[f64; 2]]`, unit pairs of x and y coordinates, L): at least three finite points in boundary order. Limits: with nonzero area. Either direction is allowed. Edges must not cross; the function does not check crossings.

- **Result:** `Result<PolygonProps<T>, Error>` (T is `f32` or `f64`). `PolygonProps`: positive `area` and `signed_area` (L²), `perimeter` (L), and centroid coordinates `cx`, `cy` (L). Counterclockwise order gives positive signed area.

Fields of `PolygonProps`:

| Field | Type | Meaning |
|---|---|---|
| `area` | `f32` or `f64` | Absolute area. It does not depend on the direction of the vertices. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `signed_area` | `f32` or `f64` | Signed area: positive counterclockwise, negative clockwise. Units: caller's units; radians for angles. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `perimeter` | `f32` or `f64` | Sum of the edge lengths. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `cx` | `f32` or `f64` | The x coordinate of the centroid. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `cy` | `f32` or `f64` | The y coordinate of the centroid. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |

- **Errors:**

  - `Error::InvalidInput { name, reason }`: There are fewer than three points, a coordinate is not finite, the calculated area is zero, or a result is not finite. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::polygon_props;

let corners = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
let props = polygon_props(&corners).unwrap();
println!("{props:?}");
```

Printed result:

```text
PolygonProps { area: 12.0, signed_area: 12.0, perimeter: 14.0, cx: 2.0, cy: 1.5 }
```

- **Method:** Adds edge contributions relative to the first vertex using the shoelace method.

### `polygon_volume_under_plane`

- **In plain words:** Finds how much space lies between a flat base shape and a sloping surface. Use it for a height that changes steadily across a site. Parts below zero height subtract from the volume.

- **Call:**

```rust,ignore
pub fn polygon_volume_under_plane<T: Float>(
    vertices: &[[T; 2]],
    z0: T,
    gx: T,
    gy: T,
) -> Result<T, Error>
```

- **Inputs:**

- `vertices` (`&[[f64; 2]]`, unit coordinate pairs, L): the same range as `polygon_props`. Limits: no limit stated.
- `z0` (`f32` or `f64`, unit L): surface height at the coordinate origin. Limits: no limit stated.
- `gx`, `gy` (`f32` or `f64`, unit ratios, no unit): height changes per unit x and y distance; these three values must be finite and may have either sign. Limits: no limit stated.

- **Result:** `Result<T, Error>` (T is `f32` or `f64`). Signed volume (L³).

- **Errors:**

  - `Error::InvalidInput { name, reason }`: The boundary has fewer than three points, nonfinite coordinates or zero calculated area, another input is not finite, or the volume is not finite. Crossings are not checked. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::polygon_volume_under_plane;

let corners = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
let volume = polygon_volume_under_plane(
    &corners,
    1.0,
    0.1,
    0.0,
).unwrap();
println!("{volume}");
```

Printed result:

```text
14.399999999999999
```

- **Method:** Multiplies the polygon area by the plane height at its centroid.

### `polygon_with_holes_props`

- **In plain words:** Finds the usable area and balance point of a flat shape with openings. Use it for a floor with spaces to leave out. The edge length includes the edges of the openings.

- **Call:**

```rust,ignore
pub fn polygon_with_holes_props<T: Float>(
    outer: &[[T; 2]],
    holes: &[&[[T; 2]]],
) -> Result<PolygonProps<T>, Error>
```

This function is in the module `ricemath_arch_geom::polygon`.

- **Inputs:**

- `outer` (`&[[f64; 2]]`, unit coordinate pairs, L): the outer boundary. Limits: no limit stated.
- `holes` (`&[&[[f64; 2]]]`, unit list of boundaries, coordinate pairs, L): possibly empty. Each boundary needs at least three finite points and nonzero area. Limits: in either direction. The remaining area must be positive. Supply holes inside the outer boundary with no overlap or crossing; containment and intersections are not checked.

- **Result:** `Result<PolygonProps<T>, Error>` (T is `f32` or `f64`). `PolygonProps`: net area and signed area (L²), total boundary perimeter (L), and net centroid coordinates (L). Signed area follows the outer boundary direction.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: A boundary has too few points, a coordinate is not finite, a boundary has zero area, the net area is not positive, or a checked calculation is not finite. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::polygon::polygon_with_holes_props;

let outer = [[0.0_f64, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
let hole = [[4.0_f64, 4.0], [6.0, 4.0], [6.0, 6.0], [4.0, 6.0]];
let props = polygon_with_holes_props(&outer, &[&hole]).unwrap();
println!("{props:?}");
```

Printed result:

```text
PolygonProps { area: 96.0, signed_area: 96.0, perimeter: 48.0, cx: 5.0, cy: 5.0 }
```

- **Method:** Subtracts hole areas and their area-weighted centre positions from the outer shape.

### `grid_volume`

- **In plain words:** Finds the volume above or below a chosen height from a grid of measured heights. Use it when site measurements are spaced equally in rows and columns. Heights below the chosen height subtract from the volume.

- **Call:**

```rust,ignore
pub fn grid_volume<T: Float>(
    heights: &[T],
    columns: usize,
    dx: T,
    dy: T,
    datum: T,
) -> Result<T, Error>
```

This function is in the module `ricemath_arch_geom::volume`.

- **Inputs:**

- `heights` (`&[f64]`, unit L): finite grid heights listed row by row. Limits: no limit stated.
- `columns` (`usize`, unit count): at least 2. Limits: with an exact number of complete rows and at least 2 rows.
- `dx`, `dy` (`f32` or `f64`, unit L): positive column and row spacing. Limits: no limit stated.
- `datum` (`f32` or `f64`, unit L): finite reference height of either sign. Limits: no limit stated.

- **Result:** `Result<T, Error>` (T is `f32` or `f64`). Signed volume (L³).

- **Errors:**

  - `Error::InvalidInput { name, reason }`: Heights or datum are not finite, the grid shape is invalid, spacing is not finite or positive, or the volume is not finite. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::volume::grid_volume;

let heights = [1.0_f64, 2.0, 3.0, 1.5, 2.5, 3.5];
let volume = grid_volume(&heights, 3, 2.0, 2.0, 0.0).unwrap();
println!("{volume}");
```

Printed result:

```text
18
```

- **Method:** Adds each cell area times the mean of its four corner heights above the datum.

### `truncated_prism_volume`

- **In plain words:** Finds the volume over a triangular base with a height at each corner. Use it when a site surface is split into triangles. Negative heights subtract from the volume.

- **Call:**

```rust,ignore
pub fn truncated_prism_volume<T: Float>(
    vertices: &[[T; 2]; 3],
    heights: [T; 3],
) -> Result<T, Error>
```

This function is in the module `ricemath_arch_geom::volume`.

- **Inputs:**

- `vertices` (`&[[f64; 2]; 3]`, unit exactly three x and y pairs, L): finite points forming a nonzero-area triangle. Limits: no limit stated.
- `heights` (`[f64; 3]`, unit exactly three values, L): finite heights at the corresponding corners. Limits: with either sign allowed.

- **Result:** `Result<T, Error>` (T is `f32` or `f64`). Signed volume (L³).

- **Errors:**

  - `Error::InvalidInput { name, reason }`: A coordinate or height is not finite, the calculated triangle area is zero or NaN, or the volume is not finite. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::volume::truncated_prism_volume;

let triangle = [[0.0_f64, 0.0], [6.0, 0.0], [0.0, 4.0]];
let volume = truncated_prism_volume(
    &triangle,
    [1.0, 2.0, 3.0],
).unwrap();
println!("{volume}");
```

Printed result:

```text
24
```

- **Method:** Multiplies the triangle area by the mean of its three corner heights.

### `prismoidal_volume`

- **In plain words:** Finds a solid's volume from slices at its two ends and middle. Use it when the middle size helps describe a changing shape.

- **Call:**

```rust,ignore
pub fn prismoidal_volume<T: Float>(
    a1: T,
    am: T,
    a2: T,
    length: T,
) -> Result<T, Error>
```

- **Inputs:**

- `a1`, `am`, `a2` (`f32` or `f64`, unit L²): first-end. Limits: middle and second-end cross-section areas, nonnegative.
- `length` (`f32` or `f64`, unit L): distance between ends. Limits: positive.

- **Result:** `Result<T, Error>` (T is `f32` or `f64`). Volume (L³), exact for a prismoid.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range, or the volume is not finite. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::prismoidal_volume;

let volume = prismoidal_volume(10.0_f64, 14.0, 18.0, 30.0).unwrap();
println!("{volume}");
```

Printed result:

```text
420
```

- **Method:** Uses the prismoidal weighted average of the end and middle areas.

### `average_end_area_volume`

- **In plain words:** Estimates volume from the areas at two ends. Use it when you have end measurements but no middle measurement.

- **Call:**

```rust,ignore
pub fn average_end_area_volume<T: Float>(
    a1: T,
    a2: T,
    length: T,
) -> Result<T, Error>
```

- **Inputs:**

- `a1`, `a2` (`f32` or `f64`, unit L²): end cross-section areas. Limits: nonnegative.
- `length` (`f32` or `f64`, unit L): distance between ends. Limits: positive.

- **Result:** `Result<T, Error>` (T is `f32` or `f64`). Volume (L³), exact when cross-section area changes at a constant rate along the length.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range, or the volume is not finite. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::average_end_area_volume;

let volume = average_end_area_volume(10.0_f64, 18.0, 30.0).unwrap();
println!("{volume}");
```

Printed result:

```text
420
```

- **Method:** Multiplies the mean of the end areas by the length.

### `frustum_volume`

- **In plain words:** Finds the volume of a pyramid with its tip cut off. Use it when the two parallel ends have the same shape at different sizes. One end may be a point.

- **Call:**

```rust,ignore
pub fn frustum_volume<T: Float>(
    a1: T,
    a2: T,
    height: T,
) -> Result<T, Error>
```

- **Inputs:**

- `a1`, `a2` (`f32` or `f64`, unit L²): areas of the similar parallel ends. Limits: nonnegative.
- `height` (`f32` or `f64`, unit L): perpendicular distance between ends. Limits: positive.

- **Result:** `Result<T, Error>` (T is `f32` or `f64`). Volume (L³).

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range, or the volume is not finite. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::frustum_volume;

let volume = frustum_volume(16.0_f64, 4.0, 3.0).unwrap();
println!("{volume}");
```

Printed result:

```text
28
```

- **Method:** Uses the pyramid-frustum formula with the geometric mean of the end areas.

### `cone_frustum_volume`

- **In plain words:** Finds the volume of a cone with its tip cut off. Use it for a solid with two circular parallel ends. One end may be a point.

- **Call:**

```rust,ignore
pub fn cone_frustum_volume<T: Float>(
    r1: T,
    r2: T,
    height: T,
) -> Result<T, Error>
```

- **Inputs:**

- `r1`, `r2` (`f32` or `f64`, unit L): end radii. Limits: nonnegative.
- `height` (`f32` or `f64`, unit L): perpendicular distance between ends. Limits: positive.

- **Result:** `Result<T, Error>` (T is `f32` or `f64`). Volume (L³).

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range, or the volume is not finite. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::cone_frustum_volume;

let volume = cone_frustum_volume(2.0_f64, 1.0, 3.0).unwrap();
println!("{volume:.4}");
```

Printed result:

```text
21.9911
```

- **Method:** Uses the circular cone-frustum formula.

### `spherical_cap_volume`

- **In plain words:** Finds the volume of a rounded cap cut from a sphere. Use it when you know the sphere size and the cap height.

- **Call:**

```rust,ignore
pub fn spherical_cap_volume<T: Float>(
    radius: T,
    height: T,
) -> Result<T, Error>
```

- **Inputs:**

- `radius` (`f32` or `f64`, unit L): sphere radius. Limits: positive.
- `height` (`f32` or `f64`, unit L): distance from the cut plane to the cap top. Limits: from 0 through twice the radius, inclusive.

- **Result:** `Result<T, Error>` (T is `f32` or `f64`). Volume (L³); zero height gives zero volume.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range, or the volume is not finite. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::spherical_cap_volume;

let volume = spherical_cap_volume(5.0_f64, 2.0).unwrap();
println!("{volume:.4}");
```

Printed result:

```text
54.4543
```

- **Method:** Uses the spherical-cap formula.

### `hip_valley`

- **In plain words:** Finds the length and direction of a roof join above a right-angle corner. Use it for a hip or valley where two roof slopes meet.

- **Call:**

```rust,ignore
pub fn hip_valley<T: Float>(
    rise: T,
    pitch_a: T,
    pitch_b: T,
) -> Result<HipValley<T>, Error>
```

- **Inputs:**

- `rise` (`f32` or `f64`, unit L): height of the join. Limits: positive.
- `pitch_a`, `pitch_b` (`f32` or `f64`, unit ratios, no unit): the two roof pitches. Limits: positive.

- **Result:** `Result<HipValley<T>, Error>` (T is `f32` or `f64`). `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

Fields of `HipValley`:

| Field | Type | Meaning |
|---|---|---|
| `plan_length` | `f32` or `f64` | The length of the intersection line in plan. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `length` | `f32` or `f64` | The true length `hypot(plan_length, rise)`. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `pitch` | `f32` or `f64` | The pitch of the line, `rise / plan_length`. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `plan_angle` | `f32` or `f64` | The plan angle from wall A, in radians. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `dihedral` | `f32` or `f64` | The angle between the plane normals, in radians. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or positive, or a result is not finite. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::hip_valley;

let hip = hip_valley(6.0_f64, 0.5, 0.5).unwrap();
println!("{hip:?}");
```

Printed result:

```text
HipValley { plan_length: 16.97056274847714, length: 18.0, pitch: 0.3535533905932738, plan_angle: 0.7853981633974483, dihedral: 0.6435011087932845 }
```

- **Method:** Finds the intersection of two roof planes above a right-angle plan corner.

### `hip_valley_at_corner`

- **In plain words:** Finds a roof join above a corner that need not be a right angle. Use it for a hip or valley above an angled building corner.

- **Call:**

```rust,ignore
pub fn hip_valley_at_corner<T: Float>(
    rise: T,
    pitch_a: T,
    pitch_b: T,
    corner: T,
) -> Result<HipValley<T>, Error>
```

This function is in the module `ricemath_arch_geom::roof`.

- **Inputs:**

- `rise` (`f32` or `f64`, unit L): height of the join. Limits: positive.
- `pitch_a`, `pitch_b` (`f32` or `f64`, unit ratios, no unit): roof pitches. Limits: positive.
- `corner` (`f32` or `f64`, unit radians): interior plan corner angle. Limits: greater than 0 and less than pi.

- **Result:** `Result<HipValley<T>, Error>` (T is `f32` or `f64`). `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range, or a checked calculation is not finite. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::roof::hip_valley_at_corner;

let hip = hip_valley_at_corner(
    6.0_f64,
    0.5,
    0.5,
    core::f64::consts::FRAC_PI_2,
).unwrap();
println!("{hip:?}");
```

Printed result:

```text
HipValley { plan_length: 16.97056274847714, length: 18.0, pitch: 0.3535533905932738, plan_angle: 0.7853981633974483, dihedral: 0.6435011087932845 }
```

- **Method:** Solves the roof-plane intersection at the supplied corner angle.

### `roof_surface_area`

- **In plain words:** Finds how much sloping roof surface covers a horizontal area. Use it to estimate the area of roofing material for one roof plane.

- **Call:**

```rust,ignore
pub fn roof_surface_area<T: Float>(
    plan_area: T,
    pitch: T,
) -> Result<T, Error>
```

- **Inputs:**

- `plan_area` (`f32` or `f64`, unit L²): area seen from above. Limits: positive.
- `pitch` (`f32` or `f64`, unit ratio, no unit): roof steepness. Limits: nonnegative.

- **Result:** `Result<T, Error>` (T is `f32` or `f64`). Sloping surface area (L²).

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range, or the area is not finite. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::roof_surface_area;

let area = roof_surface_area(100.0_f64, 0.75).unwrap();
println!("{area}");
```

Printed result:

```text
125
```

- **Method:** Multiplies plan area by the slope factor.

### `gable_end_area`

- **In plain words:** Finds the triangular wall area below a roof with two equal slopes. Use it when you know the full roof width and steepness.

- **Call:**

```rust,ignore
pub fn gable_end_area<T: Float>(span: T, pitch: T) -> Result<T, Error>
```

- **Inputs:**

- `span` (`f32` or `f64`, unit L): full width between the roof supports. Limits: positive.
- `pitch` (`f32` or `f64`, unit ratio, no unit): roof steepness. Limits: nonnegative.

- **Result:** `Result<T, Error>` (T is `f32` or `f64`). Gable triangle area (L²).

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range, or the area is not finite. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::gable_end_area;

let area = gable_end_area(8.0_f64, 0.5).unwrap();
println!("{area}");
```

Printed result:

```text
8
```

- **Method:** Uses the triangle area with the rise implied by half the span.

### `shadow_angles`

- **In plain words:** Tells you where the sun is relative to a wall. Use it before working out the shade from an overhang or fin. You supply the sun position.

- **Call:**

```rust,ignore
pub fn shadow_angles<T: Float>(
    altitude: T,
    azimuth: T,
    wall_azimuth: T,
) -> Result<ShadowAngles<T>, Error>
```

- **Inputs:**

- `altitude` (`f32` or `f64`, unit radians): sun angle above the horizon. Limits: from -pi/2 through pi/2.
- `azimuth` (`f32` or `f64`, unit radians): sun direction. Limits: from -TAU through TAU.
- `wall_azimuth` (`f32` or `f64`, unit radians): outward wall-normal direction in the same convention. Limits: from -TAU through TAU; all endpoints are included.

- **Result:** `Result<ShadowAngles<T>, Error>` (T is `f32` or `f64`). `ShadowAngles`: horizontal angle in (-pi, pi] and vertical angle (radians), plus `facing`, true when the sun is above the horizon and in front of the wall. Check the flag before using shade functions.

Fields of `ShadowAngles`:

| Field | Type | Meaning |
|---|---|---|
| `horizontal` | `f32` or `f64` | Azimuth difference in radians, reduced to `(-pi, pi]`. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `vertical` | `f32` or `f64` | Profile angle in radians, from the ray projected normal to the wall. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `facing` | `bool` | True when the sun is above the horizon and in front of the wall. Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range, or a result is not finite. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::shadow_angles;

let angles = shadow_angles(0.6_f64, 0.3, 0.0).unwrap();
println!("{angles:?}");
```

Printed result:

```text
ShadowAngles { horizontal: 0.3, vertical: 0.6214638863392152, facing: true }
```

- **Method:** Wraps the direction difference and projects the sun direction onto the wall's vertical plane.

### `overhang_shade`

- **In plain words:** Finds the part of a window's height shaded by an overhang. Use it when the overhang extends far enough on both sides that its ends do not affect the shade.

- **Call:**

```rust,ignore
pub fn overhang_shade<T: Float>(
    projection: T,
    gap: T,
    height: T,
    vertical_angle: T,
) -> Result<T, Error>
```

- **Inputs:**

- `projection` (`f32` or `f64`, unit L): reach out from the wall. Limits: positive.
- `gap` (`f32` or `f64`, unit L): vertical distance above the window. Limits: nonnegative.
- `height` (`f32` or `f64`, unit L): window height. Limits: positive.
- `vertical_angle` (`f32` or `f64`, unit radians): vertical shadow angle. Limits: at least 0 and less than pi/2.

- **Result:** `Result<T, Error>` (T is `f32` or `f64`). Shaded height fraction, from 0 through 1, with no unit.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::overhang_shade;

let shaded = overhang_shade(0.6_f64, 0.1, 1.5, 0.9).unwrap();
println!("{shaded:.4}");
```

Printed result:

```text
0.4374
```

- **Method:** Projects the overhang shadow down the wall and limits the covered height to the window.

### `overhang_projection`

- **In plain words:** Finds how far an overhang must reach to shade a chosen part of a window. Use it when you have a shade target for a given sun direction.

- **Call:**

```rust,ignore
pub fn overhang_projection<T: Float>(
    gap: T,
    height: T,
    vertical_angle: T,
    fraction: T,
) -> Result<T, Error>
```

- **Inputs:**

- `gap` (`f32` or `f64`, unit L): vertical distance above the window. Limits: nonnegative.
- `height` (`f32` or `f64`, unit L): window height. Limits: positive.
- `vertical_angle` (`f32` or `f64`, unit radians): vertical shadow angle. Limits: greater than 0 and less than pi/2.
- `fraction` (`f32` or `f64`, unit no unit): wanted shaded height fraction. Limits: from 0 through 1, inclusive.

- **Result:** `Result<T, Error>` (T is `f32` or `f64`). Required projection (L) for an overhang whose side ends do not affect shade.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range, or the projection is not finite. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::overhang_projection;

let projection = overhang_projection(0.1_f64, 1.5, 0.9, 0.5).unwrap();
println!("{projection:.4}");
```

Printed result:

```text
0.6745
```

- **Method:** Divides the required shadow drop by the tangent of the vertical shadow angle.

### `fin_shade`

- **In plain words:** Finds the part of a window's width shaded by a side fin. Use it for a fin on the sun side that is tall enough for its top and bottom ends to have no effect.

- **Call:**

```rust,ignore
pub fn fin_shade<T: Float>(
    projection: T,
    gap: T,
    width: T,
    horizontal_angle: T,
) -> Result<T, Error>
```

- **Inputs:**

- `projection` (`f32` or `f64`, unit L): reach out from the wall. Limits: positive.
- `gap` (`f32` or `f64`, unit L): horizontal distance beside the window. Limits: nonnegative.
- `width` (`f32` or `f64`, unit L): window width. Limits: positive.
- `horizontal_angle` (`f32` or `f64`, unit radians): horizontal shadow angle. Limits: greater than -pi/2 and less than pi/2.

- **Result:** `Result<T, Error>` (T is `f32` or `f64`). Shaded width fraction, from 0 through 1, with no unit.

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::fin_shade;

let shaded = fin_shade(0.4_f64, 0.1, 1.2, 0.5).unwrap();
println!("{shaded:.4}");
```

Printed result:

```text
0.0988
```

- **Method:** Projects the fin shadow across the wall and limits the covered width to the window.

### `finite_overhang_shade`

- **In plain words:** Finds the part of a window's area shaded by an overhang with a limited width. Use it when sunlight can pass around either end of the overhang.

- **Call:**

```rust,ignore
pub fn finite_overhang_shade<T: Float>(
    overhang: &FiniteOverhang<T>,
    width: T,
    height: T,
    vertical_angle: T,
    horizontal_angle: T,
) -> Result<T, Error>
```

This function is in the module `ricemath_arch_geom::shade`.

- **Inputs:**

- `overhang` (`&FiniteOverhang<f64>`, unit `FiniteOverhang`): : `projection` (L). Limits: positive reach from the wall.
- `gap` (see Call, unit L): nonnegative height above the window. Limits: no limit stated.
- `left`, `right` (see Call, unit L): nonnegative extensions past the window edges. `width`. Limits: `height` (L), window sizes, positive.
- `vertical_angle` (`f32` or `f64`, unit radians): at least 0 and less than pi/2. Limits: no limit stated.
- `horizontal_angle` (`f32` or `f64`, unit radians): greater than -pi/2 and less than pi/2. Positive horizontal angles use the right extension; negative angles use the left. Limits: no limit stated.

- **Result:** `Result<T, Error>` (T is `f32` or `f64`). Shaded window area fraction, from 0 through 1, with no unit.

Fields of `FiniteOverhang`:

| Field | Type | Meaning |
|---|---|---|
| `projection` | `f32` or `f64` | Depth outward from the wall, strictly positive. Units: caller's units; radians for angles. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `gap` | `f32` or `f64` | Vertical distance above the window, nonnegative. Units: caller's units; radians for angles. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `left` | `f32` or `f64` | Extension past the left window edge, nonnegative. Units: caller's units; radians for angles. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |
| `right` | `f32` or `f64` | Extension past the right window edge, nonnegative. Units: caller's units; radians for angles. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`. |

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input or overhang field is not finite or is outside its range, or a checked calculation is not finite. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::shade::{FiniteOverhang, finite_overhang_shade};

let overhang = FiniteOverhang {
    projection: 0.6_f64,
    gap: 0.1,
    left: 0.2,
    right: 0.2,
};
let shaded = finite_overhang_shade(
    &overhang,
    1.2,
    1.5,
    0.9,
    0.3,
).unwrap();
println!("{shaded:.4}");
```

Printed result:

```text
0.4374
```

- **Method:** Integrates the clipped shadow height across the window width.

### `arc_from_chord_rise`

- **In plain words:** Finds the circle size and curved length of an arch from its width and rise. Use it when you can measure the straight distance between the ends and the greatest height above that line.

- **Call:**

```rust,ignore
pub fn arc_from_chord_rise<T: Float>(
    chord: T,
    rise: T,
) -> Result<ArcSegment<T>, Error>
```

- **Inputs:**

- `chord` (`f32` or `f64`, unit L): straight distance between arc ends. Limits: positive.
- `rise` (`f32` or `f64`, unit L): greatest distance from chord to arc. Limits: positive. Rise may exceed half the chord for an arc larger than a semicircle.

- **Result:** `Result<ArcSegment<T>, Error>` (T is `f32` or `f64`). `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

Fields of `ArcSegment`:

| Field | Type | Meaning |
|---|---|---|
| `radius` | `f32` or `f64` | Radius of the circle, in the caller's length unit; finite and > 0. Example: 1.25 for a chord 2 and rise 0.5. Citation: none cited. Evaluated in `f32` or `f64`. |
| `angle` | `f32` or `f64` | Central angle of the arc, in radians, in `(0, 2 pi)`. Example: `pi` for a half circle. Range: finite. Citation: none cited. Evaluated in `f32` or `f64`. |
| `chord` | `f32` or `f64` | Straight distance between the arc's ends, in the length unit; >= 0. Example: 2 for a half circle of radius 1. Range: finite. Citation: none cited. Evaluated in `f32` or `f64`. |
| `rise` | `f32` or `f64` | Largest distance from the chord to the arc, in the length unit; >= 0. Example: 1 for a half circle of radius 1. Range: finite. Citation: none cited. Evaluated in `f32` or `f64`. |
| `arc_length` | `f32` or `f64` | Length along the arc, in the length unit; `radius * angle`. Example: `pi` for a half circle of radius 1. Range: finite. Citation: none cited. Evaluated in `f32` or `f64`. |
| `area` | `f32` or `f64` | Area between the chord and the arc, in the length unit squared; >= 0. Example: `pi / 2` for a half circle of radius 1. Each field is evaluated in the caller's type `T`. Citation: none cited. Range: finite. |

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or positive, or a result is not finite. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::arc_from_chord_rise;

let arc = arc_from_chord_rise(8.0_f64, 2.0).unwrap();
println!("{arc:?}");
```

Printed result:

```text
ArcSegment { radius: 5.0, angle: 1.8545904360032244, chord: 8.0, rise: 2.0, arc_length: 9.272952180016121, area: 11.182380450040304 }
```

- **Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

### `arc_from_radius_angle`

- **In plain words:** Finds the size of a circular arc when you know its circle radius and angle. Use it to find the curved length or the area between the arc and its straight chord.

- **Call:**

```rust,ignore
pub fn arc_from_radius_angle<T: Float>(
    radius: T,
    angle: T,
) -> Result<ArcSegment<T>, Error>
```

- **Inputs:**

- `radius` (`f32` or `f64`, unit L): circle radius. Limits: positive.
- `angle` (`f32` or `f64`, unit radians): central angle. Limits: greater than 0 and less than TAU.

- **Result:** `Result<ArcSegment<T>, Error>` (T is `f32` or `f64`). `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not finite or is outside its range, or a result is not finite. Correct the input that `name` gives.
  - `Error::NotFinite`: the inputs are valid, but the result is too large for the number type. Use smaller inputs or `f64`.

- **Example:**

```rust
use ricemath_arch_geom::arc_from_radius_angle;

let arc = arc_from_radius_angle(
    5.0_f64,
    core::f64::consts::FRAC_PI_2,
).unwrap();
println!("{arc:?}");
```

Printed result:

```text
ArcSegment { radius: 5.0, angle: 1.5707963267948966, chord: 7.071067811865475, rise: 1.4644660940672625, arc_length: 7.853981633974483, area: 7.134954084936207 }
```

- **Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

### `Float::from_f64`

- **In plain words:** Converts a 64-bit number to the number type used by your calculation. Use it to supply a constant in shared f32 and f64 code.

- **Call:**

```rust,ignore
pub fn from_f64(v: f64) -> Self
```

- **Inputs:**

- `v` (`f64`, unit same unit as the result): any f64 value. Limits: including infinity and NaN.

- **Result:** `Self`. Nearest value in the chosen type; narrowing to f32 can round or overflow.

- **Errors:** This function gives no `Error`. Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;

let value = <f64 as Float>::from_f64(0.1);
println!("{value:?}");
```

Printed result:

```text
0.1
```

- **Method:** Uses the conversion with rounding to the nearest value and ties to an even last bit.

### `Float::from_u32`

- **In plain words:** Converts a whole-number count to the number type used by your calculation. Use it when a count must take part in a length or area calculation.

- **Call:**

```rust,ignore
pub fn from_u32(v: u32) -> Self
```

- **Inputs:**

- `v` (`u32`, unit count, no unit): any u32 from 0 through 4,294,967,295. Limits: no limit stated.

- **Result:** `Self`. Count as the chosen floating-point type; large counts can round in f32.

- **Errors:** This function gives no `Error`. Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;

let value = <f64 as Float>::from_u32(16);
println!("{value:?}");
```

Printed result:

```text
16.0
```

- **Method:** Converts the unsigned integer to the chosen number type.

### `Float::to_f64`

- **In plain words:** Converts a number to a 64-bit number. Use it when the next tool needs f64.

- **Call:**

```rust,ignore
pub fn to_f64(self) -> f64
```

- **Inputs:**

- `self` (`Self`, unit same unit as the result): any f32 or f64 value. Limits: including infinity and NaN.

- **Result:** `f64`. The value as f64, exact for finite inputs.

- **Errors:** This function gives no `Error`. Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;

let value = Float::to_f64(1.5_f32);
println!("{value:?}");
```

Printed result:

```text
1.5
```

- **Method:** Widens f32 to f64 or keeps an f64 value.

### `Float::abs`

- **In plain words:** Removes the sign from a number. Use it when you need a distance without a direction.

- **Call:**

```rust,ignore
pub fn abs(self) -> Self
```

- **Inputs:**

- `self` (`Self`, unit any unit): any value. Limits: including infinity and NaN.

- **Result:** `Self`. Magnitude in the same unit; NaN stays NaN.

- **Errors:** This function gives no `Error`. Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;

let value = Float::abs(-2.5_f64);
println!("{value:?}");
```

Printed result:

```text
2.5
```

- **Method:** Clears the sign bit.

### `Float::min`

- **In plain words:** Chooses the smaller of two numbers. Use it to cap a value at an upper bound.

- **Call:**

```rust,ignore
pub fn min(self, other: Self) -> Self
```

- **Inputs:**

- `self`, `other` (`Self`, unit matching units): any values. Limits: including infinity and NaN.

- **Result:** `Self`. The smaller value in the same unit; returns `other` when `self` is NaN, and `self` when only `other` is NaN.

- **Errors:** This function gives no `Error`. Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;

let value = Float::min(2.0_f64, 3.0);
println!("{value:?}");
```

Printed result:

```text
2.0
```

- **Method:** Uses the number type’s minimum operation.

### `Float::max`

- **In plain words:** Chooses the larger of two numbers. Use it to keep a value above a lower bound.

- **Call:**

```rust,ignore
pub fn max(self, other: Self) -> Self
```

- **Inputs:**

- `self`, `other` (`Self`, unit matching units): any values. Limits: including infinity and NaN.

- **Result:** `Self`. The larger value in the same unit; returns `other` when `self` is NaN, and `self` when only `other` is NaN.

- **Errors:** This function gives no `Error`. Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;

let value = Float::max(2.0_f64, 3.0);
println!("{value:?}");
```

Printed result:

```text
3.0
```

- **Method:** Uses the number type’s maximum operation.

### `Float::sqrt`

- **In plain words:** Finds the side length of a square from its area. Use it when you need a square root in code that accepts either number type.

- **Call:**

```rust,ignore
pub fn sqrt(self) -> Self
```

- **Inputs:**

- `self` (`Self`, unit for example L²): any value; nonnegative values give real roots. Limits: no limit stated.

- **Result:** `Self`. Square root (for example L); negative inputs give NaN, while positive infinity stays infinity.

- **Errors:** This function gives no `Error`. Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;

let value = Float::sqrt(2.0_f64);
println!("{value:?}");
```

Printed result:

```text
1.4142135623730951
```

- **Method:** Calls the libm square-root function for the chosen type.

### `Float::hypot`

- **In plain words:** Finds the straight distance across a right-angle corner. Use it for a diagonal when you know the two side lengths.

- **Call:**

```rust,ignore
pub fn hypot(self, y: Self) -> Self
```

- **Inputs:**

- `self`, `y` (`Self`, unit matching units): any values; signs do not change the distance. Limits: no limit stated.

- **Result:** `Self`. Nonnegative diagonal length in the input unit; it can be infinite or NaN.

- **Errors:** This function gives no `Error`. Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;

let value = Float::hypot(3.0_f64, 4.0);
println!("{value:?}");
```

Printed result:

```text
5.0
```

- **Method:** Calls libm to find the diagonal without directly squaring the inputs.

### `Float::sin`

- **In plain words:** Finds the vertical part of a unit-length line at a given angle. Use it to project a length in angle calculations.

- **Call:**

```rust,ignore
pub fn sin(self) -> Self
```

- **Inputs:**

- `self` (`Self`, unit radians): any value; finite angles give values from -1 through 1. Limits: no limit stated.

- **Result:** `Self`. Sine (ratio, no unit); infinity or NaN gives NaN.

- **Errors:** This function gives no `Error`. Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;

let value = Float::sin(0.5_f64);
println!("{value:?}");
```

Printed result:

```text
0.479425538604203
```

- **Method:** Calls the libm sine function for the chosen type.

### `Float::cos`

- **In plain words:** Finds the horizontal part of a unit-length line at a given angle. Use it to project a length in angle calculations.

- **Call:**

```rust,ignore
pub fn cos(self) -> Self
```

- **Inputs:**

- `self` (`Self`, unit radians): any value; finite angles give values from -1 through 1. Limits: no limit stated.

- **Result:** `Self`. Cosine (ratio, no unit); infinity or NaN gives NaN.

- **Errors:** This function gives no `Error`. Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;

let value = Float::cos(0.5_f64);
println!("{value:?}");
```

Printed result:

```text
0.8775825618903728
```

- **Method:** Calls the libm cosine function for the chosen type.

### `Float::tan`

- **In plain words:** Converts an angle to a signed slope. Use it in angle calculations that need rise per unit run.

- **Call:**

```rust,ignore
pub fn tan(self) -> Self
```

- **Inputs:**

- `self` (`Self`, unit radians): any value; the method does not restrict the angle. Limits: no limit stated.

- **Result:** `Self`. Tangent (ratio, no unit); it can be very large near odd quarter turns, and nonfinite inputs give NaN.

- **Errors:** This function gives no `Error`. Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;

let value = Float::tan(0.5_f64);
println!("{value:?}");
```

Printed result:

```text
0.5463024898437905
```

- **Method:** Calls the libm tangent function for the chosen type.

### `Float::atan`

- **In plain words:** Converts a signed slope to an angle. Use it when the horizontal direction is positive.

- **Call:**

```rust,ignore
pub fn atan(self) -> Self
```

- **Inputs:**

- `self` (`Self`, unit ratio, no unit): any value. Limits: including infinity and NaN.

- **Result:** `Self`. Angle in radians from -pi/2 through pi/2; infinite slopes reach the endpoints, and NaN stays NaN.

- **Errors:** This function gives no `Error`. Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;

let value = Float::atan(1.0_f64);
println!("{value:?}");
```

Printed result:

```text
0.7853981633974483
```

- **Method:** Calls the libm inverse-tangent function for the chosen type.

### `Float::atan2`

- **In plain words:** Finds the direction of a point from its horizontal and vertical position. Use it when the point can lie on either side of the origin.

- **Call:**

```rust,ignore
pub fn atan2(self, x: Self) -> Self
```

- **Inputs:**

- `self` (`Self`, unit vertical coordinate): `x` (horizontal coordinate). Limits: matching units; any values are accepted.

- **Result:** `Self`. Direction in radians from -pi through pi; NaN coordinates give NaN.

- **Errors:** This function gives no `Error`. Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;

let value = Float::atan2(1.0_f64, 2.0);
println!("{value:?}");
```

Printed result:

```text
0.4636476090008061
```

- **Method:** Calls libm’s two-input inverse tangent with self as the vertical coordinate.

### `Float::floor`

- **In plain words:** Rounds a number down to a whole number. Use it to find the whole amount that fits without exceeding a value.

- **Call:**

```rust,ignore
pub fn floor(self) -> Self
```

- **Inputs:**

- `self` (`Self`, unit any unit): any value. Limits: including infinity and NaN.

- **Result:** `Self`. Largest whole value no greater than the input, in the same type and unit; infinity and NaN pass through.

- **Errors:** This function gives no `Error`. Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;

let value = Float::floor(2.7_f64);
println!("{value:?}");
```

Printed result:

```text
2.0
```

- **Method:** Calls the libm floor function for the chosen type.

### `Float::ceil`

- **In plain words:** Rounds a number up to a whole number. Use it to find how many equal parts you need to cover a total.

- **Call:**

```rust,ignore
pub fn ceil(self) -> Self
```

- **Inputs:**

- `self` (`Self`, unit any unit): any value. Limits: including infinity and NaN.

- **Result:** `Self`. Smallest whole value no less than the input, in the same type and unit; infinity and NaN pass through.

- **Errors:** This function gives no `Error`. Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;

let value = Float::ceil(2.1_f64);
println!("{value:?}");
```

Printed result:

```text
3.0
```

- **Method:** Calls the libm ceiling function for the chosen type.

### `Float::to_count`

- **In plain words:** Turns a whole-valued number into a checked count. Use it for step and run counts that both number types can store exactly.

- **Call:**

```rust,ignore
pub fn to_count(self) -> Option<u32>
```

- **Inputs:**

- `self` (`Self`, unit count, no unit): any value; conversion succeeds only for whole numbers from 0 through 16,777,216. Limits: no limit stated.

- **Result:** `Option<u32>`. `Some(u32)` for a valid count, otherwise `None`.

- **Errors:** This function gives no `Error`. Never returns an Error; a value outside the count range returns `None`.

- **Example:**

```rust
use ricemath_arch_geom::Float;

let value = Float::to_count(16.0_f64);
println!("{value:?}");
```

Printed result:

```text
Some(16)
```

- **Method:** Checks the range and the absence of a fractional part before conversion.

### `Float::is_nan`

- **In plain words:** Tells you whether a number means that no numeric answer exists. Use it to detect NaN before you use a result.

- **Call:**

```rust,ignore
pub fn is_nan(self) -> bool
```

- **Inputs:**

- `self` (`Self`, unit any unit): any value. Limits: including infinity and NaN.

- **Result:** `bool`. True for NaN; false for every other value.

- **Errors:** This function gives no `Error`. Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;

let value = Float::is_nan(f64::NAN);
println!("{value:?}");
```

Printed result:

```text
true
```

- **Method:** Uses the number type’s NaN test.

### `Float::is_finite`

- **In plain words:** Tells you whether a number has a finite value. Use it to reject infinity and NaN.

- **Call:**

```rust,ignore
pub fn is_finite(self) -> bool
```

- **Inputs:**

- `self` (`Self`, unit any unit): any value. Limits: including infinity and NaN.

- **Result:** `bool`. True for finite values; false for infinity and NaN.

- **Errors:** This function gives no `Error`. Never returns an Error; special numeric results are described above.

- **Example:**

```rust
use ricemath_arch_geom::Float;

let value = Float::is_finite(1.5_f64);
println!("{value:?}");
```

Printed result:

```text
true
```

- **Method:** Uses the number type’s finite-value test.

## Errors

`Error::InvalidInput { name, reason }` means that an input is NaN, infinite or out of its range.
The crate checks the inputs first. `name` is the first input that fails. `reason` says what is wrong.

- For a polygon outline, `name` is `"vertices"`. The causes are fewer than 3 vertices, a value that is not finite, or zero area.
- A stair or ramp count above 2^24 gives `"max_riser"` or `"max_run_rise"`.
- `Error::NotFinite` means that the inputs are valid but a result overflows the type.
- `Error` is `#[non_exhaustive]`: add a catch-all arm when you match it.
- The crate does not find a self-crossing polygon.

`Error` has a `Display` text and implements `core::error::Error`. See the second program in
[Quick start](#quick-start) for a `match` on the error.

## Number types

Each plain `name` function takes `f64`. Where listed, `name_f32` takes `f32` and rounds its result once. `name_u` takes measured numbers. `name_ratio` takes integers and exact ratios. The ratio result is exact when the function has a formula made only from addition, subtraction, multiplication, division and whole powers, with no cases. An integer that `f64` cannot hold exactly is an error. The complete list is in `docs/number-forms.tsv`.

For example, `pitch_angle(3.0_f64, 4.0)` gives about `0.6435` radians; `pitch_angle(3.0_f32, 4.0)` rounds the result once to `f32`; `pitch_angle_u(Measured::exact(3.0), Measured::exact(4.0))` gives a measured result; and `pitch_angle_ratio(3_i32, 4_i32)` gives about `0.6435` as an `f64` result. For a formula marked exact, `average_end_area_volume_ratio(10_i32, 16_i32, 20_i32)` gives the exact `Fraction` 260.

```rust
use ricemath_arch_geom::{Error, rafter_length, slope_factor};

fn main() {
    let narrow = slope_factor(0.75_f32).unwrap();
    println!("f32 slope factor: {narrow}");
    let wide = slope_factor(0.75_f64).unwrap();
    println!("f64 slope factor: {wide}");
    let overflow = rafter_length(1e30_f32, 1e10);
    println!("{}", overflow == Err(Error::NotFinite));
}
```

```text
f32 slope factor: 1.25
f64 slope factor: 1.25
true
```


## Accuracy

We compared each function with reference values. We made the reference values with a program that
works to 60 digits (mpmath), and we checked them with a second route in the same program. We also
compared with a coarse check in plain `f64` (numpy and math) and with property tests.

- The report [`docs/validation-report.json`](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/validation-report.json) covers 45 functions, each with its `f64` and `f32` test rows.
- The report gives, for each function, the number of rows, the error rows and the largest error. The unit is
  `EPSILON * scale` of each row.
- These values are maxima over the test rows, not bounds for every input. Counts and flags are
  exact.

## Sources

The methods are standard geometry and trigonometry: the shoelace formula for polygons, the
prismoidal and frustum formulas for volumes, plane equations for roofs, and shadow angles for
shading. The code was written new from the mathematics. We read no source text for the methods.
We called mpmath and numpy to make reference values. We did not read their source.
No limit, factor or clause of a building code or design standard is in this crate.

[PROVENANCE.md](https://github.com/ricemath/ricemath-arch-geom/blob/main/PROVENANCE.md) gives the sources in detail, with a table that shows what we read.
The licence is MIT OR Apache-2.0. [`NOTICE`](https://github.com/ricemath/ricemath-arch-geom/blob/main/NOTICE) gives the third-party material that we used to
design and check the crate.

## Batch volume calculations

See the [batch reference](docs/pages/functions.md#batch-volume-calculations) for inputs, results and errors.
See the [worked examples](docs/pages/examples.md) for complete Rust and Python calculations.

### prismoidal_volume_batch

**In plain words:** Computes many prismoidal volume results in one call.

### average_end_area_volume_batch

**In plain words:** Computes many average end area volume results in one call.

### frustum_volume_batch

**In plain words:** Computes many frustum volume results in one call.

### cone_frustum_volume_batch

**In plain words:** Computes many cone frustum volume results in one call.

### spherical_cap_volume_batch

**In plain words:** Computes many spherical cap volume results in one call.

### batch_kernel

**In plain words:** Names the active batch calculation method: scalar, AVX2, or NEON.

## Numbers with an uncertainty

`volume::grid_volume_u` propagates independent measured grid heights, spacings and datum to a volume and standard deviation (L³), using caller-owned work space. See its [method](#grid_volume).

If you know how exact each input is, give a standard deviation with it. Each plain call has a form with the suffix `_u`. The measured-value types (`Measured`, `Uncertain`, `Warning`, `Unavailable`) are shared by the ricemath libraries (crate `ricemath-core`, alias `num_core`), so a `Measured` value of one library goes into a `_u` function of another with no conversion.

```rust
use ricemath_arch_geom::{
    pitch::rafter_length_u, rafter_length, uncertain::Measured,
};

fn main() {
    let plain = rafter_length(12.0_f64, 0.5).unwrap();
    let run = Measured::new(12.0_f64, 0.1).unwrap();
    let pitch = Measured::new(0.5_f64, 0.01).unwrap();
    let rafter = rafter_length_u(run, pitch).unwrap();
    println!("{plain:.4} and {:.4} +/- {:.4}", rafter.value, rafter.std_dev);
}
```

Printed result:

```text
13.4164 and 13.4164 +/- 0.1240
```

The value is the plain result. The plain calls above do not change. See the [guide](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-arch-geom/blob/main/CHANGELOG.md).

**0.1.2 (2026-12-14)**

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New batch functions: `prismoidal_volume_batch`, `average_end_area_volume_batch`, `frustum_volume_batch`, `cone_frustum_volume_batch` and `spherical_cap_volume_batch` compute many volumes in one call. Each result is the same as one call of the plain function. `batch_kernel` gives the name of the kernel. Slices of different lengths give the error `BatchError`.
- No change to the other functions or their results.

**0.1.1 (2026-12-08)**

- Release 0.1.1 provides the building geometry calculations for `f32` and `f64`.

**0.1.0 (2026-12-07)**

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
  Disable default features for `no_std` use; the dependencies are `libm` and `ricemath-core`.

## Help

For a question, a bug or a missing function, open an issue on the [issues page](https://github.com/ricemath/ricemath-arch-geom/issues).

## Polygon construction (Rust)

### `polygon_triangulate`

**In plain words:** Splits a polygon into triangles using its existing corners.

See the [function catalog](docs/pages/functions.md) for buffers, units, errors and a Rust example.

### `polygon_clip_half_plane`

**In plain words:** Keeps the part of a polygon on the left of a line.

See the [function catalog](docs/pages/functions.md) for buffers, units, errors and a Rust example.

### `polygon_clip_convex`

**In plain words:** Keeps the part of a polygon inside a convex polygon.

See the [function catalog](docs/pages/functions.md) for buffers, units, errors and a Rust example.

### `polygon_offset`

**In plain words:** Grows or shrinks a polygon by a distance, with sharp corners cut at a limit.

See the [function catalog](docs/pages/functions.md) for buffers, units, errors and a Rust example.

## Framing and window shade (Rust)

### `rafter_cuts`

**In plain words:** Finds the backing angle and side-cut angles of a hip or valley rafter at a right-angle corner. Use it to set saw cuts for the two roof pitches.

See the [function catalog](docs/pages/functions.md) for buffers, units, errors and a Rust example.

### `hip_roof_framing`

**In plain words:** Lists the common, hip and jack rafters of a rectangular hip roof with their counts and lengths. You give a buffer for the list.

See the [function catalog](docs/pages/functions.md) for buffers, units, errors and a Rust example.

### `overhang_fins_shade`

**In plain words:** Finds the part of a window's area shaded by an overhang with side fins. Use it when fins stand at the window sides as well as the overhang above. With no fins the result equals the overhang alone.

See the [function catalog](docs/pages/functions.md) for buffers, units, errors and a Rust example.

### `window_grid_shade`

**In plain words:** Finds the shaded area of a grid of equal windows under one overhang with fins. You give a buffer that receives the shaded area of each window.

See the [function catalog](docs/pages/functions.md) for buffers, units, errors and a Rust example.

## Whole tasks (Rust)

### `stair_design`

**In plain words:** Gives a complete straight stair in one record. Use it to get the layout, the check against your own limits and the opening distance in one call.

See the [function catalog](docs/pages/functions.md) for buffers, units, errors and a Rust example.

### `roof_areas`

**In plain words:** Gives the areas and lengths of a gable or hip roof over a rectangle house. The areas have no waste for cutting: you add it.

See the [function catalog](docs/pages/functions.md) for buffers, units, errors and a Rust example.

Stair winders, clear heights, landings, rafter cuts, framing lists and window-grid shading
are available through the C library and its language bindings. See the
[C examples](docs/c-api.md#stair-openings-framing-and-window-grids).

The [bibliography](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/bibliography.md) names the source of each function.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

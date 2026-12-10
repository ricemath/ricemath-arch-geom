# ricemath-arch-geom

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

```sh
cargo add ricemath-arch-geom
```

Or add this line to `Cargo.toml`:

```toml
[dependencies]
ricemath-arch-geom = "0.1"
```

For `no_std`, turn off the default feature `std`:
`ricemath-arch-geom = { version = "0.1", default-features = false }`.
The import name is `ricemath_arch_geom`. The minimum Rust version is 1.85.

## Example

This example calculates a roof pitch angle and a rafter length.

```rust
use ricemath_arch_geom::{pitch_angle, rafter_length};

// Rise 6 over run 12: the pitch (rise / run) is 0.5.
let angle = pitch_angle(6.0_f64, 12.0).unwrap();
let degrees = angle.to_degrees();
assert!((degrees - 26.565_051_177_077_99).abs() < 1e-12);
// Common rafter over a horizontal run of 12, in the same length unit.
let rafter = rafter_length(12.0_f64, 0.5).unwrap();
assert!((rafter - 13.416_407_864_998_739).abs() < 1e-13);
```

## What you can calculate

- [Roof pitch angle, slope factor and rafter length](docs/guide/roof-pitch-and-rafter-length.md)
- [Stair rise, run and tread layout, with the 2R + T step sum (Blondel)](docs/guide/stair-rise-run-and-tread-layout.md)
- [Ramp slope, run length and landings](docs/guide/ramp-slope-and-landing-layout.md)
- [Polygon area, perimeter and centroid (shoelace formula), and volume under a sloped plane](docs/guide/polygon-area-perimeter-and-centroid.md)
- [Volume of a prismoid, average end area, pyramid frustum, cone frustum and spherical cap](docs/guide/volume-of-prismoid-frustum-and-spherical-cap.md)
- [Hip and valley length, roof surface area and gable end area](docs/guide/hip-and-valley-length-and-roof-area.md)
- [Sun shadow angles, overhang shading and fin shading](docs/guide/sun-shadow-angles-overhang-and-fin-shading.md)
- [Circular arc radius from chord and rise, arc length and segment area](docs/guide/circular-arc-radius-from-chord-and-rise.md)

## Functions

The crate has no fixed unit. Give every length in one unit, written `L` below. Areas are `L^2`
and volumes are `L^3`. Angles are in radians (`rad`). A pitch or slope is the ratio rise / run (no
unit). Every function returns `Result<_, Error>`. The table names the value inside `Ok`. The table
lists all 24 public functions at the crate root.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `pitch_angle` | roof slope angle (rad) | rise (L), run (L) | `atan2(rise, run)`; rise >= 0, run > 0 |
| `pitch_from_angle` | pitch (ratio) | angle (rad) | `tan(angle)`; angle in [0, pi/2) |
| `slope_factor` | slope factor (ratio) | pitch (ratio) | `sqrt(1 + p^2)`; pitch >= 0 |
| `rafter_length` | common rafter length (L) | run (L), pitch (ratio) | overhang and ridge board are not included |
| `stair_layout` | `StairLayout`: risers, treads (counts), riser, total run, nosing line, 2R + T (L), angle (rad) | total rise, largest riser, tread (L) | straight flight with equal risers; at most 2^24 risers |
| `stair_check` | `StairCheck`: riser, tread and 2R + T flags | riser, tread (L), `StairLimits` (L) | inclusive limits that you give |
| `ramp_layout` | `RampLayout`: runs (count), run rise, run length, slope length, total length (L), angle (rad) | total rise (L), largest slope (ratio), largest run rise (L), landing (L) | equal runs, level landings between runs; at most 2^24 runs |
| `ramp_check` | `RampCheck`: slope and rise flags | rise, run (L), largest slope (ratio), largest run rise (L) | a limit met exactly passes |
| `polygon_props` | `PolygonProps`: area, signed area (L^2), perimeter, centroid x and y (L) | vertices `[x, y]` (L) | shoelace formula; simple polygon, either direction |
| `polygon_volume_under_plane` | volume (L^3) | vertices (L), `z0` (L), `gx`, `gy` (ratio) | plane `z = z0 + gx x + gy y`; negative where the plane is below 0 |
| `prismoidal_volume` | volume (L^3) | end, mid and end areas (L^2), length (L) | prismoidal formula |
| `average_end_area_volume` | volume (L^3) | two end areas (L^2), length (L) | average end area method for earthwork |
| `frustum_volume` | volume (L^3) | two parallel areas (L^2), height (L) | pyramid frustum; one area 0 gives a pyramid |
| `cone_frustum_volume` | volume (L^3) | two radii (L), height (L) | truncated cone; one radius 0 gives a cone |
| `spherical_cap_volume` | volume (L^3) | sphere radius (L), cap height (L) | height in [0, 2 radius] |
| `hip_valley` | `HipValley`: plan length, true length (L), pitch (ratio), plan angle, dihedral (rad) | rise (L), two pitches (ratio) | two roof planes over a square corner; dihedral is the angle between the plane normals |
| `roof_surface_area` | sloped roof area (L^2) | plan area (L^2), pitch (ratio) | plan area times the slope factor |
| `gable_end_area` | gable triangle area (L^2) | span (L), pitch (ratio) | symmetric roof |
| `shadow_angles` | `ShadowAngles`: horizontal and vertical shadow angle (rad), facing flag | sun altitude, sun azimuth, wall azimuth (rad) | you supply the sun position; the wall azimuth is of the outward normal |
| `overhang_shade` | shaded fraction of window height (0 to 1) | projection, gap, height (L), vertical shadow angle (rad) | infinitely long overhang |
| `overhang_projection` | overhang projection (L) | gap, height (L), vertical shadow angle (rad), fraction (0 to 1) | projection for a wanted shaded fraction |
| `fin_shade` | shaded fraction of window width (0 to 1) | projection, gap, width (L), horizontal shadow angle (rad) | infinitely tall fin on the sun side |
| `arc_from_chord_rise` | `ArcSegment`: radius, chord, rise, arc length (L), central angle (rad), segment area (L^2) | chord, rise (L) | minor and major arcs |
| `arc_from_radius_angle` | `ArcSegment`: the same six fields | radius (L), central angle (rad) | angle in (0, 2 pi) |

The root also exports the result and limit structs in the table, the `Error` type, the sealed
`Float` trait and the `VERSION` string.

## Errors and number types

`Error::InvalidInput { name, reason }` means that an input is NaN, infinite or out of its range.
The crate checks the inputs first. `name` is the first input that fails. For a polygon outline,
`name` is `"vertices"` (fewer than 3 vertices, a value that is not finite, or zero area). A stair
or ramp count above 2^24 gives `"max_riser"` or `"max_run_rise"`. `Error::NotFinite` means that
the inputs are valid but a result overflows the type. `Error` is `#[non_exhaustive]`. The crate
does not find a self-crossing polygon.

Each function takes `f32` or `f64` through the sealed `Float` trait:

```rust
use ricemath_arch_geom::{Error, rafter_length, slope_factor};

let bad = rafter_length(0.0_f64, 0.5);
assert!(matches!(bad, Err(Error::InvalidInput { name: "run", .. })));
assert_eq!(rafter_length(1e30_f32, 1e10), Err(Error::NotFinite));
let factor = slope_factor(0.75_f32).unwrap();
assert!((factor - 1.25).abs() <= 2.0 * f32::EPSILON);
```

All transcendental math goes through `libm`, so results are bit-identical on every platform.

## Accuracy and validation

- Route O is an mpmath oracle at 60 digits. The generator checks it against a second mpmath route S.
- Route X is numpy and math float64 (a coarse check). Route P is property tests.
- [`docs/validation-report.json`](docs/validation-report.json) covers 24 functions with 731 `f64`
  and 703 `f32` fixture rows.
- The largest route O error is 15.01 (`f64`) and 17.63 (`f32`), both for `shadow_angles`. For the
  other functions it is at most 1.582. The unit is `EPSILON * scale` of each row.
- These values are maxima over the fixture rows, not bounds for every input. Counts and flags are
  exact.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (package `pyrmatharchgeom`).
Status: complete, not yet published. See [docs/python.md](docs/python.md).
The `pyrmatharchgeom` package uses standard-library ctypes over the C library, with f64/f32 calls and typed errors.
The PyPI package is `pyrmatharchgeom` (`pip install pyrmatharchgeom`, platform wheels); see [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over the Rust core for C, with 32 functions in `f64` and `f32`.
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over the Rust core for WebAssembly, with a JavaScript wrapper for Node and browsers.
Install from npm: `npm install @ricemath/arch-geom`. Use Node 22 or later.
Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `archgeom`, standard library only).
Install: `go get ricemath.com/arch-geom@latest`. Documentation: https://pkg.go.dev/ricemath.com/arch-geom
Status: complete, not yet published. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`Math::RiceMath::ArchGeom`, with FFI::Platypus).
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office add-in for Excel, with one custom function for each core function.
Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel as an XLL add-in (64-bit Excel for Windows only).
Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave, through one MEX gateway.
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The table gives the sources that `spec/*.yaml` cites. No source text was read, so the read state of
each source is `none`.

| Subject or source | Used for | Locator | Read |
|---|---|---|---|
| Roof framing geometry (pitch, slope factor, common rafter), as in carpentry and building construction texts | pitch and rafter | missing | none |
| Roof framing geometry of hips and valleys, as in carpentry texts | roof functions, written from the plane equations | missing | none |
| Stair geometry (riser and tread, the 2R + T step rule attributed to Blondel), as in architectural texts | stairs | missing | none |
| Ramp geometry (slope, runs and landings), as in architectural texts | ramps | missing | none |
| Green's theorem and the shoelace (surveyor's) formula | polygons | missing | none |
| Elementary plane and solid geometry and trigonometry (textbook relations) | volumes and arcs | missing | none |
| Shadow angle geometry of overhangs and fins (horizontal and vertical shadow angles), as in building physics and architectural texts | shading | missing | none |
| mpmath 1.4.1 (BSD-3-Clause) | route O and S values only | called, source not read | none |
| numpy 2.5.5 (BSD-3-Clause) | route X values and the float mirror only | called, source not read | none |

Licence: MIT OR Apache-2.0. [`NOTICE`](NOTICE) gives the third-party material that we used to
design and check the crate.

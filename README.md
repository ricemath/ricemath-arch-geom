# ricemath-arch-geom

Architectural geometry in Rust for `f32` and `f64`: roof pitch, slope factor and rafter length, hips and
valleys of roofs, the area of a roof plane and a gable end, the layout of straight stairs and ramps with
checks against limits that the caller gives, polygon area takeoffs (area, perimeter, centroid, the volume
under a sloped plane), volumes of prismoids, frustums and spherical caps, the shadow angles of the sun on
a wall with the shade of overhangs and fins, and circular arcs from a chord and a rise. No allocation,
`no_std`, no unsafe code, results bit-identical on every platform (all transcendental math through
`libm`).

## Status: release 0.1 ready for the owner

Release 0.1.0 is ready for the owner to publish. Nothing is on crates.io yet;
`publish = false` remains set. See the [release checklist](docs/release-checklist-0.1.md).

Every function is checked against an mpmath oracle at 60 digits with a second, independent mpmath route
(for example Green's theorem by quadrature along each polygon edge, the plane normals of a roof, the sun
vector and the wall normal), with bounds of a few units of rounding measured with a float mirror of the
stated method, and against numpy float64 values as a coarse check.

```rust
use ricemath_arch_geom::{pitch_angle, rafter_length};

// A 6 in 12 roof (pitch 0.5) over a horizontal run of 12: 26.57 degrees, rafter 13.42.
let a = pitch_angle(6.0_f64, 12.0).unwrap();
assert!((a.to_degrees() - 26.565_051_177_077_99).abs() < 1e-12);
let l = rafter_length(12.0_f64, 0.5).unwrap();
assert!((l - 13.416_407_864_998_739).abs() < 1e-13);
```

```rust
use ricemath_arch_geom::{polygon_props, stair_layout};

// Arbitrary geometry inputs, all lengths in one unit.
let flight = stair_layout(3.0_f64, 0.25, 0.5).unwrap();
assert_eq!(flight.risers, 12);
assert_eq!(flight.treads, 11);
let footprint = polygon_props(&[
    [0.0_f64, 0.0], [2.0, 0.0], [2.0, flight.total_run], [0.0, flight.total_run],
]).unwrap();
assert!((footprint.area - 11.0).abs() < 1e-12);
```

The crate is unit-neutral: the caller gives every length in one unit and gets areas and volumes in that
unit squared and cubed; angles are in radians; a pitch is rise / run.

This crate is a calculation library of pure geometry, not a code-compliance tool. It holds no limit,
factor, table or clause of a building code or a design standard: a check compares with the limits that
the caller gives. Check every result that a design depends on.

## Functions

All inputs are finite. Ranges summarize `spec/*.yaml`; see the API docs for argument details.
Overflow gives `Error::NotFinite`, including the tested `f32` overflow cases.
The last two columns copy the largest route O errors from
[`docs/validation-report.json`](docs/validation-report.json), in units of each fixture row's
`EPSILON * scale`: `abs(result - oracle) / (EPSILON * scale)`. These are measured fixture
maxima, not bounds for every input. Counts and flags are exact. The `StairCheck::all_ok`
and `RampCheck::all_ok` methods combine their check flags.

| Function | What it gives | Stated range (short form) | Route O f64 | Route O f32 |
|---|---|---|---:|---:|
| `pitch_angle` | Angle of a roof pitch | rise >= 0; run > 0 | 7.517e-01 | 5.659e-01 |
| `pitch_from_angle` | Pitch of an angle | angle in [0, pi/2) | 5.000e-01 | 4.328e-01 |
| `slope_factor` | Slope factor | pitch >= 0 | 9.965e-01 | 2.793e-01 |
| `rafter_length` | Common rafter length | run > 0; pitch >= 0 | 5.060e-01 | 4.213e-01 |
| `stair_layout` | Straight flight layout from total rise | lengths > 0; at most 2^24 risers | 8.503e-01 | 5.427e-01 |
| `stair_check` | Riser, tread and 2R + T checks against caller limits | lengths > 0; limits >= 0, min <= max | 0.000e+00 | 0.000e+00 |
| `ramp_layout` | Equal ramp runs with landings | lengths, slope > 0; landing >= 0; at most 2^24 runs | 8.523e-01 | 6.377e-01 |
| `ramp_check` | Run slope and rise checks against caller limits | lengths, slope > 0 | 0.000e+00 | 0.000e+00 |
| `polygon_props` | Area, signed area, perimeter and centroid | simple polygon; at least 3 finite vertices; nonzero area; either orientation | 1.212e+00 | 6.171e-01 |
| `polygon_volume_under_plane` | Volume under a sloped plane over a polygon | same polygon range; finite plane coefficients | 9.127e-01 | 4.944e-01 |
| `prismoidal_volume` | Prismoid volume | areas >= 0; length > 0 | 0.000e+00 | 1.684e-01 |
| `average_end_area_volume` | Average end area volume | areas >= 0; length > 0 | 6.944e-01 | 1.250e-01 |
| `frustum_volume` | Pyramid frustum volume | areas >= 0; height > 0 | 5.082e-01 | 2.403e-01 |
| `cone_frustum_volume` | Cone frustum volume | radii >= 0; height > 0 | 1.091e+00 | 1.052e+00 |
| `spherical_cap_volume` | Spherical cap volume | radius > 0; height in [0, 2 radius] | 1.078e+00 | 6.460e-01 |
| `hip_valley` | Hip or valley lengths, pitch, plan angle and dihedral over a square corner | rise and both pitches > 0 | 9.549e-01 | 8.591e-01 |
| `roof_surface_area` | Area of a roof plane | plan area > 0; pitch >= 0 | 9.541e-01 | 2.731e-01 |
| `gable_end_area` | Gable end area | span > 0; pitch >= 0 | 0.000e+00 | 5.144e-01 |
| `shadow_angles` | Horizontal and vertical shadow angles of the sun on a wall | altitude in [-pi/2, pi/2]; azimuths in [-2 pi, 2 pi] | 1.501e+01 | 1.763e+01 |
| `overhang_shade` | Window height fraction shaded by an overhang | lengths > 0; gap >= 0; angle in [0, pi/2) | 8.634e-01 | 7.790e-01 |
| `overhang_projection` | Projection for a requested shaded fraction | height > 0; gap >= 0; angle in (0, pi/2); fraction in [0, 1] | 8.652e-01 | 4.078e-01 |
| `fin_shade` | Window width fraction shaded by a fin | lengths > 0; gap >= 0; absolute angle < pi/2 | 5.393e-01 | 2.677e-01 |
| `arc_from_chord_rise` | Radius, angle, chord, rise, arc length and segment area from chord and rise | chord, rise > 0; minor and major arcs | 1.482e+00 | 1.429e+00 |
| `arc_from_radius_angle` | Radius, angle, chord, rise, arc length and segment area from radius and angle | radius > 0; angle in (0, 2 pi) | 1.582e+00 | 1.482e+00 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.

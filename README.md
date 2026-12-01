# ricemath-arch-geom

Architectural geometry in Rust for `f32` and `f64`: roof pitch, slope factor and rafter length, hips and
valleys of roofs, the area of a roof plane and a gable end, the layout of straight stairs and ramps with
checks against limits that the caller gives, polygon area takeoffs (area, perimeter, centroid, the volume
under a sloped plane), volumes of prismoids, frustums and spherical caps, the shadow angles of the sun on
a wall with the shade of overhangs and fins, and circular arcs from a chord and a rise. No allocation,
`no_std`, no unsafe code, results bit-identical on every platform (all transcendental math through
`libm`).

## Status: started, nothing published

The repository is seeded: the shared API (`Float`, `Error`), the roof pitch functions, the oracle
fixtures of every planned item and the gate. The SkyBuild factory writes the other items row by row
(`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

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

The crate is unit-neutral: the caller gives every length in one unit and gets areas and volumes in that
unit squared and cubed; angles are in radians; a pitch is rise / run.

This crate is a calculation library of pure geometry, not a code-compliance tool. It holds no limit,
factor, table or clause of a building code or a design standard: a check compares with the limits that
the caller gives. Check every result that a design depends on.

## Functions

The release row fills this table (item, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.

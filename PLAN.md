# PLAN: ricemath-arch-geom

Status 2026-12-01: all rows of release 0.1 are done; release 0.1.0 is ready for the owner to
publish. Nothing is published; `publish = false` stays in place until the owner releases it.
Plan source: the owner's `ricemathplan` directory (domains/struct-structural-architectural.md
row STRUCT-9, risk "low", milestone S2).

## Why this crate is still worth it (risk and overlap check)

1. The plan row has risk "low" and names no overlap. The polygon area overlaps `ricemath-sections`
   (STRUCT-1), but sections gives second moments for structural work; this crate gives takeoffs (area,
   perimeter, the volume under a sloped plane) and the other geometry of building design.
2. `no_std`, `f32` and no allocation: the functions run in calculator pages (WebAssembly) for stairs,
   ramps, roofs and shading, the most common geometry questions of building design, and on small devices.
3. Every value is checked by two mpmath routes at 60 digits (largest difference 2e-54 of the value) and by
   numpy float64, with committed fixtures that any port can replay; counts and pass flags are exact.
4. Provenance is clean: written from elementary geometry; no code of another program and no building
   code read. The plan row says "code limits as user inputs, not embedded": the checks take every limit
   from the caller (owner decision D13).
5. The sun position comes from the caller (for example `ricemath-solar`, BUILD-4); it is not a dependency.

## Scope of release 0.1

Architectural geometry, pure geometry, for `f32` and `f64`:

- `pitch_angle`, `pitch_from_angle`, `slope_factor`, `rafter_length` (seed).
- `stair_layout`, `stair_check` with `StairLayout`, `StairLimits`, `StairCheck`.
- `ramp_layout`, `ramp_check` with `RampLayout`, `RampCheck`.
- `polygon_props`, `polygon_volume_under_plane` with `PolygonProps`.
- `prismoidal_volume`, `average_end_area_volume`, `frustum_volume`, `cone_frustum_volume`,
  `spherical_cap_volume`.
- `hip_valley`, `roof_surface_area`, `gable_end_area` with `HipValley`.
- `shadow_angles`, `overhang_shade`, `overhang_projection`, `fin_shade` with `ShadowAngles`.
- `arc_from_chord_rise`, `arc_from_radius_angle` with `ArcSegment`.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; dependency `libm` only, no dev-dependency, no other ricemath crate. The crate is
unit-neutral: the caller gives all lengths in one unit and gets areas in unit^2 and volumes in unit^3;
angles are in radians; a pitch is the ratio rise / run.

Adjustments to the plan row STRUCT-9 (2026-12-01). The owner can change each one:

1. Owner gate D13: no limit, factor or table of a building code (riser and tread limits, ramp slopes,
   headroom, guard heights) is in the crate, its docs, its specs or its fixtures. The checks compare with
   limits that the caller gives; the fixture limits are arbitrary test numbers, not code values.
2. Stairs: straight flights with equal risers (the count is the ceiling of the total rise over the largest
   riser). Spiral stairs are implemented (`spec/spiral_stair.yaml`); winders, headroom and landings of stairs are implemented (`spec/stair_winder.yaml`, `spec/stair_headroom.yaml`).
3. Ramps: equal runs at the largest slope with level landings between them. Curved ramps are implemented (`spec/curved_ramp.yaml`); cross slopes are later.
4. Polygon takeoffs: simple polygons (no self-crossing; not checked), either orientation; area, perimeter,
   centroid and the volume between the polygon and a sloped plane. Polygons with holes and grid volumes are implemented (`spec/polygon_holes.yaml`,
   `spec/grid_volume.yaml`); clipping and triangulation are implemented (`spec/polygon_clip.yaml`, `spec/polygon_triangulate.yaml`); offsets (wall thickness) remain later (see `docs/expansion/x50-polygon-offsets-clipping-tri.md`).
5. Roofs: the hip or valley of two planes over a right-angle corner, the area of a roof plane, the gable
   end area. Corners at other plan angles are implemented (`spec/roof_corner.yaml`); the backing and side cuts of rafters and roof framing lists are
   later.
6. Sun shading: the shadow angles from a sun position of the caller, an infinitely long overhang and an
   infinitely tall fin. Finite overhangs are implemented (`spec/finite_overhang.yaml`); combined overhangs and fins and shaded areas of window grids are
   later. Solar position is the job of `ricemath-solar` (BUILD-4).
7. Circular arcs (arches, curved walls, bay windows): added from the plan word "general geometry"; the
   segment area uses a series below an angle of 1 because `angle - sin(angle)` cancels.

## Design points

| Point | Rule |
|---|---|
| D1 | `Float` (`src/float.rs`): a sealed trait for `f32` and `f64` with the constants (`PI`, `FRAC_PI_2`, `TAU`, `EPSILON`) and the `libm` functions the crate needs (sqrt, hypot, sin, cos, tan, atan, atan2, floor, ceil); `from_f64` rounds to the type; `to_count` gives a whole number in `[0, 2^24]` as `u32`. |
| D2 | Unit-neutral inputs; radians; no unit types. A pitch is rise / run; an azimuth is in the convention of the caller (only differences are used). |
| D3 | `Error` (`src/error.rs`, `#[non_exhaustive]`): `InvalidInput { name, reason }`, `NotFinite` (a result overflows the type). Inputs are checked first, in the order of the arguments; helpers `crate::error::{invalid, check_finite, check_positive, check_nonnegative, finite}`. |
| D4 | Input rules: lengths, areas of a plan, spans, slopes finite and > 0; rises of a pitch, pitches, gaps, areas and radii of a solid, landings finite and >= 0; angles with their stated ranges; limits finite and >= 0 with min <= max; a vertex slice has at least 3 finite vertices and a nonzero area. |
| D5 | Multi-value results are structs with named public fields (field order = fixture `index`); a count is `u32`; a pass flag is `bool` (fixture 1 or 0). A struct with flags has a `#[must_use] fn all_ok(&self) -> bool`. |
| D6 | Pitch (seed): `atan2(rise, run)`, `tan(angle)`, `hypot(1, pitch)`, `run * hypot(1, pitch)`. |
| D7 | Polygons: the shoelace sums are made about the first vertex, so a polygon far from the origin keeps its accuracy (the fixtures hold a hexagon moved by 3e9 where the plain sums about the origin fail); the summation order is stated in the stub. |
| D8 | Counts: `n = max(ceil(total / step), 1)` with at most 2^24 (exact in `f32`); larger counts are an `InvalidInput` of the step. |
| D9 | No allocation and no slice indexing in `src/` (lint `indexing_slicing`); a vertex slice is read with iterators (`zip` with `cycle().skip(1)`). |
| D10 | Accuracy. Each fixture row holds its bound `|y - o| <= k * eps * |o|` (eps of the type). `k` is the smallest power of two at least 4 times the largest error of a float mirror of the stated method (`tools/oracle/mirror.py`, numpy, same type), at least 16. A throwaway Rust version of every stub method (not committed) passed every row of both files in the seed session (largest error 1.6 units of `eps * |o|`, 17.6 for the shadow angles where the wrap by a rounded 2 pi meets a small angle). Counts and flags are exact. |
| D11 | Hard cases in the fixtures: `f32` overflow of a result (`NotFinite` rows), a polygon far from the origin, a nearly flat triangle, tiny and huge coordinates, vertices that round to zero area in `f32`; exact riser counts (2800 / 175) and limits met exactly; a rise of 1e-12 of the chord (the series of `angle - sin(angle)`), a semicircle and more, an angle near 2 pi; azimuth differences that wrap one and two times; the sun behind the wall; clamped shade fractions 0 and 1. |
| D12 | One public module per row, declared in the seed. A stub holds only its doc (row, signatures, method). Only the seed items are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded. Each spec cites its subject
with `read: none` and no locator (`PROVENANCE.md`).

| Route | What | Where |
|---|---|---|
| O | mpmath at 60 digits of the stated closed form (the segment area and the radius-angle forms at 120 digits), with the inputs rounded to the type | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath calculation: asin, sin / cos and the distance of end points in place of atan2, tan and hypot; the counts by a search; Green's theorem by `mpmath.quad` along each polygon edge; `mpmath.quad` of the cross-section area along each solid; the plane normals and their cross product for hips and valleys; the sun vector and the wall normal for the shadow angles; `mpmath.quad` of the height of a circular segment. The generator stops when O and S differ by more than 1e-30 of the value (largest 2e-54 over 634 values) | the generator only |
| X | numpy and math float64 of the plain forms (no local origin, no series): a coarse check; dropped where it fails | the `x` column |
| P | Properties in the test files: round trips, shifts and mirror images of polygons, limits, the input error rows | the test files |

There is no independent package for these functions in the oracle environment (fluids, ht, gsw, acoustics,
miepython, scipy have none): route X is numpy and math only.

Fixture rows: 731 (f64) and 703 (f32); function counts are in the row drafts and the test files.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
items are set from a float mirror of the method stated in the stub doc, not from the code of the row. If a
row cannot meet a tolerance with a correct method, the author does not change the fixture and writes in the
commit message: the function, the fixture rows (case, index), the largest measured error in units of the
fixture bound, and the method used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, pitch, oracle, fixtures, stubs, specs, gate | - |
| STAIR-LAYOUT-AND-CHECK | `stair`: 2 functions, 3 structs | - |
| RAMP-LAYOUT-AND-CHECK | `ramp`: 2 functions, 2 structs | - |
| POLYGON-TAKEOFF | `polygon`: 2 functions, 1 struct | - |
| VOLUME-TAKEOFF | `volume`: 5 functions | - |
| ROOF-HIP-VALLEY | `roof`: 3 functions, 1 struct | - |
| SUN-SHADING | `shade`: 4 functions, 1 struct | - |
| ARC-SEGMENT | `arc`: 2 functions, 1 struct | - |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `tests/validation_report.rs`, `docs/validation-report.json` | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: 24 functions in f64 and f32, stateless codes, error details, generated header, `no_std` static library, smoke, replay and thread tests, `docs/c-api.md` | RELEASE-0-1-DRY-RUN |
| WASM-1 to -4 | WebAssembly module, private JavaScript wrapper, declarations, native-bit fixture replay, gate and `docs/wasm.md` example | C-LIBRARY-1 to -7 |
| PYTHON-1 to -4 | Python ctypes package, typed results and errors, equal-bit fixture and thread tests, gate and `docs/python.md` example (not published, no wheel) | C-LIBRARY-1 to -7 |

Each function row edits only its own module file and spec file and creates its own test file, so the seven
rows without a dependency run in parallel without conflicts.

## Later (not 0.1)

Cross slopes, wall offsets (see the X50 expansion note), rafter cuts, combined shading
devices, shaded areas of windows, units, the Python package, calculator pages,
WebAssembly, the platform matrix. Building-code limits stay out (owner decision D13): a later, separate
crate may hold them after the legal check R4-7.

## Not measured or not done in the seed

- The stub methods were checked by a throwaway Rust version in the seed session (not committed): each
  row still writes and tests its own code.
- The float mirror uses the C library of the host for sin, cos, tan, atan, atan2 and hypot; the crate uses
  `libm`; the factor 4 covers the difference.
- No comparison with worked examples of books (not read, not on this machine).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.

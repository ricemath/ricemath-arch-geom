# Expansion plan for ricemath-arch-geom (after release 0.1)

Scope: this document is a plan. It adds no code. Inputs read: PLAN.md ("Later (not 0.1)"), spec/,
the `pub use` lines of src/lib.rs and PROVENANCE.md. Shelf row: STRUCT-9.

SKIPPED: download of upstream sources (no network call was made; the run used the repository only).
SKIPPED: upstream docstrings of mpmath, numpy and scipy were not read; the candidates below come from
the names of the catalog, PLAN.md and textbook topics. A later row must read them at the pinned version.

Reading the columns. Oracle route: O = mpmath at high precision, X = float64 cross check, P = property
test (as in spec/). Size: rows of size m; a Rust function with spec, oracle and fixtures is 1 to 2 rows,
and each binding (C, wasm, Go, ctypes, pyo3) adds work. Fixture values come only from tools/oracle.
No candidate holds a limit, factor or table of a building code (owner decision D13).

## Candidates

| # | Kind | Name and Rust sketch | Why a user wants it (source) | Source and licence | Route | Size | Needs |
|---|------|----------------------|------------------------------|--------------------|-------|------|-------|
| 1 | Convenience | `slope_convert(from: SlopeForm<T>) -> Result<Slope<T>, Error>` (ratio, percent, angle, 1:n, rise per 12) | Plans give a ramp or roof slope in one form and the checks need another (frequent use) | Textbook trigonometry; no upstream; no licence issue | O, X, P | 1 row, + bindings | none |
| 2 | Convenience | `stair_from_counts(total_rise: T, risers: u32, tread: T) -> Result<StairLayout<T>, Error>` | A designer fixes the riser count, not a maximum riser (stair texts) | Textbook; none | O, X, P | 1 row | none |
| 3 | Convenience | `stair_from_angle(total_rise: T, angle: T, max_riser: T) -> Result<StairLayout<T>, Error>` | The angle is the given quantity on site sketches (stair texts) | Textbook; none | O, X, P | 1 row | none |
| 4 | Convenience | `ramp_from_length(total_rise: T, available_run: T, landing: T) -> Result<RampLayout<T>, Error>` | Inverse form: the site gives the run, the user wants the slope (frequent use) | Textbook; none | O, X, P | 1 row | none |
| 5 | Convenience | `polygon_props_flat(xy: &[T]) -> Result<PolygonProps<T>, Error>` and batch `polygon_props_many` | Takeoff data arrives as flat coordinate lists; saves a copy (frequent use) | Textbook shoelace; none | O, X, P | 1 row | none |
| 6 | Convenience | `grid_cut_fill(heights, columns, dx, dy, datum) -> Result<CutFill<T>, Error>` | Earthwork needs cut and fill apart, not the net (earthwork texts; scipy integrate names the rule only) | Textbook; scipy BSD-3-Clause for oracle calls | O, X, P | 1 to 2 rows | none |
| 7 | Convenience | `roof_area_from_rise_per_run(plan_area: T, rise: T, run: T)` | Roof pitch is stated as rise per 12 in many plans (roof framing texts) | Textbook; none | O, X, P | 1 row | needs #1 first |
| 8 | Sibling | `rafter_cuts(pitch: T, width: T) -> Result<RafterCuts<T>, Error>` (plumb, seat, bird's mouth angles and lengths) | PLAN.md lists rafter cuts as later; the reason was "after roof corners"; roof_corner now exists, so the reason no longer holds | Roof framing texts; none | O, X, P | 2 rows | none |
| 9 | Sibling | `stair_headroom(layout, clear: T) -> Result<Headroom<T>, Error>` | PLAN.md: later because it needs a floor opening model; the reason holds in part: only the opening length is geometry | Textbook; none | O, X, P | 1 to 2 rows | an owner choice on the opening model |
| 10 | Sibling | `cross_slope(rise: T, width: T)` and `resultant_slope(longitudinal, cross)` | PLAN.md: later with ramps; the reason (ramp first) no longer holds | Textbook; none | O, X, P | 1 row | none |
| 11 | Sibling | `polygon_offset(ring, distance) -> Result<Vec<..>, Error>` (wall offsets) | PLAN.md: later because of self-intersection cases; the reason still holds | Textbook; a paper may be needed (Clipper uses Boost licence: do not read) | O, P | 3 rows | research, owner check of licence |
| 12 | Sibling | `polygon_clip_convex(subject, clip)` and `triangulate_ear_clip(ring)` | PLAN.md: later; the reason (robust predicates) still holds | Textbook algorithms (Sutherland-Hodgman, ear clipping); scipy.spatial wraps Qhull, which has its own terms: owner check | O, P | 3 rows | robust-predicate research |
| 13 | Adjacent | `point_in_polygon(ring, p) -> Result<Containment, Error>` and holes form | Takeoff and hole checks need containment; polygon_holes states it does no containment check (spec/polygon_holes.yaml) | Textbook winding number; none | O, X, P | 1 row | none |
| 14 | Adjacent | `window_shaded_area(window, overhang, fin, angles)` | Combined overhang and fin shade of a window; PLAN.md lists it as later | Textbook; none | O, X, P | 2 rows | none |
| 15 | Adjacent | Sun position (altitude, azimuth from time and place) | Shading inputs today are given by hand; owner crate: ricemath-solar (BUILD-4), not this one | Paper or upstream of that crate | O | not here | another crate |
| 16 | Adjacent | Feet-inch parse and unit conversion for lengths | Plans use feet and inches; owner crate: a units crate (PLAN.md lists units as later) | Textbook; none | O, P | not here | another crate |
| 17 | Adjacent | Code limit tables for stairs and ramps | Users want them; owner crate: a separate code crate after the legal check R4-7 | Building codes: own terms | none | not here | owner decision D13, legal check |

## Ranked list (best use for size first)

1. `slope_convert` (#1): proposed/slope_convert.yaml. Decide: the set of forms and the name of the percent form.
2. `stair_from_counts` (#2): proposed/stair_from_counts.yaml. Decide: reuse of StairLayout, rounding of risers.
3. `point_in_polygon` (#13): proposed/point_in_polygon.yaml. Decide: boundary points inside or on the edge (a three-valued result).
4. `rafter_cuts` (#8): proposed/rafter_cuts.yaml. Decide: the cut names and the angle convention (from plumb or from level).
5. `grid_cut_fill` (#6): proposed/grid_cut_fill.yaml. Decide: the rule on cells crossed by the datum.
6. `ramp_from_length` (#4). Decide: what the result is when the run is too short for the slope limit of the caller.
7. `polygon_props_flat` (#5). Decide: the batch form needs an allocation-free signature.
8. `stair_from_angle` (#3). Decide: the order of rounding when the angle and the maximum riser disagree.
9. `cross_slope` (#10). Decide: sign convention.
10. `window_shaded_area` (#14). Decide: the overlap rule of overhang and fin.
11. `roof_area_from_rise_per_run` (#7). Decide: it may be left out when #1 is done.
12. `stair_headroom` (#9). Decide: the opening model.
13. `polygon_clip_convex` and `triangulate_ear_clip` (#12). Decide: the predicate research and the Qhull-free route.
14. `polygon_offset` (#11). Decide: the licence check and the self-intersection policy.
15. #15, #16, #17: for other crates; nothing is decided here.

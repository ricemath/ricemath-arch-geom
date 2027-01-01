# archgeom, for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-arch-geom/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-arch-geom/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-arch-geom/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-arch-geom/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-arch-geom/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-arch-geom/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-arch-geom/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-arch-geom/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-arch-geom/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-arch-geom/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-arch-geom/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-arch-geom/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-arch-geom/blob/main/cobol/README.md)

This library is a set of calculations for computer programs that work with building shapes.
It works out lengths, areas and volumes from numbers that you give.
Builders, designers and people who write calculation tools can use it.
For example, you can find the length of a sloping roof beam from its horizontal reach and roof steepness.
You can also find how much a roof shade covers a window.
You choose the units and the limits for each check.

`archgeom` is the R package of this library, version 0.1.1. It links the C library of this repository as a static library, so the installed package does not need the build folder. The R code has no geometry formulas of its own. Each function takes the argument `single`; with `single = TRUE` the library computes in single precision.

## Install

You need R, a C compiler and the built C library. Build the library once, then install the package from a checkout:

```sh
git clone https://github.com/ricemath/ricemath-arch-geom
cd ricemath-arch-geom
cargo build --release -p ricemath-arch-geom-capi
R CMD INSTALL r
```

The package is in no package registry. To build with the library in another place, set `RICEMATH_CAPI_INCLUDE` to the folder with `ricemath_archgeom.h` and `RICEMATH_CAPI_LIB` to the folder with the library before `R CMD INSTALL`.

## Quick start

```r
library(archgeom)
rafter_length(run = 4, pitch = 0.75)
```

```text
[1] 5
```

## Functions

Use one length unit for all inputs. Areas use its square and volumes its cube. Angles are in radians. A result is a number, or a named list when it has several parts. Whole-number counts are R integers and yes-or-no results are `TRUE` or `FALSE`. A list of points is a two-column matrix of x and y, or a vector of x,y pairs.

### `pitch_angle`

**Call:** `pitch_angle(rise, run, single = FALSE)`

**In plain words:** Tells you how steep a roof is as an angle. Use it when you know the height gained over a horizontal distance.

**Inputs:** `rise` (L), height gained, nonnegative; `run` (L), horizontal reach, positive.

**Result:** Slope angle in radians.

**It fails when:** An input is not finite or is outside its range.

**Method:** Uses the two-input inverse tangent of rise and run.

### `pitch_from_angle`

**Call:** `pitch_from_angle(angle, single = FALSE)`

**In plain words:** Converts a roof angle to the height gained for each unit of horizontal distance. Use it when another tool gives you an angle.

**Inputs:** `angle` (radians), slope above horizontal, at least 0 and less than pi/2.

**Result:** Pitch as a ratio with no unit.

**It fails when:** The angle is not finite or is outside its range, or the result overflows.

**Method:** Takes the tangent of the angle.

### `slope_factor`

**Call:** `slope_factor(pitch, single = FALSE)`

**In plain words:** Tells you how much longer a sloping line is than its horizontal reach. Use it to convert a horizontal length or area to one along the slope.

**Inputs:** `pitch` (ratio, no unit), rise per unit run, nonnegative.

**Result:** Length multiplier with no unit.

**It fails when:** Pitch is not finite or is negative, or the result overflows.

**Method:** Finds the length of a right triangle with sides one and pitch.

### `rafter_length`

**Call:** `rafter_length(run, pitch, single = FALSE)`

**In plain words:** Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. Add any overhang to the reach first. Make your own allowance for the ridge board.

**Inputs:** `run` (L), horizontal reach, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Length along the rafter (L).

**It fails when:** An input is not finite or is outside its range, or the length overflows.

**Method:** Multiplies the run by the slope factor.

### `hip_valley`

**Call:** `hip_valley(rise, pitch_a, pitch_b, single = FALSE)`

**In plain words:** Finds the length and direction of a roof join above a right-angle corner. Use it for a hip or valley where two roof slopes meet.

**Inputs:** `rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), the two roof pitches, positive.

**Result:** `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

**It fails when:** An input is not finite or positive, or a result is not finite.

**Method:** Finds the intersection of two roof planes above a right-angle plan corner.

### `hip_valley_at_corner`

**Call:** `hip_valley_at_corner(rise, pitch_a, pitch_b, corner, single = FALSE)`

**In plain words:** Finds a roof join above a corner that need not be a right angle. Use it for a hip or valley above an angled building corner.

**Inputs:** `rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), roof pitches, positive; `corner` (radians), interior plan corner angle, greater than 0 and less than pi.

**Result:** `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

**It fails when:** An input is not finite or is outside its range, or a checked calculation is not finite.

**Method:** Solves the roof-plane intersection at the supplied corner angle.

### `roof_surface_area`

**Call:** `roof_surface_area(plan_area, pitch, single = FALSE)`

**In plain words:** Finds how much sloping roof surface covers a horizontal area. Use it to estimate the area of roofing material for one roof plane.

**Inputs:** `plan_area` (L²), area seen from above, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Sloping surface area (L²).

**It fails when:** An input is not finite or is outside its range, or the area is not finite.

**Method:** Multiplies plan area by the slope factor.

### `gable_end_area`

**Call:** `gable_end_area(span, pitch, single = FALSE)`

**In plain words:** Finds the triangular wall area below a roof with two equal slopes. Use it when you know the full roof width and steepness.

**Inputs:** `span` (L), full width between the roof supports, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Gable triangle area (L²).

**It fails when:** An input is not finite or is outside its range, or the area is not finite.

**Method:** Uses the triangle area with the rise implied by half the span.

### `prismoidal_volume`

**Call:** `prismoidal_volume(a1, am, a2, length, single = FALSE)`

**In plain words:** Finds a solid's volume from slices at its two ends and middle. Use it when the middle size helps describe a changing shape.

**Inputs:** `a1`, `am`, `a2` (L²), first-end, middle and second-end cross-section areas, nonnegative; `length` (L), distance between ends, positive.

**Result:** Volume (L³), exact for a prismoid.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Uses the prismoidal weighted average of the end and middle areas.

### `average_end_area_volume`

**Call:** `average_end_area_volume(a1, a2, length, single = FALSE)`

**In plain words:** Estimates volume from the areas at two ends. Use it when you have end measurements but no middle measurement.

**Inputs:** `a1`, `a2` (L²), end cross-section areas, nonnegative; `length` (L), distance between ends, positive.

**Result:** Volume (L³), exact when cross-section area changes at a constant rate along the length.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Multiplies the mean of the end areas by the length.

### `frustum_volume`

**Call:** `frustum_volume(a1, a2, height, single = FALSE)`

**In plain words:** Finds the volume of a pyramid with its tip cut off. Use it when the two parallel ends have the same shape at different sizes. One end may be a point.

**Inputs:** `a1`, `a2` (L²), areas of the similar parallel ends, nonnegative; `height` (L), perpendicular distance between ends, positive.

**Result:** Volume (L³).

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Uses the pyramid-frustum formula with the geometric mean of the end areas.

### `cone_frustum_volume`

**Call:** `cone_frustum_volume(r1, r2, height, single = FALSE)`

**In plain words:** Finds the volume of a cone with its tip cut off. Use it for a solid with two circular parallel ends. One end may be a point.

**Inputs:** `r1`, `r2` (L), end radii, nonnegative; `height` (L), perpendicular distance between ends, positive.

**Result:** Volume (L³).

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Uses the circular cone-frustum formula.

### `spherical_cap_volume`

**Call:** `spherical_cap_volume(radius, height, single = FALSE)`

**In plain words:** Finds the volume of a rounded cap cut from a sphere. Use it when you know the sphere size and the cap height.

**Inputs:** `radius` (L), sphere radius, positive; `height` (L), distance from the cut plane to the cap top, from 0 through twice the radius, inclusive.

**Result:** Volume (L³); zero height gives zero volume.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Uses the spherical-cap formula.

### `arc_from_chord_rise`

**Call:** `arc_from_chord_rise(chord, rise, single = FALSE)`

**In plain words:** Finds the circle size and curved length of an arch from its width and rise. Use it when you can measure the straight distance between the ends and the greatest height above that line.

**Inputs:** `chord` (L), straight distance between arc ends, positive; `rise` (L), greatest distance from chord to arc, positive. Rise may exceed half the chord for an arc larger than a semicircle.

**Result:** `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

**It fails when:** An input is not finite or positive, or a result is not finite.

**Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

### `arc_from_radius_angle`

**Call:** `arc_from_radius_angle(radius, angle, single = FALSE)`

**In plain words:** Finds the size of a circular arc when you know its circle radius and angle. Use it to find the curved length or the area between the arc and its straight chord.

**Inputs:** `radius` (L), circle radius, positive; `angle` (radians), central angle, greater than 0 and less than TAU.

**Result:** `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

**It fails when:** An input is not finite or is outside its range, or a result is not finite.

**Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

### `stair_layout`

**Call:** `stair_layout(total_rise, max_riser, tread, single = FALSE)`

**In plain words:** Splits a stair height into equal steps. Use it to find the number of steps and the floor space for a straight stair.

**Inputs:** `total_rise` (L), floor-to-floor height, positive; `max_riser` (L), your largest permitted step height, positive; `tread` (L), depth of each tread, positive.

**Result:** `StairLayout`: riser and tread counts; riser height, total horizontal run, nosing-line length and step sum (L); stair angle (radians). There is one fewer tread than risers. The upper floor is the last step.

**It fails when:** An input is not finite or is outside its range, more than 16,777,216 risers are needed, or a result overflows.

**Method:** Rounds the required riser count up, then divides the height equally.

### `stair_check`

**Call:** `stair_check(riser, tread, riser_min, riser_max, tread_min, tread_max, step_sum_min, step_sum_max, single = FALSE)`

**In plain words:** Checks a stair step against the limits you supply. Use it to see which of the height, depth and step-sum checks pass.

**Inputs:** `riser` (L), step height, positive; `tread` (L), step depth, positive; `limits` (`StairLimits`), your `riser_min`, `riser_max`, `tread_min`, `tread_max`, `step_sum_min` and `step_sum_max` (L), all nonnegative with each minimum at most its maximum.

**Result:** `StairCheck` with `riser_ok`, `tread_ok` and `step_sum_ok` flags. A value on a limit passes.

**It fails when:** An input or limit is not finite or is outside its range, or a minimum exceeds its maximum. A failed comparison returns a false flag, not an error.

**Method:** Compares the riser, tread and step sum with inclusive limits.

### `ramp_layout`

**Call:** `ramp_layout(total_rise, max_slope, max_run_rise, landing, single = FALSE)`

**In plain words:** Splits a ramp into equal sloping runs with level landings between them. Use it to find how much horizontal space the ramp needs.

**Inputs:** `total_rise` (L), total height, positive; `max_slope` (ratio, no unit), your largest slope, positive; `max_run_rise` (L), your largest height gain per run, positive; `landing` (L), length of each intermediate landing, nonnegative.

**Result:** `RampLayout`: run count; rise, horizontal length and sloping length per run (L); total horizontal length including intermediate landings (L); slope angle (radians). End landings are not included.

**It fails when:** An input is not finite or is outside its range, more than 16,777,216 runs are needed, or a result overflows.

**Method:** Rounds the run count up and divides the rise equally at the supplied slope.

### `ramp_check`

**Call:** `ramp_check(rise, run, max_slope, max_run_rise, single = FALSE)`

**In plain words:** Checks a ramp run against the slope and height limits you supply. Use it to see which limit a proposed run meets.

**Inputs:** `rise` (L), run height gain, positive; `run` (L), horizontal distance, positive; `max_slope` (ratio, no unit), your largest slope, positive; `max_run_rise` (L), your largest run height gain, positive.

**Result:** `RampCheck` with `slope_ok` and `rise_ok` flags. A value on a limit passes.

**It fails when:** An input is not finite or positive. A failed comparison returns a false flag, not an error.

**Method:** Compares rise divided by run and rise with the supplied upper limits.

### `polygon_props`

**Call:** `polygon_props(vertices, single = FALSE)`

**In plain words:** Finds the area, edge length and balance point of a flat shape with straight sides. Use it for a floor outline or a site boundary.

**Inputs:** `vertices` (pairs of x and y coordinates, L), at least three finite points in boundary order, with nonzero area. Either direction is allowed. Edges must not cross; the function does not check crossings.

**Result:** `PolygonProps`: positive `area` and `signed_area` (L²), `perimeter` (L), and centroid coordinates `cx`, `cy` (L). Counterclockwise order gives positive signed area.

**It fails when:** There are fewer than three points, a coordinate is not finite, the calculated area is zero, or a result is not finite.

**Method:** Adds edge contributions relative to the first vertex using the shoelace method.

### `polygon_volume_under_plane`

**Call:** `polygon_volume_under_plane(vertices, z0, gx, gy, single = FALSE)`

**In plain words:** Finds how much space lies between a flat base shape and a sloping surface. Use it for a height that changes steadily across a site. Parts below zero height subtract from the volume.

**Inputs:** `vertices` (coordinate pairs, L), the same range as `polygon_props`; `z0` (L), surface height at the coordinate origin; `gx`, `gy` (ratios, no unit), height changes per unit x and y distance; these three values must be finite and may have either sign.

**Result:** Signed volume (L³).

**It fails when:** The boundary has fewer than three points, nonfinite coordinates or zero calculated area, another input is not finite, or the volume is not finite. Crossings are not checked.

**Method:** Multiplies the polygon area by the plane height at its centroid.

### `polygon_with_holes_props`

**Call:** `polygon_with_holes_props(outer, holes = list()`

**In plain words:** Finds the usable area and balance point of a flat shape with openings. Use it for a floor with spaces to leave out. The edge length includes the edges of the openings.

**Inputs:** `outer` (coordinate pairs, L), the outer boundary; `holes` (list of boundaries, coordinate pairs, L), possibly empty. Each boundary needs at least three finite points and nonzero area, in either direction. The remaining area must be positive. Supply holes inside the outer boundary with no overlap or crossing; containment and intersections are not checked.

**Result:** `PolygonProps`: net area and signed area (L²), total boundary perimeter (L), and net centroid coordinates (L). Signed area follows the outer boundary direction.

**It fails when:** A boundary has too few points, a coordinate is not finite, a boundary has zero area, the net area is not positive, or a checked calculation is not finite.

**Method:** Subtracts hole areas and their area-weighted centre positions from the outer shape.

### `shadow_angles`

**Call:** `shadow_angles(altitude, azimuth, wall_azimuth, single = FALSE)`

**In plain words:** Tells you where the sun is relative to a wall. Use it before working out the shade from an overhang or fin. You supply the sun position.

**Inputs:** `altitude` (radians), sun angle above the horizon, from -pi/2 through pi/2; `azimuth` (radians), sun direction, from -TAU through TAU; `wall_azimuth` (radians), outward wall-normal direction in the same convention, from -TAU through TAU; all endpoints are included.

**Result:** `ShadowAngles`: horizontal angle in (-pi, pi] and vertical angle (radians), plus `facing`, true when the sun is above the horizon and in front of the wall. Check the flag before using shade functions.

**It fails when:** An input is not finite or is outside its range, or a result is not finite.

**Method:** Wraps the direction difference and projects the sun direction onto the wall's vertical plane.

### `overhang_shade`

**Call:** `overhang_shade(projection, gap, height, vertical_angle, single = FALSE)`

**In plain words:** Finds the part of a window's height shaded by an overhang. Use it when the overhang extends far enough on both sides that its ends do not affect the shade.

**Inputs:** `projection` (L), reach out from the wall, positive; `gap` (L), vertical distance above the window, nonnegative; `height` (L), window height, positive; `vertical_angle` (radians), vertical shadow angle, at least 0 and less than pi/2.

**Result:** Shaded height fraction, from 0 through 1, with no unit.

**It fails when:** An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows.

**Method:** Projects the overhang shadow down the wall and limits the covered height to the window.

### `overhang_projection`

**Call:** `overhang_projection(gap, height, vertical_angle, fraction, single = FALSE)`

**In plain words:** Finds how far an overhang must reach to shade a chosen part of a window. Use it when you have a shade target for a given sun direction.

**Inputs:** `gap` (L), vertical distance above the window, nonnegative; `height` (L), window height, positive; `vertical_angle` (radians), vertical shadow angle, greater than 0 and less than pi/2; `fraction` (no unit), wanted shaded height fraction, from 0 through 1, inclusive.

**Result:** Required projection (L) for an overhang whose side ends do not affect shade.

**It fails when:** An input is not finite or is outside its range, or the projection is not finite.

**Method:** Divides the required shadow drop by the tangent of the vertical shadow angle.

### `fin_shade`

**Call:** `fin_shade(projection, gap, width, horizontal_angle, single = FALSE)`

**In plain words:** Finds the part of a window's width shaded by a side fin. Use it for a fin on the sun side that is tall enough for its top and bottom ends to have no effect.

**Inputs:** `projection` (L), reach out from the wall, positive; `gap` (L), horizontal distance beside the window, nonnegative; `width` (L), window width, positive; `horizontal_angle` (radians), horizontal shadow angle, greater than -pi/2 and less than pi/2.

**Result:** Shaded width fraction, from 0 through 1, with no unit.

**It fails when:** An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows.

**Method:** Projects the fin shadow across the wall and limits the covered width to the window.

### `curved_ramp_slopes`

**Call:** `curved_ramp_slopes(rise, turn, centre_radius, width, single = FALSE)`

**In plain words:** Tells you how steep a curved ramp is at its inner edge, centre and outer edge. Use it because the shorter inner path is steeper than the outer path.

**Inputs:** `rise` (L), height gain, positive; `turn` (radians), rotation along the ramp, positive with no upper bound; `centre_radius` (L), radius of the centre path, positive; `width` (L), ramp width, positive and less than twice the centre radius.

**Result:** `CurvedRampSlopes`: `inner`, `centre` and `outer` slopes (ratios, no unit), and sloping `centre_length` (L).

**It fails when:** An input is not finite or is outside its range, or a result overflows.

**Method:** Divides rise by each horizontal arc length and finds the sloping centre length.

### `resultant_slope`

**Call:** `resultant_slope(running, cross, single = FALSE)`

**In plain words:** Combines steepness along a path with steepness across it. Use it to find the greatest slope on that surface.

**Inputs:** `running` (ratio, no unit), slope along the path; `cross` (ratio, no unit), slope across it; both finite, with either sign allowed.

**Result:** Nonnegative combined slope (ratio, no unit).

**It fails when:** An input is not finite or the result overflows.

**Method:** Finds the length of a right triangle whose sides are the two slopes.

### `finite_overhang_shade`

**Call:** `finite_overhang_shade(projection, gap, left, right, width, height, vertical_angle, horizontal_angle, single = FALSE)`

**In plain words:** Finds the part of a window's area shaded by an overhang with a limited width. Use it when sunlight can pass around either end of the overhang.

**Inputs:** `overhang` (`FiniteOverhang`): `projection` (L), positive reach from the wall; `gap` (L), nonnegative height above the window; `left`, `right` (L), nonnegative extensions past the window edges. `width`, `height` (L), window sizes, positive; `vertical_angle` (radians), at least 0 and less than pi/2; `horizontal_angle` (radians), greater than -pi/2 and less than pi/2. Positive horizontal angles use the right extension; negative angles use the left.

**Result:** Shaded window area fraction, from 0 through 1, with no unit.

**It fails when:** An input or overhang field is not finite or is outside its range, or a checked calculation is not finite.

**Method:** Integrates the clipped shadow height across the window width.

### `spiral_stair_layout`

**Call:** `spiral_stair_layout(total_rise, max_riser, turn, walkline_radius, single = FALSE)`

**In plain words:** Splits a turning stair into equal steps. Use it to find tread sizes along the path where a person walks.

**Inputs:** `total_rise` (L), total height, positive; `max_riser` (L), largest step height, positive; `turn` (radians), total rotation, positive with no upper bound; `walkline_radius` (L), distance from the centre to the walking path, positive.

**Result:** `SpiralStairLayout`: riser and tread counts; riser height (L); tread angle (radians); tread length along the walkline (L); walkline slope angle (radians); height gained per full turn (L).

**It fails when:** An input is not finite or positive, the count exceeds 16,777,216 risers, only one riser is needed, or a result overflows.

**Method:** Divides the height into equal risers and the turn among the treads.

### `grid_volume`

**Call:** `grid_volume(heights, columns, dx, dy, datum, single = FALSE)`

**In plain words:** Finds the volume above or below a chosen height from a grid of measured heights. Use it when site measurements are spaced equally in rows and columns. Heights below the chosen height subtract from the volume.

**Inputs:** `heights` (L), finite grid heights listed row by row; `columns` (count), at least 2, with an exact number of complete rows and at least 2 rows; `dx`, `dy` (L), positive column and row spacing; `datum` (L), finite reference height of either sign.

**Result:** Signed volume (L³).

**It fails when:** Heights or datum are not finite, the grid shape is invalid, spacing is not finite or positive, or the volume is not finite.

**Method:** Adds each cell area times the mean of its four corner heights above the datum.

### `truncated_prism_volume`

**Call:** `truncated_prism_volume(vertices, heights, single = FALSE)`

**In plain words:** Finds the volume over a triangular base with a height at each corner. Use it when a site surface is split into triangles. Negative heights subtract from the volume.

**Inputs:** `vertices` (exactly three x and y pairs, L), finite points forming a nonzero-area triangle; `heights` (exactly three values, L), finite heights at the corresponding corners, with either sign allowed.

**Result:** Signed volume (L³).

**It fails when:** A coordinate or height is not finite, the calculated triangle area is zero or NaN, or the volume is not finite.

**Method:** Multiplies the triangle area by the mean of its three corner heights.

The batch functions and the number methods of the Rust library are not in R. R numbers do that work. The yes-or-no results have the entry `all_ok` in the result list.

Not in this language: Float::abs, Float::atan, Float::atan2, Float::ceil, Float::cos, Float::floor, Float::from_f64, Float::from_u32, Float::hypot, Float::is_finite, Float::is_nan, Float::max, Float::min, Float::sin, Float::sqrt, Float::tan, Float::to_count, Float::to_f64, RampCheck::all_ok, StairCheck::all_ok, average_end_area_volume_batch, batch_kernel, cone_frustum_volume_batch, frustum_volume_batch, prismoidal_volume_batch, spherical_cap_volume_batch

## Errors

When the library rejects an input, the function stops with an error of class `archgeom_error`. Your R session goes on. Catch the error with `tryCatch`:

```r
library(archgeom)
result <- tryCatch(pitch_angle(NA_real_, 1), archgeom_error = function(e) e)
class(result)[1]
result$kind
```

```text
[1] "archgeom_error"
[1] "invalid_input"
```

- The error has the entries `status`, `kind`, `field` and `reason`. `field` names the input that the library rejected.
- `kind` is `invalid_input` when an input is outside its range, `not_finite` when the result is too large, and `panic` or `unknown_error` for an internal fault.
- A wrong R call, such as text instead of a number, gives a plain R error.

## Number types

- Inputs are R numbers. The default computes in double precision.
- With `single = TRUE` the library rounds the inputs to single precision and the result is returned as an R number.

## Accuracy

The package calls the Rust calculations through the C library. It gives the same numbers as the Rust code and the C library. The R tests replay the results of the shared case files of this library, in double and single precision, and compare all bits.

## Measured inputs

Each in-scope function also takes an `uncertain` object in place of a number. Here are the plain call and the measured call side by side, under the same name:

```r
library(archgeom)

plain <- pitch_angle(rise = 3, run = 12)
cat(sprintf("plain: %.6f\n", plain))

# A small class of independent measured values: the nominal value, the standard deviation, the
# base quantities (d, the derivative of each, and sds, their standard deviations) and the operators.
base_var <- function(nominal, sd, id) {
  structure(list(nominal = nominal, std_dev = sd, id = id, d = stats::setNames(1, id),
                 sds = stats::setNames(sd, id), cov = NULL), class = "uncertain")
}
Ops.uncertain <- function(e1, e2) {
  u <- function(x) if (inherits(x, "uncertain")) unclass(x) else list(nominal = x, d = numeric(0), sds = numeric(0))
  if (.Generic == "*") {
    f <- if (inherits(e1, "uncertain")) e2 else e1
    x <- if (inherits(e1, "uncertain")) u(e1) else u(e2)
    return(structure(list(nominal = f * x$nominal, std_dev = abs(f) * x$std_dev, id = NULL,
                          d = f * x$d, sds = x$sds, cov = NULL), class = "uncertain"))
  }
  a <- u(e1)
  b <- u(e2)
  k <- if (.Generic == "+") 1 else -1
  d <- c(a$d, k * b$d)
  sds <- c(a$sds, b$sds)
  sds <- sds[!duplicated(names(sds))]
  sd <- sqrt(sum(d^2 * sds[names(d)]^2))
  structure(list(nominal = a$nominal + k * b$nominal, std_dev = sd, id = NULL, d = d,
                 sds = sds, cov = NULL), class = "uncertain")
}
# The package calls the operators from its own code, so the method is registered for them.
registerS3method("Ops", "uncertain", Ops.uncertain)
rise <- base_var(3, 0.1, "rise")
run <- base_var(12, 0.2, "run")
angle <- pitch_angle(rise, run)
cat(sprintf("measured: %.6f std_dev=%.6f\n", angle$nominal, angle$std_dev))
```

```text
plain: 0.244979
measured: 0.244979 std_dev=0.008769
```

The plain call and the measured call have the same name. Plain calls do not change: their results
have the same bits as before, and the measured code is not loaded for plain numbers. The in-scope
functions are listed in [uncertainty-scope.md](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/uncertainty-scope.md).

## Stair, framing and shading calls

| Plain call | Inputs and units | Result |
|---|---|---|
| `winder_tread(1, 1, 3, 1.5)` | angle is in (0, pi) radians. inner_distance is nonnegative; stair_width is positive; walkline_distance is between zero and stair_width. Distances are L. All numbers must be finite. Add `single = TRUE` after the inputs to compute in f32. | narrow_width, walkline_width and wide_width are L; area is L². Structured results are named lists; framing is a list of group lists. Grid shading returns cells and total. |
| `flight_clear_height(3, 4, 2, 5)` | total_rise and total_run are positive L. opening_start is in [0, total_run] L; opening_height is positive L. All numbers must be finite. Add `single = TRUE` after the inputs to compute in f32. | vertical and normal are clear heights in L; a negative value means the edge is below the nosing line. Structured results are named lists; framing is a list of group lists. Grid shading returns cells and total. |
| `winder_clear_height(2, 3, 1, 5)` | turn is positive radians; opening_angle is in [0, turn] radians. winder_rise and opening_height are positive L. All numbers must be finite. Add `single = TRUE` after the inputs to compute in f32. | Vertical clear height in L. Structured results are named lists; framing is a list of group lists. Grid shading returns cells and total. |
| `headroom_opening_start(3, 4, 5, 2)` | total_rise, total_run and opening_height are positive L; min_clear is positive L and must not exceed opening_height. All numbers must be finite. Add `single = TRUE` after the inputs to compute in f32. | Distance from the first riser in L; it can exceed total_run. Structured results are named lists; framing is a list of group lists. Grid shading returns cells and total. |
| `stair_landings(3, 0.2, 1.6, 0.3, 1)` | total_rise, max_riser, max_flight_rise and tread_depth are positive L. landing_depth is nonnegative L. max_flight_rise must hold at least one riser. All numbers must be finite. Add `single = TRUE` after the inputs to compute in f32. | risers, flights, landings, risers_longest and risers_shortest are integer counts. riser, landing_height and total_run are L. Longer flights come first. Structured results are named lists; framing is a list of group lists. Grid shading returns cells and total. |
| `rafter_cuts(0.5, 0.75)` | pitch_a and pitch_b are positive rise/run ratios. All numbers must be finite. Add `single = TRUE` after the inputs to compute in f32. | backing_a, backing_b, side_cut_a and side_cut_b are radians. Structured results are named lists; framing is a list of group lists. Grid shading returns cells and total. |
| `hip_roof_framing(10, 6, 0.75, 2)` | length, width and spacing are positive L; length must be at least width. pitch is a positive rise/run ratio. All numbers must be finite. Add `single = TRUE` after the inputs to compute in f32. | Each RafterGroup has integer kind (0 common, 1 hip, 2 jack), integer count and length in L. Common and hip groups precede the jack groups. Structured results are named lists; framing is a list of group lists. Grid shading returns cells and total. |
| `polygon_clip_half_plane(square, c(1, -1), c(1, 3))` | square is a two-column matrix of x, y rows (L): at least three points, no repeated closing point, no crossing edges. The line points are c(x, y) and must differ. Gives a matrix of the part left of the line. Add `single = TRUE` for f32. |
| `polygon_clip_convex(square, clip)` | Both are two-column matrices (L). clip must be strictly convex. Gives a matrix of the part of the first ring inside clip. |
| `polygon_offset(square, -1, 2)` | distance is L (positive grows, negative shrinks); miter_limit is at least 1. Gives a matrix; a bevel gives two rows for a corner. |
| `polygon_triangulate(square)` | square is a two-column matrix (L). Gives a matrix with columns a, b, c of zero-based row indexes, n - 2 rows. |
| `overhang_fins_shade(1, 0, 0, 0, 0.5, 2, 3, 0.5, 0.2)` | Give projection, gap, left, right and fin_projection as lengths first: projection is positive, the others nonnegative. Follow with positive window dimensions; a grid then takes nonnegative gaps and positive whole columns and rows. End with vertical_angle in [0, pi/2) and horizontal_angle in (-pi/2, pi/2), in radians. All numbers must be finite. Add `single = TRUE` after the inputs to compute in f32. | Shaded fraction in [0, 1], including overlap only once. Structured results are named lists; framing is a list of group lists. Grid shading returns cells and total. |
| `window_grid_shade(1, 0, 0, 0, 0.5, 2, 3, 0.2, 0.2, 2, 1, 0.5, 0.2)` | Give projection, gap, left, right and fin_projection as lengths first: projection is positive, the others nonnegative. Follow with positive window dimensions; a grid then takes nonnegative gaps and positive whole columns and rows. End with vertical_angle in [0, pi/2) and horizontal_angle in (-pi/2, pi/2), in radians. All numbers must be finite. Add `single = TRUE` after the inputs to compute in f32. | cells is a tuple of shaded areas in row-major order, in L². total is their sum in L². Structured results are named lists; framing is a list of group lists. Grid shading returns cells and total. |

All numeric inputs must be finite. Invalid inputs and overflow use the error handling described on this page. The single precision forms take the same inputs and return the same fields.

### Examples

```r
print(unlist(winder_tread(1, 1, 3, 1.5)), use.names = FALSE)
print(unlist(flight_clear_height(3, 4, 2, 5)), use.names = FALSE)
print(unlist(winder_clear_height(2, 3, 1, 5)), use.names = FALSE)
print(unlist(headroom_opening_start(3, 4, 5, 2)), use.names = FALSE)
print(unlist(stair_landings(3, 0.2, 1.6, 0.3, 1)), use.names = FALSE)
print(unlist(rafter_cuts(0.5, 0.75)), use.names = FALSE)
print(unlist(hip_roof_framing(10, 6, 0.75, 2)), use.names = FALSE)
print(unlist(overhang_fins_shade(1, 0, 0, 0, 0.5, 2, 3, 0.5, 0.2)), use.names = FALSE)
print(unlist(window_grid_shade(1, 0, 0, 0, 0.5, 2, 3, 0.2, 0.2, 2, 1, 0.5, 0.2)), use.names = FALSE)
```

```text
  narrow_width walkline_width     wide_width           area 
      1.092605       2.731512       4.370420       8.194537
vertical   normal 
     3.5      2.8
[1] 3.5
[1] 4
         risers         flights        landings  risers_longest risers_shortest 
           15.0             2.0             1.0             8.0             7.0 
          riser  landing_height       total_run 
            0.2             1.6             4.9
 backing_a  backing_b side_cut_a side_cut_b 
 0.2506869  0.5227101  1.0331131  0.6947383
    kind    count   length     kind    count   length     kind    count 
0.000000 4.000000 3.750000 1.000000 4.000000 4.802343 2.000000 8.000000 
  length 
2.500000
[1] 0.2212428
  cells1   cells2    total 
1.092605 1.327457 2.420062
```










### Polygon tools example

```r
square <- rbind(c(0, 0), c(4, 0), c(4, 4), c(0, 4))
print(polygon_offset(square, -1, 2))
```

```text
     x y
[1,] 1 1
[2,] 3 1
[3,] 3 3
[4,] 1 3
```

A rejected ring raises an `archgeom_error`; the R session goes on.

## Release notes

Newest first.

### Rust 0.1.1, 2026-12-08

- R support is in this repository, in no package registry. Build it from a checkout, as in Install.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-arch-geom/issues).

The source of this package is in the [r folder](https://github.com/ricemath/ricemath-arch-geom/tree/main/r).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Whole task functions

`roof_areas(kind, length, width, pitch, overhang, single = FALSE)`: Rectangular gable (kind 0) or hip (kind 1) roof; length, width and pitch must be positive, overhang nonnegative. A hip roof requires length at least width. Returns plan_area, roof_area, eave_length, ridge_length, rake_length, hip_length, gable_wall_area, rise and rafter_length.

`stair_design(total_rise, max_riser, tread, riser_min, riser_max, tread_min, tread_max, step_sum_min, step_sum_max, opening_height, min_clear, single = FALSE)`: Combines stair layout, caller limit checks and opening position. Lengths use one unit. All six limits come from the caller. opening_height and min_clear are positive, with min_clear no greater than opening_height. The result includes layout values, check flags and an opening position with a presence flag (has_opening_start is false and opening_start is NaN for a single riser). Both return named lists; single = TRUE uses single precision.

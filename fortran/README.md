# ricemath-arch-geom for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-arch-geom/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-arch-geom/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-arch-geom/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-arch-geom/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-arch-geom/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-arch-geom/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-arch-geom/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-arch-geom/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-arch-geom/blob/main/cobol/README.md)

This library calculates building lengths, areas, volumes and window shade from numbers that you give.
It is a Fortran module, `ricemath_archgeom`, that calls the C library.
It has no building code limits. You give every limit.

## Install

You need a Fortran compiler (gfortran), the Fortran Package Manager (fpm), and Rust with Cargo.

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-arch-geom
cd ricemath-arch-geom
cargo build --release -p ricemath-arch-geom-capi
```

2. Run the example. `ROOT` is the folder of the clone:

```sh
ROOT="$PWD"
cd fortran
export LD_LIBRARY_PATH="$ROOT/target/release"
fpm run --example rafter --link-flag "-L$ROOT/target/release"
```

To use the library in your own fpm project, add this to your `fpm.toml`.
Then pass the same `--link-flag` when you build.

```toml
[dependencies]
ricemath-archgeom = { path = "../ricemath-arch-geom/fortran" }
```

## One complete example

```fortran
program rafter
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_archgeom
  implicit none

  type(rm_archgeom_error_detail) :: detail
  real(c_double) :: length
  integer(c_int32_t) :: code

  code = rm_archgeom_rafter_length(4.0_c_double, 0.75_c_double, length, detail)
  if (code == RM_ARCHGEOM_OK) print '(a, f0.3)', 'rafter length: ', length

  code = rm_archgeom_rafter_length(-4.0_c_double, 0.75_c_double, length, detail)
  if (code /= RM_ARCHGEOM_OK) then
    print '(5a)', rm_archgeom_error_kind_name(code), ' in ', &
        rm_archgeom_text(detail%field), ': ', rm_archgeom_text(detail%reason)
  end if
end program rafter
```

The output is:

<!-- expected output of fortran/example/rafter.f90 -->
```text
rafter length: 5.000
invalid_input in run: must be finite and greater than 0
```

## How to read an error

Each function returns a status code. `RM_ARCHGEOM_OK` (0) means success.
Any other code means that the call failed. The program does not stop, and the result is not changed.

- `rm_archgeom_error_kind(code)` gives the kind: `RM_ARCHGEOM_INVALID_INPUT`, `RM_ARCHGEOM_NOT_FINITE`, `RM_ARCHGEOM_NULL_POINTER`, `RM_ARCHGEOM_PANIC` or `RM_ARCHGEOM_UNKNOWN_ERROR`.
- `rm_archgeom_error_kind_name(code)` gives the kind as text.
- The last argument, `detail`, is optional. If you give it, `rm_archgeom_text(detail%field)` names the wrong input and `rm_archgeom_text(detail%reason)` says why.

## Functions

Use one length unit in a call. L is that unit, L² is its square and L³ is its cube.
Angles are in radians.
Real numbers are `real(c_double)`. Add `_f32` to a name to use `real(c_float)`; the types then end in `_f32` too.
Counts and lengths of arrays are `integer(c_size_t)`.
Vertices are one array of x, y pairs; `vertices_len` is the number of pairs.
`detail` can be left out of every call.

`rm_archgeom_version()` gives the version of the C library.

### pitch_angle

**In plain words:** Tells you how steep a roof is as an angle. Use it when you know the height gained over a horizontal distance.

**Fortran call:** `code = rm_archgeom_pitch_angle(rise, run, out, detail)`

**Inputs:** `rise` (L), height gained, nonnegative; `run` (L), horizontal reach, positive.

**Result:** Slope angle in radians.

**It fails when:** An input is not finite or is outside its range.

### pitch_from_angle

**In plain words:** Converts a roof angle to the height gained for each unit of horizontal distance. Use it when another tool gives you an angle.

**Fortran call:** `code = rm_archgeom_pitch_from_angle(angle, out, detail)`

**Inputs:** `angle` (radians), slope above horizontal, at least 0 and less than pi/2.

**Result:** Pitch as a ratio with no unit.

**It fails when:** The angle is not finite or is outside its range, or the result overflows.

### slope_factor

**In plain words:** Tells you how much longer a sloping line is than its horizontal reach. Use it to convert a horizontal length or area to one along the slope.

**Fortran call:** `code = rm_archgeom_slope_factor(pitch, out, detail)`

**Inputs:** `pitch` (ratio, no unit), rise per unit run, nonnegative.

**Result:** Length multiplier with no unit.

**It fails when:** Pitch is not finite or is negative, or the result overflows.

### rafter_length

**In plain words:** Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. Add any overhang to the reach first. Make your own allowance for the ridge board.

**Fortran call:** `code = rm_archgeom_rafter_length(run, pitch, out, detail)`

**Inputs:** `run` (L), horizontal reach, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Length along the rafter (L).

**It fails when:** An input is not finite or is outside its range, or the length overflows.

### hip_valley

**In plain words:** Finds the length and direction of a roof join above a right-angle corner. Use it for a hip or valley where two roof slopes meet.

**Fortran call:** `code = rm_archgeom_hip_valley(rise, pitch_a, pitch_b, out, detail)`

**Inputs:** `rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), the two roof pitches, positive.

**Result:** `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

**It fails when:** An input is not finite or positive, or a result is not finite.

### roof_surface_area

**In plain words:** Finds how much sloping roof surface covers a horizontal area. Use it to estimate the area of roofing material for one roof plane.

**Fortran call:** `code = rm_archgeom_roof_surface_area(plan_area, pitch, out, detail)`

**Inputs:** `plan_area` (L²), area seen from above, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Sloping surface area (L²).

**It fails when:** An input is not finite or is outside its range, or the area is not finite.

### gable_end_area

**In plain words:** Finds the triangular wall area below a roof with two equal slopes. Use it when you know the full roof width and steepness.

**Fortran call:** `code = rm_archgeom_gable_end_area(span, pitch, out, detail)`

**Inputs:** `span` (L), full width between the roof supports, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Gable triangle area (L²).

**It fails when:** An input is not finite or is outside its range, or the area is not finite.

### prismoidal_volume

**In plain words:** Finds a solid's volume from slices at its two ends and middle. Use it when the middle size helps describe a changing shape.

**Fortran call:** `code = rm_archgeom_prismoidal_volume(a1, am, a2, length, out, detail)`

**Inputs:** `a1`, `am`, `a2` (L²), first-end, middle and second-end cross-section areas, nonnegative; `length` (L), distance between ends, positive.

**Result:** Volume (L³), exact for a prismoid.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

### average_end_area_volume

**In plain words:** Estimates volume from the areas at two ends. Use it when you have end measurements but no middle measurement.

**Fortran call:** `code = rm_archgeom_average_end_area_volume(a1, a2, length, out, detail)`

**Inputs:** `a1`, `a2` (L²), end cross-section areas, nonnegative; `length` (L), distance between ends, positive.

**Result:** Volume (L³), exact when cross-section area changes at a constant rate along the length.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

### frustum_volume

**In plain words:** Finds the volume of a pyramid with its tip cut off. Use it when the two parallel ends have the same shape at different sizes. One end may be a point.

**Fortran call:** `code = rm_archgeom_frustum_volume(a1, a2, height, out, detail)`

**Inputs:** `a1`, `a2` (L²), areas of the similar parallel ends, nonnegative; `height` (L), perpendicular distance between ends, positive.

**Result:** Volume (L³).

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

### cone_frustum_volume

**In plain words:** Finds the volume of a cone with its tip cut off. Use it for a solid with two circular parallel ends. One end may be a point.

**Fortran call:** `code = rm_archgeom_cone_frustum_volume(r1, r2, height, out, detail)`

**Inputs:** `r1`, `r2` (L), end radii, nonnegative; `height` (L), perpendicular distance between ends, positive.

**Result:** Volume (L³).

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

### spherical_cap_volume

**In plain words:** Finds the volume of a rounded cap cut from a sphere. Use it when you know the sphere size and the cap height.

**Fortran call:** `code = rm_archgeom_spherical_cap_volume(radius, height, out, detail)`

**Inputs:** `radius` (L), sphere radius, positive; `height` (L), distance from the cut plane to the cap top, from 0 through twice the radius, inclusive.

**Result:** Volume (L³); zero height gives zero volume.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

### arc_from_chord_rise

**In plain words:** Finds the circle size and curved length of an arch from its width and rise. Use it when you can measure the straight distance between the ends and the greatest height above that line.

**Fortran call:** `code = rm_archgeom_arc_from_chord_rise(chord, rise, out, detail)`

**Inputs:** `chord` (L), straight distance between arc ends, positive; `rise` (L), greatest distance from chord to arc, positive. Rise may exceed half the chord for an arc larger than a semicircle.

**Result:** `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

**It fails when:** An input is not finite or positive, or a result is not finite.

### arc_from_radius_angle

**In plain words:** Finds the size of a circular arc when you know its circle radius and angle. Use it to find the curved length or the area between the arc and its straight chord.

**Fortran call:** `code = rm_archgeom_arc_from_radius_angle(radius, angle, out, detail)`

**Inputs:** `radius` (L), circle radius, positive; `angle` (radians), central angle, greater than 0 and less than TAU.

**Result:** `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

**It fails when:** An input is not finite or is outside its range, or a result is not finite.

### stair_layout

**In plain words:** Splits a stair height into equal steps. Use it to find the number of steps and the floor space for a straight stair.

**Fortran call:** `code = rm_archgeom_stair_layout(total_rise, max_riser, tread, out, detail)`

**Inputs:** `total_rise` (L), floor-to-floor height, positive; `max_riser` (L), your largest permitted step height, positive; `tread` (L), depth of each tread, positive.

**Result:** `StairLayout`: riser and tread counts; riser height, total horizontal run, nosing-line length and step sum (L); stair angle (radians). There is one fewer tread than risers. The upper floor is the last step.

**It fails when:** An input is not finite or is outside its range, more than 16,777,216 risers are needed, or a result overflows.

### stair_check

**In plain words:** Checks a stair step against the limits you supply. Use it to see which of the height, depth and step-sum checks pass.

**Fortran call:** `code = rm_archgeom_stair_check(riser, tread, limits, out, detail)`

**Inputs:** `riser` (L), step height, positive; `tread` (L), step depth, positive; `limits` (`StairLimits`), your `riser_min`, `riser_max`, `tread_min`, `tread_max`, `step_sum_min` and `step_sum_max` (L), all nonnegative with each minimum at most its maximum.

**Result:** `StairCheck` with `riser_ok`, `tread_ok` and `step_sum_ok` flags. A value on a limit passes.

**It fails when:** An input or limit is not finite or is outside its range, or a minimum exceeds its maximum. A failed comparison returns a false flag, not an error.

### ramp_layout

**In plain words:** Splits a ramp into equal sloping runs with level landings between them. Use it to find how much horizontal space the ramp needs.

**Fortran call:** `code = rm_archgeom_ramp_layout(total_rise, max_slope, max_run_rise, landing, out, detail)`

**Inputs:** `total_rise` (L), total height, positive; `max_slope` (ratio, no unit), your largest slope, positive; `max_run_rise` (L), your largest height gain per run, positive; `landing` (L), length of each intermediate landing, nonnegative.

**Result:** `RampLayout`: run count; rise, horizontal length and sloping length per run (L); total horizontal length including intermediate landings (L); slope angle (radians). End landings are not included.

**It fails when:** An input is not finite or is outside its range, more than 16,777,216 runs are needed, or a result overflows.

### ramp_check

**In plain words:** Checks a ramp run against the slope and height limits you supply. Use it to see which limit a proposed run meets.

**Fortran call:** `code = rm_archgeom_ramp_check(rise, run, max_slope, max_run_rise, out, detail)`

**Inputs:** `rise` (L), run height gain, positive; `run` (L), horizontal distance, positive; `max_slope` (ratio, no unit), your largest slope, positive; `max_run_rise` (L), your largest run height gain, positive.

**Result:** `RampCheck` with `slope_ok` and `rise_ok` flags. A value on a limit passes.

**It fails when:** An input is not finite or positive. A failed comparison returns a false flag, not an error.

### polygon_props

**In plain words:** Finds the area, edge length and balance point of a flat shape with straight sides. Use it for a floor outline or a site boundary.

**Fortran call:** `code = rm_archgeom_polygon_props(vertices, vertices_len, out, detail)`

**Inputs:** `vertices` (pairs of x and y coordinates, L), at least three finite points in boundary order, with nonzero area. Either direction is allowed. Edges must not cross; the function does not check crossings.

**Result:** `PolygonProps`: positive `area` and `signed_area` (L²), `perimeter` (L), and centroid coordinates `cx`, `cy` (L). Counterclockwise order gives positive signed area.

**It fails when:** There are fewer than three points, a coordinate is not finite, the calculated area is zero, or a result is not finite.

### polygon_volume_under_plane

**In plain words:** Finds how much space lies between a flat base shape and a sloping surface. Use it for a height that changes steadily across a site. Parts below zero height subtract from the volume.

**Fortran call:** `code = rm_archgeom_polygon_volume_under_plane(vertices, vertices_len, z0, gx, gy, out, detail)`

**Inputs:** `vertices` (coordinate pairs, L), the same range as `polygon_props`; `z0` (L), surface height at the coordinate origin; `gx`, `gy` (ratios, no unit), height changes per unit x and y distance; these three values must be finite and may have either sign.

**Result:** Signed volume (L³).

**It fails when:** The boundary has fewer than three points, nonfinite coordinates or zero calculated area, another input is not finite, or the volume is not finite. Crossings are not checked.

### shadow_angles

**In plain words:** Tells you where the sun is relative to a wall. Use it before working out the shade from an overhang or fin. You supply the sun position.

**Fortran call:** `code = rm_archgeom_shadow_angles(altitude, azimuth, wall_azimuth, out, detail)`

**Inputs:** `altitude` (radians), sun angle above the horizon, from -pi/2 through pi/2; `azimuth` (radians), sun direction, from -TAU through TAU; `wall_azimuth` (radians), outward wall-normal direction in the same convention, from -TAU through TAU; all endpoints are included.

**Result:** `ShadowAngles`: horizontal angle in (-pi, pi] and vertical angle (radians), plus `facing`, true when the sun is above the horizon and in front of the wall. Check the flag before using shade functions.

**It fails when:** An input is not finite or is outside its range, or a result is not finite.

### overhang_shade

**In plain words:** Finds the part of a window's height shaded by an overhang. Use it when the overhang extends far enough on both sides that its ends do not affect the shade.

**Fortran call:** `code = rm_archgeom_overhang_shade(projection, gap, height, vertical_angle, out, detail)`

**Inputs:** `projection` (L), reach out from the wall, positive; `gap` (L), vertical distance above the window, nonnegative; `height` (L), window height, positive; `vertical_angle` (radians), vertical shadow angle, at least 0 and less than pi/2.

**Result:** Shaded height fraction, from 0 through 1, with no unit.

**It fails when:** An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows.

### overhang_projection

**In plain words:** Finds how far an overhang must reach to shade a chosen part of a window. Use it when you have a shade target for a given sun direction.

**Fortran call:** `code = rm_archgeom_overhang_projection(gap, height, vertical_angle, fraction, out, detail)`

**Inputs:** `gap` (L), vertical distance above the window, nonnegative; `height` (L), window height, positive; `vertical_angle` (radians), vertical shadow angle, greater than 0 and less than pi/2; `fraction` (no unit), wanted shaded height fraction, from 0 through 1, inclusive.

**Result:** Required projection (L) for an overhang whose side ends do not affect shade.

**It fails when:** An input is not finite or is outside its range, or the projection is not finite.

### fin_shade

**In plain words:** Finds the part of a window's width shaded by a side fin. Use it for a fin on the sun side that is tall enough for its top and bottom ends to have no effect.

**Fortran call:** `code = rm_archgeom_fin_shade(projection, gap, width, horizontal_angle, out, detail)`

**Inputs:** `projection` (L), reach out from the wall, positive; `gap` (L), horizontal distance beside the window, nonnegative; `width` (L), window width, positive; `horizontal_angle` (radians), horizontal shadow angle, greater than -pi/2 and less than pi/2.

**Result:** Shaded width fraction, from 0 through 1, with no unit.

**It fails when:** An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows.

### polygon_with_holes_props

**In plain words:** Finds the usable area and balance point of a flat shape with openings. Use it for a floor with spaces to leave out. The edge length includes the edges of the openings.

**Fortran call:** `code = rm_archgeom_polygon_with_holes_props(outer, outer_len, holes, hole_lens, hole_count, out, detail)`

**Inputs:** `outer` (coordinate pairs, L), the outer boundary; `holes` (list of boundaries, coordinate pairs, L), possibly empty. Each boundary needs at least three finite points and nonzero area, in either direction. The remaining area must be positive. Supply holes inside the outer boundary with no overlap or crossing; containment and intersections are not checked.

**Result:** `PolygonProps`: net area and signed area (L²), total boundary perimeter (L), and net centroid coordinates (L). Signed area follows the outer boundary direction.

**It fails when:** A boundary has too few points, a coordinate is not finite, a boundary has zero area, the net area is not positive, or a checked calculation is not finite.

### curved_ramp_slopes

**In plain words:** Tells you how steep a curved ramp is at its inner edge, centre and outer edge. Use it because the shorter inner path is steeper than the outer path.

**Fortran call:** `code = rm_archgeom_curved_ramp_slopes(rise, turn, centre_radius, width, out, detail)`

**Inputs:** `rise` (L), height gain, positive; `turn` (radians), rotation along the ramp, positive with no upper bound; `centre_radius` (L), radius of the centre path, positive; `width` (L), ramp width, positive and less than twice the centre radius.

**Result:** `CurvedRampSlopes`: `inner`, `centre` and `outer` slopes (ratios, no unit), and sloping `centre_length` (L).

**It fails when:** An input is not finite or is outside its range, or a result overflows.

### resultant_slope

**In plain words:** Combines steepness along a path with steepness across it. Use it to find the greatest slope on that surface.

**Fortran call:** `code = rm_archgeom_resultant_slope(running, cross, out, detail)`

**Inputs:** `running` (ratio, no unit), slope along the path; `cross` (ratio, no unit), slope across it; both finite, with either sign allowed.

**Result:** Nonnegative combined slope (ratio, no unit).

**It fails when:** An input is not finite or the result overflows.

### hip_valley_at_corner

**In plain words:** Finds a roof join above a corner that need not be a right angle. Use it for a hip or valley above an angled building corner.

**Fortran call:** `code = rm_archgeom_hip_valley_at_corner(rise, pitch_a, pitch_b, corner, out, detail)`

**Inputs:** `rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), roof pitches, positive; `corner` (radians), interior plan corner angle, greater than 0 and less than pi.

**Result:** `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

**It fails when:** An input is not finite or is outside its range, or a checked calculation is not finite.

### finite_overhang_shade

**In plain words:** Finds the part of a window's area shaded by an overhang with a limited width. Use it when sunlight can pass around either end of the overhang.

**Fortran call:** `code = rm_archgeom_finite_overhang_shade(overhang, width, height, vertical_angle, horizontal_angle, out, detail)`

**Inputs:** `overhang` (`FiniteOverhang`): `projection` (L), positive reach from the wall; `gap` (L), nonnegative height above the window; `left`, `right` (L), nonnegative extensions past the window edges. `width`, `height` (L), window sizes, positive; `vertical_angle` (radians), at least 0 and less than pi/2; `horizontal_angle` (radians), greater than -pi/2 and less than pi/2. Positive horizontal angles use the right extension; negative angles use the left.

**Result:** Shaded window area fraction, from 0 through 1, with no unit.

**It fails when:** An input or overhang field is not finite or is outside its range, or a checked calculation is not finite.

### overhang_fins_shade

**In plain words:** Finds the part of a window's area shaded by an overhang with side fins. Use it when fins stand at the window sides as well as the overhang above. With no fins the result equals the overhang alone.

**Fortran call:** `code = rm_archgeom_overhang_fins_shade(overhang, fin_projection, width, height, vertical_angle, horizontal_angle, out, detail)`

**Inputs:** `overhang` (`FiniteOverhang`), as for the finite overhang; `fin_projection` (L), fin depth, not negative; `width`, `height` (L), window sizes, positive; `vertical_angle` (radians), at least 0 and less than pi/2; `horizontal_angle` (radians), greater than -pi/2 and less than pi/2.

**Result:** Shaded window area fraction, from 0 through 1, with no unit. The value is in `out`.

**It fails when:** An input is not finite or is outside its range, or a result overflows. The return code is not zero; read `detail`.

### window_grid_shade

**In plain words:** Finds the shaded area of a grid of equal windows under one overhang with fins. You give a buffer that receives the shaded area of each window.

**Fortran call:** `code = rm_archgeom_window_grid_shade(overhang, fin_projection, grid, vertical_angle, horizontal_angle, cells, out_len, out, detail)`

**Inputs:** `overhang` (`FiniteOverhang`), as for the finite overhang; `fin_projection` (L), not negative; `grid` (`WindowGrid`): window size, spacings and the number of columns and rows; `vertical_angle`, `horizontal_angle` (radians), as for `overhang_fins_shade`; `cells` with `out_len`, room for one area per window.

**Result:** `out` is the total shaded area (L squared). Each element of `cells` is the shaded area of one window.

**It fails when:** An input is outside its range, the buffer is too small (the error holds the needed length and nothing is written), or a result overflows. The return code is not zero; read `detail`.

### rafter_cuts

**In plain words:** Finds the backing angle and side-cut angles of a hip or valley rafter at a right-angle corner. Use it to set saw cuts for the two roof pitches.

**Fortran call:** `code = rm_archgeom_rafter_cuts(pitch_a, pitch_b, out, detail)`

**Inputs:** `pitch_a`, `pitch_b` (rise over run, no unit), each finite and greater than 0.

**Result:** `RafterCuts`: backing angles and side-cut angles for both roof planes (radians). The value is in `out`.

**It fails when:** A pitch is not finite or not greater than 0, or a result is not finite. The return code is not zero; read `detail`.

### hip_roof_framing

**In plain words:** Lists the common, hip and jack rafters of a rectangular hip roof with their counts and lengths. You give a buffer for the list.

**Fortran call:** `code = rm_archgeom_hip_roof_framing(length, width, pitch, spacing, groups, out_len, written, detail)`

**Inputs:** `length`, `width` (L), plan size with width not above length; `pitch` (rise over run), positive; `spacing` (L), rafter spacing, positive; `groups` with `out_len`, room for `rafter_group` records; `written` receives the number of groups.

**Result:** `written` is the number of groups. Each group has an integer `kind` (0 common, 1 hip, 2 jack), an integer `count` and a `length` (L). Common and hip groups come before the jack groups.

**It fails when:** An input is not valid, too many spacings fit, or a result overflows. When the buffer is too small, the error holds the needed length. The return code is not zero; read `detail`.

### spiral_stair_layout

**In plain words:** Splits a turning stair into equal steps. Use it to find tread sizes along the path where a person walks.

**Fortran call:** `code = rm_archgeom_spiral_stair_layout(total_rise, max_riser, turn, walkline_radius, out, detail)`

**Inputs:** `total_rise` (L), total height, positive; `max_riser` (L), largest step height, positive; `turn` (radians), total rotation, positive with no upper bound; `walkline_radius` (L), distance from the centre to the walking path, positive.

**Result:** `SpiralStairLayout`: riser and tread counts; riser height (L); tread angle (radians); tread length along the walkline (L); walkline slope angle (radians); height gained per full turn (L).

**It fails when:** An input is not finite or positive, the count exceeds 16,777,216 risers, only one riser is needed, or a result overflows.

### winder_tread

**In plain words:** Gives the width of a wedge-shaped winder tread at its narrow end, at the walking line and at its wide end. Use it to compare tread widths with limits that you choose.

**Fortran call:** `code = rm_archgeom_winder_tread(angle, inner_distance, stair_width, walkline_distance, out, detail)`

**Inputs:** `angle` (radians), turn of the tread, above 0 and below PI; `inner_distance` (L), pivot to narrow end, not negative; `stair_width` (L), narrow end to wide end, positive; `walkline_distance` (L), narrow end to walking line, from 0 to `stair_width`.

**Result:** `WinderTread`: narrow, walkline and wide widths (L); tread area (L squared). The value is in `out`.

**It fails when:** An input is not finite or is outside its range, or a result overflows. The return code is not zero; read `detail`.

### flight_clear_height

**In plain words:** Gives the clear height between the nosing line of a straight flight and an opening or flight above.

**Fortran call:** `code = rm_archgeom_flight_clear_height(total_rise, total_run, opening_start, opening_height, out, detail)`

**Inputs:** `total_rise` (L), positive; `total_run` (L), positive; `opening_start` (L), distance from the first riser to the opening edge, from 0 to `total_run`; `opening_height` (L), height of the edge above the lower floor, positive.

**Result:** `FlightClearance`: clear height straight up (L), and square to the nosing line (L). The value is in `out`.

**It fails when:** An input is not finite or is outside its range, or a result overflows. The return code is not zero; read `detail`.

### winder_clear_height

**In plain words:** Gives the clear height straight up under an opening above a winder flight.

**Fortran call:** `code = rm_archgeom_winder_clear_height(turn, winder_rise, opening_angle, opening_height, out, detail)`

**Inputs:** `turn` (radians), positive; `winder_rise` (L), positive; `opening_angle` (radians), from 0 to `turn`; `opening_height` (L), positive.

**Result:** Clear height (L). The value is in `out`.

**It fails when:** An input is not finite or is outside its range, or the result overflows. The return code is not zero; read `detail`.

### headroom_opening_start

**In plain words:** Gives the smallest distance from the first riser at which an opening edge keeps the clear height that you need.

**Fortran call:** `code = rm_archgeom_headroom_opening_start(total_rise, total_run, opening_height, min_clear, out, detail)`

**Inputs:** `total_rise` (L), `total_run` (L), `opening_height` (L) and `min_clear` (L), all positive; `min_clear` not above `opening_height`.

**Result:** Distance (L). It can exceed `total_run`. The value is in `out`.

**It fails when:** An input is not finite or is outside its range, or the result overflows. The return code is not zero; read `detail`.

### stair_landings

**In plain words:** Splits a tall stair into equal risers and into flights with landings between them.

**Fortran call:** `code = rm_archgeom_stair_landings(total_rise, max_riser, max_flight_rise, tread_depth, landing_depth, out, detail)`

**Inputs:** `total_rise` (L), `max_riser` (L), `max_flight_rise` (L) and `tread_depth` (L), positive; `landing_depth` (L), not negative.

**Result:** `LandingLayout`: counts of risers, flights, landings, risers of the longest and the shortest flight; riser height (L); height of the first landing (L); total horizontal length (L). The value is in `out`.

**It fails when:** An input is not finite or is outside its range, a count exceeds 16,777,216, there are more flights than risers, or a result overflows. The return code is not zero; read `detail`.

### grid_volume

**In plain words:** Finds the volume above or below a chosen height from a grid of measured heights. Use it when site measurements are spaced equally in rows and columns. Heights below the chosen height subtract from the volume.

**Fortran call:** `code = rm_archgeom_grid_volume(heights, heights_len, columns, dx, dy, datum, out, detail)`

**Inputs:** `heights` (L), finite grid heights listed row by row; `columns` (count), at least 2, with an exact number of complete rows and at least 2 rows; `dx`, `dy` (L), positive column and row spacing; `datum` (L), finite reference height of either sign.

**Result:** Signed volume (L³).

**It fails when:** Heights or datum are not finite, the grid shape is invalid, spacing is not finite or positive, or the volume is not finite.

### truncated_prism_volume

**In plain words:** Finds the volume over a triangular base with a height at each corner. Use it when a site surface is split into triangles. Negative heights subtract from the volume.

**Fortran call:** `code = rm_archgeom_truncated_prism_volume(vertices, heights, out, detail)`

**Inputs:** `vertices` (exactly three x and y pairs, L), finite points forming a nonzero-area triangle; `heights` (exactly three values, L), finite heights at the corresponding corners, with either sign allowed.

**Result:** Signed volume (L³).

**It fails when:** A coordinate or height is not finite, the calculated triangle area is zero or NaN, or the volume is not finite.

### polygon_triangulate

**In plain words:** Splits a polygon into triangles using its existing corners.

**Fortran call:** `code = rm_archgeom_polygon_triangulate(vertices, vertices_len, output, output_len, scratch, scratch_len, count, detail)`

**Inputs:** `vertices` (x and y pairs, L), at least three points, a simple ring; `vertices_len`, the number of points; `output`, `output_len`, room for integer index triples; `scratch`, `scratch_len`, work space of integer indices (one per point); `count` receives the triangle count.

**Result:** `count` is the triangle count; `output` holds triangle corners as zero-based original vertex indices.

**It fails when:** The ring is invalid, arithmetic overflows, or a buffer is too small. The return code is not zero; read `detail`.

### polygon_clip_half_plane

**In plain words:** Keeps the part of a polygon on the left of a line.

**Fortran call:** `code = rm_archgeom_polygon_clip_half_plane(vertices, vertices_len, line_start, line_end, output, output_len, count, detail)`

**Inputs:** `vertices` (x and y pairs, L) and `vertices_len`, the number of points; `line_start`, `line_end` (x and y, L), two different points of the line; `output`, `output_len`, room for x and y pairs; `count` receives the vertex count.

**Result:** `count` is the retained vertex count, or zero for an empty or boundary-only contact; `output` holds the x and y pairs.

**It fails when:** The ring or line is invalid, arithmetic overflows, the result is disconnected or degenerate, or output is too small. The return code is not zero; read `detail`.

### polygon_clip_convex

**In plain words:** Keeps the part of a polygon inside a convex polygon.

**Fortran call:** `code = rm_archgeom_polygon_clip_convex(vertices, vertices_len, clip, clip_len, output, output_len, scratch_a, scratch_a_len, scratch_b, scratch_b_len, count, detail)`

**Inputs:** `vertices` (x and y pairs, L) and `vertices_len`, the number of points; `clip` (x and y pairs, L) and `clip_len`, a strictly convex ring; `output`, `scratch_a`, `scratch_b` with their lengths, room for x and y pairs; `count` receives the vertex count.

**Result:** `count` is the retained vertex count, or zero for an empty or boundary-only contact; `output` holds the x and y pairs.

**It fails when:** A ring is invalid, the clip is not strictly convex, arithmetic overflows, a cut is disconnected or degenerate, or a buffer is too small. The return code is not zero; read `detail`.

### polygon_offset

**In plain words:** Grows or shrinks a polygon by a distance, with sharp corners cut at a limit.

**Fortran call:** `code = rm_archgeom_polygon_offset(vertices, vertices_len, distance, miter_limit, output, output_len, count, detail)`

**Inputs:** `vertices` (x and y pairs, L) and `vertices_len`, the number of points; `distance` (L), positive outward, negative inward; `miter_limit` (no unit), at least 1; `output`, `output_len`, room for x and y pairs; `count` receives the vertex count.

**Result:** `count` is the vertex count of the offset ring, in the same direction order as the input; `output` holds the x and y pairs. Each corner gives one vertex, or two where it is cut.

**It fails when:** The ring or a number is invalid, arithmetic overflows, the buffer is too small (`BufferTooSmall` with the needed count), the polygon vanishes (`Vanished`), or the offset ring crosses or touches itself or splits (`SelfIntersecting`). The return code is not zero; read `detail`.

**Example of the polygon calls:** this program, `fortran/example/polygon.f90`, splits, clips and offsets a square. Its output is:

```fortran
program polygon
  use, intrinsic :: iso_c_binding
  use ricemath_archgeom
  implicit none
  type(rm_archgeom_error_detail) :: detail
  real(c_double) :: square(8), clip(8), line_start(2), line_end(2), out(16)
  real(c_double) :: scratch_a(16), scratch_b(16)
  integer(c_size_t) :: triangles(3), work(4), count
  integer(c_int32_t) :: code
  square = [0.0_c_double, 0.0_c_double, 4.0_c_double, 0.0_c_double, &
      4.0_c_double, 4.0_c_double, 0.0_c_double, 4.0_c_double]
  clip = [1.0_c_double, 1.0_c_double, 5.0_c_double, 1.0_c_double, &
      5.0_c_double, 5.0_c_double, 1.0_c_double, 5.0_c_double]
  line_start = [2.0_c_double, 0.0_c_double]
  line_end = [2.0_c_double, 4.0_c_double]
  code = rm_archgeom_polygon_triangulate(square, 4_c_size_t, triangles(1), 2_c_size_t, &
      work(1), 4_c_size_t, count, detail)
  if (code /= RM_ARCHGEOM_OK) stop 1
  print '(a,i0)', 'polygon_triangulate triangles: ', count
  code = rm_archgeom_polygon_clip_half_plane(square, 4_c_size_t, line_start, line_end, &
      out(1), 8_c_size_t, count, detail)
  if (code /= RM_ARCHGEOM_OK) stop 1
  print '(a,i0)', 'polygon_clip_half_plane vertices: ', count
  code = rm_archgeom_polygon_clip_convex(square, 4_c_size_t, clip, 4_c_size_t, out(1), &
      8_c_size_t, scratch_a(1), 16_c_size_t, scratch_b(1), 16_c_size_t, count, detail)
  if (code /= RM_ARCHGEOM_OK) stop 1
  print '(a,i0)', 'polygon_clip_convex vertices: ', count
  code = rm_archgeom_polygon_offset(square, 4_c_size_t, -0.5_c_double, 2.0_c_double, &
      out(1), 8_c_size_t, count, detail)
  if (code /= RM_ARCHGEOM_OK) stop 1
  print '(a,i0,a,es24.12)', 'polygon_offset vertices: ', count, ' first x: ', out(1)
end program polygon
```

<!-- expected output of fortran/example/polygon.f90 -->
```text
polygon_triangulate triangles: 2
polygon_clip_half_plane vertices: 4
polygon_clip_convex vertices: 4
polygon_offset vertices: 4 first x:       5.000000000000E-01
```

Not in this language: prismoidal_volume_batch, average_end_area_volume_batch, frustum_volume_batch, cone_frustum_volume_batch, spherical_cap_volume_batch, batch_kernel

The batch functions are in the Rust library only.

Not in this language: StairCheck::all_ok, RampCheck::all_ok, Float::from_f64, Float::from_u32, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::hypot, Float::sin, Float::cos, Float::tan, Float::atan, Float::atan2, Float::floor, Float::ceil, Float::to_count, Float::is_nan, Float::is_finite

The Rust number methods are not public functions in Fortran.

## Release notes

### Fortran 0.1.1

- First Fortran release in this repository. It has the functions of the C library.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-arch-geom/issues).
The source is in the [fortran folder](https://github.com/ricemath/ricemath-arch-geom/tree/main/fortran).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Stair openings, framing and window grids

## Stair, framing and shading calls

| Plain call | Inputs and units | Result |
|---|---|---|
| `code = rm_archgeom_winder_tread(angle, inner_distance, stair_width, walkline_distance, out, detail)` | angle is in (0, pi) radians. inner_distance is nonnegative; stair_width is positive; walkline_distance is between zero and stair_width. Distances are L. Use the bind(C) records of `ricemath_archgeom`; lengths use `real(c_double)` or the `_f32` form with `real(c_float)`. | narrow_width, walkline_width and wide_width are L; area is L². Framing and grid calls take the first element of each caller array; array lengths use `integer(c_size_t)`. |
| `code = rm_archgeom_flight_clear_height(total_rise, total_run, opening_start, opening_height, out, detail)` | total_rise and total_run are positive L. opening_start is in [0, total_run] L; opening_height is positive L. Use the bind(C) records of `ricemath_archgeom`; lengths use `real(c_double)` or the `_f32` form with `real(c_float)`. | vertical and normal are clear heights in L; a negative value means the edge is below the nosing line. Framing and grid calls take the first element of each caller array; array lengths use `integer(c_size_t)`. |
| `code = rm_archgeom_winder_clear_height(turn, winder_rise, opening_angle, opening_height, out, detail)` | turn is positive radians; opening_angle is in [0, turn] radians. winder_rise and opening_height are positive L. Use the bind(C) records of `ricemath_archgeom`; lengths use `real(c_double)` or the `_f32` form with `real(c_float)`. | Vertical clear height in L. Framing and grid calls take the first element of each caller array; array lengths use `integer(c_size_t)`. |
| `code = rm_archgeom_headroom_opening_start(total_rise, total_run, opening_height, min_clear, out, detail)` | total_rise, total_run and opening_height are positive L; min_clear is positive L and must not exceed opening_height. Use the bind(C) records of `ricemath_archgeom`; lengths use `real(c_double)` or the `_f32` form with `real(c_float)`. | Distance from the first riser in L; it can exceed total_run. Framing and grid calls take the first element of each caller array; array lengths use `integer(c_size_t)`. |
| `code = rm_archgeom_stair_landings(total_rise, max_riser, max_flight_rise, tread_depth, landing_depth, out, detail)` | total_rise, max_riser, max_flight_rise and tread_depth are positive L. landing_depth is nonnegative L. max_flight_rise must hold at least one riser. Use the bind(C) records of `ricemath_archgeom`; lengths use `real(c_double)` or the `_f32` form with `real(c_float)`. | risers, flights, landings, risers_longest and risers_shortest are integer counts. riser, landing_height and total_run are L. Longer flights come first. Framing and grid calls take the first element of each caller array; array lengths use `integer(c_size_t)`. |
| `code = rm_archgeom_rafter_cuts(pitch_a, pitch_b, out, detail)` | pitch_a and pitch_b are positive rise/run ratios. Use the bind(C) records of `ricemath_archgeom`; lengths use `real(c_double)` or the `_f32` form with `real(c_float)`. | backing_a, backing_b, side_cut_a and side_cut_b are radians. Framing and grid calls take the first element of each caller array; array lengths use `integer(c_size_t)`. |
| `code = rm_archgeom_hip_roof_framing(length, width, pitch, spacing, groups, out_len, written, detail)` | length, width and spacing are positive L; length must be at least width. pitch is a positive rise/run ratio. Use the bind(C) records of `ricemath_archgeom`; lengths use `real(c_double)` or the `_f32` form with `real(c_float)`. | Each RafterGroup has integer kind (0 common, 1 hip, 2 jack), integer count and length in L. Common and hip groups precede the jack groups. Framing and grid calls take the first element of each caller array; array lengths use `integer(c_size_t)`. |
| `code = rm_archgeom_overhang_fins_shade(overhang, fin_projection, width, height, vertical_angle, horizontal_angle, out, detail)` | overhang is FiniteOverhang(projection, gap, left, right), in L, with positive projection and nonnegative other fields. fin_projection is nonnegative L. width and height are positive L. vertical_angle is in [0, pi/2) radians; abs(horizontal_angle) is less than pi/2. Use the bind(C) records of `ricemath_archgeom`; lengths use `real(c_double)` or the `_f32` form with `real(c_float)`. | Shaded fraction in [0, 1], including overlap only once. Framing and grid calls take the first element of each caller array; array lengths use `integer(c_size_t)`. |
| `code = rm_archgeom_window_grid_shade(overhang, fin_projection, grid, vertical_angle, horizontal_angle, cells, out_len, out, detail)` | overhang and fin_projection have the same units and ranges as overhang_fins_shade. grid is WindowGrid(window_width, window_height, spacing_x, spacing_y, columns, rows): positive window dimensions in L, nonnegative gaps in L, positive integer counts. Angles have the ranges of overhang_fins_shade. Use the bind(C) records of `ricemath_archgeom`; lengths use `real(c_double)` or the `_f32` form with `real(c_float)`. | cells is a tuple of shaded areas in row-major order, in L². total is their sum in L². Framing and grid calls take the first element of each caller array; array lengths use `integer(c_size_t)`. |

All numeric inputs must be finite. Invalid inputs and overflow use the error handling described on this page. The single precision forms take the same inputs and return the same fields.


The complete [example](example/stair_framing.f90) runs all nine calls. Its output is:

<!-- expected output of fortran/example/stair_framing.f90 -->
```text
winder_tread narrow_width:       1.092604979688E+00
flight_clear_height vertical:       3.500000000000E+00
winder_clear_height:       3.500000000000E+00
headroom_opening_start:       4.000000000000E+00
stair_landings total_run:       4.900000000000E+00
rafter_cuts backing_a:       2.506869231230E-01
hip_roof_framing groups: 3
overhang_fins_shade fraction:       2.212428182923E-01
window_grid_shade total:       2.420061889441E+00
```

## Uncertainty calls

The module `ricemath_archgeom_measured` adds a second form of each in-scope function. It uses the same
name as the plain call. The plain call is the specific procedure that you already use; the measured form
takes `rm_measured` values (a nominal value and a standard deviation) in the same order of inputs. It
calls the `_propagate` functions of the C library.

```fortran
program measured_example
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_archgeom_measured
  implicit none

  type(rm_measured_result) :: result
  real(c_double) :: angle
  integer(c_int32_t) :: code

  ! The plain call.
  code = rm_archgeom_pitch_angle(3.0_c_double, 12.0_c_double, angle)
  print '(a, f0.6)', 'plain angle: ', angle

  ! The same call with measured inputs: each is a value and a standard deviation.
  code = rm_archgeom_pitch_angle(rm_measured(3.0_c_double, 0.05_c_double), &
      rm_measured(12.0_c_double, 0.1_c_double), result)
  print '(a, f0.6)', 'nominal angle: ', result%nominal(1)
  print '(a, f0.6)', 'standard deviation: ', result%std_dev(1)
  print '(a, f0.6)', 'gradient wrt rise: ', result%gradient(1, 1)

  ! A pitch of 0.1 with a standard deviation of 0.1 reaches below 0: a note, not a failure.
  code = rm_archgeom_slope_factor(rm_measured(0.1_c_double, 0.1_c_double), result)
  print '(a, i0, 2a)', 'status ', code, ' note: ', rm_measured_note_text(result%note(1))
end program measured_example
```

The output is:

<!-- expected output of fortran/example/measured.f90 -->
```text
plain angle: .244979
nominal angle: .244979
standard deviation: .004384
gradient wrt rise: .078431
status 0 note: near_limit: an input range limit or a seam is within two standard deviations
```

How the two calls compare:

- The plain call returns a number. The measured call returns `result`, a `rm_measured_result`.
- `result%nominal(o)` is the same number as the plain call gives, bit for bit.
- `result%std_dev(o)` is the standard deviation of output `o`. `result%gradient(o, i)` is the partial
  derivative of output `o` with respect to input `i`. Outputs are in the order of the fields of the plain
  result. `result%outputs` and `result%inputs` give the counts.
- A fourth argument, `correlation`, is optional: a symmetric n by n matrix with a unit diagonal.
  If you leave it out, the inputs are independent. An exact input has the standard deviation 0
  (`rm_exact(x)` makes one). `rm_measured_overhang` holds the four measured fields of a finite overhang.
- A negative, infinite or NaN `std_dev` fails with kind `RM_ARCH_GEOM_BAD_STD_DEV`, and `detail` names
  the input. A bad matrix fails with `RM_ARCH_GEOM_BAD_CORRELATION`. The kind of a status code is
  `modulo(code, 256)`; the rest is the input position.

### Notes

Every output has a note, `result%note(o)`. The value 0 means nothing to report. Check the notes even when
the status is 0.

- `RM_NOTE_NEAR_LIMIT` (kind 1, text `near_limit`): the value is valid, but an input range limit or a seam of the formula is
  within two standard deviations of the input.
- `RM_NOTE_UNAVAILABLE` (kind 2, text `unavailable`): the value and the standard deviation are NaN. The output has a seam
  that is too large to treat as a corner.
- `rm_measured_note_kind(note)` and `rm_measured_note_input(note)` give the kind and the input position.
  `rm_measured_note_text(note)` gives the text; give the names of the inputs as a second argument to add
  the name of the input.
- If no output is usable, the call fails with `RM_ARCH_GEOM_UNAVAILABLE` and `result` is not changed.

Plain calls do not change: the plain procedures, their signatures, results and error messages stay as in
the sections above, and they need no new argument. The measured calls exist for `real(c_double)`
only, and `truncated_prism_volume` has no measured form because the C library has no `_propagate`
function for it.

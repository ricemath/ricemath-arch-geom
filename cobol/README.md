# ricemath-arch-geom for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-arch-geom/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-arch-geom/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-arch-geom/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-arch-geom/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-arch-geom/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-arch-geom/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-arch-geom/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-arch-geom/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-arch-geom/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-arch-geom/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-arch-geom/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-arch-geom/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-arch-geom/blob/main/cobol/README.md)

This library calculates building lengths, areas, volumes and window shade from numbers that you give.
It is a set of COBOL copybooks that call the C library with `CALL STATIC`.
It has no building code limits. You give every limit.

## Install

You need GnuCOBOL 3 or later (`cobc`), a C compiler, and Rust with Cargo.

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-arch-geom
cd ricemath-arch-geom
cargo build --release -p ricemath-arch-geom-capi
```

2. Build and run the example from the folder of the clone:

```sh
mkdir -p target/cobol
cobc -x -free -I cobol/copy cobol/examples/rafter.cob target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm -o target/cobol/rafter
target/cobol/rafter
```

In your own program, add `-I` with the path of `cobol/copy` and link the static library `libricemath_arch_geom_capi.a`.

## One complete example

The file [`examples/rafter.cob`](examples/rafter.cob) makes one call that works and one that fails:

```cobol
      *> One plain call that works and one that fails; shows the error kind and the detail text.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RAFTER-EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "rm-archgeom-error-detail.cpy" REPLACING ==:P:== BY ==ERR-DETAIL==.
       01 RUN-V COMP-2.
       01 PITCH-V COMP-2.
       01 OUT-V COMP-2.
       01 CODE-V PIC S9(9) COMP-5.
       01 SHOW PIC -9.999999.
       PROCEDURE DIVISION.
       MAIN-PARA.
           MOVE 4.0 TO RUN-V
           MOVE 0.75 TO PITCH-V
           CALL STATIC "rm_archgeom_rafter_length" USING
               BY VALUE RUN-V BY VALUE PITCH-V
               BY REFERENCE OUT-V BY REFERENCE ERR-DETAIL
               RETURNING CODE-V
           IF CODE-V = 0
               MOVE OUT-V TO SHOW
               DISPLAY "rafter length " SHOW
           END-IF
           MOVE -4.0 TO RUN-V
           CALL STATIC "rm_archgeom_rafter_length" USING
               BY VALUE RUN-V BY VALUE PITCH-V
               BY REFERENCE OUT-V BY REFERENCE ERR-DETAIL
               RETURNING CODE-V
           IF CODE-V NOT = 0
               INSPECT ERR-DETAIL-FIELD REPLACING ALL LOW-VALUE BY SPACE
               INSPECT ERR-DETAIL-REASON REPLACING ALL LOW-VALUE BY SPACE
               DISPLAY "code " CODE-V
               DISPLAY "field " FUNCTION TRIM(ERR-DETAIL-FIELD)
               DISPLAY "reason " FUNCTION TRIM(ERR-DETAIL-REASON)
           END-IF
           STOP RUN.
```

The output is:

<!-- expected output of cobol/examples/rafter.cob -->
```text
rafter length  5.000000
code +0000000257
field run
reason must be finite and greater than 0
```

## How to read an error

Each function returns a status code in `CODE-V`. 0 means success.
Any other code means that the call failed. The program does not stop, and the result is not changed.

- The remainder of the code by 256 is the kind: 1 invalid input, 2 not finite, 3 null pointer, 4 internal failure, 5 unknown error. The rest is the position of the input that is wrong. In the example, 257 is kind 1 at input 1.
- The last argument is the error detail record. `ERR-DETAIL-FIELD` names the wrong input and `ERR-DETAIL-REASON` says why. The text ends with a NUL character; replace it with a space before you show it, as the example does.
- The constants are in `rm-archgeom-constants.cpy`.

## Functions

Use one length unit in a call. L is that unit, L² is its square and L³ is its cube.
Angles are in radians.
Real numbers are `COMP-2` (double). Use the `_f32` form of a name with `COMP-1` (float) records and buffers.
Pass a COMP-2 input `BY VALUE`. Pass an output record, a vertex table or the error detail `BY REFERENCE`.
A vertex table is one array of x, y pairs; `vertices_len` is the number of pairs.
The records are in the folder `cobol/copy`. Copy one with `COPY "rm-archgeom-<name>.cpy"`.
Float calls need the adapters of `cobol/generated/float_calls.c`; see [the usage page](USAGE.md).

`CODE-V` is `PIC S9(9) COMP-5`.

### pitch_angle

**In plain words:** Tells you how steep a roof is as an angle. Use it when you know the height gained over a horizontal distance.

**COBOL call:** `CALL STATIC "rm_archgeom_pitch_angle" USING BY VALUE RISE BY VALUE RUN BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `rise` (L), height gained, nonnegative; `run` (L), horizontal reach, positive.

**Result:** Slope angle in radians.

**It fails when:** An input is not finite or is outside its range.

### pitch_from_angle

**In plain words:** Converts a roof angle to the height gained for each unit of horizontal distance. Use it when another tool gives you an angle.

**COBOL call:** `CALL STATIC "rm_archgeom_pitch_from_angle" USING BY VALUE ANGLE BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `angle` (radians), slope above horizontal, at least 0 and less than pi/2.

**Result:** Pitch as a ratio with no unit.

**It fails when:** The angle is not finite or is outside its range, or the result overflows.

### slope_factor

**In plain words:** Tells you how much longer a sloping line is than its horizontal reach. Use it to convert a horizontal length or area to one along the slope.

**COBOL call:** `CALL STATIC "rm_archgeom_slope_factor" USING BY VALUE PITCH BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `pitch` (ratio, no unit), rise per unit run, nonnegative.

**Result:** Length multiplier with no unit.

**It fails when:** Pitch is not finite or is negative, or the result overflows.

### rafter_length

**In plain words:** Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. Add any overhang to the reach first. Make your own allowance for the ridge board.

**COBOL call:** `CALL STATIC "rm_archgeom_rafter_length" USING BY VALUE RUN BY VALUE PITCH BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `run` (L), horizontal reach, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Length along the rafter (L).

**It fails when:** An input is not finite or is outside its range, or the length overflows.

### hip_valley

**In plain words:** Finds the length and direction of a roof join above a right-angle corner. Use it for a hip or valley where two roof slopes meet.

**COBOL call:** `CALL STATIC "rm_archgeom_hip_valley" USING BY VALUE RISE BY VALUE PITCH-A BY VALUE PITCH-B BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), the two roof pitches, positive.

**Result:** `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

**It fails when:** An input is not finite or positive, or a result is not finite.

### roof_surface_area

**In plain words:** Finds how much sloping roof surface covers a horizontal area. Use it to estimate the area of roofing material for one roof plane.

**COBOL call:** `CALL STATIC "rm_archgeom_roof_surface_area" USING BY VALUE PLAN-AREA BY VALUE PITCH BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `plan_area` (L²), area seen from above, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Sloping surface area (L²).

**It fails when:** An input is not finite or is outside its range, or the area is not finite.

### gable_end_area

**In plain words:** Finds the triangular wall area below a roof with two equal slopes. Use it when you know the full roof width and steepness.

**COBOL call:** `CALL STATIC "rm_archgeom_gable_end_area" USING BY VALUE SPAN BY VALUE PITCH BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `span` (L), full width between the roof supports, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Gable triangle area (L²).

**It fails when:** An input is not finite or is outside its range, or the area is not finite.

### prismoidal_volume

**In plain words:** Finds a solid's volume from slices at its two ends and middle. Use it when the middle size helps describe a changing shape.

**COBOL call:** `CALL STATIC "rm_archgeom_prismoidal_volume" USING BY VALUE A1 BY VALUE AM BY VALUE A2 BY VALUE LENGTH BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `a1`, `am`, `a2` (L²), first-end, middle and second-end cross-section areas, nonnegative; `length` (L), distance between ends, positive.

**Result:** Volume (L³), exact for a prismoid.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

### average_end_area_volume

**In plain words:** Estimates volume from the areas at two ends. Use it when you have end measurements but no middle measurement.

**COBOL call:** `CALL STATIC "rm_archgeom_average_end_area_volume" USING BY VALUE A1 BY VALUE A2 BY VALUE LENGTH BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `a1`, `a2` (L²), end cross-section areas, nonnegative; `length` (L), distance between ends, positive.

**Result:** Volume (L³), exact when cross-section area changes at a constant rate along the length.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

### frustum_volume

**In plain words:** Finds the volume of a pyramid with its tip cut off. Use it when the two parallel ends have the same shape at different sizes. One end may be a point.

**COBOL call:** `CALL STATIC "rm_archgeom_frustum_volume" USING BY VALUE A1 BY VALUE A2 BY VALUE HEIGHT BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `a1`, `a2` (L²), areas of the similar parallel ends, nonnegative; `height` (L), perpendicular distance between ends, positive.

**Result:** Volume (L³).

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

### cone_frustum_volume

**In plain words:** Finds the volume of a cone with its tip cut off. Use it for a solid with two circular parallel ends. One end may be a point.

**COBOL call:** `CALL STATIC "rm_archgeom_cone_frustum_volume" USING BY VALUE R1 BY VALUE R2 BY VALUE HEIGHT BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `r1`, `r2` (L), end radii, nonnegative; `height` (L), perpendicular distance between ends, positive.

**Result:** Volume (L³).

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

### spherical_cap_volume

**In plain words:** Finds the volume of a rounded cap cut from a sphere. Use it when you know the sphere size and the cap height.

**COBOL call:** `CALL STATIC "rm_archgeom_spherical_cap_volume" USING BY VALUE RADIUS BY VALUE HEIGHT BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `radius` (L), sphere radius, positive; `height` (L), distance from the cut plane to the cap top, from 0 through twice the radius, inclusive.

**Result:** Volume (L³); zero height gives zero volume.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

### arc_from_chord_rise

**In plain words:** Finds the circle size and curved length of an arch from its width and rise. Use it when you can measure the straight distance between the ends and the greatest height above that line.

**COBOL call:** `CALL STATIC "rm_archgeom_arc_from_chord_rise" USING BY VALUE CHORD BY VALUE RISE BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `chord` (L), straight distance between arc ends, positive; `rise` (L), greatest distance from chord to arc, positive. Rise may exceed half the chord for an arc larger than a semicircle.

**Result:** `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

**It fails when:** An input is not finite or positive, or a result is not finite.

### arc_from_radius_angle

**In plain words:** Finds the size of a circular arc when you know its circle radius and angle. Use it to find the curved length or the area between the arc and its straight chord.

**COBOL call:** `CALL STATIC "rm_archgeom_arc_from_radius_angle" USING BY VALUE RADIUS BY VALUE ANGLE BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `radius` (L), circle radius, positive; `angle` (radians), central angle, greater than 0 and less than TAU.

**Result:** `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

**It fails when:** An input is not finite or is outside its range, or a result is not finite.

### stair_layout

**In plain words:** Splits a stair height into equal steps. Use it to find the number of steps and the floor space for a straight stair.

**COBOL call:** `CALL STATIC "rm_archgeom_stair_layout" USING BY VALUE TOTAL-RISE BY VALUE MAX-RISER BY VALUE TREAD BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `total_rise` (L), floor-to-floor height, positive; `max_riser` (L), your largest permitted step height, positive; `tread` (L), depth of each tread, positive.

**Result:** `StairLayout`: riser and tread counts; riser height, total horizontal run, nosing-line length and step sum (L); stair angle (radians). There is one fewer tread than risers. The upper floor is the last step.

**It fails when:** An input is not finite or is outside its range, more than 16,777,216 risers are needed, or a result overflows.

### stair_check

**In plain words:** Checks a stair step against the limits you supply. Use it to see which of the height, depth and step-sum checks pass.

**COBOL call:** `CALL STATIC "rm_archgeom_stair_check" USING BY VALUE RISER BY VALUE TREAD BY REFERENCE LIMITS BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `riser` (L), step height, positive; `tread` (L), step depth, positive; `limits` (`StairLimits`), your `riser_min`, `riser_max`, `tread_min`, `tread_max`, `step_sum_min` and `step_sum_max` (L), all nonnegative with each minimum at most its maximum.

**Result:** `StairCheck` with `riser_ok`, `tread_ok` and `step_sum_ok` flags. A value on a limit passes.

**It fails when:** An input or limit is not finite or is outside its range, or a minimum exceeds its maximum. A failed comparison returns a false flag, not an error.

### ramp_layout

**In plain words:** Splits a ramp into equal sloping runs with level landings between them. Use it to find how much horizontal space the ramp needs.

**COBOL call:** `CALL STATIC "rm_archgeom_ramp_layout" USING BY VALUE TOTAL-RISE BY VALUE MAX-SLOPE BY VALUE MAX-RUN-RISE BY VALUE LANDING BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `total_rise` (L), total height, positive; `max_slope` (ratio, no unit), your largest slope, positive; `max_run_rise` (L), your largest height gain per run, positive; `landing` (L), length of each intermediate landing, nonnegative.

**Result:** `RampLayout`: run count; rise, horizontal length and sloping length per run (L); total horizontal length including intermediate landings (L); slope angle (radians). End landings are not included.

**It fails when:** An input is not finite or is outside its range, more than 16,777,216 runs are needed, or a result overflows.

### ramp_check

**In plain words:** Checks a ramp run against the slope and height limits you supply. Use it to see which limit a proposed run meets.

**COBOL call:** `CALL STATIC "rm_archgeom_ramp_check" USING BY VALUE RISE BY VALUE RUN BY VALUE MAX-SLOPE BY VALUE MAX-RUN-RISE BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `rise` (L), run height gain, positive; `run` (L), horizontal distance, positive; `max_slope` (ratio, no unit), your largest slope, positive; `max_run_rise` (L), your largest run height gain, positive.

**Result:** `RampCheck` with `slope_ok` and `rise_ok` flags. A value on a limit passes.

**It fails when:** An input is not finite or positive. A failed comparison returns a false flag, not an error.

### polygon_props

**In plain words:** Finds the area, edge length and balance point of a flat shape with straight sides. Use it for a floor outline or a site boundary.

**COBOL call:** `CALL STATIC "rm_archgeom_polygon_props" USING BY REFERENCE VERTICES BY VALUE VERTICES-LEN BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `vertices` (pairs of x and y coordinates, L), at least three finite points in boundary order, with nonzero area. Either direction is allowed. Edges must not cross; the function does not check crossings.

**Result:** `PolygonProps`: positive `area` and `signed_area` (L²), `perimeter` (L), and centroid coordinates `cx`, `cy` (L). Counterclockwise order gives positive signed area.

**It fails when:** There are fewer than three points, a coordinate is not finite, the calculated area is zero, or a result is not finite.

### polygon_volume_under_plane

**In plain words:** Finds how much space lies between a flat base shape and a sloping surface. Use it for a height that changes steadily across a site. Parts below zero height subtract from the volume.

**COBOL call:** `CALL STATIC "rm_archgeom_polygon_volume_under_plane" USING BY REFERENCE VERTICES BY VALUE VERTICES-LEN BY VALUE Z0 BY VALUE GX BY VALUE GY BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `vertices` (coordinate pairs, L), the same range as `polygon_props`; `z0` (L), surface height at the coordinate origin; `gx`, `gy` (ratios, no unit), height changes per unit x and y distance; these three values must be finite and may have either sign.

**Result:** Signed volume (L³).

**It fails when:** The boundary has fewer than three points, nonfinite coordinates or zero calculated area, another input is not finite, or the volume is not finite. Crossings are not checked.

### shadow_angles

**In plain words:** Tells you where the sun is relative to a wall. Use it before working out the shade from an overhang or fin. You supply the sun position.

**COBOL call:** `CALL STATIC "rm_archgeom_shadow_angles" USING BY VALUE ALTITUDE BY VALUE AZIMUTH BY VALUE WALL-AZIMUTH BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `altitude` (radians), sun angle above the horizon, from -pi/2 through pi/2; `azimuth` (radians), sun direction, from -TAU through TAU; `wall_azimuth` (radians), outward wall-normal direction in the same convention, from -TAU through TAU; all endpoints are included.

**Result:** `ShadowAngles`: horizontal angle in (-pi, pi] and vertical angle (radians), plus `facing`, true when the sun is above the horizon and in front of the wall. Check the flag before using shade functions.

**It fails when:** An input is not finite or is outside its range, or a result is not finite.

### overhang_shade

**In plain words:** Finds the part of a window's height shaded by an overhang. Use it when the overhang extends far enough on both sides that its ends do not affect the shade.

**COBOL call:** `CALL STATIC "rm_archgeom_overhang_shade" USING BY VALUE PROJECTION BY VALUE GAP BY VALUE HEIGHT BY VALUE VERTICAL-ANGLE BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `projection` (L), reach out from the wall, positive; `gap` (L), vertical distance above the window, nonnegative; `height` (L), window height, positive; `vertical_angle` (radians), vertical shadow angle, at least 0 and less than pi/2.

**Result:** Shaded height fraction, from 0 through 1, with no unit.

**It fails when:** An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows.

### overhang_projection

**In plain words:** Finds how far an overhang must reach to shade a chosen part of a window. Use it when you have a shade target for a given sun direction.

**COBOL call:** `CALL STATIC "rm_archgeom_overhang_projection" USING BY VALUE GAP BY VALUE HEIGHT BY VALUE VERTICAL-ANGLE BY VALUE FRACTION BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `gap` (L), vertical distance above the window, nonnegative; `height` (L), window height, positive; `vertical_angle` (radians), vertical shadow angle, greater than 0 and less than pi/2; `fraction` (no unit), wanted shaded height fraction, from 0 through 1, inclusive.

**Result:** Required projection (L) for an overhang whose side ends do not affect shade.

**It fails when:** An input is not finite or is outside its range, or the projection is not finite.

### fin_shade

**In plain words:** Finds the part of a window's width shaded by a side fin. Use it for a fin on the sun side that is tall enough for its top and bottom ends to have no effect.

**COBOL call:** `CALL STATIC "rm_archgeom_fin_shade" USING BY VALUE PROJECTION BY VALUE GAP BY VALUE WIDTH BY VALUE HORIZONTAL-ANGLE BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `projection` (L), reach out from the wall, positive; `gap` (L), horizontal distance beside the window, nonnegative; `width` (L), window width, positive; `horizontal_angle` (radians), horizontal shadow angle, greater than -pi/2 and less than pi/2.

**Result:** Shaded width fraction, from 0 through 1, with no unit.

**It fails when:** An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows.

### polygon_with_holes_props

**In plain words:** Finds the usable area and balance point of a flat shape with openings. Use it for a floor with spaces to leave out. The edge length includes the edges of the openings.

**COBOL call:** `CALL STATIC "rm_archgeom_polygon_with_holes_props" USING BY REFERENCE OUTER BY VALUE OUTER-LEN BY REFERENCE HOLES BY REFERENCE HOLE-LENS BY VALUE HOLE-COUNT BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `outer` (coordinate pairs, L), the outer boundary; `holes` (list of boundaries, coordinate pairs, L), possibly empty. Each boundary needs at least three finite points and nonzero area, in either direction. The remaining area must be positive. Supply holes inside the outer boundary with no overlap or crossing; containment and intersections are not checked.

**Result:** `PolygonProps`: net area and signed area (L²), total boundary perimeter (L), and net centroid coordinates (L). Signed area follows the outer boundary direction.

**It fails when:** A boundary has too few points, a coordinate is not finite, a boundary has zero area, the net area is not positive, or a checked calculation is not finite.

### curved_ramp_slopes

**In plain words:** Tells you how steep a curved ramp is at its inner edge, centre and outer edge. Use it because the shorter inner path is steeper than the outer path.

**COBOL call:** `CALL STATIC "rm_archgeom_curved_ramp_slopes" USING BY VALUE RISE BY VALUE TURN BY VALUE CENTRE-RADIUS BY VALUE WIDTH BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `rise` (L), height gain, positive; `turn` (radians), rotation along the ramp, positive with no upper bound; `centre_radius` (L), radius of the centre path, positive; `width` (L), ramp width, positive and less than twice the centre radius.

**Result:** `CurvedRampSlopes`: `inner`, `centre` and `outer` slopes (ratios, no unit), and sloping `centre_length` (L).

**It fails when:** An input is not finite or is outside its range, or a result overflows.

### resultant_slope

**In plain words:** Combines steepness along a path with steepness across it. Use it to find the greatest slope on that surface.

**COBOL call:** `CALL STATIC "rm_archgeom_resultant_slope" USING BY VALUE RUNNING BY VALUE CROSS BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `running` (ratio, no unit), slope along the path; `cross` (ratio, no unit), slope across it; both finite, with either sign allowed.

**Result:** Nonnegative combined slope (ratio, no unit).

**It fails when:** An input is not finite or the result overflows.

### hip_valley_at_corner

**In plain words:** Finds a roof join above a corner that need not be a right angle. Use it for a hip or valley above an angled building corner.

**COBOL call:** `CALL STATIC "rm_archgeom_hip_valley_at_corner" USING BY VALUE RISE BY VALUE PITCH-A BY VALUE PITCH-B BY VALUE CORNER BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), roof pitches, positive; `corner` (radians), interior plan corner angle, greater than 0 and less than pi.

**Result:** `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

**It fails when:** An input is not finite or is outside its range, or a checked calculation is not finite.

### finite_overhang_shade

**In plain words:** Finds the part of a window's area shaded by an overhang with a limited width. Use it when sunlight can pass around either end of the overhang.

**COBOL call:** `CALL STATIC "rm_archgeom_finite_overhang_shade" USING BY REFERENCE OVERHANG BY VALUE WIDTH BY VALUE HEIGHT BY VALUE VERTICAL-ANGLE BY VALUE HORIZONTAL-ANGLE BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `overhang` (`FiniteOverhang`): `projection` (L), positive reach from the wall; `gap` (L), nonnegative height above the window; `left`, `right` (L), nonnegative extensions past the window edges. `width`, `height` (L), window sizes, positive; `vertical_angle` (radians), at least 0 and less than pi/2; `horizontal_angle` (radians), greater than -pi/2 and less than pi/2. Positive horizontal angles use the right extension; negative angles use the left.

**Result:** Shaded window area fraction, from 0 through 1, with no unit.

**It fails when:** An input or overhang field is not finite or is outside its range, or a checked calculation is not finite.

### spiral_stair_layout

**In plain words:** Splits a turning stair into equal steps. Use it to find tread sizes along the path where a person walks.

**COBOL call:** `CALL STATIC "rm_archgeom_spiral_stair_layout" USING BY VALUE TOTAL-RISE BY VALUE MAX-RISER BY VALUE TURN BY VALUE WALKLINE-RADIUS BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `total_rise` (L), total height, positive; `max_riser` (L), largest step height, positive; `turn` (radians), total rotation, positive with no upper bound; `walkline_radius` (L), distance from the centre to the walking path, positive.

**Result:** `SpiralStairLayout`: riser and tread counts; riser height (L); tread angle (radians); tread length along the walkline (L); walkline slope angle (radians); height gained per full turn (L).

**It fails when:** An input is not finite or positive, the count exceeds 16,777,216 risers, only one riser is needed, or a result overflows.

### grid_volume

**In plain words:** Finds the volume above or below a chosen height from a grid of measured heights. Use it when site measurements are spaced equally in rows and columns. Heights below the chosen height subtract from the volume.

**COBOL call:** `CALL STATIC "rm_archgeom_grid_volume" USING BY REFERENCE HEIGHTS BY VALUE HEIGHTS-LEN BY VALUE COLUMNS BY VALUE DX BY VALUE DY BY VALUE DATUM BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `heights` (L), finite grid heights listed row by row; `columns` (count), at least 2, with an exact number of complete rows and at least 2 rows; `dx`, `dy` (L), positive column and row spacing; `datum` (L), finite reference height of either sign.

**Result:** Signed volume (L³).

**It fails when:** Heights or datum are not finite, the grid shape is invalid, spacing is not finite or positive, or the volume is not finite.

### truncated_prism_volume

**In plain words:** Finds the volume over a triangular base with a height at each corner. Use it when a site surface is split into triangles. Negative heights subtract from the volume.

**COBOL call:** `CALL STATIC "rm_archgeom_truncated_prism_volume" USING BY REFERENCE VERTICES BY REFERENCE HEIGHTS BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

**Inputs:** `vertices` (exactly three x and y pairs, L), finite points forming a nonzero-area triangle; `heights` (exactly three values, L), finite heights at the corresponding corners, with either sign allowed.

**Result:** Signed volume (L³).

**It fails when:** A coordinate or height is not finite, the calculated triangle area is zero or NaN, or the volume is not finite.

Not in this language: prismoidal_volume_batch, average_end_area_volume_batch, frustum_volume_batch, cone_frustum_volume_batch, spherical_cap_volume_batch, batch_kernel

The batch functions are in the Rust library only.

Not in this language: StairCheck::all_ok, RampCheck::all_ok, Float::from_f64, Float::from_u32, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::hypot, Float::sin, Float::cos, Float::tan, Float::atan, Float::atan2, Float::floor, Float::ceil, Float::to_count, Float::is_nan, Float::is_finite

The Rust number methods are not public functions in COBOL.

## Stair, framing and shading calls


| Plain call | Inputs and units | Result |
|---|---|---|
| `CALL STATIC "rm_archgeom_winder_tread" USING BY VALUE ANGLE BY VALUE INNER-DISTANCE BY VALUE STAIR-WIDTH BY VALUE WALKLINE-DISTANCE BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V` | angle is in (0, pi) radians. inner_distance is nonnegative; stair_width is positive; walkline_distance is between zero and stair_width. Distances are L. All numeric inputs must be finite. Record fields follow the C header order. | narrow_width, walkline_width and wide_width are L; area is L². Framing writes kind, count and length records; grid shading writes a row-major area buffer and a separate total. Supply buffer lengths in element counts and a size_t-compatible written count for framing. |
| `CALL STATIC "rm_archgeom_flight_clear_height" USING BY VALUE TOTAL-RISE BY VALUE TOTAL-RUN BY VALUE OPENING-START BY VALUE OPENING-HEIGHT BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V` | total_rise and total_run are positive L. opening_start is in [0, total_run] L; opening_height is positive L. All numeric inputs must be finite. Record fields follow the C header order. | vertical and normal are clear heights in L; a negative value means the edge is below the nosing line. Framing writes kind, count and length records; grid shading writes a row-major area buffer and a separate total. Supply buffer lengths in element counts and a size_t-compatible written count for framing. |
| `CALL STATIC "rm_archgeom_winder_clear_height" USING BY VALUE TURN BY VALUE WINDER-RISE BY VALUE OPENING-ANGLE BY VALUE OPENING-HEIGHT BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V` | turn is positive radians; opening_angle is in [0, turn] radians. winder_rise and opening_height are positive L. All numeric inputs must be finite. Record fields follow the C header order. | Vertical clear height in L. Framing writes kind, count and length records; grid shading writes a row-major area buffer and a separate total. Supply buffer lengths in element counts and a size_t-compatible written count for framing. |
| `CALL STATIC "rm_archgeom_headroom_opening_start" USING BY VALUE TOTAL-RISE BY VALUE TOTAL-RUN BY VALUE OPENING-HEIGHT BY VALUE MIN-CLEAR BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V` | total_rise, total_run and opening_height are positive L; min_clear is positive L and must not exceed opening_height. All numeric inputs must be finite. Record fields follow the C header order. | Distance from the first riser in L; it can exceed total_run. Framing writes kind, count and length records; grid shading writes a row-major area buffer and a separate total. Supply buffer lengths in element counts and a size_t-compatible written count for framing. |
| `CALL STATIC "rm_archgeom_stair_landings" USING BY VALUE TOTAL-RISE BY VALUE MAX-RISER BY VALUE MAX-FLIGHT-RISE BY VALUE TREAD-DEPTH BY VALUE LANDING-DEPTH BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V` | total_rise, max_riser, max_flight_rise and tread_depth are positive L. landing_depth is nonnegative L. max_flight_rise must hold at least one riser. All numeric inputs must be finite. Record fields follow the C header order. | risers, flights, landings, risers_longest and risers_shortest are integer counts. riser, landing_height and total_run are L. Longer flights come first. Framing writes kind, count and length records; grid shading writes a row-major area buffer and a separate total. Supply buffer lengths in element counts and a size_t-compatible written count for framing. |
| `CALL STATIC "rm_archgeom_rafter_cuts" USING BY VALUE PITCH-A BY VALUE PITCH-B BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V` | pitch_a and pitch_b are positive rise/run ratios. All numeric inputs must be finite. Record fields follow the C header order. | backing_a, backing_b, side_cut_a and side_cut_b are radians. Framing writes kind, count and length records; grid shading writes a row-major area buffer and a separate total. Supply buffer lengths in element counts and a size_t-compatible written count for framing. |
| `CALL STATIC "rm_archgeom_hip_roof_framing" USING BY VALUE LENGTH BY VALUE WIDTH BY VALUE PITCH BY VALUE SPACING BY REFERENCE GROUPS BY VALUE OUT-LEN BY REFERENCE WRITTEN BY REFERENCE ERR-DETAIL RETURNING CODE-V` | length, width and spacing are positive L; length must be at least width. pitch is a positive rise/run ratio. All numeric inputs must be finite. Record fields follow the C header order. | Each RafterGroup has integer kind (0 common, 1 hip, 2 jack), integer count and length in L. Common and hip groups precede the jack groups. Framing writes kind, count and length records; grid shading writes a row-major area buffer and a separate total. Supply buffer lengths in element counts and a size_t-compatible written count for framing. |
| `CALL STATIC "rm_archgeom_overhang_fins_shade" USING BY REFERENCE OVERHANG BY VALUE FIN-PROJECTION BY VALUE WIDTH BY VALUE HEIGHT BY VALUE VERTICAL-ANGLE BY VALUE HORIZONTAL-ANGLE BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V` | overhang is FiniteOverhang(projection, gap, left, right), in L, with positive projection and nonnegative other fields. fin_projection is nonnegative L. width and height are positive L. vertical_angle is in [0, pi/2) radians; abs(horizontal_angle) is less than pi/2. All numeric inputs must be finite. Record fields follow the C header order. | Shaded fraction in [0, 1], including overlap only once. Framing writes kind, count and length records; grid shading writes a row-major area buffer and a separate total. Supply buffer lengths in element counts and a size_t-compatible written count for framing. |
| `CALL STATIC "rm_archgeom_window_grid_shade" USING BY REFERENCE OVERHANG BY VALUE FIN-PROJECTION BY REFERENCE GRID BY VALUE VERTICAL-ANGLE BY VALUE HORIZONTAL-ANGLE BY REFERENCE CELLS BY VALUE OUT-LEN BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V` | overhang and fin_projection have the same units and ranges as overhang_fins_shade. grid is WindowGrid(window_width, window_height, spacing_x, spacing_y, columns, rows): positive window dimensions in L, nonnegative gaps in L, positive integer counts. Angles have the ranges of overhang_fins_shade. All numeric inputs must be finite. Record fields follow the C header order. | cells is a tuple of shaded areas in row-major order, in L². total is their sum in L². Framing writes kind, count and length records; grid shading writes a row-major area buffer and a separate total. Supply buffer lengths in element counts and a size_t-compatible written count for framing. |
| `CALL STATIC "rm_archgeom_polygon_clip_half_plane" USING BY REFERENCE VERTICES BY VALUE VERTICES-LEN BY REFERENCE LINE-START BY REFERENCE LINE-END BY REFERENCE OUTPUT BY VALUE OUTPUT-LEN BY REFERENCE COUNT BY REFERENCE ERR-DETAIL RETURNING CODE-V` | vertices is a ring of coordinate pairs in L; line_start and line_end are two numbers each (L). OUTPUT-LEN and COUNT are `PIC 9(18) COMP-5` (size_t). | The part of the ring on the left of the line. OUTPUT holds two numbers per vertex; COUNT is the vertex count. On a buffer error COUNT is the count needed. |
| `CALL STATIC "rm_archgeom_polygon_clip_convex" USING BY REFERENCE VERTICES BY VALUE VERTICES-LEN BY REFERENCE CLIP BY VALUE CLIP-LEN BY REFERENCE OUTPUT BY VALUE OUTPUT-LEN BY REFERENCE SCRATCH-A BY VALUE SCRATCH-A-LEN BY REFERENCE SCRATCH-B BY VALUE SCRATCH-B-LEN BY REFERENCE COUNT BY REFERENCE ERR-DETAIL RETURNING CODE-V` | vertices is the subject ring and clip a strictly convex ring, coordinate pairs in L. Each buffer holds two numbers per vertex of its length. | The part of the subject inside the clip ring, written to OUTPUT; COUNT is the vertex count. |
| `CALL STATIC "rm_archgeom_polygon_offset" USING BY REFERENCE VERTICES BY VALUE VERTICES-LEN BY VALUE DISTANCE BY VALUE MITER-LIMIT BY REFERENCE OUTPUT BY VALUE OUTPUT-LEN BY REFERENCE COUNT BY REFERENCE ERR-DETAIL RETURNING CODE-V` | vertices is a simple ring in L. distance is signed L, positive outward. miter_limit is at least 1 and has no unit. | The offset ring in OUTPUT, two numbers per vertex, same orientation; COUNT is the vertex count. It fails when the ring vanishes, crosses itself or splits. |
| `CALL STATIC "rm_archgeom_polygon_triangulate" USING BY REFERENCE VERTICES BY VALUE VERTICES-LEN BY REFERENCE OUTPUT BY VALUE OUTPUT-LEN BY REFERENCE SCRATCH BY VALUE SCRATCH-LEN BY REFERENCE COUNT BY REFERENCE ERR-DETAIL RETURNING CODE-V` | vertices is a simple ring in L. OUTPUT, SCRATCH and COUNT are `PIC 9(18) COMP-5` (size_t); OUTPUT holds three indices per triangle. | Vertex index triples in OUTPUT; COUNT is the triangle count. |

All numeric inputs must be finite. Invalid inputs and overflow use the error handling described on this page. The single precision forms take the same inputs and return the same fields.



## Release notes

### COBOL 0.1.1

- First COBOL user page in this repository. It has the functions of the C library.
- Measured inputs: the `-U` calls are on the [usage page](USAGE.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-arch-geom/issues).
The source is in the [cobol folder](https://github.com/ricemath/ricemath-arch-geom/tree/main/cobol).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Whole-task calls and release text

### stair_design

**COBOL call:** `CALL STATIC "rm_archgeom_stair_design" USING BY VALUE TOTAL-RISE BY VALUE MAX-RISER BY VALUE TREAD BY REFERENCE LIMITS BY VALUE OPENING-HEIGHT BY VALUE MIN-CLEAR BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

Copy `rm-archgeom-stair-limits.cpy` for LIMITS and
`rm-archgeom-stair-design-result.cpy` for OUT. The result combines the layout,
three limit flags, their conjunction, and an opening start. Lengths share one
unit; angles are radians. HAS-OPENING-START is zero for a single riser.
Inputs are checked in layout, limits, opening-height, clearance order.
A bad input returns its name in the detail; overflow returns not finite.

### roof_areas

**COBOL call:** `CALL STATIC "rm_archgeom_roof_areas" USING BY VALUE KIND BY VALUE LENGTH-V BY VALUE WIDTH-V BY VALUE PITCH BY VALUE OVERHANG BY REFERENCE OUT BY REFERENCE ERR-DETAIL RETURNING CODE-V`

KIND is `PIC S9(9) COMP-5`, using RM-ARCHGEOM-ROOF-GABLE or
RM-ARCHGEOM-ROOF-HIP from `rm-archgeom-constants.cpy`.
Copy `rm-archgeom-roof-areas-result.cpy` for OUT. It holds plan and roof areas
(in squared length units), eave, ridge, rake, hip, rafter lengths, rise and gable
wall area. Length, width and pitch must be positive; overhang may be zero.
A hip requires length at least width. Bad inputs and overflow return a status
and error detail. Both whole-task calls already have f64 and f32 fixture replay.

### version

**COBOL call:** `CALL STATIC "rm_archgeom_version" RETURNING VERSION-PTR`

VERSION-PTR is `USAGE POINTER`. It points to immutable NUL-terminated release
text owned by the library. Associate a linkage `PIC X(256)` with the pointer
and read until LOW-VALUE; do not change or free the text. There is no argument,
status code or error detail. The replay test checks the pointer and first byte.

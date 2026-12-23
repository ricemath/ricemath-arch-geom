# ricemath-arch-geom

**Languages:** [Rust](https://github.com/ricemath/ricemath-arch-geom/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-arch-geom/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-arch-geom/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-arch-geom/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-arch-geom/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-arch-geom/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library does the sums behind building shapes, such as roofs, stairs and ramps.
You give it measurements, and it gives back lengths, areas, volumes and angles.
It does not draw anything and it has no screen.

![A right triangle with a run of 4, a rise of 3 and a rafter of 5.](../images/roof-triangle.svg)

*Roof triangle: illustration, not to scale. The pitch is 3 / 4 = 0.75.*

### What you can do with it

- Find the length of a roof beam: [`rafter_length`](#rafter_length).
- Find the angle of a roof: [`pitch_angle`](#pitch_angle).
- Split a floor-to-floor height into equal steps: [`stair_layout`](#stair_layout).
- Plan a ramp and check its slope: [`ramp_layout`](#ramp_layout).
- Find the area and balance point of a flat shape: [`polygon_props`](#polygon_props).
- Find the volume of earth between two cross-sections: [`average_end_area_volume`](#average_end_area_volume).
- Find the area of a roof surface: [`roof_surface_area`](#roof_surface_area).
- Find how much a roof shade covers a window: [`overhang_shade`](#overhang_shade).

### Who uses it

- A carpenter cuts rafters to the right length and needs the beam length before cutting.
- A stair designer needs whole numbers of equal steps that fit one floor height.
- A site engineer estimates the earth to move between two cross-sections.
- A tool author adds these checks to a calculator or a spreadsheet.

### Main topics

- [Roof pitch](https://en.wikipedia.org/wiki/Pitch_(roof)) is the steepness of a roof; the first section gives its angle, factor and beam length.
- [Stairs](https://en.wikipedia.org/wiki/Stairs) need equal steps; the Stairs section lays out risers and treads.
- [Wheelchair ramps](https://en.wikipedia.org/wiki/Wheelchair_ramp) need gentle slopes; the Ramps section checks slope and landings.
- [Polygons](https://en.wikipedia.org/wiki/Polygon) are flat shapes; the flat shapes section gives area, perimeter and balance point.
- [Volume](https://en.wikipedia.org/wiki/Volume) measures space; the volume sections cover solids, cut and fill and spherical caps.
- [Roof surfaces](https://en.wikipedia.org/wiki/Roof) include hips and valleys; that section gives their lengths and areas.
- [Solar shading](https://en.wikipedia.org/wiki/Solar_shading) uses the sun's angles; the shade section finds the part of a window in shadow.
- [Circular arcs](https://en.wikipedia.org/wiki/Circular_arc) are curved edges; the last geometry section converts between chord, rise, radius and angle.

### A worked example

A roof has a run of 4 and a pitch of 0.75.
The slope factor is the square root of 1 + 0.75 × 0.75, which is 1.25.
The rafter length is 4 × 1.25, which is exactly 5.
Call `rafter_length(4.0, 0.75)` and it gives 5.

For stairs, `stair_layout(3.0, 0.25, 0.25)` with a total rise of 3 and a largest riser of 0.25 gives 12 risers of height 0.25.

![Side view of stair steps with a riser, a tread and the step sum formula.](../images/stair-step.svg)

*Stair steps: illustration, not to scale.*

## Words to know

- [Geometry](https://en.wikipedia.org/wiki/Geometry) means the sizes and shapes of lines, surfaces and solids.
- A function is a named calculation that you call with input values.
- A method is a function that belongs to a type or a value.
- A crate is a Rust library package.
- A [plane](https://en.wikipedia.org/wiki/Plane_(geometry)) is a flat surface that can extend without an edge.
- A plan is a view from directly above.
- Rise is vertical height; run is horizontal distance.
- Pitch or slope is rise divided by run, with no unit.
- A [ratio](https://en.wikipedia.org/wiki/Ratio) compares two numbers by division.
- A [radian](https://en.wikipedia.org/wiki/Radian) is an angle unit; pi radians is half a turn.
- [Pi](https://en.wikipedia.org/wiki/Pi) is the circle circumference divided by its diameter; TAU is twice pi.
- A [rafter](https://en.wikipedia.org/wiki/Rafter) is a roof beam that follows the roof slope.
- A [riser](https://en.wikipedia.org/wiki/Stair_riser) is the vertical part of a stair step.
- A tread is the horizontal part of a stair step.
- A nosing is the front edge of a tread.
- The step sum is twice the riser height plus the tread depth.
- A [landing](https://en.wikipedia.org/wiki/Landing_(architecture)) is a level part between ramp runs.
- A walkline is the path used to measure stair treads.
- Cross slope is steepness across a path rather than along it.
- A [polygon](https://en.wikipedia.org/wiki/Polygon) is a flat shape with straight sides.
- A [vertex](https://en.wikipedia.org/wiki/Vertex_(geometry)) is a corner point of a shape; vertices means more than one vertex.
- Coordinates give a point's position along the x and y directions.
- A [perimeter](https://en.wikipedia.org/wiki/Perimeter) is the length around a shape.
- A [centroid](https://en.wikipedia.org/wiki/Centroid) is the balance point of a flat shape with even thickness.
- Signed area records the direction in which vertices go around a shape.
- A [datum](https://en.wikipedia.org/wiki/Datum_(geodesy)) is a chosen height from which other heights are measured.
- A [cross-section](https://en.wikipedia.org/wiki/Cross_section_(geometry)) is a flat slice through a solid.
- A [prismoid](https://en.wikipedia.org/wiki/Prismatoid) is a solid whose corner points all lie in two parallel planes.
- A [frustum](https://en.wikipedia.org/wiki/Frustum) is the part of a cone or pyramid left after a parallel cut removes its tip.
- A [spherical cap](https://en.wikipedia.org/wiki/Spherical_cap) is the part of a sphere cut off by a plane.
- A [hip](https://en.wikipedia.org/wiki/Hip_roof) is an outward roof ridge; a valley is an inward roof join.
- A [gable](https://en.wikipedia.org/wiki/Gable) is the triangular wall below a roof with two equal slopes.
- A [normal](https://en.wikipedia.org/wiki/Normal_(geometry)) is a line at a right angle to a plane.
- A dihedral here is the angle between the normals of two roof planes.
- [Altitude](https://en.wikipedia.org/wiki/Solar_zenith_angle) is the sun's angle above the horizon.
- [Azimuth](https://en.wikipedia.org/wiki/Azimuth) is a direction angle measured around the horizon.
- A shadow angle describes the sun's direction relative to a wall.
- An overhang is a horizontal shade above a window.
- A fin is a vertical shade beside a window.
- Projection is the distance a shade extends out from the wall.
- A fraction is a part of a whole; 0 means none and 1 means all.
- An [arc](https://en.wikipedia.org/wiki/Circular_arc) is part of a circle's edge.
- A [chord](https://en.wikipedia.org/wiki/Chord_(geometry)) is the straight line between an arc's ends.
- Arc rise is the greatest distance from the chord to the arc.
- A circular segment is the region between a chord and its arc.
- A [radius](https://en.wikipedia.org/wiki/Radius) is the distance from a circle's centre to its edge.
- A [central angle](https://en.wikipedia.org/wiki/Central_angle) is the angle between the radii to an arc's ends.
- A finite number is neither infinity nor NaN, the value that means “not a number”.
- A [floating-point type](https://en.wikipedia.org/wiki/Floating-point_arithmetic) stores numbers with limited precision; Rust offers f32 and f64 here.
- Overflow means a number is too large for the chosen number type.
- A flag is a true or false result.
- libm is the maths library used for roots and angle calculations.
- A [square root](https://en.wikipedia.org/wiki/Square_root) is a number that gives the original value when multiplied by itself.
- Sine and cosine give the vertical and horizontal parts of a line of length one at an angle.
- [Tangent](https://en.wikipedia.org/wiki/Trigonometric_functions) is sine divided by cosine; for a slope angle it gives rise divided by run.
- [Inverse tangent](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions) converts that ratio back to an angle.
- A [geometric mean](https://en.wikipedia.org/wiki/Geometric_mean) of two nonnegative values is the square root of their product.
- A [weighted average](https://en.wikipedia.org/wiki/Weighted_arithmetic_mean) gives some values more influence than others.
- A [series](https://en.wikipedia.org/wiki/Series_(mathematics)) adds a sequence of terms to calculate a value.
- [Integration](https://en.wikipedia.org/wiki/Integral) adds small contributions across a length, area or volume.
- Clipping limits a value or shape to a chosen boundary.
- Inclusive limits accept values on the limits.
- [Counterclockwise](https://en.wikipedia.org/wiki/Clockwise) means the direction opposite to a clock's hands.
- [Perpendicular lines](https://en.wikipedia.org/wiki/Perpendicular) meet at a right angle; parallel lines stay the same distance apart.
- [Logical AND](https://en.wikipedia.org/wiki/Logical_conjunction) is true only when every input flag is true.
- A [bit](https://en.wikipedia.org/wiki/Bit) is one binary digit; f32 uses 32 bits and f64 uses 64 bits.
- An [unsigned integer](https://en.wikipedia.org/wiki/Integer_(computer_science)) is a whole number with no negative values.
- [Rounding](https://en.wikipedia.org/wiki/Rounding) selects a nearby value that the number type can store.
- A conversion changes the type used to store a value.
- Some holds a value in Rust; None means that no value was returned.

## How the parts fit together

- Roof pitch functions form a chain: `pitch_angle` or `pitch_from_angle` gives a pitch, `slope_factor` turns the pitch into a length multiplier and `rafter_length` uses that factor.
- Use `stair_layout` first for a straight stair; it gives the riser count and height. Use `stair_check` to test a stair you already have and `stair_landings` to place landings.
- Alternatives for stairs: `spiral_stair_layout` for a spiral and `winder_tread` for turning steps.
- Use `ramp_layout` first for a ramp. Use `ramp_check` to test a rise and run you already have, and `curved_ramp_slopes` for a curved ramp.
- Pass the vertices of a polygon to `polygon_props`; use `polygon_with_holes_props` when the shape has holes.
- For volume, use `average_end_area_volume` for a quick estimate and `prismoidal_volume` for more exact results; the batch functions repeat one calculation over many inputs.
- Roof surface functions, `roof_surface_area` and `gable_end_area`, take the pitch that `pitch_from_angle` or your own rise and run give.
- Shade functions start with `shadow_angles`; pass its vertical angle to `overhang_shade` and its horizontal angle to `fin_shade`. Use `overhang_fins_shade` when a window has both.
- Every function returns a value or an `Error`; handle the error before you pass a result to the next call.

## Units and results

Use one length unit throughout a call.
Below, L means that length unit, L² means its square and L³ means its cube.
Angles use radians, never degrees.
All numeric geometry inputs must be finite.
“Positive” means greater than 0; “nonnegative” means 0 or greater.
Geometry functions return a value or an Error.
InvalidInput names an input that fails a check.
NotFinite means a checked calculation produces a nonfinite value.
The library supplies no building or design limits.

## Roof pitch and beam length

### pitch_angle

**In plain words:** Tells you how steep a roof is as an angle. Use it when you know the height gained over a horizontal distance.

**Inputs:** `rise` (L), height gained, nonnegative; `run` (L), horizontal reach, positive.

**Result:** Slope angle in radians.

**It fails when:** An input is not finite or is outside its range.

**Method:** Uses the two-input inverse tangent of rise and run.

### pitch_from_angle

**In plain words:** Converts a roof angle to the height gained for each unit of horizontal distance. Use it when another tool gives you an angle.

**Inputs:** `angle` (radians), slope above horizontal, at least 0 and less than pi/2.

**Result:** Pitch as a ratio with no unit.

**It fails when:** The angle is not finite or is outside its range, or the result overflows.

**Method:** Takes the tangent of the angle.

### slope_factor

**In plain words:** Tells you how much longer a sloping line is than its horizontal reach. Use it to convert a horizontal length or area to one along the slope.

**Inputs:** `pitch` (ratio, no unit), rise per unit run, nonnegative.

**Result:** Length multiplier with no unit.

**It fails when:** Pitch is not finite or is negative, or the result overflows.

**Method:** Finds the length of a right triangle with sides one and pitch.

### rafter_length

**In plain words:** Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. Add any overhang to the reach first. Make your own allowance for the ridge board.

**Inputs:** `run` (L), horizontal reach, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Length along the rafter (L).

**It fails when:** An input is not finite or is outside its range, or the length overflows.

**Method:** Multiplies the run by the slope factor.

## Stairs

### stair_layout

**In plain words:** Splits a stair height into equal steps. Use it to find the number of steps and the floor space for a straight stair.

**Inputs:** `total_rise` (L), floor-to-floor height, positive; `max_riser` (L), your largest permitted step height, positive; `tread` (L), depth of each tread, positive.

**Result:** `StairLayout`: riser and tread counts; riser height, total horizontal run, nosing-line length and step sum (L); stair angle (radians). There is one fewer tread than risers. The upper floor is the last step.

**It fails when:** An input is not finite or is outside its range, more than 16,777,216 risers are needed, or a result overflows.

**Method:** Rounds the required riser count up, then divides the height equally.

### stair_check

**In plain words:** Checks a stair step against the limits you supply. Use it to see which of the height, depth and step-sum checks pass.

**Inputs:** `riser` (L), step height, positive; `tread` (L), step depth, positive; `limits` (`StairLimits`), your `riser_min`, `riser_max`, `tread_min`, `tread_max`, `step_sum_min` and `step_sum_max` (L), all nonnegative with each minimum at most its maximum.

**Result:** `StairCheck` with `riser_ok`, `tread_ok` and `step_sum_ok` flags. A value on a limit passes.

**It fails when:** An input or limit is not finite or is outside its range, or a minimum exceeds its maximum. A failed comparison returns a false flag, not an error.

**Method:** Compares the riser, tread and step sum with inclusive limits.

### StairCheck::all_ok

**In plain words:** Tells you whether all three stair checks pass. Use it when you need one answer for the whole step.

**Inputs:** `self` (`StairCheck`), the three flags to combine; no unit or numeric range.

**Result:** True if all three flags are true; otherwise false.

**It fails when:** Never; every combination of flags is valid.

**Method:** Joins the three flags with logical AND.

### spiral_stair_layout

**In plain words:** Splits a turning stair into equal steps. Use it to find tread sizes along the path where a person walks.

**Inputs:** `total_rise` (L), total height, positive; `max_riser` (L), largest step height, positive; `turn` (radians), total rotation, positive with no upper bound; `walkline_radius` (L), distance from the centre to the walking path, positive.

**Result:** `SpiralStairLayout`: riser and tread counts; riser height (L); tread angle (radians); tread length along the walkline (L); walkline slope angle (radians); height gained per full turn (L).

**It fails when:** An input is not finite or positive, the count exceeds 16,777,216 risers, only one riser is needed, or a result overflows.

**Method:** Divides the height into equal risers and the turn among the treads.

### winder_tread

**In plain words:** Gives the width of a wedge-shaped winder tread at its narrow end, at the walking line and at its wide end. Use it to compare tread widths with limits that you choose.

**Inputs:** `angle` (radians), turn of the tread, above 0 and below PI; `inner_distance` (L), pivot to narrow end, not negative; `stair_width` (L), narrow end to wide end, positive; `walkline_distance` (L), narrow end to walking line, from 0 to `stair_width`.

**Result:** `WinderTread`: narrow, walkline and wide widths (L); tread area (L squared).

**It fails when:** An input is not finite or is outside its range, or a result overflows.

**Method:** The width at a distance d from the pivot is 2 d tan(angle / 2).

**Example:** `winder_tread(FRAC_PI_2, 1.0, 3.0, 1.5)` gives widths 2, 5 and 8.

**Availability:** Rust, Go and Ada.

### flight_clear_height

**In plain words:** Gives the clear height between the nosing line of a straight flight and an opening or flight above.

**Inputs:** `total_rise` (L), positive; `total_run` (L), positive; `opening_start` (L), distance from the first riser to the opening edge, from 0 to `total_run`; `opening_height` (L), height of the edge above the lower floor, positive.

**Result:** `FlightClearance`: clear height straight up (L), and square to the nosing line (L).

**It fails when:** An input is not finite or is outside its range, or a result overflows.

**Method:** Height of the edge minus the height of the nosing line at that distance.

**Example:** `flight_clear_height(3.0, 4.0, 2.0, 5.0)` gives 3.5 straight up.

**Availability:** Rust, Go and Ada.

### winder_clear_height

**In plain words:** Gives the clear height straight up under an opening above a winder flight.

**Inputs:** `turn` (radians), positive; `winder_rise` (L), positive; `opening_angle` (radians), from 0 to `turn`; `opening_height` (L), positive.

**Result:** Clear height (L).

**It fails when:** An input is not finite or is outside its range, or the result overflows.

**Method:** Nosing height is taken as proportional to the turn angle.

**Example:** `winder_clear_height(1.5, 1.0, 0.75, 4.0)` gives 3.5.

**Availability:** Rust, Go and Ada.

### headroom_opening_start

**In plain words:** Gives the smallest distance from the first riser at which an opening edge keeps the clear height that you need.

**Inputs:** `total_rise` (L), `total_run` (L), `opening_height` (L) and `min_clear` (L), all positive; `min_clear` not above `opening_height`.

**Result:** Distance (L). It can exceed `total_run`.

**It fails when:** An input is not finite or is outside its range, or the result overflows.

**Method:** Solves the clear-height line for the distance.

**Example:** `headroom_opening_start(3.0, 4.0, 5.0, 3.5)` gives 2.

**Availability:** Rust, Go and Ada.

### stair_landings

**In plain words:** Splits a tall stair into equal risers and into flights with landings between them.

**Inputs:** `total_rise` (L), `max_riser` (L), `max_flight_rise` (L) and `tread_depth` (L), positive; `landing_depth` (L), not negative.

**Result:** `LandingLayout`: counts of risers, flights, landings, risers of the longest and the shortest flight; riser height (L); height of the first landing (L); total horizontal length (L).

**It fails when:** An input is not finite or is outside its range, a count exceeds 16,777,216, there are more flights than risers, or a result overflows.

**Method:** Rounds both counts up; each landing takes the place of the last tread of a flight.

**Example:** `stair_landings(3.0, 0.25, 1.5, 0.25, 1.0)` gives 12 risers, 2 flights and 1 landing.

**Availability:** Rust, Go and Ada.

## Ramps

### ramp_layout

**In plain words:** Splits a ramp into equal sloping runs with level landings between them. Use it to find how much horizontal space the ramp needs.

**Inputs:** `total_rise` (L), total height, positive; `max_slope` (ratio, no unit), your largest slope, positive; `max_run_rise` (L), your largest height gain per run, positive; `landing` (L), length of each intermediate landing, nonnegative.

**Result:** `RampLayout`: run count; rise, horizontal length and sloping length per run (L); total horizontal length including intermediate landings (L); slope angle (radians). End landings are not included.

**It fails when:** An input is not finite or is outside its range, more than 16,777,216 runs are needed, or a result overflows.

**Method:** Rounds the run count up and divides the rise equally at the supplied slope.

### ramp_check

**In plain words:** Checks a ramp run against the slope and height limits you supply. Use it to see which limit a proposed run meets.

**Inputs:** `rise` (L), run height gain, positive; `run` (L), horizontal distance, positive; `max_slope` (ratio, no unit), your largest slope, positive; `max_run_rise` (L), your largest run height gain, positive.

**Result:** `RampCheck` with `slope_ok` and `rise_ok` flags. A value on a limit passes.

**It fails when:** An input is not finite or positive. A failed comparison returns a false flag, not an error.

**Method:** Compares rise divided by run and rise with the supplied upper limits.

### RampCheck::all_ok

**In plain words:** Tells you whether both ramp checks pass. Use it when you need one answer for a ramp run.

**Inputs:** `self` (`RampCheck`), the two flags to combine; no unit or numeric range.

**Result:** True if both flags are true; otherwise false.

**It fails when:** Never; every combination of flags is valid.

**Method:** Joins the two flags with logical AND.

### curved_ramp_slopes

**In plain words:** Tells you how steep a curved ramp is at its inner edge, centre and outer edge. Use it because the shorter inner path is steeper than the outer path.

**Inputs:** `rise` (L), height gain, positive; `turn` (radians), rotation along the ramp, positive with no upper bound; `centre_radius` (L), radius of the centre path, positive; `width` (L), ramp width, positive and less than twice the centre radius.

**Result:** `CurvedRampSlopes`: `inner`, `centre` and `outer` slopes (ratios, no unit), and sloping `centre_length` (L).

**It fails when:** An input is not finite or is outside its range, or a result overflows.

**Method:** Divides rise by each horizontal arc length and finds the sloping centre length.

### resultant_slope

**In plain words:** Combines steepness along a path with steepness across it. Use it to find the greatest slope on that surface.

**Inputs:** `running` (ratio, no unit), slope along the path; `cross` (ratio, no unit), slope across it; both finite, with either sign allowed.

**Result:** Nonnegative combined slope (ratio, no unit).

**It fails when:** An input is not finite or the result overflows.

**Method:** Finds the length of a right triangle whose sides are the two slopes.

## Flat shapes and volumes below surfaces

### polygon_props

**In plain words:** Finds the area, edge length and balance point of a flat shape with straight sides. Use it for a floor outline or a site boundary.

**Inputs:** `vertices` (pairs of x and y coordinates, L), at least three finite points in boundary order, with nonzero area. Either direction is allowed. Edges must not cross; the function does not check crossings.

**Result:** `PolygonProps`: positive `area` and `signed_area` (L²), `perimeter` (L), and centroid coordinates `cx`, `cy` (L). Counterclockwise order gives positive signed area.

**It fails when:** There are fewer than three points, a coordinate is not finite, the calculated area is zero, or a result is not finite.

**Method:** Adds edge contributions relative to the first vertex using the shoelace method.

### polygon_volume_under_plane

**In plain words:** Finds how much space lies between a flat base shape and a sloping surface. Use it for a height that changes steadily across a site. Parts below zero height subtract from the volume.

**Inputs:** `vertices` (coordinate pairs, L), the same range as `polygon_props`; `z0` (L), surface height at the coordinate origin; `gx`, `gy` (ratios, no unit), height changes per unit x and y distance; these three values must be finite and may have either sign.

**Result:** Signed volume (L³).

**It fails when:** The boundary has fewer than three points, nonfinite coordinates or zero calculated area, another input is not finite, or the volume is not finite. Crossings are not checked.

**Method:** Multiplies the polygon area by the plane height at its centroid.

### polygon_with_holes_props

**In plain words:** Finds the usable area and balance point of a flat shape with openings. Use it for a floor with spaces to leave out. The edge length includes the edges of the openings.

**Inputs:** `outer` (coordinate pairs, L), the outer boundary; `holes` (list of boundaries, coordinate pairs, L), possibly empty. Each boundary needs at least three finite points and nonzero area, in either direction. The remaining area must be positive. Supply holes inside the outer boundary with no overlap or crossing; containment and intersections are not checked.

**Result:** `PolygonProps`: net area and signed area (L²), total boundary perimeter (L), and net centroid coordinates (L). Signed area follows the outer boundary direction.

**It fails when:** A boundary has too few points, a coordinate is not finite, a boundary has zero area, the net area is not positive, or a checked calculation is not finite.

**Method:** Subtracts hole areas and their area-weighted centre positions from the outer shape.

### grid_volume

**In plain words:** Finds the volume above or below a chosen height from a grid of measured heights. Use it when site measurements are spaced equally in rows and columns. Heights below the chosen height subtract from the volume.

**Inputs:** `heights` (L), finite grid heights listed row by row; `columns` (count), at least 2, with an exact number of complete rows and at least 2 rows; `dx`, `dy` (L), positive column and row spacing; `datum` (L), finite reference height of either sign.

**Result:** Signed volume (L³).

**It fails when:** Heights or datum are not finite, the grid shape is invalid, spacing is not finite or positive, or the volume is not finite.

**Method:** Adds each cell area times the mean of its four corner heights above the datum.

### truncated_prism_volume

**In plain words:** Finds the volume over a triangular base with a height at each corner. Use it when a site surface is split into triangles. Negative heights subtract from the volume.

**Inputs:** `vertices` (exactly three x and y pairs, L), finite points forming a nonzero-area triangle; `heights` (exactly three values, L), finite heights at the corresponding corners, with either sign allowed.

**Result:** Signed volume (L³).

**It fails when:** A coordinate or height is not finite, the calculated triangle area is zero or NaN, or the volume is not finite.

**Method:** Multiplies the triangle area by the mean of its three corner heights.

## Solid volumes

### prismoidal_volume

**In plain words:** Finds a solid's volume from slices at its two ends and middle. Use it when the middle size helps describe a changing shape.

**Inputs:** `a1`, `am`, `a2` (L²), first-end, middle and second-end cross-section areas, nonnegative; `length` (L), distance between ends, positive.

**Result:** Volume (L³), exact for a prismoid.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Uses the prismoidal weighted average of the end and middle areas.

### average_end_area_volume

**In plain words:** Estimates volume from the areas at two ends. Use it when you have end measurements but no middle measurement.

**Inputs:** `a1`, `a2` (L²), end cross-section areas, nonnegative; `length` (L), distance between ends, positive.

**Result:** Volume (L³), exact when cross-section area changes at a constant rate along the length.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Multiplies the mean of the end areas by the length.

### frustum_volume

**In plain words:** Finds the volume of a pyramid with its tip cut off. Use it when the two parallel ends have the same shape at different sizes. One end may be a point.

**Inputs:** `a1`, `a2` (L²), areas of the similar parallel ends, nonnegative; `height` (L), perpendicular distance between ends, positive.

**Result:** Volume (L³).

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Uses the pyramid-frustum formula with the geometric mean of the end areas.

### cone_frustum_volume

**In plain words:** Finds the volume of a cone with its tip cut off. Use it for a solid with two circular parallel ends. One end may be a point.

**Inputs:** `r1`, `r2` (L), end radii, nonnegative; `height` (L), perpendicular distance between ends, positive.

**Result:** Volume (L³).

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Uses the circular cone-frustum formula.

### spherical_cap_volume

**In plain words:** Finds the volume of a rounded cap cut from a sphere. Use it when you know the sphere size and the cap height.

**Inputs:** `radius` (L), sphere radius, positive; `height` (L), distance from the cut plane to the cap top, from 0 through twice the radius, inclusive.

**Result:** Volume (L³); zero height gives zero volume.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Uses the spherical-cap formula.

## Roof surfaces and joins

### hip_valley

**In plain words:** Finds the length and direction of a roof join above a right-angle corner. Use it for a hip or valley where two roof slopes meet.

**Inputs:** `rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), the two roof pitches, positive.

**Result:** `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

**It fails when:** An input is not finite or positive, or a result is not finite.

**Method:** Finds the intersection of two roof planes above a right-angle plan corner.

### hip_valley_at_corner

**In plain words:** Finds a roof join above a corner that need not be a right angle. Use it for a hip or valley above an angled building corner.

**Inputs:** `rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), roof pitches, positive; `corner` (radians), interior plan corner angle, greater than 0 and less than pi.

**Result:** `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

**It fails when:** An input is not finite or is outside its range, or a checked calculation is not finite.

**Method:** Solves the roof-plane intersection at the supplied corner angle.

### roof_surface_area

**In plain words:** Finds how much sloping roof surface covers a horizontal area. Use it to estimate the area of roofing material for one roof plane.

**Inputs:** `plan_area` (L²), area seen from above, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Sloping surface area (L²).

**It fails when:** An input is not finite or is outside its range, or the area is not finite.

**Method:** Multiplies plan area by the slope factor.

### gable_end_area

**In plain words:** Finds the triangular wall area below a roof with two equal slopes. Use it when you know the full roof width and steepness.

**Inputs:** `span` (L), full width between the roof supports, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Gable triangle area (L²).

**It fails when:** An input is not finite or is outside its range, or the area is not finite.

**Method:** Uses the triangle area with the rise implied by half the span.

## Sun and window shade

### shadow_angles

**In plain words:** Tells you where the sun is relative to a wall. Use it before working out the shade from an overhang or fin. You supply the sun position.

**Inputs:** `altitude` (radians), sun angle above the horizon, from -pi/2 through pi/2; `azimuth` (radians), sun direction, from -TAU through TAU; `wall_azimuth` (radians), outward wall-normal direction in the same convention, from -TAU through TAU; all endpoints are included.

**Result:** `ShadowAngles`: horizontal angle in (-pi, pi] and vertical angle (radians), plus `facing`, true when the sun is above the horizon and in front of the wall. Check the flag before using shade functions.

**It fails when:** An input is not finite or is outside its range, or a result is not finite.

**Method:** Wraps the direction difference and projects the sun direction onto the wall's vertical plane.

### overhang_shade

**In plain words:** Finds the part of a window's height shaded by an overhang. Use it when the overhang extends far enough on both sides that its ends do not affect the shade.

**Inputs:** `projection` (L), reach out from the wall, positive; `gap` (L), vertical distance above the window, nonnegative; `height` (L), window height, positive; `vertical_angle` (radians), vertical shadow angle, at least 0 and less than pi/2.

**Result:** Shaded height fraction, from 0 through 1, with no unit.

**It fails when:** An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows.

**Method:** Projects the overhang shadow down the wall and limits the covered height to the window.

### overhang_projection

**In plain words:** Finds how far an overhang must reach to shade a chosen part of a window. Use it when you have a shade target for a given sun direction.

**Inputs:** `gap` (L), vertical distance above the window, nonnegative; `height` (L), window height, positive; `vertical_angle` (radians), vertical shadow angle, greater than 0 and less than pi/2; `fraction` (no unit), wanted shaded height fraction, from 0 through 1, inclusive.

**Result:** Required projection (L) for an overhang whose side ends do not affect shade.

**It fails when:** An input is not finite or is outside its range, or the projection is not finite.

**Method:** Divides the required shadow drop by the tangent of the vertical shadow angle.

### fin_shade

**In plain words:** Finds the part of a window's width shaded by a side fin. Use it for a fin on the sun side that is tall enough for its top and bottom ends to have no effect.

**Inputs:** `projection` (L), reach out from the wall, positive; `gap` (L), horizontal distance beside the window, nonnegative; `width` (L), window width, positive; `horizontal_angle` (radians), horizontal shadow angle, greater than -pi/2 and less than pi/2.

**Result:** Shaded width fraction, from 0 through 1, with no unit.

**It fails when:** An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows.

**Method:** Projects the fin shadow across the wall and limits the covered width to the window.

### finite_overhang_shade

**In plain words:** Finds the part of a window's area shaded by an overhang with a limited width. Use it when sunlight can pass around either end of the overhang.

**Inputs:** `overhang` (`FiniteOverhang`): `projection` (L), positive reach from the wall; `gap` (L), nonnegative height above the window; `left`, `right` (L), nonnegative extensions past the window edges. `width`, `height` (L), window sizes, positive; `vertical_angle` (radians), at least 0 and less than pi/2; `horizontal_angle` (radians), greater than -pi/2 and less than pi/2. Positive horizontal angles use the right extension; negative angles use the left.

**Result:** Shaded window area fraction, from 0 through 1, with no unit.

**It fails when:** An input or overhang field is not finite or is outside its range, or a checked calculation is not finite.

**Method:** Integrates the clipped shadow height across the window width.

### overhang_fins_shade

**In plain words:** Finds the part of a window's area shaded by an overhang with side fins. Use it when fins stand at the window sides as well as the overhang above. With no fins the result equals the overhang alone.

**Availability:** Rust, Go and Ada.

**Inputs:** `overhang` (`FiniteOverhang`), as for the finite overhang; `fin_projection` (L), fin depth, not negative; `width`, `height` (L), window sizes, positive; `vertical_angle` (radians), at least 0 and less than pi/2; `horizontal_angle` (radians), greater than -pi/2 and less than pi/2.

**Result:** Shaded window area fraction, from 0 through 1, with no unit.

**It fails when:** An input is not finite or is outside its range, or a result overflows.

**Method:** Takes the exact union of the overhang shadow and the fin shadow on the window plane.

### window_grid_shade

**In plain words:** Finds the shaded area of a grid of equal windows under one overhang with fins. You give a buffer that receives the shaded area of each window.

**Availability:** Rust, Go and Ada.

**Inputs:** `overhang` (`FiniteOverhang`); `fin_projection` (L), not negative; `grid` (`WindowGrid`): window size, spacings and the number of columns and rows; `vertical_angle`, `horizontal_angle` (radians), as for `overhang_fins_shade`; `out`, a buffer with one slot per window.

**Result:** Total shaded area (L squared). Each slot of `out` holds the shaded area of one window.

**It fails when:** An input is outside its range, the buffer is too small (the error holds the needed length and nothing is written), or a result overflows.

**Method:** Moves the window across the grid and sums the shaded area of each window.

### rafter_cuts

**In plain words:** Finds the backing angle and side-cut angles of a hip or valley rafter at a right-angle corner. Use it to set saw cuts for the two roof pitches.

**Availability:** Rust, Go and Ada.

**Inputs:** `pitch_a`, `pitch_b` (rise over run, no unit), each finite and greater than 0.

**Result:** `RafterCuts`: backing angles and side-cut angles for both roof planes (radians).

**It fails when:** A pitch is not finite or not greater than 0, or a result is not finite.

**Method:** Measures the angles between the plane normals and the hip line direction.

### hip_roof_framing

**In plain words:** Lists the common, hip and jack rafters of a rectangular hip roof with their counts and lengths. You give a buffer for the list.

**Availability:** Rust, Go and Ada.

**Inputs:** `length`, `width` (L), plan size with width not above length; `pitch` (rise over run), positive; `spacing` (L), rafter spacing, positive; `out`, a buffer of rafter groups.

**Result:** The number of groups written. Each group has a kind, a count and a length (L).

**It fails when:** An input is not valid, too many spacings fit, or a result overflows. When the buffer is too small, the error holds the needed length.

**Method:** Places rafters at each spacing and takes each length from the plan run and the rise.

## Circular arcs

### arc_from_chord_rise

**In plain words:** Finds the circle size and curved length of an arch from its width and rise. Use it when you can measure the straight distance between the ends and the greatest height above that line.

**Inputs:** `chord` (L), straight distance between arc ends, positive; `rise` (L), greatest distance from chord to arc, positive. Rise may exceed half the chord for an arc larger than a semicircle.

**Result:** `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

**It fails when:** An input is not finite or positive, or a result is not finite.

**Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

### arc_from_radius_angle

**In plain words:** Finds the size of a circular arc when you know its circle radius and angle. Use it to find the curved length or the area between the arc and its straight chord.

**Inputs:** `radius` (L), circle radius, positive; `angle` (radians), central angle, greater than 0 and less than TAU.

**Result:** `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

**It fails when:** An input is not finite or is outside its range, or a result is not finite.

**Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

## Number methods

`Float` is the shared interface for f32 and f64.
These methods do not return the geometry Error type.
They use the same unit as their input unless stated otherwise.

### Float::from_f64

**In plain words:** Converts a 64-bit number to the number type used by your calculation. Use it to supply a constant in shared f32 and f64 code.

**Inputs:** `v` (same unit as the result), any f64 value, including infinity and NaN.

**Result:** Nearest value in the chosen type; narrowing to f32 can round or overflow.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Uses the conversion with rounding to the nearest value and ties to an even last bit.

### Float::from_u32

**In plain words:** Converts a whole-number count to the number type used by your calculation. Use it when a count must take part in a length or area calculation.

**Inputs:** `v` (count, no unit), any u32 from 0 through 4,294,967,295.

**Result:** Count as the chosen floating-point type; large counts can round in f32.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Converts the unsigned integer to the chosen number type.

### Float::to_f64

**In plain words:** Converts a number to a 64-bit number. Use it when the next tool needs f64.

**Inputs:** `self` (same unit as the result), any f32 or f64 value, including infinity and NaN.

**Result:** The value as f64, exact for finite inputs.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Widens f32 to f64 or keeps an f64 value.

### Float::abs

**In plain words:** Removes the sign from a number. Use it when you need a distance without a direction.

**Inputs:** `self` (any unit), any value, including infinity and NaN.

**Result:** Magnitude in the same unit; NaN stays NaN.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Clears the sign bit.

### Float::min

**In plain words:** Chooses the smaller of two numbers. Use it to cap a value at an upper bound.

**Inputs:** `self`, `other` (matching units), any values, including infinity and NaN.

**Result:** The smaller value in the same unit; returns `other` when `self` is NaN, and `self` when only `other` is NaN.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Uses the number type’s minimum operation.

### Float::max

**In plain words:** Chooses the larger of two numbers. Use it to keep a value above a lower bound.

**Inputs:** `self`, `other` (matching units), any values, including infinity and NaN.

**Result:** The larger value in the same unit; returns `other` when `self` is NaN, and `self` when only `other` is NaN.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Uses the number type’s maximum operation.

### Float::sqrt

**In plain words:** Finds the side length of a square from its area. Use it when you need a square root in code that accepts either number type.

**Inputs:** `self` (for example L²), any value; nonnegative values give real roots.

**Result:** Square root (for example L); negative inputs give NaN, while positive infinity stays infinity.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Calls the libm square-root function for the chosen type.

### Float::hypot

**In plain words:** Finds the straight distance across a right-angle corner. Use it for a diagonal when you know the two side lengths.

**Inputs:** `self`, `y` (matching units), any values; signs do not change the distance.

**Result:** Nonnegative diagonal length in the input unit; it can be infinite or NaN.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Calls libm to find the diagonal without directly squaring the inputs.

### Float::sin

**In plain words:** Finds the vertical part of a unit-length line at a given angle. Use it to project a length in angle calculations.

**Inputs:** `self` (radians), any value; finite angles give values from -1 through 1.

**Result:** Sine (ratio, no unit); infinity or NaN gives NaN.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Calls the libm sine function for the chosen type.

### Float::cos

**In plain words:** Finds the horizontal part of a unit-length line at a given angle. Use it to project a length in angle calculations.

**Inputs:** `self` (radians), any value; finite angles give values from -1 through 1.

**Result:** Cosine (ratio, no unit); infinity or NaN gives NaN.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Calls the libm cosine function for the chosen type.

### Float::tan

**In plain words:** Converts an angle to a signed slope. Use it in angle calculations that need rise per unit run.

**Inputs:** `self` (radians), any value; the method does not restrict the angle.

**Result:** Tangent (ratio, no unit); it can be very large near odd quarter turns, and nonfinite inputs give NaN.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Calls the libm tangent function for the chosen type.

### Float::atan

**In plain words:** Converts a signed slope to an angle. Use it when the horizontal direction is positive.

**Inputs:** `self` (ratio, no unit), any value, including infinity and NaN.

**Result:** Angle in radians from -pi/2 through pi/2; infinite slopes reach the endpoints, and NaN stays NaN.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Calls the libm inverse-tangent function for the chosen type.

### Float::atan2

**In plain words:** Finds the direction of a point from its horizontal and vertical position. Use it when the point can lie on either side of the origin.

**Inputs:** `self` (vertical coordinate), `x` (horizontal coordinate), matching units; any values are accepted.

**Result:** Direction in radians from -pi through pi; NaN coordinates give NaN.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Calls libm’s two-input inverse tangent with self as the vertical coordinate.

### Float::floor

**In plain words:** Rounds a number down to a whole number. Use it to find the whole amount that fits without exceeding a value.

**Inputs:** `self` (any unit), any value, including infinity and NaN.

**Result:** Largest whole value no greater than the input, in the same type and unit; infinity and NaN pass through.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Calls the libm floor function for the chosen type.

### Float::ceil

**In plain words:** Rounds a number up to a whole number. Use it to find how many equal parts you need to cover a total.

**Inputs:** `self` (any unit), any value, including infinity and NaN.

**Result:** Smallest whole value no less than the input, in the same type and unit; infinity and NaN pass through.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Calls the libm ceiling function for the chosen type.

### Float::to_count

**In plain words:** Turns a whole-valued number into a checked count. Use it for step and run counts that both number types can store exactly.

**Inputs:** `self` (count, no unit), any value; conversion succeeds only for whole numbers from 0 through 16,777,216.

**Result:** `Some(u32)` for a valid count, otherwise `None`.

**It fails when:** Never returns an Error; a value outside the count range returns `None`.

**Method:** Checks the range and the absence of a fractional part before conversion.

### Float::is_nan

**In plain words:** Tells you whether a number means that no numeric answer exists. Use it to detect NaN before you use a result.

**Inputs:** `self` (any unit), any value, including infinity and NaN.

**Result:** True for NaN; false for every other value.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Uses the number type’s NaN test.

### Float::is_finite

**In plain words:** Tells you whether a number has a finite value. Use it to reject infinity and NaN.

**Inputs:** `self` (any unit), any value, including infinity and NaN.

**Result:** True for finite values; false for infinity and NaN.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Uses the number type’s finite-value test.

## Batch volume calculations

Each volume call takes equal-length slices, including empty slices. Length errors write nothing. Scalar errors affect only their lane. Results have scalar bits and units.

### prismoidal_volume_batch

**In plain words:** Computes many prismoidal volume results in one call.

**Inputs:** Slices for `a1`, `am`, `a2`, `length`, with the scalar units and ranges, and an output slice. **Result:** Cubic volume results or lane errors. **It fails when:** Lengths differ (`BatchError`). **Method:** Calls `prismoidal_volume` in chunks of at most 64 lanes.

### average_end_area_volume_batch

**In plain words:** Computes many average end area volume results in one call.

**Inputs:** Slices for `a1`, `a2`, `length`, with the scalar units and ranges, and an output slice. **Result:** Cubic volume results or lane errors. **It fails when:** Lengths differ (`BatchError`). **Method:** Calls `average_end_area_volume` in chunks of at most 64 lanes.

### frustum_volume_batch

**In plain words:** Computes many frustum volume results in one call.

**Inputs:** Slices for `a1`, `a2`, `height`, with the scalar units and ranges, and an output slice. **Result:** Cubic volume results or lane errors. **It fails when:** Lengths differ (`BatchError`). **Method:** Calls `frustum_volume` in chunks of at most 64 lanes.

### cone_frustum_volume_batch

**In plain words:** Computes many cone frustum volume results in one call.

**Inputs:** Slices for `r1`, `r2`, `height`, with the scalar units and ranges, and an output slice. **Result:** Cubic volume results or lane errors. **It fails when:** Lengths differ (`BatchError`). **Method:** Calls `cone_frustum_volume` in chunks of at most 64 lanes.

### spherical_cap_volume_batch

**In plain words:** Computes many spherical cap volume results in one call.

**Inputs:** Slices for `radius`, `height`, with the scalar units and ranges, and an output slice. **Result:** Cubic volume results or lane errors. **It fails when:** Lengths differ (`BatchError`). **Method:** Calls `spherical_cap_volume` in chunks of at most 64 lanes.

### batch_kernel

**In plain words:** Names the active batch calculation method.

**Inputs:** None. **Result:** The unitless string `"scalar"`. **It fails when:** It does not fail. **Method:** Returns a constant name.

## Polygon triangulation and clipping (Rust)

These calls use caller-owned buffers. They return the number of output elements written.
Coordinates use one length unit of your choice; indices and buffer sizes have no unit.
All three calls accept `f32` or `f64`. They allocate no memory.

### `polygon_triangulate`

**In plain words:** Splits a polygon into triangles using its existing corners.

**Availability:** Rust only.

**Inputs:** vertices in one length unit; output triangle slots and scratch indices.

**Result:** The triangle count; triangle corners are original vertex indices.

**It fails when:** The ring is invalid, arithmetic overflows, or a buffer is too small.

**Method:** Remove convex ears that contain no other active vertex.

Split a simple polygon into triangles whose corners are indices of the original vertices.

```rust
use ricemath_arch_geom::polygon_triangulate;
let vertices = [[0.0_f64, 0.0], [2.0, 0.0], [0.0, 2.0]];
let mut triangles = [[0; 3]; 1];
let count = polygon_triangulate(&vertices, &mut triangles, &mut [0; 3]).unwrap();
assert_eq!(count, 1);
```

Provide `n-2` triangle slots and `n` scratch indices for `n` vertices.
The triangles follow the input's clockwise or counterclockwise order.

### `polygon_clip_half_plane`

**In plain words:** Keeps the part of a polygon on the left of a line.

**Availability:** Rust only.

**Inputs:** vertices and two different line points in one length unit; output vertex slots.

**Result:** The retained vertex count, or zero for an empty or boundary-only contact.

**It fails when:** The ring or line is invalid, arithmetic overflows, the result is disconnected or degenerate, or output is too small.

**Method:** Intersect edges using their signed distances from the line.

Keep the part to the left of a directed line, including its boundary.

```rust
use ricemath_arch_geom::polygon_clip_half_plane;
let vertices = [[0.0_f64, 0.0], [2.0, 0.0], [0.0, 2.0]];
let mut output = [[0.0; 2]; 4];
let count = polygon_clip_half_plane(&vertices, [3.0, 0.0], [3.0, 1.0], &mut output).unwrap();
assert_eq!(count, 3);
```

The two line points must be finite and different. A point or line contact returns zero vertices.
A buffer error gives the exact number of vertex slots needed and leaves output unchanged.

### `polygon_clip_convex`

**In plain words:** Keeps the part of a polygon inside a convex polygon.

**Availability:** Rust only.

**Inputs:** vertices and a strictly convex clip in one length unit; output and two scratch buffers.

**Result:** The retained vertex count, or zero for an empty or boundary-only contact.

**It fails when:** A ring is invalid, the clip is not strictly convex, arithmetic overflows, a cut is disconnected or degenerate, or a buffer is too small.

**Method:** Apply one closed half-plane cut for each clip edge.

Keep the part inside a strictly convex polygon. Either input orientation is accepted.

```rust
use ricemath_arch_geom::polygon_clip_convex;
let vertices = [[0.0_f64, 0.0], [2.0, 0.0], [0.0, 2.0]];
let mut output = [[0.0; 2]; 4];
let count = polygon_clip_convex(&vertices, &vertices, &mut output,
    &mut [[0.0; 2]; 4], &mut [[0.0; 2]; 4]).unwrap();
assert_eq!(count, 3);
```

The two scratch buffers hold intermediate polygons. A buffer error names the buffer and its
needed element count. The final output is written only on success.

For all calls, a ring has at least three finite vertices and nonzero area. Remove any repeated
closing vertex and consecutive collinear vertices first. Crossing or touching edges are errors.
`PolygonToolsError::Geometry` holds an input or arithmetic error. `BufferTooSmall` names the buffer
and needed count. Clipping returns `Disconnected` when a cut cannot form one strict simple ring;
this includes a split at an intermediate convex cut or a degenerate output boundary.
Predicates use the computed float values without a fitted tolerance. Nearly degenerate inputs
can behave differently in `f32` and `f64`. See the module docs for the determinant derivations
(no source text read).

### `polygon_offset`

**In plain words:** Grows or shrinks a polygon by a distance, with sharp corners cut at a limit.

**Availability:** Rust only.

**Inputs:** vertices and a signed distance in one length unit (positive outward, negative inward); a miter limit of at least 1 (no unit); an output buffer.

**Result:** The vertex count of the offset ring, same orientation as the input. Each corner gives one vertex, or two where it is cut.

**It fails when:** The ring or a number is invalid, arithmetic overflows, the buffer is too small (`BufferTooSmall` with the needed count), the polygon vanishes (`Vanished`), or the offset ring crosses or touches itself or splits (`SelfIntersecting`).

**Method:** Shift each edge line by the distance and meet neighbours at the mitre tip. Where the shifted lines diverge and the tip is farther than the limit times the distance from the vertex, use a bevel of two vertices instead.

```rust
use ricemath_arch_geom::polygon_offset;
let vertices = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]];
let mut output = [[0.0; 2]; 8];
let count = polygon_offset(&vertices, -1.0, 2.0, &mut output).unwrap();
assert_eq!(count, 4);
assert_eq!(output[0], [1.0, 1.0]);
```

The limit applies to diverging corners only (convex corners outward, reflex corners inward); a limit of 1
cuts all of them. A split into several polygons is not returned as a list: it gives `SelfIntersecting`.
The result is checked for edge direction, simplicity, orientation and position (inside for inward,
around for outward) with the computed float values and no fitted tolerance. Input rules are those of
the clipping functions. Buffer errors leave the output unchanged.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

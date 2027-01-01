# ricemath-arch-geom

**Languages:** [Rust](https://github.com/ricemath/ricemath-arch-geom/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-arch-geom/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-arch-geom/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-arch-geom/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-arch-geom/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-arch-geom/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-arch-geom/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-arch-geom/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-arch-geom/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-arch-geom/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-arch-geom/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-arch-geom/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-arch-geom/blob/main/cobol/README.md)

## In plain words

This library does the basic <abbr title="Geometry means the sizes and shapes of lines, surfaces and solids.">geometry</abbr> of buildings: roofs, stairs, ramps, floor outlines, earth volumes and window shade.
You give it lengths and angles, and it gives back sizes, areas, volumes and yes-or-no checks.

**What you can do with it:**

- Find the angle and the length of a roof [<abbr title="A rafter is a roof beam that follows the roof slope.">rafter</abbr>](https://en.wikipedia.org/wiki/Rafter) from its <abbr title="Rise is the height gained.">rise</abbr> and <abbr title="Run is the horizontal distance covered.">run</abbr>: [pitch_angle](#pitch_angle), [rafter_length](#rafter_length).
- Split a floor-to-floor height into equal [stair](https://en.wikipedia.org/wiki/Stairs) steps with [stair_layout](#stair_layout). Then test one step against your own limits with [stair_check](#stair_check).
- Arrange a [ramp](https://en.wikipedia.org/wiki/Inclined_plane) in equal runs with level <abbr title="A landing is a flat resting place between two runs of a ramp or stair.">landings</abbr>: [ramp_layout](#ramp_layout).
- Find the area, edge length and centre of a floor <abbr title="A plan is a drawing of a building seen from directly above.">plan</abbr>, with or without openings: [polygon_props](#polygon_props), [polygon_with_holes_props](#polygon_with_holes_props).
- Estimate the volume of earth to move from a grid of surveyed heights ([grid_volume](#grid_volume)) or from [cross-sections](https://en.wikipedia.org/wiki/Cross-section_(geometry)) ([prismoidal_volume](#prismoidal_volume)).
- Find the length of a [<abbr title="A hip is an outward roof ridge; a valley is an inward roof join.">hip</abbr>](https://en.wikipedia.org/wiki/Hip_roof) or <abbr title="A valley is an inward line where two roof planes meet.">valley</abbr> rafter and its saw angles: [hip_valley](#hip_valley), [rafter_cuts](#rafter_cuts).
- Find how much of a window an [<abbr title="An overhang is a horizontal shade above a window.">overhang</abbr>](https://en.wikipedia.org/wiki/Overhang_(architecture)) or a side <abbr title="A fin is a vertical plate beside a window that shades it from low sun at the side.">fin</abbr> keeps in shade: [shadow_angles](#shadow_angles), [overhang_shade](#overhang_shade), [overhang_fins_shade](#overhang_fins_shade).
- Find the <abbr title="The radius is the distance from the centre of a circle to its edge.">radius</abbr>, the curved length and the area of an arch from its width and height: [arc_from_chord_rise](#arc_from_chord_rise).

**Who uses it:**

- Architects and building designers, who split a storey height into equal steps and test each step against the limits of their project.
- Carpenters and roof framers, who need rafter lengths and saw angles.
- Site and civil engineers, who estimate how much soil to cut or to fill from survey heights.
- Energy and daylight consultants, who test how much sun a shade keeps off a window.
- Software developers, who build design and estimating tools on top of checked geometry functions.

**Main topics:**

- [Roof <abbr title="Pitch or slope is rise divided by run, with no unit.">pitch</abbr>](https://en.wikipedia.org/wiki/Roof_pitch): how steep a roof is, as rise over run, and the length of a [rafter](https://en.wikipedia.org/wiki/Rafter).
- [Stairs](https://en.wikipedia.org/wiki/Stairs) and ramps (an [inclined <abbr title="A plane is a flat surface that can extend without an edge.">plane</abbr>](https://en.wikipedia.org/wiki/Inclined_plane)): equal steps, landings, clear height and <abbr title="Pitch or slope is rise divided by run, with no unit.">slope</abbr>.
- [Polygons](https://en.wikipedia.org/wiki/Polygon): area, <abbr title="A perimeter is the length around a shape.">perimeter</abbr> and [<abbr title="A centroid is the balance point of a flat shape with even thickness.">centroid</abbr>](https://en.wikipedia.org/wiki/Centroid) with the [<abbr title="Signed area records the direction in which vertices go around a shape (see the shoelace formula.">shoelace formula</abbr>](https://en.wikipedia.org/wiki/Shoelace_formula), and tools to split, clip and offset them.
- [Earthworks](https://en.wikipedia.org/wiki/Earthworks_(engineering)): the volume of ground and of solids such as a [prismatoid](https://en.wikipedia.org/wiki/Prismatoid), a [<abbr title="A frustum is the part of a cone or pyramid left after a parallel cut removes its tip.">frustum</abbr>](https://en.wikipedia.org/wiki/Frustum) and a [<abbr title="A spherical cap is the part of a sphere cut off by a plane.">spherical cap</abbr>](https://en.wikipedia.org/wiki/Spherical_cap).
- [Hip roofs](https://en.wikipedia.org/wiki/Hip_roof): the line where two roof planes meet, the saw angles and the list of rafters.
- [Overhangs](https://en.wikipedia.org/wiki/Overhang_(architecture)) and fins: the part of a window that stays in shade, from the sun's <abbr title="Altitude is the sun&#x27;s angle above the horizon.">altitude</abbr> and <abbr title="Azimuth is a direction angle measured around the horizon.">azimuth</abbr> in the [horizontal coordinate system](https://en.wikipedia.org/wiki/Horizontal_coordinate_system).
- [Circular segments](https://en.wikipedia.org/wiki/Circular_segment): radius, <abbr title="An arc is part of a circle&#x27;s edge.">arc</abbr> length and area from a <abbr title="A chord is the straight line between an arc&#x27;s ends.">chord</abbr> and a rise.
- [<abbr title="A floating-point type stores numbers with limited precision; Rust offers f32 and f64 here.">Floating-point</abbr> arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic): every <abbr title="A function is a named calculation that you call with input values.">function</abbr> works with the number types <abbr title="A floating-point type stores numbers with limited precision; Rust offers f32 and f64 here.">f32</abbr> and <abbr title="A floating-point type stores numbers with limited precision; Rust offers f32 and f64 here.">f64</abbr>.

**Example:** A "6 in 12" roof rises 6 units over a run of 12 units. Its pitch is 0.5. The rafter over a run of 12 at that pitch is 13.416 units long.
A rectangle that is 4 wide and 3 high has area 12, perimeter 14 and centroid (2, 1.5).

```rust
use ricemath_arch_geom::{pitch_angle, polygon_props, rafter_length};

let angle = pitch_angle(6.0_f64, 12.0).unwrap();   // 0.4636476090008061 radians, 26.565 degrees
let length = rafter_length(12.0_f64, 0.5).unwrap(); // 13.416407864998739
let corners = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
let p = polygon_props(&corners).unwrap();           // area 12, perimeter 14, centroid (2, 1.5)
```

![A right triangle that shows the run, the rise, the rafter length and the slope angle of a 6 in 12 roof](../images/roof-pitch-triangle.svg)

Each plain `name` function takes `f64`. Where listed, `name_f32` takes `f32` and rounds its result once. `name_u` takes measured numbers. `name_ratio` takes integers and exact ratios. A `_ratio` result is exact when its formula is marked exact; otherwise each input is rounded once to `f64`. An integer that `f64` cannot hold exactly is an error. The complete list is in `docs/number-forms.tsv`. For example, `pitch_angle(3.0_f64, 4.0)` gives about `0.6435` radians; `pitch_angle(3.0_f32, 4.0)` rounds once to `f32`; `pitch_angle_u(Measured::exact(3.0), Measured::exact(4.0))` gives a measured result; and `pitch_angle_ratio(3_i32, 4_i32)` gives about `0.6435` as an `f64` result. For a formula marked exact, `average_end_area_volume_ratio(10_i32, 16_i32, 20_i32)` gives the exact `Fraction` 260.

## Numbers with an uncertainty

The measured-value types of the `_u` forms (`Measured`, `Uncertain`, `Warning`, `Unavailable`) are shared by the ricemath libraries (the package `ricemath-core`), so a measured value of one library goes into a `_u` function of another as it is.

## Words to know

Each term links to its English Wikipedia article where one exists. A term with a hover definition shows a short definition when you point at it.

- [<abbr title="Geometry means the sizes and shapes of lines, surfaces and solids.">Geometry</abbr>](https://en.wikipedia.org/wiki/Geometry) means the sizes and shapes of lines, surfaces and solids.
- A [<abbr title="A function is a named calculation that you call with input values.">function</abbr>](https://en.wikipedia.org/wiki/Function_(mathematics)) is a named calculation that you call with input values.
- A [<abbr title="A method is a function that belongs to a type or a value.">method</abbr>](https://en.wikipedia.org/wiki/Method_(computer_programming)) is a function that belongs to a type or a value.
- A [<abbr title="A crate is a package of Rust code that other programs can use.">crate</abbr>](https://en.wikipedia.org/wiki/Rust_(programming_language)) is a [<abbr title="Rust is a programming language used to write this library.">Rust</abbr>](https://en.wikipedia.org/wiki/Rust_(programming_language)) library package.
- A [<abbr title="A plane is a flat surface that can extend without an edge.">plane</abbr>](https://en.wikipedia.org/wiki/Plane_(geometry)) is a flat surface that can extend without an edge.
- A [<abbr title="A plan is a drawing of a building seen from directly above.">plan</abbr>](https://en.wikipedia.org/wiki/Floor_plan) is a view from directly above.
- <abbr title="Rise is the height gained.">Rise</abbr> is vertical height; <abbr title="Run is the horizontal distance covered.">run</abbr> is horizontal distance.
- [<abbr title="Pitch or slope is rise divided by run, with no unit.">Pitch</abbr>](https://en.wikipedia.org/wiki/Roof_pitch) or [<abbr title="Pitch or slope is rise divided by run, with no unit.">slope</abbr>](https://en.wikipedia.org/wiki/Slope) is rise divided by run, with no unit.
- A [<abbr title="A ratio compares two numbers by division.">ratio</abbr>](https://en.wikipedia.org/wiki/Ratio) compares two numbers by division.
- A [<abbr title="A radian is an angle unit; pi radians is half a turn.">radian</abbr>](https://en.wikipedia.org/wiki/Radian) is an angle unit; pi radians is half a turn.
- [<abbr title="Pi is the circle circumference divided by its diameter; TAU is twice pi.">Pi</abbr>](https://en.wikipedia.org/wiki/Pi) is the circle circumference divided by its diameter; [<abbr title="Pi is the circle circumference divided by its diameter; TAU is twice pi.">TAU</abbr>](https://en.wikipedia.org/wiki/Tau_(mathematical_constant)) is twice pi.
- The [<abbr title="The slope factor is the length along a slope for each unit of horizontal run. It equals the square root of 1 plus the pitch squared.">slope factor</abbr>](https://en.wikipedia.org/wiki/Pythagorean_theorem) turns a horizontal length into a length along the slope.
- A [<abbr title="A rafter is a roof beam that follows the roof slope.">rafter</abbr>](https://en.wikipedia.org/wiki/Rafter) is a roof beam that follows the roof slope.
- A [<abbr title="A common rafter runs straight from the top of a wall to the ridge, square to the wall.">common rafter</abbr>](https://en.wikipedia.org/wiki/Rafter) runs from the wall straight up to the ridge.
- A [<abbr title="A jack rafter is a short rafter between a hip or valley and a wall or the ridge.">jack rafter</abbr>](https://en.wikipedia.org/wiki/Rafter) is a short rafter between a hip or valley and a wall.
- A [<abbr title="A riser is the vertical part of a stair step.">riser</abbr>](https://en.wikipedia.org/wiki/Stairs) is the vertical part of a stair step.
- A [<abbr title="A tread is the horizontal part of a stair step that you step on.">tread</abbr>](https://en.wikipedia.org/wiki/Stairs) is the horizontal part of a stair step.
- A [<abbr title="A nosing is the front edge of a tread, which sticks out over the riser below.">nosing</abbr>](https://en.wikipedia.org/wiki/Stairs) is the front edge of a tread.
- The [<abbr title="The step sum is two times the riser height plus the tread depth.">step sum</abbr>](https://en.wikipedia.org/wiki/Stairs) is twice the riser height plus the tread depth.
- A [<abbr title="A landing is a flat resting place between two runs of a ramp or stair.">landing</abbr>](https://en.wikipedia.org/wiki/Stairs) is a level part between ramp runs or stair flights.
- A [<abbr title="A winder is a wedge-shaped tread that turns a stair around a corner.">winder</abbr>](https://en.wikipedia.org/wiki/Stairs) is a wedge-shaped tread in a stair that turns.
- A [<abbr title="The walkline is the path along which a person walks on a turning stair. Tread depth is measured on it.">walkline</abbr>](https://en.wikipedia.org/wiki/Stairs) is the path used to measure stair treads.
- [<abbr title="Cross slope is the steepness across a path, at a right angle to the direction of travel.">Cross slope</abbr>](https://en.wikipedia.org/wiki/Cross_slope) is steepness across a path rather than along it.
- A [<abbr title="A polygon is a flat shape with straight sides.">polygon</abbr>](https://en.wikipedia.org/wiki/Polygon) is a flat shape with straight sides.
- A [<abbr title="A ring is the closed outline of a polygon, given as a list of corner points.">ring</abbr>](https://en.wikipedia.org/wiki/Polygon) is the closed outline of a polygon, as a list of corners.
- A [<abbr title="A convex polygon has no corner that points inward.">convex</abbr>](https://en.wikipedia.org/wiki/Convex_polygon) polygon has no corner that points inward.
- A [<abbr title="A vertex is a corner point of a shape; vertices means more than one vertex.">vertex</abbr>](https://en.wikipedia.org/wiki/Vertex_(geometry)) is a corner point of a shape; vertices means more than one vertex.
- [<abbr title="Coordinates give a point&#x27;s position along the x and y directions.">Coordinates</abbr>](https://en.wikipedia.org/wiki/Coordinate_system) give a point's position along the x and y directions.
- A [<abbr title="A perimeter is the length around a shape.">perimeter</abbr>](https://en.wikipedia.org/wiki/Perimeter) is the length around a shape.
- A [<abbr title="A centroid is the balance point of a flat shape with even thickness.">centroid</abbr>](https://en.wikipedia.org/wiki/Centroid) is the balance point of a flat shape with even thickness.
- [<abbr title="Signed area is an area with a sign. It is positive when the corners go counterclockwise and negative when they go clockwise.">Signed area</abbr>](https://en.wikipedia.org/wiki/Shoelace_formula) records the direction in which vertices go around a shape (see the [<abbr title="Signed area records the direction in which vertices go around a shape (see the shoelace formula.">shoelace formula</abbr>](https://en.wikipedia.org/wiki/Shoelace_formula)).
- A [<abbr title="A datum is a chosen height from which other heights are measured.">datum</abbr>](https://en.wikipedia.org/wiki/Datum_reference) is a chosen height from which other heights are measured.
- A [<abbr title="A cross-section is a flat slice through a solid.">cross-section</abbr>](https://en.wikipedia.org/wiki/Cross-section_(geometry)) is a flat slice through a solid.
- A [<abbr title="A prismoid is a solid whose corner points all lie in two parallel planes.">prismoid</abbr>](https://en.wikipedia.org/wiki/Prismoid) is a solid whose corner points all lie in two parallel planes.
- A [<abbr title="A frustum is the part of a cone or pyramid left after a parallel cut removes its tip.">frustum</abbr>](https://en.wikipedia.org/wiki/Frustum) is the part of a cone or pyramid left after a parallel cut removes its tip.
- A [<abbr title="A spherical cap is the part of a sphere cut off by a plane.">spherical cap</abbr>](https://en.wikipedia.org/wiki/Spherical_cap) is the part of a sphere cut off by a plane.
- A [<abbr title="A hip is an outward roof ridge; a valley is an inward roof join.">hip</abbr>](https://en.wikipedia.org/wiki/Hip_roof) is an outward roof ridge; a [<abbr title="A valley is an inward line where two roof planes meet.">valley</abbr>](https://en.wikipedia.org/wiki/Hip_roof) is an inward roof join.
- A [<abbr title="A gable is the triangular wall below a roof with two equal slopes.">gable</abbr>](https://en.wikipedia.org/wiki/Gable) is the triangular wall below a roof with two equal slopes.
- A [<abbr title="A normal is a line at a right angle to a plane.">normal</abbr>](https://en.wikipedia.org/wiki/Normal_(geometry)) is a line at a right angle to a plane.
- A [<abbr title="A dihedral here is the angle between the normals of two roof planes.">dihedral</abbr>](https://en.wikipedia.org/wiki/Dihedral_angle) here is the angle between the normals of two roof planes.
- [<abbr title="The backing angle is the bevel that you cut on the top edge of a hip rafter so that it lies in a roof plane.">Backing angle</abbr>](https://en.wikipedia.org/wiki/Hip_roof) and [<abbr title="The side cut is the angle from a square cut at the end of a jack rafter, so that it fits against the hip.">side cut</abbr>](https://en.wikipedia.org/wiki/Rafter) are the saw angles of a hip rafter and a jack rafter.
- [<abbr title="Altitude is the sun&#x27;s angle above the horizon.">Altitude</abbr>](https://en.wikipedia.org/wiki/Altitude_(astronomy)) is the sun's angle above the horizon.
- [<abbr title="Azimuth is a direction angle measured around the horizon.">Azimuth</abbr>](https://en.wikipedia.org/wiki/Azimuth) is a direction angle measured around the horizon.
- A [<abbr title="A shadow angle describes the direction of the sun's rays relative to a wall, seen in plan or in a vertical plane.">shadow angle</abbr>](https://en.wikipedia.org/wiki/Sundial) describes the sun's direction relative to a wall.
- An [<abbr title="An overhang is a horizontal shade above a window.">overhang</abbr>](https://en.wikipedia.org/wiki/Overhang_(architecture)) is a horizontal shade above a window.
- A [<abbr title="A fin is a vertical plate beside a window that shades it from low sun at the side.">fin</abbr>](https://en.wikipedia.org/wiki/Brise_soleil) is a vertical shade beside a window.
- [<abbr title="Projection is how far a shade sticks out from the wall.">Projection</abbr>](https://en.wikipedia.org/wiki/Projection_(geometry)) is the distance a shade extends out from the wall.
- A [<abbr title="A fraction is a part of a whole. 0 means none of it and 1 means all of it.">fraction</abbr>](https://en.wikipedia.org/wiki/Fraction) is a part of a whole; 0 means none and 1 means all.
- An [<abbr title="An arc is part of a circle&#x27;s edge.">arc</abbr>](https://en.wikipedia.org/wiki/Circular_arc) is part of a circle's edge.
- A [<abbr title="A chord is the straight line between an arc&#x27;s ends.">chord</abbr>](https://en.wikipedia.org/wiki/Chord_(geometry)) is the straight line between an arc's ends.
- Arc <abbr title="The rise of an arc is the greatest distance from the chord to the arc.">rise</abbr> is the greatest distance from the chord to the arc (the [<abbr title="Arc rise is the greatest distance from the chord to the arc (the sagitta.">sagitta</abbr>](https://en.wikipedia.org/wiki/Sagitta_(geometry))).
- A [<abbr title="A circular segment is the region between a chord and its arc.">circular segment</abbr>](https://en.wikipedia.org/wiki/Circular_segment) is the region between a chord and its arc.
- A [<abbr title="The radius is the distance from the centre of a circle to its edge.">radius</abbr>](https://en.wikipedia.org/wiki/Radius) is the distance from a circle's centre to its edge.
- A [<abbr title="A central angle is the angle between the radii to an arc&#x27;s ends.">central angle</abbr>](https://en.wikipedia.org/wiki/Central_angle) is the angle between the radii to an arc's ends.
- A [<abbr title="A finite number is an ordinary number: it is neither infinity nor NaN.">finite</abbr>](https://en.wikipedia.org/wiki/Floating-point_arithmetic) number is neither infinity nor [<abbr title="A finite number is neither infinity nor NaN, the value that means &quot;not a number&quot;.">NaN</abbr>](https://en.wikipedia.org/wiki/NaN), the value that means "not a number".
- A [<abbr title="A floating-point type stores numbers with limited precision; Rust offers f32 and f64 here.">floating-point</abbr>](https://en.wikipedia.org/wiki/Floating-point_arithmetic) type stores numbers with limited precision; Rust offers [<abbr title="A floating-point type stores numbers with limited precision; Rust offers f32 and f64 here.">f32</abbr>](https://en.wikipedia.org/wiki/Single-precision_floating-point_format) and [<abbr title="A floating-point type stores numbers with limited precision; Rust offers f32 and f64 here.">f64</abbr>](https://en.wikipedia.org/wiki/Double-precision_floating-point_format) here.
- [<abbr title="Overflow means that a number is too large for the number type that you chose.">Overflow</abbr>](https://en.wikipedia.org/wiki/Arithmetic_overflow) means a number is too large for the chosen number type.
- A [<abbr title="A flag is a value that is either true or false.">flag</abbr>](https://en.wikipedia.org/wiki/Boolean_data_type) is a true or false result.
- <abbr title="libm is a standard library of maths routines, such as square root, sine and tangent.">libm</abbr> is the maths library used for roots and angle calculations (see [<abbr title="libm is the maths library used for roots and angle calculations (see C mathematical functions.">C mathematical functions</abbr>](https://en.wikipedia.org/wiki/C_mathematical_functions)).
- A [<abbr title="A square root is a number that gives the original value when multiplied by itself.">square root</abbr>](https://en.wikipedia.org/wiki/Square_root) is a number that gives the original value when multiplied by itself.
- [<abbr title="Sine and cosine give the vertical and horizontal parts of a line of length one at an angle.">Sine and cosine</abbr>](https://en.wikipedia.org/wiki/Sine_and_cosine) give the vertical and horizontal parts of a line of length one at an angle.
- [<abbr title="Tangent is sine divided by cosine; for a slope angle it gives rise divided by run.">Tangent</abbr>](https://en.wikipedia.org/wiki/Trigonometric_functions) is sine divided by cosine; for a slope angle it gives rise divided by run.
- [<abbr title="Inverse tangent converts that ratio back to an angle.">Inverse tangent</abbr>](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions) converts that ratio back to an angle.
- A [<abbr title="A geometric mean of two nonnegative values is the square root of their product.">geometric mean</abbr>](https://en.wikipedia.org/wiki/Geometric_mean) of two nonnegative values is the square root of their product.
- A [<abbr title="A weighted average gives some values more influence than others.">weighted average</abbr>](https://en.wikipedia.org/wiki/Weighted_arithmetic_mean) gives some values more influence than others.
- A [<abbr title="A series adds a sequence of terms to calculate a value.">series</abbr>](https://en.wikipedia.org/wiki/Series_(mathematics)) adds a sequence of terms to calculate a value.
- [<abbr title="Integration adds small contributions across a length, area or volume.">Integration</abbr>](https://en.wikipedia.org/wiki/Integral) adds small contributions across a length, area or volume.
- [<abbr title="Clipping limits a value or shape to a chosen boundary.">Clipping</abbr>](https://en.wikipedia.org/wiki/Clipping_(computer_graphics)) limits a value or shape to a chosen boundary.
- [<abbr title="Inclusive limits accept a value that is exactly equal to the limit.">Inclusive</abbr>](https://en.wikipedia.org/wiki/Interval_(mathematics)) limits accept values on the limits.
- [<abbr title="Counterclockwise means the direction opposite to the way the hands of a clock turn.">Counterclockwise</abbr>](https://en.wikipedia.org/wiki/Clockwise) means the direction opposite to a clock's hands.
- [<abbr title="Perpendicular lines meet at a right angle; parallel lines stay the same distance apart.">Perpendicular</abbr>](https://en.wikipedia.org/wiki/Perpendicular) lines meet at a right angle; [<abbr title="Perpendicular lines meet at a right angle; parallel lines stay the same distance apart.">parallel</abbr>](https://en.wikipedia.org/wiki/Parallel_(geometry)) lines stay the same distance apart.
- [<abbr title="Logical AND is true only when every input flag is true.">Logical AND</abbr>](https://en.wikipedia.org/wiki/Logical_conjunction) is true only when every input flag is true.
- A [<abbr title="A bit is one binary digit; f32 uses 32 bits and f64 uses 64 bits.">bit</abbr>](https://en.wikipedia.org/wiki/Bit) is one binary digit; f32 uses 32 bits and f64 uses 64 bits.
- An [<abbr title="An unsigned integer is a whole number that cannot be negative.">unsigned integer</abbr>](https://en.wikipedia.org/wiki/Integer_(computer_science)) is a whole number with no negative values.
- [<abbr title="Rounding selects a nearby value that the number type can store.">Rounding</abbr>](https://en.wikipedia.org/wiki/Rounding) selects a nearby value that the number type can store.
- A [<abbr title="A conversion changes the type that stores a value, for example from f64 to f32.">conversion</abbr>](https://en.wikipedia.org/wiki/Type_conversion) changes the type used to store a value.
- [<abbr title="Some and None are the two outcomes of an optional value in Rust. Some holds a value. None means that there is no value.">Some</abbr>](https://en.wikipedia.org/wiki/Option_type) holds a value in Rust; None means that no value was returned.
- A [<abbr title="A slice is a view of a list of values stored one after the other.">slice</abbr>](https://en.wikipedia.org/wiki/Array_slicing) is a list of values; a [<abbr title="A buffer is a block of memory that you supply and the function fills in.">buffer</abbr>](https://en.wikipedia.org/wiki/Data_buffer) is memory that you give to a function to fill.
- A [<abbr title="A lane is one position in a batch call. It takes one value from each input slice and gives one result.">lane</abbr>](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) is one position in a batch call.
- A [<abbr title="The miter limit caps how far a sharp corner of an offset may stick out. It is a multiple of the offset distance.">miter limit</abbr>](https://en.wikipedia.org/wiki/Miter_joint) caps how far a sharp corner sticks out when a polygon is offset.
- [<abbr title="A cross product measures the signed area spanned by two directions.">cross product</abbr>](https://en.wikipedia.org/wiki/Cross_product) A cross product measures the signed area spanned by two directions.
- [<abbr title="A dot product multiplies matching coordinates and adds the products.">dot product</abbr>](https://en.wikipedia.org/wiki/Dot_product) A dot product multiplies matching coordinates and adds the products.
- [<abbr title="A determinant is a signed scale factor used here to test which side of a line contains a point.">determinant</abbr>](https://en.wikipedia.org/wiki/Determinant) A determinant is a signed scale factor used here to test which side of a line contains a point.
- [<abbr title="A unit normal has length one and points at a right angle to a line or surface.">unit normal</abbr>](https://en.wikipedia.org/wiki/Normal_(geometry)) A unit normal has length one and points at a right angle to a line or surface.
- [<abbr title="A half-plane is one side of an infinitely long straight line.">half-plane</abbr>](https://en.wikipedia.org/wiki/Half-plane) A half-plane is one side of an infinitely long straight line.
- [<abbr title="A mitre is the corner where two shifted edge lines meet.">mitre</abbr>](https://en.wikipedia.org/wiki/Miter_joint) A mitre is the corner where two shifted edge lines meet.
- [<abbr title="A bevel replaces a sharp corner with a short straight edge.">bevel</abbr>](https://en.wikipedia.org/wiki/Bevel) A bevel replaces a sharp corner with a short straight edge.
- [<abbr title="Ear clipping removes one triangle at a time from a simple polygon.">ear clipping</abbr>](https://en.wikipedia.org/wiki/Polygon_triangulation) Ear clipping removes one triangle at a time from a simple polygon.
- [<abbr title="A kernel is the part of the program that carries out a calculation.">kernel</abbr>](https://en.wikipedia.org/wiki/Computational_kernel) A kernel is the part of the program that carries out a calculation.
- [<abbr title="SIMD applies one instruction to several numbers at once.">SIMD</abbr>](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) SIMD applies one instruction to several numbers at once.
- [<abbr title="Underflow occurs when a result is too small in magnitude to keep full precision in the chosen number type.">underflow</abbr>](https://en.wikipedia.org/wiki/Arithmetic_underflow) Underflow occurs when a result is too small in magnitude to keep full precision in the chosen number type.
- [<abbr title="Cancellation loses significant digits when nearly equal numbers are subtracted.">cancellation</abbr>](https://en.wikipedia.org/wiki/Catastrophic_cancellation) Cancellation loses significant digits when nearly equal numbers are subtracted.

Use one length unit throughout a call.
Below, L means that length unit, L² means its square and L³ means its cube.
Angles use radians, never degrees.
All numeric geometry inputs must be finite.
“Positive” means greater than 0; “nonnegative” means 0 or greater.
Geometry functions return a value or an Error.
InvalidInput names an input that fails a check.
NotFinite means a checked calculation produces a nonfinite value.
The library supplies no building or design limits.

## How the parts fit together

![A map of the function groups: roof pitch feeds roof surfaces and joins, which feed roof framing; stairs and ramps, flat shapes and ground volumes, solid volumes, sun and window shade, circular arcs and polygon tools stand beside them; every group works with f32 and f64](../images/call-map.svg)

The usual order of calls in each group:

- **Roof pitch.** Start with a [pitch](https://en.wikipedia.org/wiki/Roof_pitch), which is rise over run. Use [pitch_from_angle](#pitch_from_angle) if you only know an angle. Then call [slope_factor](#slope_factor) or [rafter_length](#rafter_length). [pitch_angle](#pitch_angle) goes the other way.
- **Roof surfaces and joins.** [roof_surface_area](#roof_surface_area) and [gable_end_area](#gable_end_area) use the same pitch. For the line where two roof planes meet, call [hip_valley](#hip_valley) at a right-angle corner and [hip_valley_at_corner](#hip_valley_at_corner) at any other corner.
- **Roof framing.** [rafter_cuts](#rafter_cuts) gives the saw angles for the hip that you found. [hip_roof_framing](#hip_roof_framing) lists every rafter of a whole hip roof when all four sides have the same pitch.
- **Stairs.** Call [stair_layout](#stair_layout) first, then [stair_check](#stair_check) with your own limits. Use [stair_landings](#stair_landings) instead of [stair_layout](#stair_layout) for a tall stair with landings, and [spiral_stair_layout](#spiral_stair_layout) for a stair that turns. [winder_tread](#winder_tread) measures a wedge-shaped tread. For headroom call [flight_clear_height](#flight_clear_height) or [winder_clear_height](#winder_clear_height); [headroom_opening_start](#headroom_opening_start) runs the same calculation backwards.
- **Ramps.** Call [ramp_layout](#ramp_layout), then [ramp_check](#ramp_check). Use [curved_ramp_slopes](#curved_ramp_slopes) for a turning ramp and [resultant_slope](#resultant_slope) to combine a running slope with a cross slope.
- **Flat shapes and volumes below surfaces.** Find the area with [polygon_props](#polygon_props), or [polygon_with_holes_props](#polygon_with_holes_props) when there are openings. Then find a volume with [polygon_volume_under_plane](#polygon_volume_under_plane) for a tilted surface, [grid_volume](#grid_volume) for a grid of heights, or [truncated_prism_volume](#truncated_prism_volume) for one triangle.
- **Solid volumes.** Use [prismoidal_volume](#prismoidal_volume) when you know the middle area. Use [average_end_area_volume](#average_end_area_volume) as an estimate when you do not. Use [frustum_volume](#frustum_volume) or [cone_frustum_volume](#cone_frustum_volume) for similar ends, and [spherical_cap_volume](#spherical_cap_volume) for a cap. The five `_batch` functions run many of these at once.
- **Sun and window shade.** Call [shadow_angles](#shadow_angles) first and check its `facing` flag. Pass its angles to [overhang_shade](#overhang_shade) and [fin_shade](#fin_shade) for an overhang or fin of unlimited size, then to [finite_overhang_shade](#finite_overhang_shade) and [overhang_fins_shade](#overhang_fins_shade) for real sizes. [window_grid_shade](#window_grid_shade) covers a grid of windows. [overhang_projection](#overhang_projection) answers the reverse question.
- **Circular arcs.** Use [arc_from_chord_rise](#arc_from_chord_rise) when you measure the width and height of an arch. Use [arc_from_radius_angle](#arc_from_radius_angle) when you know the radius and the angle.
- **Polygon tools (Rust; also in C, COBOL, Java, Excel and MATLAB/Octave).** Check that your ring follows the rules, then call [polygon_triangulate](#polygon_triangulate), [polygon_clip_half_plane](#polygon_clip_half_plane), [polygon_clip_convex](#polygon_clip_convex) or [polygon_offset](#polygon_offset).
- **Number methods.** The `Float` methods hold the shared maths. You rarely call them yourself. Use [Float::from_f64](#floatfrom_f64) for a constant that must work with f32 and f64.

## Roof pitch and beam length

### pitch_angle

**In plain words:** Tells you how steep a roof is as an angle. Use it when you know the height gained over a horizontal distance.

**More detail:** Pitch is rise divided by run. This function returns the angle whose tangent is that ratio. It uses the two-input [inverse tangent](https://en.wikipedia.org/wiki/Atan2) (`atan2`) of rise and run. The exact angle is in radians, from 0 up to but not including pi/2, although floating-point rounding can give pi/2 for a very steep roof. For a 6 in 12 roof (rise 6, run 12) the result is 0.4636476090008061 radians, or 26.565 degrees. A run of 0 is an error, not an angle of 90 degrees.

**How it fits:** Use [pitch_from_angle](#pitch_from_angle) to go back from an angle to a pitch. [slope_factor](#slope_factor) and [rafter_length](#rafter_length) take the pitch (rise over run), not the angle.

**Inputs:** `rise` (L), height gained, nonnegative; `run` (L), horizontal reach, positive.

**Result:** Slope angle in radians.

**It fails when:** An input is not finite or is outside its range.

**Method:** Uses the two-input inverse tangent of rise and run.

**Uncertain form:** `pitch_angle_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `pitch_angle_propagate` also gives the gradient. A nominal value within 2 standard deviations of a limit or corner gives a warning; at a jump an output is unavailable.

### pitch_from_angle

**In plain words:** Converts a roof angle to the height gained for each unit of horizontal distance. Use it when another tool gives you an angle.

**More detail:** Pitch is the height gained for each unit of horizontal distance. It equals the [tangent](https://en.wikipedia.org/wiki/Trigonometric_functions) of the roof angle. This function takes the tangent of the angle that you give in radians. An angle of pi/4 (45 degrees) gives a pitch of 1. The angle must be at least 0 and less than pi/2, because the tangent grows without limit near pi/2. Pass radians, never degrees.

**How it fits:** It is the inverse of [pitch_angle](#pitch_angle). Pass its result to [slope_factor](#slope_factor) or [rafter_length](#rafter_length).

**Inputs:** `angle` (radians), slope above horizontal, at least 0 and less than pi/2.

**Result:** Pitch as a ratio with no unit.

**It fails when:** The angle is not finite or is outside its range, or the result overflows.

**Method:** Takes the tangent of the angle.

**Uncertain form:** `pitch_from_angle_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `pitch_from_angle_propagate` also gives the gradient. A nominal value within 2 standard deviations of a limit or corner gives a warning; at a jump an output is unavailable.

### slope_factor

**In plain words:** Tells you how much longer a sloping line is than its horizontal reach. Use it to convert a horizontal length or area to one along the slope.

**More detail:** A sloping line is longer than its horizontal reach. The slope factor says by how much. For a pitch p it is `sqrt(1 + p*p)`, the long side of a right triangle with sides 1 and p ([Pythagorean theorem](https://en.wikipedia.org/wiki/Pythagorean_theorem)). A pitch of 1 (a 12 in 12 roof) gives the square root of 2. The factor is never less than 1. Multiply a horizontal length by it to get the length along the slope.

**How it fits:** [rafter_length](#rafter_length) multiplies a run by this factor. [roof_surface_area](#roof_surface_area) multiplies a plan area by it. Use [pitch_from_angle](#pitch_from_angle) first when you only know an angle.

**Inputs:** `pitch` (ratio, no unit), rise per unit run, nonnegative.

**Result:** Length multiplier with no unit.

**It fails when:** Pitch is not finite or is negative, or the result overflows.

**Method:** Finds the length of a right triangle with sides one and pitch.

**Uncertain form:** `slope_factor_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `slope_factor_propagate` also gives the gradient. A nominal value within 2 standard deviations of a limit or corner gives a warning; at a jump an output is unavailable.

### rafter_length

**In plain words:** Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. Add any overhang to the reach first. Make your own allowance for the ridge board.

**More detail:** A common [rafter](https://en.wikipedia.org/wiki/Rafter) runs along the roof slope from the top of the wall up to the ridge. Its length is the horizontal run times the slope factor: `run * sqrt(1 + pitch^2)`. For a run of 12 and a pitch of 0.5 the length is 13.416407864998739. The result is the line of the rafter only. Add any eave overhang to the run before you call. Take off any allowance for the ridge board yourself.

**How it fits:** [slope_factor](#slope_factor) gives the same factor without the run. For a hip or valley rafter use [hip_valley](#hip_valley). [rafter_cuts](#rafter_cuts) gives the saw angles for that rafter.

**Inputs:** `run` (L), horizontal reach, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Length along the rafter (L).

**It fails when:** An input is not finite or is outside its range, or the length overflows.

**Method:** Multiplies the run by the slope factor.

**Uncertain form:** `rafter_length_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `rafter_length_propagate` also gives the gradient. A nominal value within 2 standard deviations of a limit or corner gives a warning; at a jump an output is unavailable.

## Stairs

![A side view of a stair with four risers, three treads, the nosing line, the total rise and the total run](../images/stair-parts.svg)

### stair_layout

**In plain words:** Splits a stair height into equal steps. Use it to find the number of steps and the floor space for a straight stair.

**More detail:** The function [rounds up](https://en.wikipedia.org/wiki/Floor_and_ceiling_functions) to count the risers with `ceil(total_rise / max_riser)`, and never fewer than 1. It divides the total rise by that count, so every riser has the same height and none is higher than your maximum. A flight has one fewer tread than risers, because the upper floor is the last step. The total run is the number of treads times the tread depth. The stair angle is the inverse tangent of riser over tread. The step sum is `2 * riser + tread`, a figure that you can compare with your own limits.

**How it fits:** Check the riser and tread with [stair_check](#stair_check). For a tall stair with landings use [stair_landings](#stair_landings). For a stair that turns use [spiral_stair_layout](#spiral_stair_layout).

**Inputs:** `total_rise` (L), floor-to-floor height, positive; `max_riser` (L), your largest permitted step height, positive; `tread` (L), depth of each tread, positive.

**Result:** `StairLayout`: riser and tread counts; riser height, total horizontal run, nosing-line length and step sum (L); stair angle (radians). There is one fewer tread than risers. The upper floor is the last step.

**It fails when:** An input is not finite or is outside its range, more than 16,777,216 risers are needed, or a result overflows.

**Method:** Rounds the required riser count up, then divides the height equally.

**Uncertain form:** `stair_layout_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `stair_layout_propagate` also gives the gradient. A nominal value within 2 standard deviations of an input limit gives a warning. Near a jump the affected output is unavailable, with the reason; the other outputs are normal.

### stair_check

**In plain words:** Checks a stair step against the limits you supply. Use it to see which of the height, depth and step-sum checks pass.

**More detail:** The function compares one riser height, one tread depth and the step sum `2 * riser + tread` with the limits that you pass in. Each [comparison](https://en.wikipedia.org/wiki/Inequality_(mathematics)) is inclusive, so a value that equals a limit passes. The result holds one true-or-false flag for each of the three checks. A failed comparison is not an error. The library holds no limits of its own, so you must give every minimum and maximum.

**How it fits:** Take the riser and the tread from [stair_layout](#stair_layout). Use [StairCheck::all_ok](#staircheckall_ok) to join the three flags into one answer.

**Inputs:** `riser` (L), step height, positive; `tread` (L), step depth, positive; `limits` (`StairLimits`), your `riser_min`, `riser_max`, `tread_min`, `tread_max`, `step_sum_min` and `step_sum_max` (L), all nonnegative with each minimum at most its maximum.

**Result:** `StairCheck` with `riser_ok`, `tread_ok` and `step_sum_ok` flags. A value on a limit passes.

**It fails when:** An input or limit is not finite or is outside its range, or a minimum exceeds its maximum. A failed comparison returns a false flag, not an error.

**Method:** Compares the riser, tread and step sum with inclusive limits.

**Uncertain form:** none. `stair_check` takes plain numbers only.

### StairCheck::all_ok

**In plain words:** Tells you whether all three stair checks pass. Use it when you need one answer for the whole step.

**More detail:** A stair step passes only when its height, its depth and its step sum all pass. This method returns true when `riser_ok`, `tread_ok` and `step_sum_ok` are all true. It joins them with a [logical AND](https://en.wikipedia.org/wiki/Logical_conjunction). It does no geometry. It only reads the flags that [stair_check](#stair_check) set.

**How it fits:** Call it on the result of [stair_check](#stair_check). Read the three flags yourself when you need to know which check failed.

**Inputs:** `self` (`StairCheck`), the three flags to combine; no unit or numeric range.

**Result:** True if all three flags are true; otherwise false.

**It fails when:** Never; every combination of flags is valid.

**Method:** Joins the three flags with logical AND.

### spiral_stair_layout

**In plain words:** Splits a turning stair into equal steps. Use it to find tread sizes along the path where a person walks.

**More detail:** A spiral stair turns as it climbs, so the tread depth depends on how far from the centre you walk. The function [rounds up](https://en.wikipedia.org/wiki/Floor_and_ceiling_functions) to count the risers with `ceil(total_rise / max_riser)` and gives every riser the same height. It spreads the total turn equally over the treads, so each tread covers the same angle. The tread length on the walkline is that angle times the walkline radius. The walkline slope angle is the inverse tangent of the riser over that tread length. The rise per full turn is the riser height times `TAU` divided by the tread angle.

**How it fits:** [stair_layout](#stair_layout) is the straight-flight version. [winder_tread](#winder_tread) gives the width of a wedge-shaped tread where a straight stair turns a corner.

**Inputs:** `total_rise` (L), total height, positive; `max_riser` (L), largest step height, positive; `turn` (radians), total rotation, positive with no upper bound; `walkline_radius` (L), distance from the centre to the walking path, positive.

**Result:** `SpiralStairLayout`: riser and tread counts; riser height (L); tread angle (radians); tread length along the walkline (L); walkline slope angle (radians); height gained per full turn (L).

**It fails when:** An input is not finite or positive, the count exceeds 16,777,216 risers, only one riser is needed, or a result overflows.

**Method:** Divides the height into equal risers and the turn among the treads.

**Uncertain form:** `spiral_stair_layout_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `spiral_stair_layout_propagate` also gives the gradient. A nominal value within 2 standard deviations of an input limit gives a warning. Near a jump the affected output is unavailable, with the reason; the other outputs are normal.

### winder_tread

**In plain words:** Gives the width of a wedge-shaped winder tread at its narrow end, at the walking line and at its wide end. Use it to compare tread widths with limits that you choose.

**More detail:** A winder is a wedge-shaped tread that turns a stair around a corner. Its two side edges meet at a pivot with the angle `angle`. At a distance d from the pivot, measured along the middle of the wedge, the tread is `2 * d * tan(angle / 2)` wide. This comes from a [right triangle](https://en.wikipedia.org/wiki/Right_triangle) with half the angle. The function finds that width at three places: the narrow end, the walkline and the wide end. It also gives the area between the narrow end and the wide end.

**How it fits:** Compare the three widths with limits that you choose. [winder_clear_height](#winder_clear_height) gives the clear height above a winder flight. [spiral_stair_layout](#spiral_stair_layout) covers a stair that turns all the way.

**Inputs:** `angle` (radians), turn of the tread, above 0 and below PI; `inner_distance` (L), pivot to narrow end, not negative; `stair_width` (L), narrow end to wide end, positive; `walkline_distance` (L), narrow end to walking line, from 0 to `stair_width`.

**Result:** `WinderTread`: narrow, walkline and wide widths (L); tread area (L squared).

**It fails when:** An input is not finite or is outside its range, or a result overflows.

**Method:** The width at a distance d from the pivot is 2 d tan(angle / 2).

**Example:** `winder_tread(FRAC_PI_2, 1.0, 3.0, 1.5)` gives widths 2, 5 and 8.

**Availability:** Rust, Go, Ada, JavaScript, C# and Fortran.

**Uncertain form:** `winder_tread_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `winder_tread_propagate` also gives the gradient. A nominal value within 2 standard deviations of an input limit gives a warning. It has one formula over its whole input range, so it has no corner and no jump.

### flight_clear_height

**In plain words:** Gives the clear height between the nosing line of a straight flight and an opening or flight above.

**More detail:** The nosing line of a straight flight is the [straight line](https://en.wikipedia.org/wiki/Linear_function) through the front edges of the treads, from the lower floor to the upper floor. At the distance x from the first riser its height is `total_rise * x / total_run`. The clear height straight up is the height of the opening edge minus that height. The function also gives the clear height at a right angle to the nosing line. That value is the vertical one times `total_run / hypot(total_rise, total_run)`. For example, `flight_clear_height(3.0, 4.0, 2.0, 5.0)` gives 3.5 straight up.

**How it fits:** Use [headroom_opening_start](#headroom_opening_start) to find where an opening may start for a clear height that you need. For a turning flight use [winder_clear_height](#winder_clear_height). Take the total rise and run from [stair_layout](#stair_layout).

**Inputs:** `total_rise` (L), positive; `total_run` (L), positive; `opening_start` (L), distance from the first riser to the opening edge, from 0 to `total_run`; `opening_height` (L), height of the edge above the lower floor, positive.

**Result:** `FlightClearance`: clear height straight up (L), and square to the nosing line (L).

**It fails when:** An input is not finite or is outside its range, or a result overflows.

**Method:** Height of the edge minus the height of the nosing line at that distance.

**Example:** `flight_clear_height(3.0, 4.0, 2.0, 5.0)` gives 3.5 straight up.

**Availability:** Rust, Go, Ada, JavaScript, C# and Fortran.

**Uncertain form:** `flight_clear_height_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `flight_clear_height_propagate` also gives the gradient. A nominal value within 2 standard deviations of an input limit gives a warning. It has one formula over its whole input range, so it has no corner and no jump.

### winder_clear_height

**In plain words:** Gives the clear height straight up under an opening above a winder flight.

**More detail:** A winder flight turns, so its nosing height grows with the turn angle. The function takes that height as [proportional](https://en.wikipedia.org/wiki/Proportionality_(mathematics)) to the angle: `winder_rise * opening_angle / turn`. The clear height is the opening height minus that nosing height. For example, `winder_clear_height(1.5, 1.0, 0.75, 4.0)` gives 3.5, because the nosing is half-way up at half the turn. The opening angle must lie between 0 and the whole turn.

**How it fits:** [flight_clear_height](#flight_clear_height) does the same for a straight flight. [winder_tread](#winder_tread) gives the tread widths of a winder turn.

**Inputs:** `turn` (radians), positive; `winder_rise` (L), positive; `opening_angle` (radians), from 0 to `turn`; `opening_height` (L), positive.

**Result:** Clear height (L).

**It fails when:** An input is not finite or is outside its range, or the result overflows.

**Method:** Nosing height is taken as proportional to the turn angle.

**Example:** `winder_clear_height(1.5, 1.0, 0.75, 4.0)` gives 3.5.

**Availability:** Rust, Go, Ada, JavaScript, C# and Fortran.

**Uncertain form:** `winder_clear_height_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `winder_clear_height_propagate` also gives the gradient. A nominal value within 2 standard deviations of an input limit gives a warning. It has one formula over its whole input range, so it has no corner and no jump.

### headroom_opening_start

**In plain words:** Gives the smallest distance from the first riser at which an opening edge keeps the clear height that you need.

**More detail:** You may need a minimum clear height under an opening. This function finds how far from the first riser the opening edge must start. It solves the [linear equation](https://en.wikipedia.org/wiki/Linear_equation) for clear height of [flight_clear_height](#flight_clear_height) for the distance: `(opening_height - min_clear) * total_run / total_rise`. The answer can be larger than `total_run`. Then the opening starts beyond the end of the flight. For example, `headroom_opening_start(3.0, 4.0, 5.0, 3.5)` gives 2.

**How it fits:** It is the reverse of [flight_clear_height](#flight_clear_height). That function gives the clear height at a known distance. This one gives the distance for a known clear height.

**Inputs:** `total_rise` (L), `total_run` (L), `opening_height` (L) and `min_clear` (L), all positive; `min_clear` not above `opening_height`.

**Result:** Distance (L). It can exceed `total_run`.

**It fails when:** An input is not finite or is outside its range, or the result overflows.

**Method:** Solves the clear-height line for the distance.

**Example:** `headroom_opening_start(3.0, 4.0, 5.0, 3.5)` gives 2.

**Availability:** Rust, Go, Ada, JavaScript, C# and Fortran.

**Uncertain form:** `headroom_opening_start_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `headroom_opening_start_propagate` also gives the gradient. A nominal value within 2 standard deviations of an input limit gives a warning. It has one formula over its whole input range, so it has no corner and no jump.

### stair_landings

**In plain words:** Splits a tall stair into equal risers and into flights with landings between them.

**More detail:** A tall stair needs landings. The function [rounds up](https://en.wikipedia.org/wiki/Floor_and_ceiling_functions) to count the risers with `ceil(total_rise / max_riser)` and the flights with `ceil(total_rise / max_flight_rise)`. It shares the risers among the flights as equally as it can, and the longer flights come first. Each landing takes the place of the last tread of a flight. So a stair with n risers and f flights has `n - f` treads and `f - 1` landings. For example, `stair_landings(3.0, 0.25, 1.5, 0.25, 1.0)` gives 12 risers, 2 flights and 1 landing.

**How it fits:** [stair_layout](#stair_layout) gives one flight with no landing. Use [flight_clear_height](#flight_clear_height) on each flight when you check headroom.

**Inputs:** `total_rise` (L), `max_riser` (L), `max_flight_rise` (L) and `tread_depth` (L), positive; `landing_depth` (L), not negative.

**Result:** `LandingLayout`: counts of risers, flights, landings, risers of the longest and the shortest flight; riser height (L); height of the first landing (L); total horizontal length (L).

**It fails when:** An input is not finite or is outside its range, a count exceeds 16,777,216, there are more flights than risers, or a result overflows.

**Method:** Rounds both counts up; each landing takes the place of the last tread of a flight.

**Example:** `stair_landings(3.0, 0.25, 1.5, 0.25, 1.0)` gives 12 risers, 2 flights and 1 landing.

**Availability:** Rust, Go, Ada, JavaScript, C# and Fortran.

## Ramps

**Uncertain form:** `stair_landings_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `stair_landings_propagate` also gives the gradient. A nominal value within 2 standard deviations of an input limit gives a warning. Near a jump the affected output is unavailable, with the reason; the other outputs are normal.

### ramp_layout

**In plain words:** Splits a ramp into equal sloping runs with level landings between them. Use it to find how much horizontal space the ramp needs.

**More detail:** A ramp rises in equal runs, with a level landing between two runs. The function [rounds up](https://en.wikipedia.org/wiki/Floor_and_ceiling_functions) to count the runs with `ceil(total_rise / max_run_rise)`, and never fewer than 1. Each run rises the total rise divided by that count. The horizontal length of a run is its rise divided by your maximum slope, and its sloping length is the long side of that right triangle. The total length adds one landing between each pair of runs. The slope angle is the inverse tangent of the slope.

**How it fits:** Check a run that you already have with [ramp_check](#ramp_check). Use [curved_ramp_slopes](#curved_ramp_slopes) for a ramp that turns, and [resultant_slope](#resultant_slope) to combine a running slope with a cross slope.

**Inputs:** `total_rise` (L), total height, positive; `max_slope` (ratio, no unit), your largest slope, positive; `max_run_rise` (L), your largest height gain per run, positive; `landing` (L), length of each intermediate landing, nonnegative.

**Result:** `RampLayout`: run count; rise, horizontal length and sloping length per run (L); total horizontal length including intermediate landings (L); slope angle (radians). End landings are not included.

**It fails when:** An input is not finite or is outside its range, more than 16,777,216 runs are needed, or a result overflows.

**Method:** Rounds the run count up and divides the rise equally at the supplied slope.

**Uncertain form:** `ramp_layout_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `ramp_layout_propagate` also gives the gradient. A nominal value within 2 standard deviations of a limit or corner gives a warning; at a jump an output is unavailable.

### ramp_check

**In plain words:** Checks a ramp run against the slope and height limits you supply. Use it to see which limit a proposed run meets.

**More detail:** The function divides the rise by the run and compares the result with your maximum slope. It also compares the rise with your maximum rise for one run. Both [comparisons](https://en.wikipedia.org/wiki/Inequality_(mathematics)) are inclusive, so a value that equals a limit passes. A failed comparison gives a false flag, not an error. The library holds no limit, so you must give both.

**How it fits:** Join the two flags with [RampCheck::all_ok](#rampcheckall_ok). [ramp_layout](#ramp_layout) plans the runs of a whole ramp.

**Inputs:** `rise` (L), run height gain, positive; `run` (L), horizontal distance, positive; `max_slope` (ratio, no unit), your largest slope, positive; `max_run_rise` (L), your largest run height gain, positive.

**Result:** `RampCheck` with `slope_ok` and `rise_ok` flags. A value on a limit passes.

**It fails when:** An input is not finite or positive. A failed comparison returns a false flag, not an error.

**Method:** Compares rise divided by run and rise with the supplied upper limits.

**Uncertain form:** none. `ramp_check` takes plain numbers only.

### RampCheck::all_ok

**In plain words:** Tells you whether both ramp checks pass. Use it when you need one answer for a ramp run.

**More detail:** A ramp run passes only when its slope and its rise both pass. This method returns true when `slope_ok` and `rise_ok` are both true. It joins them with a [logical AND](https://en.wikipedia.org/wiki/Logical_conjunction). It does no geometry. It only reads the flags that [ramp_check](#ramp_check) set.

**How it fits:** Call it on the result of [ramp_check](#ramp_check). Read the two flags yourself when you need to know which limit failed.

**Inputs:** `self` (`RampCheck`), the two flags to combine; no unit or numeric range.

**Result:** True if both flags are true; otherwise false.

**It fails when:** Never; every combination of flags is valid.

**Method:** Joins the two flags with logical AND.

### curved_ramp_slopes

**In plain words:** Tells you how steep a curved ramp is at its inner edge, centre and outer edge. Use it because the shorter inner path is steeper than the outer path.

**More detail:** On a curved ramp the path along the inner edge is shorter than the path along the outer edge. The same rise over a shorter path makes a steeper slope. The function divides the rise by the [arc length](https://en.wikipedia.org/wiki/Arc_length) `radius * turn` at three radii: the inner edge, the centre and the outer edge. The inner radius is the centre radius minus half the width. The outer radius is the centre radius plus half the width. The sloping length of the centre path is `hypot(centre_radius * turn, rise)`.

**How it fits:** Compare each slope with your limit. [resultant_slope](#resultant_slope) joins a slope along a path with a slope across it.

**Inputs:** `rise` (L), height gain, positive; `turn` (radians), rotation along the ramp, positive with no upper bound; `centre_radius` (L), radius of the centre path, positive; `width` (L), ramp width, positive and less than twice the centre radius.

**Result:** `CurvedRampSlopes`: `inner`, `centre` and `outer` slopes (ratios, no unit), and sloping `centre_length` (L).

**It fails when:** An input is not finite or is outside its range, or a result overflows.

**Method:** Divides rise by each horizontal arc length and finds the sloping centre length.

**Uncertain form:** `curved_ramp_slopes_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `curved_ramp_slopes_propagate` also gives the gradient. A nominal value within 2 standard deviations of a limit or corner gives a warning; at a jump an output is unavailable.

### resultant_slope

**In plain words:** Combines steepness along a path with steepness across it. Use it to find the greatest slope on that surface.

**More detail:** A surface can slope along a path and across it at the same time. The steepest slope is then the long side of the right triangle whose two sides are those slopes. The function returns `hypot(running, cross)`, using the [Pythagorean theorem](https://en.wikipedia.org/wiki/Pythagorean_theorem). The sign of each input does not change the result, and the result is never negative.

**How it fits:** Use it with the slopes from [curved_ramp_slopes](#curved_ramp_slopes) or from a plan, and compare the answer with your own limit. [ramp_check](#ramp_check) compares a rise and a run with limits.

**Inputs:** `running` (ratio, no unit), slope along the path; `cross` (ratio, no unit), slope across it; both finite, with either sign allowed.

**Result:** Nonnegative combined slope (ratio, no unit).

**It fails when:** An input is not finite or the result overflows.

**Method:** Finds the length of a right triangle whose sides are the two slopes.

**Uncertain form:** `resultant_slope_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `resultant_slope_propagate` also gives the gradient. A nominal value within 2 standard deviations of a limit or corner gives a warning; at a jump an output is unavailable.

## Flat shapes and volumes below surfaces

### polygon_props

**In plain words:** Finds the area, edge length and balance point of a flat shape with straight sides. Use it for a floor outline or a site boundary.

**More detail:** The area, perimeter and centroid come from the [shoelace formula](https://en.wikipedia.org/wiki/Shoelace_formula). For each edge the function adds a cross product of positions, measured from the first vertex. Half of the total is the signed area, which is positive for counterclockwise vertices and negative for clockwise ones. The [centroid](https://en.wikipedia.org/wiki/Centroid) is the balance point of a flat shape of even thickness. Measuring from the first vertex keeps the result accurate for a shape that lies far from the origin. The function does not check whether edges cross.

**How it fits:** Use [polygon_with_holes_props](#polygon_with_holes_props) when the shape has openings. [polygon_volume_under_plane](#polygon_volume_under_plane) uses the same area and centroid to find a volume. [polygon_triangulate](#polygon_triangulate) splits the same shape into triangles.

**Inputs:** `vertices` (pairs of x and y coordinates, L), at least three finite points in boundary order, with nonzero area. Either direction is allowed. Edges must not cross; the function does not check crossings.

**Result:** `PolygonProps`: positive `area` and `signed_area` (L²), `perimeter` (L), and centroid coordinates `cx`, `cy` (L). Counterclockwise order gives positive signed area.

**It fails when:** There are fewer than three points, a coordinate is not finite, the calculated area is zero, or a result is not finite.

**Method:** Adds edge contributions relative to the first vertex using the shoelace method.

**Uncertain form:** none. `polygon_props` takes plain numbers only.

### polygon_volume_under_plane

**In plain words:** Finds how much space lies between a flat base shape and a sloping surface. Use it for a height that changes steadily across a site. Parts below zero height subtract from the volume.

**More detail:** The surface is a tilted plane: `z = z0 + gx * x + gy * y`. The volume between the polygon and that plane is the polygon area times the height of the plane at the centroid. This is exact for a plane. A part of the plane below zero height gives a negative share, so it subtracts. The function uses the same [shoelace](https://en.wikipedia.org/wiki/Shoelace_formula) sums as [polygon_props](#polygon_props). It does not check for crossing edges.

**How it fits:** For heights that you measured on a grid use [grid_volume](#grid_volume). For a triangle with a height at each corner use [truncated_prism_volume](#truncated_prism_volume).

**Inputs:** `vertices` (coordinate pairs, L), the same range as `polygon_props`; `z0` (L), surface height at the coordinate origin; `gx`, `gy` (ratios, no unit), height changes per unit x and y distance; these three values must be finite and may have either sign.

**Result:** Signed volume (L³).

**It fails when:** The boundary has fewer than three points, nonfinite coordinates or zero calculated area, another input is not finite, or the volume is not finite. Crossings are not checked.

**Method:** Multiplies the polygon area by the plane height at its centroid.

**Uncertain form:** none. `polygon_volume_under_plane` takes plain numbers only.

### polygon_with_holes_props

**In plain words:** Finds the usable area and balance point of a flat shape with openings. Use it for a floor with spaces to leave out. The edge length includes the edges of the openings.

**More detail:** The net area is the outer area minus the area of each hole. The balance point uses area-weighted positions. Each hole subtracts its area times the position of its own [centroid](https://en.wikipedia.org/wiki/Centroid). The perimeter adds the outer boundary and every hole boundary. The signed area takes the sign of the direction of the outer boundary. The function does not check that the holes lie inside the outer shape or that they do not overlap.

**How it fits:** It extends [polygon_props](#polygon_props) to shapes with openings. Use [polygon_props](#polygon_props) when there are no holes.

**Inputs:** `outer` (coordinate pairs, L), the outer boundary; `holes` (list of boundaries, coordinate pairs, L), possibly empty. Each boundary needs at least three finite points and nonzero area, in either direction. The remaining area must be positive. Supply holes inside the outer boundary with no overlap or crossing; containment and intersections are not checked.

**Result:** `PolygonProps`: net area and signed area (L²), total boundary perimeter (L), and net centroid coordinates (L). Signed area follows the outer boundary direction.

**It fails when:** A boundary has too few points, a coordinate is not finite, a boundary has zero area, the net area is not positive, or a checked calculation is not finite.

**Method:** Subtracts hole areas and their area-weighted centre positions from the outer shape.

**Uncertain form:** none. `polygon_with_holes_props` takes plain numbers only.

### grid_volume

**In plain words:** Finds the volume above or below a chosen height from a grid of measured heights. Use it when site measurements are spaced equally in rows and columns. Heights below the chosen height subtract from the volume.

**More detail:** The heights form a grid of rows and columns with the spacings `dx` and `dy`. The volume of a cell is its area `dx * dy` times the mean of its four corner heights above the datum. The function adds all cells. This is the [trapezoidal rule](https://en.wikipedia.org/wiki/Trapezoidal_rule) in two directions. In the code, a corner point counts once, an edge point twice and an inner point four times, and the total is multiplied by `dx * dy / 4`. A cell part below the datum subtracts.

**How it fits:** Use [polygon_volume_under_plane](#polygon_volume_under_plane) when the ground is one tilted plane. Use [truncated_prism_volume](#truncated_prism_volume) for a triangle with heights at its corners.

**Inputs:** `heights` (L), finite grid heights listed row by row; `columns` (count), at least 2, with an exact number of complete rows and at least 2 rows; `dx`, `dy` (L), positive column and row spacing; `datum` (L), finite reference height of either sign.

**Result:** Signed volume (L³).

**It fails when:** Heights or datum are not finite, the grid shape is invalid, spacing is not finite or positive, or the volume is not finite.

**Method:** Adds each cell area times the mean of its four corner heights above the datum.

**Uncertain form:** `grid_volume_u` takes independent measured heights, spacings and datum, plus a caller-owned work slice with at least one element per height. It returns the same volume bit for bit, its first-order standard deviation (L³), and a warning when a spacing is near its positive-domain limit.

### truncated_prism_volume

**In plain words:** Finds the volume over a triangular base with a height at each corner. Use it when a site surface is split into triangles. Negative heights subtract from the volume.

**More detail:** A truncated prism has a flat triangular base and a sloping top. The height of the top differs at each corner of the triangle. The volume is the base area times the [arithmetic mean](https://en.wikipedia.org/wiki/Arithmetic_mean) of the three corner heights. This is exact because the top is a plane. Heights below zero subtract. A triangle with zero area is an error.

**How it fits:** Split a ground surface into triangles and add up their volumes. For a grid of heights use [grid_volume](#grid_volume). For a polygon over a tilted plane use [polygon_volume_under_plane](#polygon_volume_under_plane).

**Inputs:** `vertices` (exactly three x and y pairs, L), finite points forming a nonzero-area triangle; `heights` (exactly three values, L), finite heights at the corresponding corners, with either sign allowed.

**Result:** Signed volume (L³).

**It fails when:** A coordinate or height is not finite, the calculated triangle area is zero or NaN, or the volume is not finite.

**Method:** Multiplies the triangle area by the mean of its three corner heights.

## Solid volumes

**Uncertain form:** the C library has `truncated_prism_volume_u` for the nine numbers x1, y1, x2, y2, x3, y3, h1, h2, h3. Go has `TruncatedPrismVolumeU` and `TruncatedPrismVolumePropagate`. JavaScript takes `{ value, stdDev }` records for the nine numbers. MATLAB takes the two arrays of the plain call as number arrays or as struct arrays with the fields `value` and `std_dev`. The function has one formula over its whole input range, so it has no corner and no jump.

### prismoidal_volume

**In plain words:** Finds a solid's volume from slices at its two ends and middle. Use it when the middle size helps describe a changing shape.

**More detail:** A [prismoid](https://en.wikipedia.org/wiki/Prismoid) is a solid whose corner points lie in two parallel planes. The prismoidal formula needs three cross-section areas: both ends and the middle. The volume is `(a1 + 4 * am + a2) * length / 6`. This is [Simpson's rule](https://en.wikipedia.org/wiki/Simpson%27s_rule) applied to the cross-section areas. The result is exact for a prismoid.

**How it fits:** Use [average_end_area_volume](#average_end_area_volume) when you have no middle area. [frustum_volume](#frustum_volume) and [cone_frustum_volume](#cone_frustum_volume) cover solids with similar parallel ends.

**Inputs:** `a1`, `am`, `a2` (L²), first-end, middle and second-end cross-section areas, nonnegative; `length` (L), distance between ends, positive.

**Result:** Volume (L³), exact for a prismoid.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Uses the prismoidal weighted average of the end and middle areas.

**Uncertain form:** `prismoidal_volume_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `prismoidal_volume_propagate` also gives the gradient. A nominal value within 2 standard deviations of an input limit gives a warning. It has one formula over its whole input range, so it has no corner and no jump.

### average_end_area_volume

**In plain words:** Estimates volume from the areas at two ends. Use it when you have end measurements but no middle measurement.

**More detail:** The volume is the [arithmetic mean](https://en.wikipedia.org/wiki/Arithmetic_mean) of the two end areas times the length: `(a1 + a2) / 2 * length`. Earthwork designers call this the average end area method. It is exact when the area changes at a constant rate along the length. For other shapes it is an estimate. For a pyramid frustum it is too large, unless the two areas are equal.

**How it fits:** [prismoidal_volume](#prismoidal_volume) is more accurate when you also know the middle area. [frustum_volume](#frustum_volume) is exact for similar ends.

**Inputs:** `a1`, `a2` (L²), end cross-section areas, nonnegative; `length` (L), distance between ends, positive.

**Result:** Volume (L³), exact when cross-section area changes at a constant rate along the length.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Multiplies the mean of the end areas by the length.

**Uncertain form:** `average_end_area_volume_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `average_end_area_volume_propagate` also gives the gradient. A nominal value within 2 standard deviations of an input limit gives a warning. It has one formula over its whole input range, so it has no corner and no jump.

### frustum_volume

**In plain words:** Finds the volume of a pyramid with its tip cut off. Use it when the two parallel ends have the same shape at different sizes. One end may be a point.

**More detail:** A [frustum](https://en.wikipedia.org/wiki/Frustum) is what remains of a pyramid after a cut parallel to its base removes the tip. Both ends have the same shape at different sizes. The volume is `(a1 + a2 + sqrt(a1 * a2)) * height / 3`. The code writes the middle term as `sqrt(a1) * sqrt(a2)`, the [geometric mean](https://en.wikipedia.org/wiki/Geometric_mean) of the two areas. If one area is 0, the solid is a whole pyramid and the volume is the other area times the height divided by 3.

**How it fits:** For round ends use [cone_frustum_volume](#cone_frustum_volume), which takes radii. Use [prismoidal_volume](#prismoidal_volume) when the ends differ in shape. [average_end_area_volume](#average_end_area_volume) gives a quick estimate.

**Inputs:** `a1`, `a2` (L²), areas of the similar parallel ends, nonnegative; `height` (L), perpendicular distance between ends, positive.

**Result:** Volume (L³).

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Uses the pyramid-frustum formula with the geometric mean of the end areas.

**Uncertain form:** `frustum_volume_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `frustum_volume_propagate` also gives the gradient. A nominal value within 2 standard deviations of an input limit gives a warning. It has one formula over its whole input range, so it has no corner and no jump.

### cone_frustum_volume

**In plain words:** Finds the volume of a cone with its tip cut off. Use it for a solid with two circular parallel ends. One end may be a point.

**More detail:** A cone frustum is a cone with its tip cut off by a plane parallel to the base. Both ends are circles with the radii r1 and r2. The volume is `pi * height * (r1^2 + r1 * r2 + r2^2) / 3`. It matches [frustum_volume](#frustum_volume) for circular ends. One radius may be 0, which gives a whole [cone](https://en.wikipedia.org/wiki/Cone).

**How it fits:** For ends that are not circles use [frustum_volume](#frustum_volume), which takes areas. [prismoidal_volume](#prismoidal_volume) also uses a middle area.

**Inputs:** `r1`, `r2` (L), end radii, nonnegative; `height` (L), perpendicular distance between ends, positive.

**Result:** Volume (L³).

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Uses the circular cone-frustum formula.

**Uncertain form:** `cone_frustum_volume_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `cone_frustum_volume_propagate` also gives the gradient. A nominal value within 2 standard deviations of an input limit gives a warning. It has one formula over its whole input range, so it has no corner and no jump.

### spherical_cap_volume

**In plain words:** Finds the volume of a rounded cap cut from a sphere. Use it when you know the sphere size and the cap height.

**More detail:** A [spherical cap](https://en.wikipedia.org/wiki/Spherical_cap) is the piece that a plane cuts off a sphere. Its height is measured from the cut plane to the top of the cap. The volume is `pi * height^2 * (radius - height / 3)`. A height of 0 gives 0. A height equal to the radius gives a hemisphere. A height of twice the radius gives the whole sphere.

**How it fits:** The other solid functions take areas or two radii. This one takes one radius and a height. In a side view, [arc_from_chord_rise](#arc_from_chord_rise) finds the radius of a cap that you measure by its width and height.

**Inputs:** `radius` (L), sphere radius, positive; `height` (L), distance from the cut plane to the cap top, from 0 through twice the radius, inclusive.

**Result:** Volume (L³); zero height gives zero volume.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Uses the spherical-cap formula.

## Roof surfaces and joins

**Uncertain form:** `spherical_cap_volume_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `spherical_cap_volume_propagate` also gives the gradient. A nominal value within 2 standard deviations of an input limit gives a warning. It has one formula over its whole input range, so it has no corner and no jump.

### hip_valley

**In plain words:** Finds the length and direction of a roof join above a right-angle corner. Use it for a hip or valley where two roof slopes meet.

**More detail:** Two roof planes meet over a right-angle corner. Plane A rises at `pitch_a` away from wall A, and plane B rises at `pitch_b` away from wall B. They cross along one line, a [hip](https://en.wikipedia.org/wiki/Hip_roof) where the corner points out and a valley where it points in. The function finds that line up to the height `rise`. It gives the plan length (seen from above), the true length, the pitch of the line and its plan angle from wall A. It also gives the [dihedral angle](https://en.wikipedia.org/wiki/Dihedral_angle), the angle between the two plane normals.

**How it fits:** For a corner that is not a right angle use [hip_valley_at_corner](#hip_valley_at_corner). [rafter_cuts](#rafter_cuts) gives the saw angles for the same hip or valley. [hip_roof_framing](#hip_roof_framing) lists all the rafters of a hip roof.

**Inputs:** `rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), the two roof pitches, positive.

**Result:** `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

**It fails when:** An input is not finite or positive, or a result is not finite.

**Method:** Finds the intersection of two roof planes above a right-angle plan corner.

**Uncertain form:** `hip_valley_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `hip_valley_propagate` also gives the gradient. A nominal value within 2 standard deviations of a limit or corner gives a warning; at a jump an output is unavailable.

### hip_valley_at_corner

**In plain words:** Finds a roof join above a corner that need not be a right angle. Use it for a hip or valley above an angled building corner.

**More detail:** This is the problem of [hip_valley](#hip_valley) with one more input: the plan angle of the corner. The corner must be greater than 0 and less than pi radians. Plane A and plane B still rise at their own pitches away from their own walls. The function solves where the two planes meet, using the [sine and the cosine](https://en.wikipedia.org/wiki/Sine_and_cosine) of the corner angle. With a corner of pi/2 the result matches [hip_valley](#hip_valley).

**How it fits:** [hip_valley](#hip_valley) is the right-angle case. The result has the same fields.

**Inputs:** `rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), roof pitches, positive; `corner` (radians), interior plan corner angle, greater than 0 and less than pi.

**Result:** `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

**It fails when:** An input is not finite or is outside its range, or a checked calculation is not finite.

**Method:** Solves the roof-plane intersection at the supplied corner angle.

**Uncertain form:** `hip_valley_at_corner_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `hip_valley_at_corner_propagate` also gives the gradient. A nominal value within 2 standard deviations of a limit or corner gives a warning; at a jump an output is unavailable.

### roof_surface_area

**In plain words:** Finds how much sloping roof surface covers a horizontal area. Use it to estimate the area of roofing material for one roof plane.

**More detail:** A sloping roof plane is bigger than the area that you see from above. The factor is the slope factor `sqrt(1 + pitch^2)` from the [Pythagorean theorem](https://en.wikipedia.org/wiki/Pythagorean_theorem). The function multiplies the plan area by it. A flat roof (pitch 0) gives the plan area. The result is exact for one plane, so add the planes of a roof one by one. It includes no allowance for waste or overhang.

**How it fits:** [slope_factor](#slope_factor) gives the multiplier alone. [gable_end_area](#gable_end_area) gives the wall area under the same roof.

**Inputs:** `plan_area` (L²), area seen from above, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Sloping surface area (L²).

**It fails when:** An input is not finite or is outside its range, or the area is not finite.

**Method:** Multiplies plan area by the slope factor.

**Uncertain form:** `roof_surface_area_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `roof_surface_area_propagate` also gives the gradient. A nominal value within 2 standard deviations of a limit or corner gives a warning; at a jump an output is unavailable.

### gable_end_area

**In plain words:** Finds the triangular wall area below a roof with two equal slopes. Use it when you know the full roof width and steepness.

**More detail:** The [gable](https://en.wikipedia.org/wiki/Gable) end is the triangle of wall under a roof with two equal slopes. Its base is the span. Its height is half the span times the pitch. The area is half the base times the height. This simplifies to `(span / 2)^2 * pitch`. A pitch of 0 gives 0.

**How it fits:** Use [roof_surface_area](#roof_surface_area) for the roof planes above it. [pitch_angle](#pitch_angle) and [pitch_from_angle](#pitch_from_angle) convert between a pitch and an angle.

**Inputs:** `span` (L), full width between the roof supports, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Gable triangle area (L²).

**It fails when:** An input is not finite or is outside its range, or the area is not finite.

**Method:** Uses the triangle area with the rise implied by half the span.

**Uncertain form:** `gable_end_area_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `gable_end_area_propagate` also gives the gradient. A nominal value within 2 standard deviations of a limit or corner gives a warning; at a jump an output is unavailable.

## Sun and window shade

![A side view of a wall, an overhang and a window: a sun ray past the tip of the overhang shades the top part of the window](../images/overhang-shade.svg)

### shadow_angles

**In plain words:** Tells you where the sun is relative to a wall. Use it before working out the shade from an overhang or fin. You supply the sun position.

**More detail:** You give the sun position as an altitude (height above the horizon) and an azimuth (direction around the horizon), the two angles of the [horizontal coordinate system](https://en.wikipedia.org/wiki/Horizontal_coordinate_system). The function compares them with the direction that the wall faces. The horizontal angle is the azimuth difference, wrapped into the range from just above -pi up to pi. The vertical angle is the sun's height angle in the vertical plane at a right angle to the wall. The flag `facing` is true when the sun is above the horizon and in front of the wall. Check it before you use the shade functions.

**How it fits:** Pass `vertical` to [overhang_shade](#overhang_shade), [overhang_projection](#overhang_projection) and [finite_overhang_shade](#finite_overhang_shade). Pass `horizontal` to [fin_shade](#fin_shade) and [finite_overhang_shade](#finite_overhang_shade).

**Inputs:** `altitude` (radians), sun angle above the horizon, from -pi/2 through pi/2; `azimuth` (radians), sun direction, from -TAU through TAU; `wall_azimuth` (radians), outward wall-normal direction in the same convention, from -TAU through TAU; all endpoints are included.

**Result:** `ShadowAngles`: horizontal angle in (-pi, pi] and vertical angle (radians), plus `facing`, true when the sun is above the horizon and in front of the wall. Check the flag before using shade functions.

**It fails when:** An input is not finite or is outside its range, or a result is not finite.

**Method:** Wraps the direction difference and projects the sun direction onto the wall's vertical plane.

**Uncertain form:** `shadow_angles_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `shadow_angles_propagate` also gives the gradient. A nominal value within 2 standard deviations of a limit or corner gives a warning; at a jump an output is unavailable.

### overhang_shade

**In plain words:** Finds the part of a window's height shaded by an overhang. Use it when the overhang extends far enough on both sides that its ends do not affect the shade.

**More detail:** A horizontal [overhang](https://en.wikipedia.org/wiki/Overhang_(architecture)) above a window casts a shadow down the wall. The shadow drops by `projection * tan(vertical_angle)`. The shaded height of the window is that drop minus the gap between the overhang and the top of the window. The function divides it by the window height and limits the answer to the range 0 through 1. The model assumes that the overhang is wide enough for its ends to have no effect.

**How it fits:** Take the vertical angle from [shadow_angles](#shadow_angles). [overhang_projection](#overhang_projection) answers the reverse question. For an overhang of limited width use [finite_overhang_shade](#finite_overhang_shade).

**Inputs:** `projection` (L), reach out from the wall, positive; `gap` (L), vertical distance above the window, nonnegative; `height` (L), window height, positive; `vertical_angle` (radians), vertical shadow angle, at least 0 and less than pi/2.

**Result:** Shaded height fraction, from 0 through 1, with no unit.

**It fails when:** An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows.

**Method:** Projects the overhang shadow down the wall and limits the covered height to the window.

**Uncertain form:** `overhang_shade_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `overhang_shade_propagate` also gives the gradient. A nominal value within 2 standard deviations of a limit or corner gives a warning; at a jump an output is unavailable.

### overhang_projection

**In plain words:** Finds how far an overhang must reach to shade a chosen part of a window. Use it when you have a shade target for a given sun direction.

**More detail:** This function reverses [overhang_shade](#overhang_shade). You say what fraction of the window height you want in shade. The shadow must then drop by the gap plus that fraction of the window height. The function divides this drop by the [tangent](https://en.wikipedia.org/wiki/Trigonometric_functions), `tan(vertical_angle)`. The result is the projection that the overhang needs. The vertical angle must be above 0, because at 0 no length of overhang gives a drop.

**How it fits:** It is the reverse of [overhang_shade](#overhang_shade). Take the vertical angle from [shadow_angles](#shadow_angles).

**Inputs:** `gap` (L), vertical distance above the window, nonnegative; `height` (L), window height, positive; `vertical_angle` (radians), vertical shadow angle, greater than 0 and less than pi/2; `fraction` (no unit), wanted shaded height fraction, from 0 through 1, inclusive.

**Result:** Required projection (L) for an overhang whose side ends do not affect shade.

**It fails when:** An input is not finite or is outside its range, or the projection is not finite.

**Method:** Divides the required shadow drop by the tangent of the vertical shadow angle.

**Uncertain form:** `overhang_projection_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `overhang_projection_propagate` also gives the gradient. A nominal value within 2 standard deviations of an input limit gives a warning. It has one formula over its whole input range, so it has no corner and no jump.

### fin_shade

**In plain words:** Finds the part of a window's width shaded by a side fin. Use it for a fin on the sun side that is tall enough for its top and bottom ends to have no effect.

**More detail:** A vertical fin beside a window casts a shadow across the wall. The shadow reaches `projection * |tan(horizontal_angle)|`, using the [tangent](https://en.wikipedia.org/wiki/Trigonometric_functions) sideways. The shaded width of the window is that reach minus the gap between the fin and the window. The function divides it by the window width and limits the answer to the range 0 through 1. The model assumes that the fin is tall enough for its top and bottom ends to have no effect. You choose the fin on the sun side.

**How it fits:** Take the horizontal angle from [shadow_angles](#shadow_angles). [overhang_shade](#overhang_shade) is the matching function for a horizontal overhang. For an overhang and fins together use [overhang_fins_shade](#overhang_fins_shade).

**Inputs:** `projection` (L), reach out from the wall, positive; `gap` (L), horizontal distance beside the window, nonnegative; `width` (L), window width, positive; `horizontal_angle` (radians), horizontal shadow angle, greater than -pi/2 and less than pi/2.

**Result:** Shaded width fraction, from 0 through 1, with no unit.

**It fails when:** An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows.

**Method:** Projects the fin shadow across the wall and limits the covered width to the window.

**Uncertain form:** `fin_shade_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `fin_shade_propagate` also gives the gradient. A nominal value within 2 standard deviations of an input limit gives a warning. Near a corner the result is given with a warning and the larger standard deviation.

### finite_overhang_shade

**In plain words:** Finds the part of a window's area shaded by an overhang with a limited width. Use it when sunlight can pass around either end of the overhang.

**More detail:** A real overhang has ends, and sunlight can pass around them. The function finds the shaded fraction of the window area. It works out how far the shadow drops (`projection * tan(vertical_angle)`) and how far the sideways shift of the shadow cuts it off at the end of the overhang. Then it [integrates](https://en.wikipedia.org/wiki/Integral) the shaded height across the width of the window. The result is a fraction from 0 through 1. With a horizontal angle of 0 it equals the result of [overhang_shade](#overhang_shade).

**How it fits:** Take both angles from [shadow_angles](#shadow_angles). Add side fins with [overhang_fins_shade](#overhang_fins_shade). For many windows use [window_grid_shade](#window_grid_shade).

**Inputs:** `overhang` (`FiniteOverhang`): `projection` (L), positive reach from the wall; `gap` (L), nonnegative height above the window; `left`, `right` (L), nonnegative extensions past the window edges. `width`, `height` (L), window sizes, positive; `vertical_angle` (radians), at least 0 and less than pi/2; `horizontal_angle` (radians), greater than -pi/2 and less than pi/2. Positive horizontal angles use the right extension; negative angles use the left.

**Result:** Shaded window area fraction, from 0 through 1, with no unit.

**It fails when:** An input or overhang field is not finite or is outside its range, or a checked calculation is not finite.

**Method:** Integrates the clipped shadow height across the window width.

**Uncertain form:** `finite_overhang_shade_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `finite_overhang_shade_propagate` also gives the gradient. A nominal value within 2 standard deviations of an input limit gives a warning. Near a corner the result is given with a warning and the larger standard deviation.

### overhang_fins_shade

**In plain words:** Finds the part of a window's area shaded by an overhang with side fins. Use it when fins stand at the window sides as well as the overhang above. With no fins the result equals the overhang alone.

**More detail:** The function combines the shadow of a finite overhang with the shadow of a fin at the side of the window. The fin casts a vertical strip of width `fin_projection * |tan(horizontal_angle)|`. The strip is shaded over the full height of the window. The function takes the [union](https://en.wikipedia.org/wiki/Union_(set_theory)) of the overhang shadow and the strip, so a shaded part is never counted twice. With no fin (`fin_projection` equal to 0) the result equals that of [finite_overhang_shade](#finite_overhang_shade). The result is a fraction of the window area, from 0 through 1.

**How it fits:** It extends [finite_overhang_shade](#finite_overhang_shade). [window_grid_shade](#window_grid_shade) repeats it for a grid of windows.

**Availability:** Rust, Go, Ada, JavaScript, C# and Fortran.

**Inputs:** `overhang` (`FiniteOverhang`), as for the finite overhang; `fin_projection` (L), fin depth, not negative; `width`, `height` (L), window sizes, positive; `vertical_angle` (radians), at least 0 and less than pi/2; `horizontal_angle` (radians), greater than -pi/2 and less than pi/2.

**Result:** Shaded window area fraction, from 0 through 1, with no unit.

**It fails when:** An input is not finite or is outside its range, or a result overflows.

**Method:** Takes the exact union of the overhang shadow and the fin shadow on the window plane.

**Uncertain form:** `overhang_fins_shade_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `overhang_fins_shade_propagate` also gives the gradient. A nominal value within 2 standard deviations of an input limit gives a warning. Near a corner the result is given with a warning and the larger standard deviation.

### window_grid_shade

**In plain words:** Finds the shaded area of a grid of equal windows under one overhang with fins. You give a buffer that receives the shaded area of each window.

**More detail:** Many facades have a regular grid of equal windows under one overhang. The function handles each window in turn. Row r lies `r * (window_height + spacing_y)` lower, which adds to its gap below the overhang. A window also has its own side extension, which grows with the number of windows between it and the relevant end of the overhang. The shaded area of each window goes into `out`, which needs one slot for each window (`columns * rows`). The return value is the [sum](https://en.wikipedia.org/wiki/Summation) of all shaded areas.

**How it fits:** It uses the same single-window model as [overhang_fins_shade](#overhang_fins_shade). Use [overhang_fins_shade](#overhang_fins_shade) when you have only one window.

**Availability:** Rust, Go, Ada, JavaScript, C# and Fortran.

**Inputs:** `overhang` (`FiniteOverhang`); `fin_projection` (L), not negative; `grid` (`WindowGrid`): window size, spacings and the number of columns and rows; `vertical_angle`, `horizontal_angle` (radians), as for `overhang_fins_shade`; `out`, a buffer with one slot per window.

**Result:** Total shaded area (L squared). Each slot of `out` holds the shaded area of one window.

**It fails when:** An input is outside its range, the buffer is too small (the error holds the needed length and nothing is written), or a result overflows.

**Method:** Moves the window across the grid and sums the shaded area of each window.

**Uncertain form:** none. `window_grid_shade` takes plain numbers only.

### rafter_cuts

**In plain words:** Finds the backing angle and side-cut angles of a hip or valley rafter at a right-angle corner. Use it to set saw cuts for the two roof pitches.

**More detail:** A hip rafter meets two roof planes, so its top edge needs a bevel to lie in both, and the backing angle is that bevel, one for each plane. A jack rafter runs down one plane and meets the hip at a slant. The side cut is the angle from a square cut that makes this joint fit. The function works with the hip direction `(pa, pb, pa*pb)` and the plane normals as vectors. Each angle is the angle between two vectors. The code finds it with the two-input inverse tangent of the length of their [cross product](https://en.wikipedia.org/wiki/Cross_product) and their dot product.

**How it fits:** Use the same pitches as for [hip_valley](#hip_valley). [hip_roof_framing](#hip_roof_framing) lists the rafters of a whole hip roof with their lengths.

**Availability:** Rust, Go, Ada, JavaScript, C# and Fortran.

**Inputs:** `pitch_a`, `pitch_b` (rise over run, no unit), each finite and greater than 0.

**Result:** `RafterCuts`: backing angles and side-cut angles for both roof planes (radians).

**It fails when:** A pitch is not finite or not greater than 0, or a result is not finite.

**Method:** Measures the angles between the plane normals and the hip line direction.

**Uncertain form:** `rafter_cuts_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `rafter_cuts_propagate` also gives the gradient. A nominal value within 2 standard deviations of a limit or corner gives a warning; at a jump an output is unavailable.

### hip_roof_framing

**In plain words:** Lists the common, hip and jack rafters of a rectangular hip roof with their counts and lengths. You give a buffer for the list.

**More detail:** The function lists the rafters of a [hip roof](https://en.wikipedia.org/wiki/Hip_roof) over a rectangle, with the same pitch on all four sides. A common rafter runs from a long wall to the ridge, with the length `(width / 2) * slope_factor`. The four hip rafters run at 45 degrees in plan, so each has the plan run `(width / 2) * sqrt(2)`. Jack rafters sit between a hip and a wall, and step k of the spacing gives 8 of them with the length `k * spacing * slope_factor`. The rafters stand at your spacing, measured from the near short wall. The return value counts the groups that the function wrote to `out`.

**How it fits:** It uses the same slope factor as [slope_factor](#slope_factor). [rafter_cuts](#rafter_cuts) gives the saw angles for the hips and the jacks. [hip_valley](#hip_valley) describes a single hip.

**Availability:** Rust, Go, Ada, JavaScript, C# and Fortran.

**Inputs:** `length`, `width` (L), plan size with width not above length; `pitch` (rise over run), positive; `spacing` (L), rafter spacing, positive; `out`, a buffer of rafter groups.

**Result:** The number of groups written. Each group has a kind, a count and a length (L).

**It fails when:** An input is not valid, too many spacings fit, or a result overflows. When the buffer is too small, the error holds the needed length.

**Method:** Places rafters at each spacing and takes each length from the plan run and the rise.

## Circular arcs

**Uncertain form:** none. `hip_roof_framing` takes plain numbers only.

### arc_from_chord_rise

**In plain words:** Finds the circle size and curved length of an arch from its width and rise. Use it when you can measure the straight distance between the ends and the greatest height above that line.

**More detail:** You measure the width of an arch (the chord) and its greatest height above that line (the rise). The radius follows from the [Pythagorean theorem](https://en.wikipedia.org/wiki/Pythagorean_theorem): `(h^2 / rise + rise) / 2`, where h is half the chord. The central angle is `4 * atan(rise / h)`. The arc length is the radius times the angle. The segment area is `radius^2 * (angle - sin(angle)) / 2`. Below 1 radian the function uses a [Taylor series](https://en.wikipedia.org/wiki/Taylor_series) for `angle - sin(angle)`, so that a nearly flat arc does not lose digits to rounding.

**How it fits:** [arc_from_radius_angle](#arc_from_radius_angle) starts from the radius and the angle instead. Both return the same `ArcSegment`.

**Inputs:** `chord` (L), straight distance between arc ends, positive; `rise` (L), greatest distance from chord to arc, positive. Rise may exceed half the chord for an arc larger than a semicircle.

**Result:** `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

**It fails when:** An input is not finite or positive, or a result is not finite.

**Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

**Uncertain form:** `arc_from_chord_rise_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `arc_from_chord_rise_propagate` also gives the gradient. A nominal value within 2 standard deviations of a limit or corner gives a warning; at a jump an output is unavailable.

### arc_from_radius_angle

**In plain words:** Finds the size of a circular arc when you know its circle radius and angle. Use it to find the curved length or the area between the arc and its straight chord.

**More detail:** You know the circle radius and the central angle. The arc length is `radius * angle`. The chord is `2 * radius * sin(angle / 2)`. The rise is `2 * radius * sin(angle / 4)^2`. The segment area is `radius^2 * (angle - sin(angle)) / 2`, with a [Taylor series](https://en.wikipedia.org/wiki/Taylor_series) below 1 radian to keep the digits. The angle must be above 0 and below TAU, a full turn.

**How it fits:** [arc_from_chord_rise](#arc_from_chord_rise) starts from a measured width and rise instead. Both return the same `ArcSegment`.

**Inputs:** `radius` (L), circle radius, positive; `angle` (radians), central angle, greater than 0 and less than TAU.

**Result:** `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

**It fails when:** An input is not finite or is outside its range, or a result is not finite.

**Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

**Uncertain form:** `arc_from_radius_angle_u` takes each number as a measured value with a standard deviation and gives the same value with a standard deviation; `arc_from_radius_angle_propagate` also gives the gradient. A nominal value within 2 standard deviations of a limit or corner gives a warning; at a jump an output is unavailable.

## Number methods

`Float` is the shared interface for f32 and f64.
These methods do not return the geometry Error type.
They use the same unit as their input unless stated otherwise.

### Float::from_f64

**In plain words:** Converts a 64-bit number to the number type used by your calculation. Use it to supply a constant in shared f32 and f64 code.

**More detail:** The type f32 holds fewer digits than f64. Narrowing a value to f32 [rounds](https://en.wikipedia.org/wiki/Rounding) it to the nearest f32 value. When two values are equally near, it picks the one whose last bit is even. A value that is too large for f32 becomes infinity. Use it to write a constant in code that works for both types.

**How it fits:** [Float::to_f64](#floatto_f64) converts the other way. [Float::from_u32](#floatfrom_u32) converts a count.

**Inputs:** `v` (same unit as the result), any f64 value, including infinity and NaN.

**Result:** Nearest value in the chosen type; narrowing to f32 can round or overflow.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Uses the conversion with rounding to the nearest value and ties to an even last bit.

### Float::from_u32

**In plain words:** Converts a whole-number count to the number type used by your calculation. Use it when a count must take part in a length or area calculation.

**More detail:** A count, such as the number of risers, is a whole number. This function turns it into an f32 or f64 value so that it can multiply a length. The type f64 holds every u32 exactly. The type f32 has 24 bits of [precision](https://en.wikipedia.org/wiki/Single-precision_floating-point_format), so a count above 16,777,216 can round.

**How it fits:** [Float::to_count](#floatto_count) converts a whole-valued number back to a count. [stair_layout](#stair_layout) and [ramp_layout](#ramp_layout) use counts in this way.

**Inputs:** `v` (count, no unit), any u32 from 0 through 4,294,967,295.

**Result:** Count as the chosen floating-point type; large counts can round in f32.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Converts the unsigned integer to the chosen number type.

### Float::to_f64

**In plain words:** Converts a number to a 64-bit number. Use it when the next tool needs f64.

**More detail:** The type [f64](https://en.wikipedia.org/wiki/Double-precision_floating-point_format) can hold every f32 value exactly, so widening loses nothing. For an f64 value the method returns the value itself. Use it to hand a result to a tool that needs f64.

**How it fits:** It is the other half of [Float::from_f64](#floatfrom_f64).

**Inputs:** `self` (same unit as the result), any f32 or f64 value, including infinity and NaN.

**Result:** The value as f64, exact for finite inputs.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Widens f32 to f64 or keeps an f64 value.

### Float::abs

**In plain words:** Removes the sign from a number. Use it when you need a distance without a direction.

**More detail:** The [absolute value](https://en.wikipedia.org/wiki/Absolute_value) of a number is its distance from zero. The method drops the minus sign. It clears the sign bit, so infinity stays infinity and NaN stays NaN.

**How it fits:** Use it with [Float::min](#floatmin) and [Float::max](#floatmax) to compare sizes without regard to sign. [Float::hypot](#floathypot) also ignores signs.

**Inputs:** `self` (any unit), any value, including infinity and NaN.

**Result:** Magnitude in the same unit; NaN stays NaN.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Clears the sign bit.

### Float::min

**In plain words:** Chooses the smaller of two numbers. Use it to cap a value at an upper bound.

**More detail:** The method returns the smaller of two numbers. If only one input is [NaN](https://en.wikipedia.org/wiki/NaN), it returns the other one. If `self` is NaN, it returns `other`. Use it to cap a value at an upper bound.

**How it fits:** [Float::max](#floatmax) returns the larger number. Together they clamp a value to a range, as [finite_overhang_shade](#finite_overhang_shade) does with a width.

**Inputs:** `self`, `other` (matching units), any values, including infinity and NaN.

**Result:** The smaller value in the same unit; returns `other` when `self` is NaN, and `self` when only `other` is NaN.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Uses the number type’s minimum operation.

### Float::max

**In plain words:** Chooses the larger of two numbers. Use it to keep a value above a lower bound.

**More detail:** The method returns the larger of two numbers. If only one input is [NaN](https://en.wikipedia.org/wiki/NaN), it returns the other one. If `self` is NaN, it returns `other`. Use it to keep a value above a lower bound.

**How it fits:** [Float::min](#floatmin) returns the smaller number. [stair_layout](#stair_layout) uses `max` to make sure that there is at least one riser.

**Inputs:** `self`, `other` (matching units), any values, including infinity and NaN.

**Result:** The larger value in the same unit; returns `other` when `self` is NaN, and `self` when only `other` is NaN.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Uses the number type’s maximum operation.

### Float::sqrt

**In plain words:** Finds the side length of a square from its area. Use it when you need a square root in code that accepts either number type.

**More detail:** The [square root](https://en.wikipedia.org/wiki/Square_root) of x is the number that gives x when multiplied by itself. For an area it is the side of a square of that area. A negative input gives NaN, because there is no real root. The method calls the libm routine for the chosen type.

**How it fits:** [frustum_volume](#frustum_volume) uses it for the geometric mean of two areas. [Float::hypot](#floathypot) is the better choice for the long side of a right triangle.

**Inputs:** `self` (for example L²), any value; nonnegative values give real roots.

**Result:** Square root (for example L); negative inputs give NaN, while positive infinity stays infinity.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Calls the libm square-root function for the chosen type.

### Float::hypot

**In plain words:** Finds the straight distance across a right-angle corner. Use it for a diagonal when you know the two side lengths.

**More detail:** `hypot(x, y)` is `sqrt(x^2 + y^2)`, the long side of a right triangle ([Pythagorean theorem](https://en.wikipedia.org/wiki/Pythagorean_theorem)). The libm routine avoids overflow and loss of digits when it squares very large or very small inputs. Signs do not change the result. The result can still be infinite if it does not fit in the type.

**How it fits:** Many functions use it. [slope_factor](#slope_factor) is `hypot(1, pitch)`. [resultant_slope](#resultant_slope) is `hypot` of two slopes.

**Inputs:** `self`, `y` (matching units), any values; signs do not change the distance.

**Result:** Nonnegative diagonal length in the input unit; it can be infinite or NaN.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Calls libm to find the diagonal without directly squaring the inputs.

### Float::sin

**In plain words:** Finds the vertical part of a unit-length line at a given angle. Use it to project a length in angle calculations.

**More detail:** Draw a line of length 1 at an angle from the horizontal. Its vertical part is the [sine](https://en.wikipedia.org/wiki/Sine_and_cosine) of the angle. The angle is in radians. The result lies from -1 through 1 for finite angles, and an infinite or NaN angle gives NaN.

**How it fits:** [Float::cos](#floatcos) gives the horizontal part. [arc_from_radius_angle](#arc_from_radius_angle) and [hip_valley_at_corner](#hip_valley_at_corner) use the sine.

**Inputs:** `self` (radians), any value; finite angles give values from -1 through 1.

**Result:** Sine (ratio, no unit); infinity or NaN gives NaN.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Calls the libm sine function for the chosen type.

### Float::cos

**In plain words:** Finds the horizontal part of a unit-length line at a given angle. Use it to project a length in angle calculations.

**More detail:** Draw a line of length 1 at an angle from the horizontal. Its horizontal part is the [cosine](https://en.wikipedia.org/wiki/Sine_and_cosine) of the angle. The angle is in radians. The result lies from -1 through 1 for finite angles, and an infinite or NaN angle gives NaN.

**How it fits:** [Float::sin](#floatsin) gives the vertical part. [hip_valley_at_corner](#hip_valley_at_corner) and [shadow_angles](#shadow_angles) use the cosine.

**Inputs:** `self` (radians), any value; finite angles give values from -1 through 1.

**Result:** Cosine (ratio, no unit); infinity or NaN gives NaN.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Calls the libm cosine function for the chosen type.

### Float::tan

**In plain words:** Converts an angle to a signed slope. Use it in angle calculations that need rise per unit run.

**More detail:** The [tangent](https://en.wikipedia.org/wiki/Trigonometric_functions) is the sine divided by the cosine. For a slope angle it gives the rise per unit of run. The method does not restrict the angle, so near an odd multiple of pi/2 the result is very large. A nonfinite angle gives NaN.

**How it fits:** [pitch_from_angle](#pitch_from_angle) uses it after it checks that the angle is in range. [Float::atan](#floatatan) undoes it.

**Inputs:** `self` (radians), any value; the method does not restrict the angle.

**Result:** Tangent (ratio, no unit); it can be very large near odd quarter turns, and nonfinite inputs give NaN.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Calls the libm tangent function for the chosen type.

### Float::atan

**In plain words:** Converts a signed slope to an angle. Use it when the horizontal direction is positive.

**More detail:** The [inverse tangent](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions) turns a slope back into an angle. The result is in radians, from -pi/2 through pi/2. An infinite slope gives an endpoint, and NaN stays NaN. It only sees the ratio, so it cannot tell which side of the origin a point lies on.

**How it fits:** Use [Float::atan2](#floatatan2) when the horizontal distance can be negative. [ramp_layout](#ramp_layout) uses `atan` for its slope angle.

**Inputs:** `self` (ratio, no unit), any value, including infinity and NaN.

**Result:** Angle in radians from -pi/2 through pi/2; infinite slopes reach the endpoints, and NaN stays NaN.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Calls the libm inverse-tangent function for the chosen type.

### Float::atan2

**In plain words:** Finds the direction of a point from its horizontal and vertical position. Use it when the point can lie on either side of the origin.

**More detail:** The [two-input inverse tangent](https://en.wikipedia.org/wiki/Atan2) gives the direction of the point (x, y) seen from the origin. It uses the signs of both numbers, so it knows which side of the origin the point lies on. The result is in radians, from -pi through pi. NaN coordinates give NaN.

**How it fits:** [pitch_angle](#pitch_angle) and [stair_layout](#stair_layout) use it to find a slope angle from a rise and a run.

**Inputs:** `self` (vertical coordinate), `x` (horizontal coordinate), matching units; any values are accepted.

**Result:** Direction in radians from -pi through pi; NaN coordinates give NaN.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Calls libm’s two-input inverse tangent with self as the vertical coordinate.

### Float::floor

**In plain words:** Rounds a number down to a whole number. Use it to find the whole amount that fits without exceeding a value.

**More detail:** The [floor](https://en.wikipedia.org/wiki/Floor_and_ceiling_functions) of a number is the largest whole number that is not above it. For example, the floor of 2.7 is 2. Infinity and NaN pass through unchanged.

**How it fits:** [Float::ceil](#floatceil) rounds up instead. [Float::to_count](#floatto_count) turns a whole-valued result into a count.

**Inputs:** `self` (any unit), any value, including infinity and NaN.

**Result:** Largest whole value no greater than the input, in the same type and unit; infinity and NaN pass through.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Calls the libm floor function for the chosen type.

### Float::ceil

**In plain words:** Rounds a number up to a whole number. Use it to find how many equal parts you need to cover a total.

**More detail:** The [ceiling](https://en.wikipedia.org/wiki/Floor_and_ceiling_functions) of a number is the smallest whole number that is not below it. For example, the ceiling of 2.1 is 3. Infinity and NaN pass through unchanged.

**How it fits:** [stair_layout](#stair_layout), [ramp_layout](#ramp_layout) and [stair_landings](#stair_landings) use it to round a count of steps, runs or flights up. [Float::floor](#floatfloor) rounds down.

**Inputs:** `self` (any unit), any value, including infinity and NaN.

**Result:** Smallest whole value no less than the input, in the same type and unit; infinity and NaN pass through.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Calls the libm ceiling function for the chosen type.

### Float::to_count

**In plain words:** Turns a whole-valued number into a checked count. Use it for step and run counts that both number types can store exactly.

**More detail:** A count is a whole number of things, such as risers. The method returns `Some` only for a whole number from 0 through 16,777,216. That is 2^24, the largest range in which [f32](https://en.wikipedia.org/wiki/Single-precision_floating-point_format) holds every whole number exactly. Any other value gives `None`. The layout functions use this limit in their error text.

**How it fits:** Use it after [Float::ceil](#floatceil) or [Float::floor](#floatfloor). [Float::from_u32](#floatfrom_u32) converts a count the other way.

**Inputs:** `self` (count, no unit), any value; conversion succeeds only for whole numbers from 0 through 16,777,216.

**Result:** `Some(u32)` for a valid count, otherwise `None`.

**It fails when:** Never returns an Error; a value outside the count range returns `None`.

**Method:** Checks the range and the absence of a fractional part before conversion.

### Float::is_nan

**In plain words:** Tells you whether a number means that no numeric answer exists. Use it to detect NaN before you use a result.

**More detail:** [NaN](https://en.wikipedia.org/wiki/NaN) means "not a number". It is the result of an operation with no numeric answer, such as the square root of a negative number. NaN is the only value that does not equal itself, so the method uses a dedicated test. It returns true for NaN and false for every other value, infinity included.

**How it fits:** [Float::is_finite](#floatis_finite) also rejects infinity. The geometry functions use that test to reject bad input.

**Inputs:** `self` (any unit), any value, including infinity and NaN.

**Result:** True for NaN; false for every other value.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Uses the number type’s NaN test.

### Float::is_finite

**In plain words:** Tells you whether a number has a finite value. Use it to reject infinity and NaN.

**More detail:** A [finite number](https://en.wikipedia.org/wiki/Floating-point_arithmetic) is neither infinity nor NaN. The method returns true for a finite value and false for infinity and for NaN. The geometry functions apply it to their inputs and their results. A failed input check gives `InvalidInput`. A result that is not finite gives `NotFinite`.

**How it fits:** [Float::is_nan](#floatis_nan) tests for NaN only. Call this method on a result before you use it, when your own code made it.

**Inputs:** `self` (any unit), any value, including infinity and NaN.

**Result:** True for finite values; false for infinity and NaN.

**It fails when:** Never returns an Error; special numeric results are described above.

**Method:** Uses the number type’s finite-value test.

## Batch volume calculations

Each volume call takes equal-length slices, including empty slices. Length errors write nothing. Scalar errors affect only their lane. Results have scalar bits and units.

### prismoidal_volume_batch

**In plain words:** Computes many prismoidal volume results in one call.

**More detail:** The function runs [prismoidal_volume](#prismoidal_volume) for many sets of inputs. Each position (a lane) takes one value from each input slice and writes one result to the output slice. A bad lane gets its own error, and the other lanes are not affected. All slices must have the same length as the output, or nothing is written and a `BatchError` returns. The work runs in chunks of at most 64 lanes. The results have the same [bits](https://en.wikipedia.org/wiki/Bit) as calls of the single function.

**How it fits:** Use [prismoidal_volume](#prismoidal_volume) for one set of values. [batch_kernel](#batch_kernel) names the kernel that runs.

**Inputs:** Slices for `a1`, `am`, `a2`, `length`, with the scalar units and ranges, and an output slice. **Result:** Cubic volume results or lane errors. **It fails when:** Lengths differ (`BatchError`). **Method:** Calls `prismoidal_volume` in chunks of at most 64 lanes.

**Uncertain form:** none. `prismoidal_volume_batch` takes plain numbers only.

### average_end_area_volume_batch

**In plain words:** Computes many average end area volume results in one call.

**More detail:** The function runs [average_end_area_volume](#average_end_area_volume) for many sets of inputs. Each position (a lane) takes one value from each input slice and writes one result to the output slice. A bad lane gets its own error, and the other lanes are not affected. All slices must have the same length as the output, or nothing is written and a `BatchError` returns. The work runs in chunks of at most 64 lanes. The results have the same [bits](https://en.wikipedia.org/wiki/Bit) as calls of the single function.

**How it fits:** Use [average_end_area_volume](#average_end_area_volume) for one set of values. [batch_kernel](#batch_kernel) names the kernel that runs.

**Inputs:** Slices for `a1`, `a2`, `length`, with the scalar units and ranges, and an output slice. **Result:** Cubic volume results or lane errors. **It fails when:** Lengths differ (`BatchError`). **Method:** Calls `average_end_area_volume` in chunks of at most 64 lanes.

**Uncertain form:** none. `average_end_area_volume_batch` takes plain numbers only.

### frustum_volume_batch

**In plain words:** Computes many frustum volume results in one call.

**More detail:** The function runs [frustum_volume](#frustum_volume) for many sets of inputs. Each position (a lane) takes one value from each input slice and writes one result to the output slice. A bad lane gets its own error, and the other lanes are not affected. All slices must have the same length as the output, or nothing is written and a `BatchError` returns. The work runs in chunks of at most 64 lanes. The results have the same [bits](https://en.wikipedia.org/wiki/Bit) as calls of the single function.

**How it fits:** Use [frustum_volume](#frustum_volume) for one set of values. [batch_kernel](#batch_kernel) names the kernel that runs.

**Inputs:** Slices for `a1`, `a2`, `height`, with the scalar units and ranges, and an output slice. **Result:** Cubic volume results or lane errors. **It fails when:** Lengths differ (`BatchError`). **Method:** Calls `frustum_volume` in chunks of at most 64 lanes.

**Uncertain form:** none. `frustum_volume_batch` takes plain numbers only.

### cone_frustum_volume_batch

**In plain words:** Computes many cone frustum volume results in one call.

**More detail:** The function runs [cone_frustum_volume](#cone_frustum_volume) for many sets of inputs. Each position (a lane) takes one value from each input slice and writes one result to the output slice. A bad lane gets its own error, and the other lanes are not affected. All slices must have the same length as the output, or nothing is written and a `BatchError` returns. The work runs in chunks of at most 64 lanes. The results have the same [bits](https://en.wikipedia.org/wiki/Bit) as calls of the single function.

**How it fits:** Use [cone_frustum_volume](#cone_frustum_volume) for one set of values. [batch_kernel](#batch_kernel) names the kernel that runs.

**Inputs:** Slices for `r1`, `r2`, `height`, with the scalar units and ranges, and an output slice. **Result:** Cubic volume results or lane errors. **It fails when:** Lengths differ (`BatchError`). **Method:** Calls `cone_frustum_volume` in chunks of at most 64 lanes.

**Uncertain form:** none. `cone_frustum_volume_batch` takes plain numbers only.

### spherical_cap_volume_batch

**In plain words:** Computes many spherical cap volume results in one call.

**More detail:** The function runs [spherical_cap_volume](#spherical_cap_volume) for many sets of inputs. Each position (a lane) takes one value from each input slice and writes one result to the output slice. A bad lane gets its own error, and the other lanes are not affected. All slices must have the same length as the output, or nothing is written and a `BatchError` returns. The work runs in chunks of at most 64 lanes. The results have the same [bits](https://en.wikipedia.org/wiki/Bit) as calls of the single function.

**How it fits:** Use [spherical_cap_volume](#spherical_cap_volume) for one set of values. [batch_kernel](#batch_kernel) names the kernel that runs.

**Inputs:** Slices for `radius`, `height`, with the scalar units and ranges, and an output slice. **Result:** Cubic volume results or lane errors. **It fails when:** Lengths differ (`BatchError`). **Method:** Calls `spherical_cap_volume` in chunks of at most 64 lanes.

**Uncertain form:** none. `spherical_cap_volume_batch` takes plain numbers only.

### batch_kernel

**In plain words:** Names the active batch calculation method: scalar, AVX2, or NEON.

**More detail:** The batch functions can run on one of several kernels. The kernel is the code that does the lane work, a form of [parallel computing](https://en.wikipedia.org/wiki/Parallel_computing). Without the cargo feature `simd`, the name is always `"scalar"`. With the feature on x86_64 and AVX2 support, it is `"avx2"`; on AArch64, it is `"neon"`. If no supported SIMD kernel is available, it is `"scalar"`. A request to force scalar mode also makes it `"scalar"`.

**How it fits:** It reports on the kernel of [frustum_volume_batch](#frustum_volume_batch) and the other batch functions. It takes no input and does no geometry.

**Inputs:** None. **Result:** The unitless string `"scalar"`, `"avx2"`, or `"neon"`, according to the feature and processor support. **It fails when:** It does not fail. **Method:** Selects a supported SIMD kernel when enabled, otherwise uses the scalar kernel.

## Polygon triangulation and clipping (Rust)

These calls use caller-owned buffers. They return the number of output elements written.
Coordinates use one length unit of your choice; indices and buffer sizes have no unit.
All three calls accept `f32` or `f64`. They allocate no memory.

**Uncertain form:** none. `batch_kernel` takes plain numbers only.

### `polygon_triangulate`

**In plain words:** Splits a polygon into triangles using its existing corners.

**More detail:** The function uses [ear clipping](https://en.wikipedia.org/wiki/Two_ears_theorem). A corner is an ear when it is convex and its triangle holds no other active vertex. The function cuts one ear off, then repeats on the smaller polygon. A polygon with n corners gives exactly n - 2 triangles. The work grows with the cube of n, so a polygon with very many corners is slow. The corners of each triangle are indices of the original vertices.

**How it fits:** The ring rules are the same as for [polygon_clip_half_plane](#polygon_clip_half_plane). [polygon_props](#polygon_props) gives the area of the same shape. The corners of each triangle refer to your vertex list.

**Availability:** Rust, Ada, JavaScript, C# and Fortran.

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

**Uncertain form:** none. `polygon_triangulate` takes plain numbers only.

### `polygon_clip_half_plane`

**In plain words:** Keeps the part of a polygon on the left of a line.

**More detail:** A directed line from point a to point b splits the plane into a left side and a right side. The function keeps the left part, including the line itself. For each vertex it finds a signed distance from the line. Where an edge crosses the line, it adds the crossing point by [linear interpolation](https://en.wikipedia.org/wiki/Linear_interpolation). If the cut leaves more than one piece, one ring cannot hold them, and the function returns `Disconnected`. The function uses no tolerance, so a nearly degenerate input can behave differently in f32 and f64.

**How it fits:** [polygon_clip_convex](#polygon_clip_convex) repeats this cut for each edge of a convex polygon. [polygon_offset](#polygon_offset) and [polygon_triangulate](#polygon_triangulate) use the same ring rules.

**Availability:** Rust, Ada, JavaScript, C# and Fortran.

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

**Uncertain form:** none. `polygon_clip_half_plane` takes plain numbers only.

### `polygon_clip_convex`

**In plain words:** Keeps the part of a polygon inside a convex polygon.

**More detail:** A [convex polygon](https://en.wikipedia.org/wiki/Convex_polygon) is the overlap of the half-planes along its edges. The function cuts your polygon once for each edge of the clip polygon. Each cut is the half-plane cut of [polygon_clip_half_plane](#polygon_clip_half_plane). The two scratch buffers hold the polygons between the cuts. The final result is written to `output` only when every cut succeeds. A cut that splits the polygon into two pieces gives `Disconnected`.

**How it fits:** It builds on [polygon_clip_half_plane](#polygon_clip_half_plane). [polygon_props](#polygon_props) gives the area of the clipped shape.

**Availability:** Rust, Ada, JavaScript, C# and Fortran.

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

**Uncertain form:** none. `polygon_clip_convex` takes plain numbers only.

### `polygon_offset`

**In plain words:** Grows or shrinks a polygon by a distance, with sharp corners cut at a limit.

**More detail:** The offset moves every edge sideways by the distance d. Two neighbouring shifted edges meet at the [mitre](https://en.wikipedia.org/wiki/Miter_joint) tip, the point `p + d(n1 + n2)/(1 + n1.n2)` for the unit normals n1 and n2. At a corner where the shifted lines drift apart, the tip may lie far from the corner. When the tip is farther than the miter limit times the distance, the function cuts the corner with a bevel of two vertices. The result is accepted only when every edge keeps its direction and the ring stays simple, with the same orientation. A split into several polygons gives `SelfIntersecting`.

**How it fits:** Use it to grow or shrink a floor outline by a distance such as a wall thickness. Its ring rules are those of [polygon_clip_half_plane](#polygon_clip_half_plane). [polygon_props](#polygon_props) gives the area of the new ring.

**Availability:** Rust, Ada, JavaScript, C# and Fortran.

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

## Stair openings, framing and window grids

- `winder_tread`: The widths and area of a wedge-shaped stair tread.
- `flight_clear_height`: Clear height above a straight flight at an opening edge.
- `winder_clear_height`: Clear height above a winder flight at an opening angle.
- `headroom_opening_start`: The latest opening edge that gives your requested clear height.
- `stair_landings`: Splits equal risers into flights with landings.
- `rafter_cuts`: Backing and side-cut angles at a right-angle roof corner.
- `hip_roof_framing`: Lists common, hip and jack rafters for an equal-pitch rectangular roof.
- `overhang_fins_shade`: The fraction of a window shaded by an overhang and side fins.
- `window_grid_shade`: The shaded area of each window in a rectangular grid.
- `polygon_clip_half_plane`: Cuts a flat shape along a line and keeps the part on its left.
- `polygon_clip_convex`: Cuts a flat shape to the inside of a convex shape.
- `polygon_offset`: Moves every edge of a flat shape out or in by one distance.
- `polygon_triangulate`: Splits a flat shape into triangles.

See the [C examples](../c-api.md), [Java page](../../java/README.md),
[Python page](../python.md), [Perl page](../perl.md),
[MATLAB page](../matlab.md), [R page](../../r/README.md),
[COBOL page](../../cobol/USAGE.md), [WebAssembly page](../wasm.md)
and [Excel page](../excel.md).

**Uncertain form:** none. `polygon_offset` takes plain numbers only.


## Whole tasks (in Rust now)

These two functions give one record for a whole task. The Rust module is `ricemath_arch_geom::whole_task`. Go provides `NewStairDesign` and `NewRoofAreas`; Ada provides `Whole_Task.Stair_Design` and `Whole_Task.Roof_Areas`. COBOL calls `rm_archgeom_stair_design` and `rm_archgeom_roof_areas` with the result copybooks. C# and Excel XLL use the constituent calls, as recorded in [language coverage](../language-coverage.md).

### stair_design

**In plain words:** Gives a complete straight stair in one record. Use it to get the layout, the check against your own limits and the opening distance in one call.

**More detail:** A [staircase](https://en.wikipedia.org/wiki/Stairs) needs equal risers and a clear height at the opening. The record holds the layout of `stair_layout`, the check of `stair_check` against your limits, `all_ok`, and the smallest distance from the first riser to the edge of an opening that keeps the clear height (`headroom_opening_start`). The distance is `None` when the flight has no tread. The library has no building code values: the limits come from you.

**How it fits:** It joins [stair_layout](#stair_layout), [stair_check](#stair_check) and [headroom_opening_start](#headroom_opening_start).

**Inputs:** `total_rise`, `max_riser`, `tread`, the limits, `opening_height` (lower side of the opening edge above the lower floor) and `min_clear`, in one length unit.

**Result:** `StairDesign`: the layout, the check, `all_ok` and `opening_start`. **Example:** `stair_design(2800, 175, 280, limits, 2500, 2000)` gives 16 risers, a riser of 175 and an opening start of 750.

**It fails when:** An input is not finite or is outside its range, or a part fails.

**Method:** Calls the three functions above and joins their results.

**Availability:** Rust.

**Uncertain form:** none. The number of risers is a step; use `stair_layout_u` for the layout.

### roof_areas

**In plain words:** Gives the areas and lengths of a gable or hip roof over a rectangle house. The areas have no waste for cutting: you add it.

**More detail:** A [gable roof](https://en.wikipedia.org/wiki/Gable_roof) and a hip roof have a plan area and a larger sloped area. The overhang is horizontal and equal on all sides. The record has plan area, roof area, eave, ridge, rake and hip lengths, gable wall area, rise and rafter length.

**How it fits:** It uses [slope_factor](#slope_factor) and the area functions of the roof pitch section.

**Inputs:** `kind` (gable or hip), `length`, `width` and `overhang` (L), `pitch` (rise over run, above 0).

**Result:** `RoofAreas`. **Example:** `roof_areas(Gable, 10, 8, 0.5, 0.5)` gives a plan area of 99 and a roof area of 110.685.

**It fails when:** A length or the pitch is not finite or not above 0, the overhang is below 0, or a hip roof has a length below the width.

**Method:** Plan area times the slope factor, with the edge lengths from the rafter length.

**Availability:** Rust.

**Uncertain form:** `roof_areas_u` takes the lengths and the pitch as measured values and gives each field with a standard deviation, computed through the whole formula from the original inputs.

# ricemath_arch_geom, for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-arch-geom/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-arch-geom/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-arch-geom/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-arch-geom/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-arch-geom/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-arch-geom/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-arch-geom/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-arch-geom/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-arch-geom/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-arch-geom/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-arch-geom/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-arch-geom/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-arch-geom/blob/main/cobol/README.md)

This library is a set of calculations for computer programs that work with building shapes.
It works out lengths, areas and volumes from numbers that you give.
Builders, designers and people who write calculation tools can use it.
For example, you can find the length of a sloping roof beam from its horizontal reach and roof steepness.
You can also find how much a roof shade covers a window.
You choose the units and the limits for each check.

`ricemath_arch_geom` is the Ada library of this work. It is written in Ada 2022. It has the same functions as the Rust crate. A function gives a result value, not an exception.

## Install

- Ada 2022 compiler (GNAT) and the Alire tool.

The library is not in the Alire index yet. Until then, make a copy of this repository and use it from
the copy.

To use it in your Alire crate, run this command in your crate. `<path of the copy>` is the folder of the
copy:

```sh
git clone https://github.com/ricemath/ricemath-arch-geom
alr with ricemath_arch_geom --use=<path of the copy>/ada
```

To build it without Alire, use the project file `ada/ricemath_arch_geom.gpr`:

```sh
cd ricemath-arch-geom/ada
gprbuild -P ricemath_arch_geom.gpr -p
```

## Quick start

Each package is generic over a floating-point type. Make one instance for the type that you want, `Float` or `Long_Float`. This program runs as it is. It uses the main functions and one error case. The tests check that the code and the output below are equal to the files in `ada/examples/`.

<!-- code of ada/examples/doc_example.adb -->
```ada
with Ada.Long_Float_Text_IO;
with Ricemath_Arch_Geom.Pitch;
with Ricemath_Arch_Geom.Stair;

package body Doc_Example is

   package Pitch is new Ricemath_Arch_Geom.Pitch (Long_Float);
   package Stair is new Ricemath_Arch_Geom.Stair (Long_Float);

   LF : constant Character := Character'Val (10);

   function Fixed (X : Long_Float) return String is
      Text : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Text, X, Aft => 4, Exp => 0);
      for I in Text'Range loop
         if Text (I) /= ' ' then
            return Text (I .. Text'Last);
         end if;
      end loop;
      return Text;
   end Fixed;

   function Output return String is
      Rafter : constant Pitch.T.Result := Pitch.Rafter_Length (4.0, 0.75);
      Layout : constant Stair.Layout_Result :=
        Stair.Stair_Layout (2.8, 0.18, 0.28);
      Bad    : constant Pitch.T.Result := Pitch.Pitch_Angle (-1.0, 1.0);
   begin
      return
        "rafter_length(4, 0.75) = " & Fixed (Rafter.Value) & LF
        & "stair_layout: risers = "
        & Ricemath_Arch_Geom.Image (Layout.Value.Risers)
        & ", riser = " & Fixed (Layout.Value.Riser) & LF
        & "error: " & Ricemath_Arch_Geom.Message (Bad.Failure) & LF;
   end Output;

end Doc_Example;
```

<!-- expected output of ada/examples/doc_example.adb -->
```text
rafter_length(4, 0.75) = 5.0000
stair_layout: risers = 16, riser = 0.1750
error: invalid input rise: must be finite and not negative
```

## Errors

An error is a value. Every function returns a record with the flag `Ok`. When `Ok` is True, read `Value`. When `Ok` is False, read `Failure`. `Failure.Kind` is `Invalid_Input` (a bad input, with a name and a reason) or `Not_Finite` (the result does not fit in the type). `Message (Failure)` gives the text:

- `invalid input <name>: <reason>`
- `the result is not finite in the type`

## Units

Lengths share one unit that you choose. Areas are the square and volumes the cube of it. Angles are in radians. A pitch or slope is a ratio with no unit.

## Functions

Each section gives the Ada call, the inputs with their units, the result, the errors and a short example. In the examples `R` holds the result, and `Pitch`, `Stair`, `Ramp`, `Roof`, `Shade`, `Arc`, `Polygon` and `Volume` are instances of the generic packages `Ricemath_Arch_Geom.<Name>`.

| Ada function | What it does |
|---|---|
| [`Pitch_Angle`](#pitch_angle) | Tells you how steep a roof is as an angle. |
| [`Pitch_From_Angle`](#pitch_from_angle) | Converts a roof angle to the height gained for each unit of horizontal distance. |
| [`Slope_Factor`](#slope_factor) | Tells you how much longer a sloping line is than its horizontal reach. |
| [`Rafter_Length`](#rafter_length) | Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. |
| [`Stair_Layout`](#stair_layout) | Splits a stair height into equal steps. |
| [`Stair_Check`](#stair_check) | Checks a stair step against the limits you supply. |
| [`StairCheck::All_Ok`](#staircheckall_ok) | Tells you whether all three stair checks pass. |
| [`Spiral_Stair_Layout`](#spiral_stair_layout) | Splits a turning stair into equal steps. |
| [`Ramp_Layout`](#ramp_layout) | Splits a ramp into equal sloping runs with level landings between them. |
| [`Ramp_Check`](#ramp_check) | Checks a ramp run against the slope and height limits you supply. |
| [`RampCheck::All_Ok`](#rampcheckall_ok) | Tells you whether both ramp checks pass. |
| [`Curved_Ramp_Slopes`](#curved_ramp_slopes) | Tells you how steep a curved ramp is at its inner edge, centre and outer edge. |
| [`Resultant_Slope`](#resultant_slope) | Combines steepness along a path with steepness across it. |
| [`Polygon_Props`](#polygon_props) | Finds the area, edge length and balance point of a flat shape with straight sides. |
| [`Polygon_Volume_Under_Plane`](#polygon_volume_under_plane) | Finds how much space lies between a flat base shape and a sloping surface. |
| [`Polygon_With_Holes_Props`](#polygon_with_holes_props) | Finds the usable area and balance point of a flat shape with openings. |
| [`Polygon_Clip_Half_Plane`](#polygon_clip_half_plane) | Keeps the part of a polygon on the left of a line. |
| [`Polygon_Clip_Convex`](#polygon_clip_convex) | Keeps the part of a polygon inside a convex polygon. |
| [`Polygon_Offset`](#polygon_offset) | Grows or shrinks a polygon by a distance, with sharp corners cut at a limit. |
| [`Polygon_Triangulate`](#polygon_triangulate) | Splits a polygon into triangles using its existing corners. |
| [`Grid_Volume`](#grid_volume) | Finds the volume above or below a chosen height from a grid of measured heights. |
| [`Truncated_Prism_Volume`](#truncated_prism_volume) | Finds the volume over a triangular base with a height at each corner. |
| [`Prismoidal_Volume`](#prismoidal_volume) | Finds a solid's volume from slices at its two ends and middle. |
| [`Average_End_Area_Volume`](#average_end_area_volume) | Estimates volume from the areas at two ends. |
| [`Frustum_Volume`](#frustum_volume) | Finds the volume of a pyramid with its tip cut off. |
| [`Cone_Frustum_Volume`](#cone_frustum_volume) | Finds the volume of a cone with its tip cut off. |
| [`Spherical_Cap_Volume`](#spherical_cap_volume) | Finds the volume of a rounded cap cut from a sphere. |
| [`Hip_Valley`](#hip_valley) | Finds the length and direction of a roof join above a right-angle corner. |
| [`Hip_Valley_At_Corner`](#hip_valley_at_corner) | Finds a roof join above a corner that need not be a right angle. |
| [`Roof_Surface_Area`](#roof_surface_area) | Finds how much sloping roof surface covers a horizontal area. |
| [`Gable_End_Area`](#gable_end_area) | Finds the triangular wall area below a roof with two equal slopes. |
| [`Shadow_Angles`](#shadow_angles) | Tells you where the sun is relative to a wall. |
| [`Overhang_Shade`](#overhang_shade) | Finds the part of a window's height shaded by an overhang. |
| [`Overhang_Projection`](#overhang_projection) | Finds how far an overhang must reach to shade a chosen part of a window. |
| [`Fin_Shade`](#fin_shade) | Finds the part of a window's width shaded by a side fin. |
| [`Finite_Overhang_Shade`](#finite_overhang_shade) | Finds the part of a window's area shaded by an overhang with a limited width. |
| [`Arc_From_Chord_Rise`](#arc_from_chord_rise) | Finds the circle size and curved length of an arch from its width and rise. |
| [`Arc_From_Radius_Angle`](#arc_from_radius_angle) | Finds the size of a circular arc when you know its circle radius and angle. |

Not in this language: prismoidal_volume_batch, average_end_area_volume_batch, frustum_volume_batch, cone_frustum_volume_batch, spherical_cap_volume_batch, batch_kernel

The batch functions are in the Rust library only.

Not in this language: Float::from_f64, Float::from_u32, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::hypot, Float::sin, Float::cos, Float::tan, Float::atan, Float::atan2, Float::floor, Float::ceil, Float::to_count, Float::is_nan, Float::is_finite

The Rust number methods are not public functions in Ada. The generic type `Real` does their work.

### Pitch_Angle

**In plain words:** Tells you how steep a roof is as an angle. Use it when you know the height gained over a horizontal distance.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Pitch`:

```ada
function Pitch_Angle (Rise, Run : Real) return T.Result;
```

**Inputs:** `rise` (L), height gained, nonnegative; `run` (L), horizontal reach, positive.

**Result:** Slope angle in radians.

**It fails when:** An input is not finite or is outside its range. The `Failure` value holds the error.

**Method:** Uses the two-input inverse tangent of rise and run.

**Example:**

```ada
R := Pitch.Pitch_Angle (0.0, 1.0);
```

### Pitch_From_Angle

**In plain words:** Converts a roof angle to the height gained for each unit of horizontal distance. Use it when another tool gives you an angle.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Pitch`:

```ada
function Pitch_From_Angle (Angle : Real) return T.Result;
```

**Inputs:** `angle` (radians), slope above horizontal, at least 0 and less than pi/2.

**Result:** Pitch as a ratio with no unit.

**It fails when:** The angle is not finite or is outside its range, or the result overflows. The `Failure` value holds the error.

**Method:** Takes the tangent of the angle.

**Example:**

```ada
R := Pitch.Pitch_From_Angle (0.5);
```

### Slope_Factor

**In plain words:** Tells you how much longer a sloping line is than its horizontal reach. Use it to convert a horizontal length or area to one along the slope.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Pitch`:

```ada
function Slope_Factor (Pitch : Real) return T.Result;
```

**Inputs:** `pitch` (ratio, no unit), rise per unit run, nonnegative.

**Result:** Length multiplier with no unit.

**It fails when:** Pitch is not finite or is negative, or the result overflows. The `Failure` value holds the error.

**Method:** Finds the length of a right triangle with sides one and pitch.

**Example:**

```ada
R := Pitch.Slope_Factor (0.75);
```

### Rafter_Length

**In plain words:** Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. Add any overhang to the reach first. Make your own allowance for the ridge board.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Pitch`:

```ada
function Rafter_Length (Run, Pitch : Real) return T.Result;
```

**Inputs:** `run` (L), horizontal reach, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Length along the rafter (L).

**It fails when:** An input is not finite or is outside its range, or the length overflows. The `Failure` value holds the error.

**Method:** Multiplies the run by the slope factor.

**Example:**

```ada
R := Pitch.Rafter_Length (4.0, 0.75);
```

### Stair_Layout

**In plain words:** Splits a stair height into equal steps. Use it to find the number of steps and the floor space for a straight stair.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Stair`:

```ada
function Stair_Layout (Total_Rise, Max_Riser, Tread : Real) return Layout_Result;
```

**Inputs:** `total_rise` (L), floor-to-floor height, positive; `max_riser` (L), your largest permitted step height, positive; `tread` (L), depth of each tread, positive.

**Result:** `StairLayout`: riser and tread counts; riser height, total horizontal run, nosing-line length and step sum (L); stair angle (radians). There is one fewer tread than risers. The upper floor is the last step.

**It fails when:** An input is not finite or is outside its range, more than 16,777,216 risers are needed, or a result overflows. The `Failure` value holds the error.

**Method:** Rounds the required riser count up, then divides the height equally.

**Example:**

```ada
R := Stair.Stair_Layout (2.8, 0.18, 0.28);
```

### Stair_Check

**In plain words:** Checks a stair step against the limits you supply. Use it to see which of the height, depth and step-sum checks pass.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Stair`:

```ada
function Stair_Check (Riser, Tread : Real; Lim : Limits) return Check_Result;
```

**Inputs:** `riser` (L), step height, positive; `tread` (L), step depth, positive; `limits` (`StairLimits`), your `riser_min`, `riser_max`, `tread_min`, `tread_max`, `step_sum_min` and `step_sum_max` (L), all nonnegative with each minimum at most its maximum.

**Result:** `StairCheck` with `riser_ok`, `tread_ok` and `step_sum_ok` flags. A value on a limit passes.

**It fails when:** An input or limit is not finite or is outside its range, or a minimum exceeds its maximum. A failed comparison returns a false flag, not an error. The `Failure` value holds the error.

**Method:** Compares the riser, tread and step sum with inclusive limits.

**Example:**

```ada
R := Stair.Stair_Check
  (0.17, 0.28,
   (Riser_Min => 0.1, Riser_Max => 0.2, Tread_Min => 0.25,
    Tread_Max => 0.35, Step_Sum_Min => 0.5, Step_Sum_Max => 0.7));
```

### StairCheck::All_Ok

**In plain words:** Tells you whether all three stair checks pass. Use it when you need one answer for the whole step.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Stair`:

```ada
function All_Ok (V : Check) return Boolean;
```

**Inputs:** `self` (`StairCheck`), the three flags to combine; no unit or numeric range.

**Result:** True if all three flags are true; otherwise false.

**It fails when:** Never; every combination of flags is valid. The `Failure` value holds the error.

**Method:** Joins the three flags with logical AND.

**Example:**

```ada
Good := Stair.All_Ok (R.Value);
```

### Spiral_Stair_Layout

**In plain words:** Splits a turning stair into equal steps. Use it to find tread sizes along the path where a person walks.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Stair`:

```ada
function Spiral_Stair_Layout (Total_Rise, Max_Riser, Turn, Walkline_Radius : Real) return Spiral_Result;
```

**Inputs:** `total_rise` (L), total height, positive; `max_riser` (L), largest step height, positive; `turn` (radians), total rotation, positive with no upper bound; `walkline_radius` (L), distance from the centre to the walking path, positive.

**Result:** `SpiralStairLayout`: riser and tread counts; riser height (L); tread angle (radians); tread length along the walkline (L); walkline slope angle (radians); height gained per full turn (L).

**It fails when:** An input is not finite or positive, the count exceeds 16,777,216 risers, only one riser is needed, or a result overflows. The `Failure` value holds the error.

**Method:** Divides the height into equal risers and the turn among the treads.

**Example:**

```ada
R := Stair.Spiral_Stair_Layout (2.8, 0.18, 6.0, 0.6);
```

### Ramp_Layout

**In plain words:** Splits a ramp into equal sloping runs with level landings between them. Use it to find how much horizontal space the ramp needs.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Ramp`:

```ada
function Ramp_Layout (Total_Rise, Max_Slope, Max_Run_Rise, Landing : Real) return Layout_Result;
```

**Inputs:** `total_rise` (L), total height, positive; `max_slope` (ratio, no unit), your largest slope, positive; `max_run_rise` (L), your largest height gain per run, positive; `landing` (L), length of each intermediate landing, nonnegative.

**Result:** `RampLayout`: run count; rise, horizontal length and sloping length per run (L); total horizontal length including intermediate landings (L); slope angle (radians). End landings are not included.

**It fails when:** An input is not finite or is outside its range, more than 16,777,216 runs are needed, or a result overflows. The `Failure` value holds the error.

**Method:** Rounds the run count up and divides the rise equally at the supplied slope.

**Example:**

```ada
R := Ramp.Ramp_Layout (0.6, 0.1, 0.3, 1.5);
```

### Ramp_Check

**In plain words:** Checks a ramp run against the slope and height limits you supply. Use it to see which limit a proposed run meets.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Ramp`:

```ada
function Ramp_Check (Rise, Run, Max_Slope, Max_Run_Rise : Real) return Check_Result;
```

**Inputs:** `rise` (L), run height gain, positive; `run` (L), horizontal distance, positive; `max_slope` (ratio, no unit), your largest slope, positive; `max_run_rise` (L), your largest run height gain, positive.

**Result:** `RampCheck` with `slope_ok` and `rise_ok` flags. A value on a limit passes.

**It fails when:** An input is not finite or positive. A failed comparison returns a false flag, not an error. The `Failure` value holds the error.

**Method:** Compares rise divided by run and rise with the supplied upper limits.

**Example:**

```ada
R := Ramp.Ramp_Check (0.1, 1.0, 0.1, 0.3);
```

### RampCheck::All_Ok

**In plain words:** Tells you whether both ramp checks pass. Use it when you need one answer for a ramp run.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Ramp`:

```ada
function All_Ok (V : T.Ramp_Check) return Boolean;
```

**Inputs:** `self` (`RampCheck`), the two flags to combine; no unit or numeric range.

**Result:** True if both flags are true; otherwise false.

**It fails when:** Never; every combination of flags is valid. The `Failure` value holds the error.

**Method:** Joins the two flags with logical AND.

**Example:**

```ada
Good := Ramp.All_Ok (R.Value);
```

### Curved_Ramp_Slopes

**In plain words:** Tells you how steep a curved ramp is at its inner edge, centre and outer edge. Use it because the shorter inner path is steeper than the outer path.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Ramp`:

```ada
function Curved_Ramp_Slopes (Rise, Turn, Centre_Radius, Width : Real) return Curved_Result;
```

**Inputs:** `rise` (L), height gain, positive; `turn` (radians), rotation along the ramp, positive with no upper bound; `centre_radius` (L), radius of the centre path, positive; `width` (L), ramp width, positive and less than twice the centre radius.

**Result:** `CurvedRampSlopes`: `inner`, `centre` and `outer` slopes (ratios, no unit), and sloping `centre_length` (L).

**It fails when:** An input is not finite or is outside its range, or a result overflows. The `Failure` value holds the error.

**Method:** Divides rise by each horizontal arc length and finds the sloping centre length.

**Example:**

```ada
R := Ramp.Curved_Ramp_Slopes (0.3, 3.0, 2.0, 1.0);
```

### Resultant_Slope

**In plain words:** Combines steepness along a path with steepness across it. Use it to find the greatest slope on that surface.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Ramp`:

```ada
function Resultant_Slope (Running, Cross : Real) return T.Result;
```

**Inputs:** `running` (ratio, no unit), slope along the path; `cross` (ratio, no unit), slope across it; both finite, with either sign allowed.

**Result:** Nonnegative combined slope (ratio, no unit).

**It fails when:** An input is not finite or the result overflows. The `Failure` value holds the error.

**Method:** Finds the length of a right triangle whose sides are the two slopes.

**Example:**

```ada
R := Ramp.Resultant_Slope (0.05, 0.02);
```

### Polygon_Props

**In plain words:** Finds the area, edge length and balance point of a flat shape with straight sides. Use it for a floor outline or a site boundary.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Polygon`:

```ada
function Polygon_Props (Points : Vertices) return Props_Result;
```

**Inputs:** `vertices` (pairs of x and y coordinates, L), at least three finite points in boundary order, with nonzero area. Either direction is allowed. Edges must not cross; the function does not check crossings.

**Result:** `PolygonProps`: positive `area` and `signed_area` (L²), `perimeter` (L), and centroid coordinates `cx`, `cy` (L). Counterclockwise order gives positive signed area.

**It fails when:** There are fewer than three points, a coordinate is not finite, the calculated area is zero, or a result is not finite. The `Failure` value holds the error.

**Method:** Adds edge contributions relative to the first vertex using the shoelace method.

**Example:**

```ada
Square : constant Polygon.Vertices :=
  [(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0)];
R := Polygon.Polygon_Props (Square);
```

### Polygon_Volume_Under_Plane

**In plain words:** Finds how much space lies between a flat base shape and a sloping surface. Use it for a height that changes steadily across a site. Parts below zero height subtract from the volume.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Polygon`:

```ada
function Polygon_Volume_Under_Plane (Points : Vertices; Z0, Gx, Gy : Real) return T.Result;
```

**Inputs:** `vertices` (coordinate pairs, L), the same range as `polygon_props`; `z0` (L), surface height at the coordinate origin; `gx`, `gy` (ratios, no unit), height changes per unit x and y distance; these three values must be finite and may have either sign.

**Result:** Signed volume (L³).

**It fails when:** The boundary has fewer than three points, nonfinite coordinates or zero calculated area, another input is not finite, or the volume is not finite. Crossings are not checked. The `Failure` value holds the error.

**Method:** Multiplies the polygon area by the plane height at its centroid.

**Example:**

```ada
R := Polygon.Polygon_Volume_Under_Plane (Square, 1.0, 0.0, 0.0);
```

### Polygon_With_Holes_Props

**In plain words:** Finds the usable area and balance point of a flat shape with openings. Use it for a floor with spaces to leave out. The edge length includes the edges of the openings.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Polygon`:

```ada
function Polygon_With_Holes_Props (Outer : Vertices; Holes : Ring_List) return Props_Result;
```

**Inputs:** `outer` (coordinate pairs, L), the outer boundary; `holes` (list of boundaries, coordinate pairs, L), possibly empty. Each boundary needs at least three finite points and nonzero area, in either direction. The remaining area must be positive. Supply holes inside the outer boundary with no overlap or crossing; containment and intersections are not checked.

**Result:** `PolygonProps`: net area and signed area (L²), total boundary perimeter (L), and net centroid coordinates (L). Signed area follows the outer boundary direction.

**It fails when:** A boundary has too few points, a coordinate is not finite, a boundary has zero area, the net area is not positive, or a checked calculation is not finite. The `Failure` value holds the error.

**Method:** Subtracts hole areas and their area-weighted centre positions from the outer shape.

**Example:**

```ada
Hole : aliased constant Polygon.Vertices :=
  [(1.0, 1.0), (2.0, 1.0), (2.0, 2.0), (1.0, 2.0)];
R := Polygon.Polygon_With_Holes_Props (Square, [Hole'Access]);
```

### Polygon_Clip_Half_Plane

**In plain words:** Keeps the part of a polygon on the left of a line.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Polygon_Tools`, made with the `Polygon` package of the same `Real`:

```ada
function Polygon_Clip_Half_Plane
  (Points : P.Vertices; Line_Start, Line_End : P.Vertex) return Ring_Result;
```

**Inputs:** `vertices` (pairs of x and y coordinates, L), a simple ring of at least three finite points with no closing duplicate, no collinear neighbours and no crossing or touching edges, in either direction; `line_start` and `line_end` (L), two different finite points.

**Result:** `Ring_Result`: `Ring` holds the retained vertices in the order of the input (L) and `Count` is their number. A shape that only touches the line gives `Count` 0 and `Kind` `None`.

**It fails when:** The ring or a line point is not valid, the two line points are equal, or a calculation is not finite (`Kind` is `Geometry` and `Failure` holds the error). A cut with several pieces gives `Kind` `Disconnected`. The result has no buffer to fill, so there is no buffer error.

**Method:** Finds the signed distance of each point from the line and adds a point where an edge changes side.

**Example:**

```ada
Triangle : constant Polygon.Vertices := [(0.0, 0.0), (2.0, 0.0), (0.0, 2.0)];
R := Tools.Polygon_Clip_Half_Plane (Triangle, (3.0, 0.0), (3.0, 1.0));
```

`R.Kind` is `None` and `R.Count` is 3.

### Polygon_Clip_Convex

**In plain words:** Keeps the part of a polygon inside a convex polygon.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Polygon_Tools`, made with the `Polygon` package of the same `Real`:

```ada
function Polygon_Clip_Convex (Points, Clip : P.Vertices) return Ring_Result;
```

**Inputs:** `vertices` and `clip` (pairs of x and y coordinates, L), both valid rings as for `Polygon_Clip_Half_Plane`; `clip` must be strictly convex, in either direction.

**Result:** `Ring_Result`: the part of `vertices` inside `clip` (L), with `Count` vertices. `Count` is 0 for an empty or boundary-only overlap.

**It fails when:** A ring is not valid, `clip` is not strictly convex (`Failure` names `clip`), a calculation is not finite, or a cut has several pieces (`Kind` `Disconnected`). The result has no buffer to fill, so there is no buffer error.

**Method:** Cuts the shape once for each clip edge with the half-plane cut.

**Example:**

```ada
Triangle : constant Polygon.Vertices := [(0.0, 0.0), (2.0, 0.0), (0.0, 2.0)];
R := Tools.Polygon_Clip_Convex (Triangle, Triangle);
```

`R.Kind` is `None` and `R.Count` is 3.

### Polygon_Offset

**In plain words:** Grows or shrinks a polygon by a distance, with sharp corners cut at a limit.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Polygon_Tools`, made with the `Polygon` package of the same `Real`:

```ada
function Polygon_Offset
  (Points : P.Vertices; Distance, Miter_Limit : Real) return Ring_Result;
```

**Inputs:** `vertices` (L), a valid ring as for `Polygon_Clip_Half_Plane`; `distance` (L), positive to grow and negative to shrink; `miter_limit` (no unit), finite and at least 1.

**Result:** `Ring_Result`: the offset ring (L) with the same direction. Each corner gives one vertex, or two where it is cut by a bevel, so `Count` is between n and 2n.

**It fails when:** An input is not valid or a calculation is not finite (`Kind` `Geometry`); the shape vanishes (`Kind` `Vanished`); the new ring crosses or touches itself or splits (`Kind` `Self_Intersecting`). The result has no buffer to fill, so there is no buffer error.

**Method:** Shifts each edge line by the distance and meets neighbours at the mitre tip, or at a bevel past the limit.

**Example:**

```ada
Square : constant Polygon.Vertices :=
  [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
R := Tools.Polygon_Offset (Square, -1.0, 2.0);
```

`R.Kind` is `None`, `R.Count` is 4 and `R.Ring (1)` is (1.0, 1.0).

### Polygon_Triangulate

**In plain words:** Splits a polygon into triangles using its existing corners.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Polygon_Tools`, made with the `Polygon` package of the same `Real`:

```ada
function Polygon_Triangulate (Points : P.Vertices) return Triangle_Result;
```

**Inputs:** `vertices` (L), a valid ring as for `Polygon_Clip_Half_Plane`.

**Result:** `Triangle_Result`: `Count` is n - 2 and `Items` holds the triangles, each as three positions in `vertices`, counted from 1.

**It fails when:** The ring is not valid or a calculation is not finite (`Kind` `Geometry`, `Failure` holds the error). The result has no buffer to fill, so there is no buffer error.

**Method:** Cuts off ears one at a time.

**Example:**

```ada
Triangle : constant Polygon.Vertices := [(0.0, 0.0), (2.0, 0.0), (0.0, 2.0)];
R := Tools.Polygon_Triangulate (Triangle);
```

`R.Count` is 1 and `R.Items (1)` is (1, 2, 3).

### Grid_Volume

**In plain words:** Finds the volume above or below a chosen height from a grid of measured heights. Use it when site measurements are spaced equally in rows and columns. Heights below the chosen height subtract from the volume.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Volume`:

```ada
function Grid_Volume (Heights : F.Reals; Columns : Natural; Dx, Dy, Datum : Real) return T.Result;
```

**Inputs:** `heights` (L), finite grid heights listed row by row; `columns` (count), at least 2, with an exact number of complete rows and at least 2 rows; `dx`, `dy` (L), positive column and row spacing; `datum` (L), finite reference height of either sign.

**Result:** Signed volume (L³).

**It fails when:** Heights or datum are not finite, the grid shape is invalid, spacing is not finite or positive, or the volume is not finite. The `Failure` value holds the error.

**Method:** Adds each cell area times the mean of its four corner heights above the datum.

**Example:**

```ada
R := Volume.Grid_Volume
  ([1.0, 1.0, 1.0, 2.0, 2.0, 2.0], 3, 1.0, 1.0, 0.0);
```

### Truncated_Prism_Volume

**In plain words:** Finds the volume over a triangular base with a height at each corner. Use it when a site surface is split into triangles. Negative heights subtract from the volume.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Volume`:

```ada
function Truncated_Prism_Volume (Vertices : Triangle; Heights : Vertex_Heights) return T.Result;
```

**Inputs:** `vertices` (exactly three x and y pairs, L), finite points forming a nonzero-area triangle; `heights` (exactly three values, L), finite heights at the corresponding corners, with either sign allowed.

**Result:** Signed volume (L³).

**It fails when:** A coordinate or height is not finite, the calculated triangle area is zero or NaN, or the volume is not finite. The `Failure` value holds the error.

**Method:** Multiplies the triangle area by the mean of its three corner heights.

**Example:**

```ada
R := Volume.Truncated_Prism_Volume
  (((0.0, 0.0), (1.0, 0.0), (0.0, 1.0)), (1.0, 2.0, 3.0));
```

### Prismoidal_Volume

**In plain words:** Finds a solid's volume from slices at its two ends and middle. Use it when the middle size helps describe a changing shape.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Volume`:

```ada
function Prismoidal_Volume (A1, Am, A2, Length : Real) return T.Result;
```

**Inputs:** `a1`, `am`, `a2` (L²), first-end, middle and second-end cross-section areas, nonnegative; `length` (L), distance between ends, positive.

**Result:** Volume (L³), exact for a prismoid.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite. The `Failure` value holds the error.

**Method:** Uses the prismoidal weighted average of the end and middle areas.

**Example:**

```ada
R := Volume.Prismoidal_Volume (10.0, 12.0, 14.0, 6.0);
```

### Average_End_Area_Volume

**In plain words:** Estimates volume from the areas at two ends. Use it when you have end measurements but no middle measurement.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Volume`:

```ada
function Average_End_Area_Volume (A1, A2, Length : Real) return T.Result;
```

**Inputs:** `a1`, `a2` (L²), end cross-section areas, nonnegative; `length` (L), distance between ends, positive.

**Result:** Volume (L³), exact when cross-section area changes at a constant rate along the length.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite. The `Failure` value holds the error.

**Method:** Multiplies the mean of the end areas by the length.

**Example:**

```ada
R := Volume.Average_End_Area_Volume (10.0, 14.0, 6.0);
```

### Frustum_Volume

**In plain words:** Finds the volume of a pyramid with its tip cut off. Use it when the two parallel ends have the same shape at different sizes. One end may be a point.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Volume`:

```ada
function Frustum_Volume (A1, A2, Height : Real) return T.Result;
```

**Inputs:** `a1`, `a2` (L²), areas of the similar parallel ends, nonnegative; `height` (L), perpendicular distance between ends, positive.

**Result:** Volume (L³).

**It fails when:** An input is not finite or is outside its range, or the volume is not finite. The `Failure` value holds the error.

**Method:** Uses the pyramid-frustum formula with the geometric mean of the end areas.

**Example:**

```ada
R := Volume.Frustum_Volume (4.0, 9.0, 3.0);
```

### Cone_Frustum_Volume

**In plain words:** Finds the volume of a cone with its tip cut off. Use it for a solid with two circular parallel ends. One end may be a point.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Volume`:

```ada
function Cone_Frustum_Volume (R1, R2, Height : Real) return T.Result;
```

**Inputs:** `r1`, `r2` (L), end radii, nonnegative; `height` (L), perpendicular distance between ends, positive.

**Result:** Volume (L³).

**It fails when:** An input is not finite or is outside its range, or the volume is not finite. The `Failure` value holds the error.

**Method:** Uses the circular cone-frustum formula.

**Example:**

```ada
R := Volume.Cone_Frustum_Volume (1.0, 2.0, 3.0);
```

### Spherical_Cap_Volume

**In plain words:** Finds the volume of a rounded cap cut from a sphere. Use it when you know the sphere size and the cap height.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Volume`:

```ada
function Spherical_Cap_Volume (Radius, Height : Real) return T.Result;
```

**Inputs:** `radius` (L), sphere radius, positive; `height` (L), distance from the cut plane to the cap top, from 0 through twice the radius, inclusive.

**Result:** Volume (L³); zero height gives zero volume.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite. The `Failure` value holds the error.

**Method:** Uses the spherical-cap formula.

**Example:**

```ada
R := Volume.Spherical_Cap_Volume (2.0, 1.0);
```

### Hip_Valley

**In plain words:** Finds the length and direction of a roof join above a right-angle corner. Use it for a hip or valley where two roof slopes meet.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Roof`:

```ada
function Hip_Valley (Rise, Pitch_A, Pitch_B : Real) return Hip_Result;
```

**Inputs:** `rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), the two roof pitches, positive.

**Result:** `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

**It fails when:** An input is not finite or positive, or a result is not finite. The `Failure` value holds the error.

**Method:** Finds the intersection of two roof planes above a right-angle plan corner.

**Example:**

```ada
R := Roof.Hip_Valley (3.0, 1.0, 1.0);
```

### Hip_Valley_At_Corner

**In plain words:** Finds a roof join above a corner that need not be a right angle. Use it for a hip or valley above an angled building corner.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Roof`:

```ada
function Hip_Valley_At_Corner (Rise, Pitch_A, Pitch_B, Corner : Real) return Hip_Result;
```

**Inputs:** `rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), roof pitches, positive; `corner` (radians), interior plan corner angle, greater than 0 and less than pi.

**Result:** `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

**It fails when:** An input is not finite or is outside its range, or a checked calculation is not finite. The `Failure` value holds the error.

**Method:** Solves the roof-plane intersection at the supplied corner angle.

**Example:**

```ada
R := Roof.Hip_Valley_At_Corner (3.0, 1.0, 1.0, 1.5);
```

### Roof_Surface_Area

**In plain words:** Finds how much sloping roof surface covers a horizontal area. Use it to estimate the area of roofing material for one roof plane.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Roof`:

```ada
function Roof_Surface_Area (Plan_Area, Pitch : Real) return T.Result;
```

**Inputs:** `plan_area` (L²), area seen from above, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Sloping surface area (L²).

**It fails when:** An input is not finite or is outside its range, or the area is not finite. The `Failure` value holds the error.

**Method:** Multiplies plan area by the slope factor.

**Example:**

```ada
R := Roof.Roof_Surface_Area (40.0, 0.75);
```

### Gable_End_Area

**In plain words:** Finds the triangular wall area below a roof with two equal slopes. Use it when you know the full roof width and steepness.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Roof`:

```ada
function Gable_End_Area (Span, Pitch : Real) return T.Result;
```

**Inputs:** `span` (L), full width between the roof supports, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Gable triangle area (L²).

**It fails when:** An input is not finite or is outside its range, or the area is not finite. The `Failure` value holds the error.

**Method:** Uses the triangle area with the rise implied by half the span.

**Example:**

```ada
R := Roof.Gable_End_Area (8.0, 0.5);
```

### Shadow_Angles

**In plain words:** Tells you where the sun is relative to a wall. Use it before working out the shade from an overhang or fin. You supply the sun position.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Shade`:

```ada
function Shadow_Angles (Altitude, Azimuth, Wall_Azimuth : Real) return Angles_Result;
```

**Inputs:** `altitude` (radians), sun angle above the horizon, from -pi/2 through pi/2; `azimuth` (radians), sun direction, from -TAU through TAU; `wall_azimuth` (radians), outward wall-normal direction in the same convention, from -TAU through TAU; all endpoints are included.

**Result:** `ShadowAngles`: horizontal angle in (-pi, pi] and vertical angle (radians), plus `facing`, true when the sun is above the horizon and in front of the wall. Check the flag before using shade functions.

**It fails when:** An input is not finite or is outside its range, or a result is not finite. The `Failure` value holds the error.

**Method:** Wraps the direction difference and projects the sun direction onto the wall's vertical plane.

**Example:**

```ada
R := Shade.Shadow_Angles (0.7, 0.3, 0.0);
```

### Overhang_Shade

**In plain words:** Finds the part of a window's height shaded by an overhang. Use it when the overhang extends far enough on both sides that its ends do not affect the shade.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Shade`:

```ada
function Overhang_Shade (Projection, Gap, Height, Vertical_Angle : Real) return T.Result;
```

**Inputs:** `projection` (L), reach out from the wall, positive; `gap` (L), vertical distance above the window, nonnegative; `height` (L), window height, positive; `vertical_angle` (radians), vertical shadow angle, at least 0 and less than pi/2.

**Result:** Shaded height fraction, from 0 through 1, with no unit.

**It fails when:** An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows. The `Failure` value holds the error.

**Method:** Projects the overhang shadow down the wall and limits the covered height to the window.

**Example:**

```ada
R := Shade.Overhang_Shade (0.5, 0.1, 1.2, 0.8);
```

### Overhang_Projection

**In plain words:** Finds how far an overhang must reach to shade a chosen part of a window. Use it when you have a shade target for a given sun direction.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Shade`:

```ada
function Overhang_Projection (Gap, Height, Vertical_Angle, Fraction : Real) return T.Result;
```

**Inputs:** `gap` (L), vertical distance above the window, nonnegative; `height` (L), window height, positive; `vertical_angle` (radians), vertical shadow angle, greater than 0 and less than pi/2; `fraction` (no unit), wanted shaded height fraction, from 0 through 1, inclusive.

**Result:** Required projection (L) for an overhang whose side ends do not affect shade.

**It fails when:** An input is not finite or is outside its range, or the projection is not finite. The `Failure` value holds the error.

**Method:** Divides the required shadow drop by the tangent of the vertical shadow angle.

**Example:**

```ada
R := Shade.Overhang_Projection (0.1, 1.2, 0.8, 0.5);
```

### Fin_Shade

**In plain words:** Finds the part of a window's width shaded by a side fin. Use it for a fin on the sun side that is tall enough for its top and bottom ends to have no effect.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Shade`:

```ada
function Fin_Shade (Projection, Gap, Width, Horizontal_Angle : Real) return T.Result;
```

**Inputs:** `projection` (L), reach out from the wall, positive; `gap` (L), horizontal distance beside the window, nonnegative; `width` (L), window width, positive; `horizontal_angle` (radians), horizontal shadow angle, greater than -pi/2 and less than pi/2.

**Result:** Shaded width fraction, from 0 through 1, with no unit.

**It fails when:** An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows. The `Failure` value holds the error.

**Method:** Projects the fin shadow across the wall and limits the covered width to the window.

**Example:**

```ada
R := Shade.Fin_Shade (0.4, 0.0, 1.0, 0.5);
```

### Finite_Overhang_Shade

**In plain words:** Finds the part of a window's area shaded by an overhang with a limited width. Use it when sunlight can pass around either end of the overhang.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Shade`:

```ada
function Finite_Overhang_Shade (Overhang : T.Finite_Overhang; Width, Height, Vertical_Angle, Horizontal_Angle : Real) return T.Result;
```

**Inputs:** `overhang` (`FiniteOverhang`): `projection` (L), positive reach from the wall; `gap` (L), nonnegative height above the window; `left`, `right` (L), nonnegative extensions past the window edges. `width`, `height` (L), window sizes, positive; `vertical_angle` (radians), at least 0 and less than pi/2; `horizontal_angle` (radians), greater than -pi/2 and less than pi/2. Positive horizontal angles use the right extension; negative angles use the left.

**Result:** Shaded window area fraction, from 0 through 1, with no unit.

**It fails when:** An input or overhang field is not finite or is outside its range, or a checked calculation is not finite. The `Failure` value holds the error.

**Method:** Integrates the clipped shadow height across the window width.

**Example:**

```ada
R := Shade.Finite_Overhang_Shade
  ((Projection => 0.5, Gap => 0.1, Left => 0.2, Right => 0.2),
   1.0, 1.2, 0.8, 0.2);
```

### Arc_From_Chord_Rise

**In plain words:** Finds the circle size and curved length of an arch from its width and rise. Use it when you can measure the straight distance between the ends and the greatest height above that line.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Arc`:

```ada
function Arc_From_Chord_Rise (Chord, Rise : Real) return Segment_Result;
```

**Inputs:** `chord` (L), straight distance between arc ends, positive; `rise` (L), greatest distance from chord to arc, positive. Rise may exceed half the chord for an arc larger than a semicircle.

**Result:** `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

**It fails when:** An input is not finite or positive, or a result is not finite. The `Failure` value holds the error.

**Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

**Example:**

```ada
R := Arc.Arc_From_Chord_Rise (6.0, 1.0);
```

### Arc_From_Radius_Angle

**In plain words:** Finds the size of a circular arc when you know its circle radius and angle. Use it to find the curved length or the area between the arc and its straight chord.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Arc`:

```ada
function Arc_From_Radius_Angle (Radius, Angle : Real) return Segment_Result;
```

**Inputs:** `radius` (L), circle radius, positive; `angle` (radians), central angle, greater than 0 and less than TAU.

**Result:** `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

**It fails when:** An input is not finite or is outside its range, or a result is not finite. The `Failure` value holds the error.

**Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

**Example:**

```ada
R := Arc.Arc_From_Radius_Angle (5.0, 1.0);
```

### Segment_Series

**In plain words:** A helper of the arc functions. It finds the small difference between an angle and its sine.

**Ada call:** in the generic package `Ricemath_Arch_Geom.Arc`:

```ada
function Segment_Series (A : Real) return Real;
```

**Inputs:** `A` in radians.

**Result:** The value of a minus the sine of a, by a short power series.

**It fails when:** It never fails.

**Example:**

```ada
X := Arc.Segment_Series (0.1);
```

## Winders, headroom, landings, framing and window shading

Instantiate `Ricemath_Arch_Geom.Expansion (Long_Float)` as `Expansion`.
`R` has the result type of the call. For framing use `Rafter_Groups (0 .. 2)`;
for the grid example use `Areas (0 .. 0)`. These examples are checked in the Ada tests.
Record results have `Ok`, `Value` and `Failure` as above.
Buffer calls return `Buffer_Result`: check `Failure.Kind`, then `Too_Small`.
A short array sets `Needed` and writes nothing. Successful calls set `Written`;
the grid also sets `Total`. Other failures may leave partial output.

### Winder_Tread

```ada
R := Expansion.Winder_Tread (1.5707963267948966, 1.0, 3.0, 1.5);
```

Widths 2, 5, 8; area 15.

**In plain words:** Gives the width of a wedge-shaped winder tread at its narrow end, at the walking line and at its wide end. Use it to compare tread widths with limits that you choose.

**Inputs:** `angle` (radians), turn of the tread, above 0 and below PI; `inner_distance` (L), pivot to narrow end, not negative; `stair_width` (L), narrow end to wide end, positive; `walkline_distance` (L), narrow end to walking line, from 0 to `stair_width`.

**Result:** `WinderTread`: narrow, walkline and wide widths (L); tread area (L squared).

**It fails when:** An input is not finite or is outside its range, or a result overflows.

**Method:** The width at a distance d from the pivot is 2 d tan(angle / 2).




### Flight_Clear_Height

```ada
R := Expansion.Flight_Clear_Height (3.0, 4.0, 2.0, 5.0);
```

Vertical 3.5; normal 2.8.

**In plain words:** Gives the clear height between the nosing line of a straight flight and an opening or flight above.

**Inputs:** `total_rise` (L), positive; `total_run` (L), positive; `opening_start` (L), distance from the first riser to the opening edge, from 0 to `total_run`; `opening_height` (L), height of the edge above the lower floor, positive.

**Result:** `FlightClearance`: clear height straight up (L), and square to the nosing line (L).

**It fails when:** An input is not finite or is outside its range, or a result overflows.

**Method:** Height of the edge minus the height of the nosing line at that distance.




### Winder_Clear_Height

```ada
R := Expansion.Winder_Clear_Height (1.5, 1.0, 0.75, 4.0);
```

Clear height 3.5.

**In plain words:** Gives the clear height straight up under an opening above a winder flight.

**Inputs:** `turn` (radians), positive; `winder_rise` (L), positive; `opening_angle` (radians), from 0 to `turn`; `opening_height` (L), positive.

**Result:** Clear height (L).

**It fails when:** An input is not finite or is outside its range, or the result overflows.

**Method:** Nosing height is taken as proportional to the turn angle.




### Headroom_Opening_Start

```ada
R := Expansion.Headroom_Opening_Start (3.0, 4.0, 5.0, 3.5);
```

Opening start 2.

**In plain words:** Gives the smallest distance from the first riser at which an opening edge keeps the clear height that you need.

**Inputs:** `total_rise` (L), `total_run` (L), `opening_height` (L) and `min_clear` (L), all positive; `min_clear` not above `opening_height`.

**Result:** Distance (L). It can exceed `total_run`.

**It fails when:** An input is not finite or is outside its range, or the result overflows.

**Method:** Solves the clear-height line for the distance.




### Stair_Landings

```ada
R := Expansion.Stair_Landings (3.0, 0.25, 1.5, 0.25, 1.0);
```

12 risers; 2 flights; 1 landing; total run 3.5.

**In plain words:** Splits a tall stair into equal risers and into flights with landings between them.

**Inputs:** `total_rise` (L), `max_riser` (L), `max_flight_rise` (L) and `tread_depth` (L), positive; `landing_depth` (L), not negative.

**Result:** `LandingLayout`: counts of risers, flights, landings, risers of the longest and the shortest flight; riser height (L); height of the first landing (L); total horizontal length (L).

**It fails when:** An input is not finite or is outside its range, a count exceeds 16,777,216, there are more flights than risers, or a result overflows.

**Method:** Rounds both counts up; each landing takes the place of the last tread of a flight.




### Rafter_Cuts

```ada
R := Expansion.Rafter_Cuts (1.0, 1.0);
```

Backing 0.523599 and 0.523599; side cuts 0.955317 and 0.955317 radians.

**In plain words:** Finds the backing angle and side-cut angles of a hip or valley rafter at a right-angle corner. Use it to set saw cuts for the two roof pitches.


**Inputs:** `pitch_a`, `pitch_b` (rise over run, no unit), each finite and greater than 0.

**Result:** `RafterCuts`: backing angles and side-cut angles for both roof planes (radians).

**It fails when:** A pitch is not finite or not greater than 0, or a result is not finite.

**Method:** Measures the angles between the plane normals and the hip line direction.


### Hip_Roof_Framing

```ada
Expansion.Hip_Roof_Framing (10.0, 6.0, 0.75, 2.0, Groups, R);
```

3 groups; first group has count 4 and length 3.75.

**In plain words:** Lists the common, hip and jack rafters of a rectangular hip roof with their counts and lengths. You give a buffer for the list.


**Inputs:** `length`, `width` (L), plan size with width not above length; `pitch` (rise over run), positive; `spacing` (L), rafter spacing, positive; `out`, a buffer of rafter groups.

**Result:** The number of groups written. Each group has a kind, a count and a length (L).

**It fails when:** An input is not valid, too many spacings fit, or a result overflows. When the buffer is too small, the error holds the needed length.

**Method:** Places rafters at each spacing and takes each length from the plan run and the rise.


### Overhang_Fins_Shade

```ada
R := Expansion.Overhang_Fins_Shade
  ((1.0, 0.0, 0.0, 0.0), 0.5, 2.0, 3.0, 0.0, 0.7853981633974483);
```

Shaded fraction 0.25.

**In plain words:** Finds the part of a window's area shaded by an overhang with side fins. Use it when fins stand at the window sides as well as the overhang above. With no fins the result equals the overhang alone.


**Inputs:** `overhang` (`FiniteOverhang`), as for the finite overhang; `fin_projection` (L), fin depth, not negative; `width`, `height` (L), window sizes, positive; `vertical_angle` (radians), at least 0 and less than pi/2; `horizontal_angle` (radians), greater than -pi/2 and less than pi/2.

**Result:** Shaded window area fraction, from 0 through 1, with no unit.

**It fails when:** An input is not finite or is outside its range, or a result overflows.

**Method:** Takes the exact union of the overhang shadow and the fin shadow on the window plane.


### Window_Grid_Shade

```ada
Expansion.Window_Grid_Shade
  ((1.0, 0.0, 0.0, 0.0), 0.5, (2.0, 3.0, 0.0, 0.0, 1, 1),
   0.0, 0.7853981633974483, Cells, R);
```

One shaded area 1.5; total 1.5.

**In plain words:** Finds the shaded area of a grid of equal windows under one overhang with fins. You give a buffer that receives the shaded area of each window.


**Inputs:** `overhang` (`FiniteOverhang`); `fin_projection` (L), not negative; `grid` (`WindowGrid`): window size, spacings and the number of columns and rows; `vertical_angle`, `horizontal_angle` (radians), as for `overhang_fins_shade`; `out`, a buffer with one slot per window.

**Result:** Total shaded area (L squared). Each slot of `out` holds the shaded area of one window.

**It fails when:** An input is outside its range, the buffer is too small (the error holds the needed length and nothing is written), or a result overflows.

**Method:** Moves the window across the grid and sums the shaded area of each window.


## Numbers with an uncertainty

The plain call is unchanged. This is the plain call:

```ada
Slope : constant P.T.Result := P.Slope_Factor (0.5);
```

The same name also takes a measured number: a value and a standard deviation. It gives an `Output`
with the value, the standard deviation, the gradient and a note:

```ada
Out_1 : constant P.U.Output := P.Slope_Factor ((Value => 0.5, Std_Dev => 0.01));
--  P.U.Value (Out_1), P.U.Std_Dev (Out_1), P.U.Gradient (Out_1)
--  P.U.Image (P.U.Note_Of (Out_1)) is "none" or "near_limit: pitch"
```

- The plain literal call and the measured call do not clash. A literal is never a measured record.
- The value of the measured result has the same bits as the plain result.
- Give inputs in the plain argument order. Add a correlation matrix as the last argument. The default is the identity (independent inputs).
- A note `near_limit: <input>` means that two standard deviations reach a limit of that input. The call still succeeds.
- Reading the value of an unavailable output raises `P.U.Unavailable_Error`.
- A negative, infinite or NaN standard deviation gives an error that names `std_dev`.

Measured overloads exist for `Pitch_Angle`, `Pitch_From_Angle`, `Slope_Factor`, `Rafter_Length`, `Average_End_Area_Volume`, `Frustum_Volume`, `Cone_Frustum_Volume`, `Gable_End_Area`, `Resultant_Slope`, `Overhang_Shade`, `Overhang_Projection`, `Fin_Shade`, `Rafter_Cuts`, `Arc_From_Chord_Rise`, `Arc_From_Radius_Angle` and `Truncated_Prism_Volume` (nine measured inputs). The other functions with an uncertainty form in the C header follow in later changes; `tools/check_ada_uncertain_coverage.py` in the gate names each one that is still missing. A slope that is not finite for an input with a standard deviation above zero gives an unavailable output.

### Uncertainty examples

A plain call and a measured call of the same function. The plain call has no standard deviation:

```ada
Plain : constant P.T.Result := P.Resultant_Slope (0.04, 0.03);   --  plain call
Meas  : constant P.U.Output := P.Resultant_Slope
  ((Value => 0.04, Std_Dev => 0.001), (Value => 0.03, Std_Dev => 0.001));
--  measured call: P.U.Value (Meas) has the bits of the plain value; P.U.Std_Dev (Meas) is the result
```

The measured forms are `Pitch_Angle`, `Pitch_From_Angle`, `Slope_Factor`, `Rafter_Length`,
`Roof_Surface_Area`, `Gable_End_Area`, `Prismoidal_Volume`, `Average_End_Area_Volume`, `Frustum_Volume`,
`Cone_Frustum_Volume`, `Spherical_Cap_Volume`, `Truncated_Prism_Volume`, `Resultant_Slope`,
`Overhang_Shade`, `Overhang_Projection`, `Fin_Shade`, `Rafter_Cuts`, `Arc_From_Chord_Rise` and
`Arc_From_Radius_Angle`. The two arc forms return a `Measured_Segment` with one `U.Output` for each of the six fields.
`Rafter_Cuts` is in `Expansion` and returns one `U.Output` for each of its four angles.
`Finite_Overhang_Shade` (in `Shade`) and `Overhang_Fins_Shade` (in `Expansion`) take a `Measured_Overhang` (projection, gap, left, right) and measured window values, and return one `U.Output`. `Stair_Landings` (in `Expansion`) returns a `Measured_Landings` with the exact counts `Risers` and `Flights` and one `U.Output` for each of `Riser`, `Landing_Height` and `Total_Run`; a length is unavailable when a riser or flight count can change within two standard deviations.

```ada
Plain : constant E.Landing_Results.Result := E.Stair_Landings (3.0, 0.18, 1.4, 0.28, 1.0);   --  plain call
Meas  : constant E.Measured_Landings := E.Stair_Landings
  ((3.0, 0.001), (0.18, 0.0005), (1.4, 0.001), (0.28, 0.002), (1.0, 0.003));
--  measured call: E.U.Std_Dev (Meas.Total_Run) is the standard deviation of the run
```

### Measured helpers

These functions are in the generic package `Ricemath_Arch_Geom.Uncertain`.

### Exact

**In plain words:** Makes a measured number with a standard deviation of 0.

```ada
function Exact (Value : Real) return Measured;
```

### Identity

**In plain words:** Gives the default correlation matrix: independent inputs.

```ada
function Identity (N : Positive) return Matrix;
```

### Image

**In plain words:** Gives the text of a note: `none`, `near_limit: <input>` or `unavailable: <reason>`.

```ada
function Image (N : Note) return String;
```

### Make_Input

**In plain words:** Names one measured input with its lower and upper limit.

```ada
function Make_Input (Name : String; Datum : Measured; Lower, Upper : Real) return Input;
```

### Value

**In plain words:** Reads the value of an output. It raises `Unavailable_Error` when the output is unavailable.

```ada
function Value (O : Output) return Real;
```

### Std_Dev

**In plain words:** Reads the standard deviation of an output. It raises `Unavailable_Error` when the output is unavailable.

```ada
function Std_Dev (O : Output) return Real;
```

### Gradient

**In plain words:** Reads the gradient of an output, one number per input. It raises `Unavailable_Error` when the output is unavailable.

```ada
function Gradient (O : Output) return Real_Array;
```

### Is_Available

**In plain words:** Tells if the output can be read.

```ada
function Is_Available (O : Output) return Boolean;
```

### Note_Of

**In plain words:** Gives the note of an output.

```ada
function Note_Of (O : Output) return Note;
```

### Bad_Std_Dev

**In plain words:** Gives the error for a negative, infinite or NaN standard deviation. The text names `std_dev`.

```ada
function Bad_Std_Dev (Name : String) return Error;
```

### Propagate

**In plain words:** Works out the standard deviation from the gradient, the standard deviations and the correlation, and sets the note.

```ada
function Propagate (Nominal : Real; Inputs : Input_Array; Gradient : Real_Array; Correlation : Matrix) return Output;
```

### Propagate_Window

**In plain words:** Works out the measured shaded fraction of a window below a plate, with or without fins. `Finite_Overhang_Shade` and `Overhang_Fins_Shade` call it. It is in the generic package `Ricemath_Arch_Geom.Window_Trace`.

```ada
function Propagate_Window (Nominal : Real; Inputs : U.Input_Array; With_Fin : Boolean; Correlation : U.Matrix) return U.Output;
```

### Usable_Gradient

**In plain words:** Sets a slope that is not finite to zero for an input with a zero standard deviation. Other slopes stay, so that `Propagate` gives the unavailable output.

```ada
function Usable_Gradient (Inputs : Input_Array; Gradient : Real_Array) return Real_Array;
```

### Unavailable_Output

**In plain words:** Makes the unavailable output. It keeps the plain value and gives a reason. Reading the standard deviation raises `Unavailable_Error`.

```ada
function Unavailable_Output (Nominal : Real; Count : Natural; Reason : String) return Output;
```

### With_Near_Limit

**In plain words:** Sets the note `near_limit` with an input name when the output has no note yet.

```ada
function With_Near_Limit (O : Output; Name : String) return Output;
```

## Whole-task geometry

Instantiate `Ricemath_Arch_Geom.Whole_Task (Real)` as `Whole`.

### Stair_Design

**In plain words:** Gives a complete straight stair in one record. Use it to get the layout, the check against your own limits and the opening distance in one call.

`Whole.Stair_Design (Total_Rise, Max_Riser, Tread, Limits, Opening_Height, Min_Clear)`
returns `Whole.Design_Results.Result`. Limits have type `Whole.S.Limits`.
It checks layout and limits before positive opening height and clearance;
clearance cannot exceed height. The value contains Layout, Check, All_Ok,
Opening_Start and Has_Opening_Start. With no tread the opening is absent and
its numeric value is zero. Lengths share caller units; angles are radians.

### Roof_Areas

**In plain words:** Gives the areas and lengths of a gable or hip roof over a rectangle house. The areas have no waste for cutting: you add it.

`Whole.Roof_Areas (Kind, Length, Width, Pitch, Overhang)` returns
`Whole.Roof_Results.Result`; Kind is `Whole.Gable` or `Whole.Hip`.
Length, width and pitch are positive; overhang is nonnegative; a hip needs
length at least width. The result contains plan, roof and gable wall areas
(squared units), eave, ridge, rake and hip lengths, rise and rafter length.
Both functions return an error value for invalid inputs or nonfinite results.

## Release notes

Newest first. These are the notes that an Ada user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-arch-geom/blob/main/CHANGELOG.md).

### Ada 0.1.1

- First Ada release in this repository. It has the pitch, polygon, ramp, roof, shade, stair, volume and arc functions of this page.
- It is generic over `Float` and `Long_Float`. It needs no other library.
- The Alire index shows the text of `ada/alire.toml`.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-arch-geom/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

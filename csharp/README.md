# archgeom, for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-arch-geom/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-arch-geom/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-arch-geom/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-arch-geom/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-arch-geom/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-arch-geom/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-arch-geom/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-arch-geom/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-arch-geom/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-arch-geom/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-arch-geom/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-arch-geom/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-arch-geom/blob/main/cobol/README.md)

This library is a set of calculations for computer programs that work with building shapes.
It works out lengths, areas and volumes from numbers that you give.
Builders, designers and people who write calculation tools can use it.
For example, you can find the length of a sloping roof beam from its horizontal reach and roof steepness.
You can also find how much a roof shade covers a window.
You choose the units and the limits for each check.

The assembly `RiceMath.ArchGeom` is the C# form of this library. It calls the C library of this
repository through `LibraryImport`. It uses no other package. F# and Visual Basic call the same assembly.

## Install

- .NET 10 or newer.
The package is not on NuGet yet. Until then, build it from the source:

```sh
git clone https://github.com/ricemath/ricemath-arch-geom
cd ricemath-arch-geom
cargo build --release -p ricemath-arch-geom-capi
dotnet build csharp/src/RiceMath.ArchGeom.csproj -c Release
dotnet add <your project>.csproj reference csharp/src/RiceMath.ArchGeom.csproj
export RICEMATH_ARCH_GEOM_LIB=$PWD/target/release/libricemath_arch_geom_capi.so
```

- Use .NET 10 or newer.
- The variable `RICEMATH_ARCH_GEOM_LIB` names the C library file. On macOS the file ends in `.dylib`.
  On Windows it is `ricemath_arch_geom_capi.dll`.
- The library file is looked for in this order: the file named by the environment variable
  `RICEMATH_ARCH_GEOM_LIB`, the library of the package, and then the system library path.
  If none works, the error names the variable and the file name that it expected.

When the package is on NuGet, this command installs it:

```sh
dotnet add package RiceMath.ArchGeom
```

- The package has the C library `ricemath_arch_geom_capi` in `runtimes/<rid>/native/` for these platforms:
  `linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64` and `win-x64`.
- No library is in the package for `win-arm64`: the release workflows do not build that platform. On
  that platform, build the C library yourself and set `RICEMATH_ARCH_GEOM_LIB`.

To build and test the package yourself, build the C library, then run `bash csharp/pack.sh`. The
script packs `target/csharp/pkg/RiceMath.ArchGeom.<version>.nupkg`, checks it, and runs the
reference-data replay against that package from the local folder. The workflow `nuget.yml` does the same with the
library of every platform. It uploads nothing to nuget.org.

## Quick start

This is a complete program. It finds the length of a rafter that spans 4 units of horizontal reach on
a roof with a pitch (rise per run) of 0.75:

```csharp
using System;
using RiceMath.ArchGeom;

double length = ArchGeom.RafterLength(4.0, 0.75);
Console.WriteLine($"Rafter length: {length}");
```

Its output:

```
Rafter length: 5
```

The same call in F#:

```fsharp
open System
open RiceMath.ArchGeom

let length = ArchGeom.RafterLength(4.0, 0.75)
printfn "Rafter length: %g" length
```

The same call in Visual Basic:

```vb
Imports System
Imports RiceMath.ArchGeom

Module Program
    Sub Main()
        Dim length As Double = ArchGeom.RafterLength(4.0, 0.75)
        Console.WriteLine("Rafter length: " & length)
    End Sub
End Module
```

## Errors

When the library rejects an input, the method throws `ArchGeomException`. The program does not stop
and you can call the library again. The exception has these parts:

- `Kind`: an `ErrorKind`: `InvalidInput`, `NotFinite`, `NullPointer`, `Panic` or `UnknownError`.
- `Field`: the name of the input that failed, for example `pitch`.
- `ParameterPosition`: the zero-based place of that input in the call, or null.
- `Reason`: the reason in words.
- `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`: extra details, null when the
  library gives none.

A status code of the C library never reaches you as a number. Example with a pitch below zero:

```csharp
using System;
using RiceMath.ArchGeom;

try
{
    ArchGeom.RafterLength(4.0, -1.0);
}
catch (ArchGeomException e)
{
    Console.WriteLine($"{e.Kind} {e.Field} {e.ParameterPosition}");
}
```

Its output:

```
InvalidInput pitch 1
```

## Functions

Every function is a static method of `ArchGeom`. Use one length unit; areas use its square and volumes
its cube. Angles are in radians. Pitch is rise divided by run. The names below are the C# names in
PascalCase. Where the text of an input says `plan_area`, the C# input is `planArea`.

- Each function has a `double` form and a `float` form. Write `1.0` for the `double` form and `1.0f`
  for the `float` form.
- A list of vertices is a `ReadOnlySpan<double>` of x,y pairs: `new double[] { 0, 0, 4, 0, 4, 3 }`.
- A result with many numbers is a `readonly record struct`, for example `HipValleyResult`. The `float`
  form ends in `F32`.
- Limits are record structs that you fill: `StairLimits` and `FiniteOverhang`.
- `ArchGeom.Version()` gives the version text of the C library.
- A callback that throws does not cross the C call: the solve stops and the exception is thrown again in C#.
- Polygon tools: `PolygonTriangulate`, `PolygonClipHalfPlane`, `PolygonClipConvex` and `PolygonOffset`
  take a ring and return an array.

## Roof pitch and beam length

### PitchAngle

**C#:** `ArchGeom.PitchAngle(double rise, double run)` gives `double`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Tells you how steep a roof is as an angle. Use it when you know the height gained over a horizontal distance.

**Inputs:** `rise` (L), height gained, nonnegative; `run` (L), horizontal reach, positive.

**Result:** Slope angle in radians.

**It fails when:** An input is not finite or is outside its range.

**Method:** Uses the two-input inverse tangent of rise and run.

### PitchFromAngle

**C#:** `ArchGeom.PitchFromAngle(double angle)` gives `double`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Converts a roof angle to the height gained for each unit of horizontal distance. Use it when another tool gives you an angle.

**Inputs:** `angle` (radians), slope above horizontal, at least 0 and less than pi/2.

**Result:** Pitch as a ratio with no unit.

**It fails when:** The angle is not finite or is outside its range, or the result overflows.

**Method:** Takes the tangent of the angle.

### SlopeFactor

**C#:** `ArchGeom.SlopeFactor(double pitch)` gives `double`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Tells you how much longer a sloping line is than its horizontal reach. Use it to convert a horizontal length or area to one along the slope.

**Inputs:** `pitch` (ratio, no unit), rise per unit run, nonnegative.

**Result:** Length multiplier with no unit.

**It fails when:** Pitch is not finite or is negative, or the result overflows.

**Method:** Finds the length of a right triangle with sides one and pitch.

### RafterLength

**C#:** `ArchGeom.RafterLength(double run, double pitch)` gives `double`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. Add any overhang to the reach first. Make your own allowance for the ridge board.

**Inputs:** `run` (L), horizontal reach, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Length along the rafter (L).

**It fails when:** An input is not finite or is outside its range, or the length overflows.

**Method:** Multiplies the run by the slope factor.

## Stairs

### StairLayout

**C#:** `ArchGeom.StairLayout(double totalRise, double maxRiser, double tread)` gives `StairLayoutResult`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Splits a stair height into equal steps. Use it to find the number of steps and the floor space for a straight stair.

**Inputs:** `total_rise` (L), floor-to-floor height, positive; `max_riser` (L), your largest permitted step height, positive; `tread` (L), depth of each tread, positive.

**Result:** `StairLayout`: riser and tread counts; riser height, total horizontal run, nosing-line length and step sum (L); stair angle (radians). There is one fewer tread than risers. The upper floor is the last step.

**It fails when:** An input is not finite or is outside its range, more than 16,777,216 risers are needed, or a result overflows.

**Method:** Rounds the required riser count up, then divides the height equally.

### StairCheck

**C#:** `ArchGeom.StairCheck(double riser, double tread, StairLimits limits)` gives `StairCheckResult`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Checks a stair step against the limits you supply. Use it to see which of the height, depth and step-sum checks pass.

**Inputs:** `riser` (L), step height, positive; `tread` (L), step depth, positive; `limits` (`StairLimits`), your `riser_min`, `riser_max`, `tread_min`, `tread_max`, `step_sum_min` and `step_sum_max` (L), all nonnegative with each minimum at most its maximum.

**Result:** `StairCheck` with `riser_ok`, `tread_ok` and `step_sum_ok` flags. A value on a limit passes.

**It fails when:** An input or limit is not finite or is outside its range, or a minimum exceeds its maximum. A failed comparison returns a false flag, not an error.

**Method:** Compares the riser, tread and step sum with inclusive limits.

### SpiralStairLayout

**C#:** `ArchGeom.SpiralStairLayout(double totalRise, double maxRiser, double turn, double walklineRadius)` gives `SpiralStairLayoutResult`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Splits a turning stair into equal steps. Use it to find tread sizes along the path where a person walks.

**Inputs:** `total_rise` (L), total height, positive; `max_riser` (L), largest step height, positive; `turn` (radians), total rotation, positive with no upper bound; `walkline_radius` (L), distance from the centre to the walking path, positive.

**Result:** `SpiralStairLayout`: riser and tread counts; riser height (L); tread angle (radians); tread length along the walkline (L); walkline slope angle (radians); height gained per full turn (L).

**It fails when:** An input is not finite or positive, the count exceeds 16,777,216 risers, only one riser is needed, or a result overflows.

**Method:** Divides the height into equal risers and the turn among the treads.

### WinderTread

**C#:** `ArchGeom.WinderTread(double angle, double innerDistance, double stairWidth, double walklineDistance)` gives `WinderTreadResult`. The `float` overload takes `float` values and gives the `F32` form of the result.

**In plain words:** Gives the width of a wedge-shaped winder tread at its narrow end, at the walking line and at its wide end. Use it to compare tread widths with limits that you choose.

**Inputs:** `angle` (radians), turn of the tread, above 0 and below pi; `innerDistance` (L), pivot to narrow end, not negative; `stairWidth` (L), narrow end to wide end, positive; `walklineDistance` (L), narrow end to the walking line, from 0 to `stairWidth`.

**Result:** `WinderTreadResult`: `NarrowWidth`, `WalklineWidth`, `WideWidth` (L) and `Area` (L squared).

**It fails when:** An input is not finite or is outside its range, or a result overflows. The call throws `ArchGeomException`.

**Method:** The width at a distance d from the pivot is 2 d tan(angle / 2).

### FlightClearHeight

**C#:** `ArchGeom.FlightClearHeight(double totalRise, double totalRun, double openingStart, double openingHeight)` gives `FlightClearanceResult`. The `float` overload takes `float` values and gives the `F32` form of the result.

**In plain words:** Gives the clear height between the nosing line of a straight flight and an opening or flight above.

**Inputs:** `totalRise` (L), `totalRun` (L), positive; `openingStart` (L), distance from the first riser to the opening edge, from 0 to `totalRun`; `openingHeight` (L), height of the edge above the lower floor, positive.

**Result:** `FlightClearanceResult`: `Vertical`, the clear height straight up (L), and `Normal`, the clear height square to the nosing line (L).

**It fails when:** An input is not finite or is outside its range, or a result overflows. The call throws `ArchGeomException`.

**Method:** Height of the edge minus the height of the nosing line at that distance.

### WinderClearHeight

**C#:** `ArchGeom.WinderClearHeight(double turn, double winderRise, double openingAngle, double openingHeight)` gives `double`. The `float` overload takes `float` values and gives the `F32` form of the result.

**In plain words:** Gives the clear height straight up under an opening above a winder flight.

**Inputs:** `turn` (radians), positive; `winderRise` (L), positive; `openingAngle` (radians), from 0 to `turn`; `openingHeight` (L), positive.

**Result:** Clear height (L).

**It fails when:** An input is not finite or is outside its range, or the result overflows. The call throws `ArchGeomException`.

**Method:** Nosing height is taken as proportional to the turn angle.

### HeadroomOpeningStart

**C#:** `ArchGeom.HeadroomOpeningStart(double totalRise, double totalRun, double openingHeight, double minClear)` gives `double`. The `float` overload takes `float` values and gives the `F32` form of the result.

**In plain words:** Gives the smallest distance from the first riser at which an opening edge keeps the clear height that you need.

**Inputs:** `totalRise` (L), `totalRun` (L), `openingHeight` (L) and `minClear` (L), all positive; `minClear` not above `openingHeight`.

**Result:** Distance (L). It can exceed `totalRun`.

**It fails when:** An input is not finite or is outside its range, or the result overflows. The call throws `ArchGeomException`.

**Method:** Solves the clear-height line for the distance.

### StairLandings

**C#:** `ArchGeom.StairLandings(double totalRise, double maxRiser, double maxFlightRise, double treadDepth, double landingDepth)` gives `LandingLayoutResult`. The `float` overload takes `float` values and gives the `F32` form of the result.

**In plain words:** Splits a tall stair into equal risers and into flights with landings between them.

**Inputs:** `totalRise` (L), `maxRiser` (L), `maxFlightRise` (L) and `treadDepth` (L), positive; `landingDepth` (L), not negative.

**Result:** `LandingLayoutResult`: the counts `Risers`, `Flights`, `Landings`, `RisersLongest` and `RisersShortest`; `Riser` and `LandingHeight` (L); `TotalRun` (L).

**It fails when:** An input is not finite or is outside its range, a count exceeds 16,777,216, there are more flights than risers, or a result overflows. The call throws `ArchGeomException`.

**Method:** Rounds both counts up; each landing takes the place of the last tread of a flight.

## Ramps

### RampLayout

**C#:** `ArchGeom.RampLayout(double totalRise, double maxSlope, double maxRunRise, double landing)` gives `RampLayoutResult`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Splits a ramp into equal sloping runs with level landings between them. Use it to find how much horizontal space the ramp needs.

**Inputs:** `total_rise` (L), total height, positive; `max_slope` (ratio, no unit), your largest slope, positive; `max_run_rise` (L), your largest height gain per run, positive; `landing` (L), length of each intermediate landing, nonnegative.

**Result:** `RampLayout`: run count; rise, horizontal length and sloping length per run (L); total horizontal length including intermediate landings (L); slope angle (radians). End landings are not included.

**It fails when:** An input is not finite or is outside its range, more than 16,777,216 runs are needed, or a result overflows.

**Method:** Rounds the run count up and divides the rise equally at the supplied slope.

### RampCheck

**C#:** `ArchGeom.RampCheck(double rise, double run, double maxSlope, double maxRunRise)` gives `RampCheckResult`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Checks a ramp run against the slope and height limits you supply. Use it to see which limit a proposed run meets.

**Inputs:** `rise` (L), run height gain, positive; `run` (L), horizontal distance, positive; `max_slope` (ratio, no unit), your largest slope, positive; `max_run_rise` (L), your largest run height gain, positive.

**Result:** `RampCheck` with `slope_ok` and `rise_ok` flags. A value on a limit passes.

**It fails when:** An input is not finite or positive. A failed comparison returns a false flag, not an error.

**Method:** Compares rise divided by run and rise with the supplied upper limits.

### CurvedRampSlopes

**C#:** `ArchGeom.CurvedRampSlopes(double rise, double turn, double centreRadius, double width)` gives `CurvedRampSlopes`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Tells you how steep a curved ramp is at its inner edge, centre and outer edge. Use it because the shorter inner path is steeper than the outer path.

**Inputs:** `rise` (L), height gain, positive; `turn` (radians), rotation along the ramp, positive with no upper bound; `centre_radius` (L), radius of the centre path, positive; `width` (L), ramp width, positive and less than twice the centre radius.

**Result:** `CurvedRampSlopes`: `inner`, `centre` and `outer` slopes (ratios, no unit), and sloping `centre_length` (L).

**It fails when:** An input is not finite or is outside its range, or a result overflows.

**Method:** Divides rise by each horizontal arc length and finds the sloping centre length.

### ResultantSlope

**C#:** `ArchGeom.ResultantSlope(double running, double cross)` gives `double`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Combines steepness along a path with steepness across it. Use it to find the greatest slope on that surface.

**Inputs:** `running` (ratio, no unit), slope along the path; `cross` (ratio, no unit), slope across it; both finite, with either sign allowed.

**Result:** Nonnegative combined slope (ratio, no unit).

**It fails when:** An input is not finite or the result overflows.

**Method:** Finds the length of a right triangle whose sides are the two slopes.

## Flat shapes and volumes below surfaces

### PolygonProps

**C#:** `ArchGeom.PolygonProps(ReadOnlySpan<double> vertices)` gives `PolygonProps`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Finds the area, edge length and balance point of a flat shape with straight sides. Use it for a floor outline or a site boundary.

**Inputs:** `vertices` (pairs of x and y coordinates, L), at least three finite points in boundary order, with nonzero area. Either direction is allowed. Edges must not cross; the function does not check crossings.

**Result:** `PolygonProps`: positive `area` and `signed_area` (L²), `perimeter` (L), and centroid coordinates `cx`, `cy` (L). Counterclockwise order gives positive signed area.

**It fails when:** There are fewer than three points, a coordinate is not finite, the calculated area is zero, or a result is not finite.

**Method:** Adds edge contributions relative to the first vertex using the shoelace method.

### PolygonVolumeUnderPlane

**C#:** `ArchGeom.PolygonVolumeUnderPlane(ReadOnlySpan<double> vertices, double z0, double gx, double gy)` gives `double`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Finds how much space lies between a flat base shape and a sloping surface. Use it for a height that changes steadily across a site. Parts below zero height subtract from the volume.

**Inputs:** `vertices` (coordinate pairs, L), the same range as `polygon_props`; `z0` (L), surface height at the coordinate origin; `gx`, `gy` (ratios, no unit), height changes per unit x and y distance; these three values must be finite and may have either sign.

**Result:** Signed volume (L³).

**It fails when:** The boundary has fewer than three points, nonfinite coordinates or zero calculated area, another input is not finite, or the volume is not finite. Crossings are not checked.

**Method:** Multiplies the polygon area by the plane height at its centroid.

### PolygonWithHolesProps

**C#:** `ArchGeom.PolygonWithHolesProps(ReadOnlySpan<double> outer, IReadOnlyList<ReadOnlySpan<double>> holes)` gives `PolygonProps`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Finds the usable area and balance point of a flat shape with openings. Use it for a floor with spaces to leave out. The edge length includes the edges of the openings.

**Inputs:** `outer` (coordinate pairs, L), the outer boundary; `holes` (list of boundaries, coordinate pairs, L), possibly empty. Each boundary needs at least three finite points and nonzero area, in either direction. The remaining area must be positive. Supply holes inside the outer boundary with no overlap or crossing; containment and intersections are not checked.

**Result:** `PolygonProps`: net area and signed area (L²), total boundary perimeter (L), and net centroid coordinates (L). Signed area follows the outer boundary direction.

**It fails when:** A boundary has too few points, a coordinate is not finite, a boundary has zero area, the net area is not positive, or a checked calculation is not finite.

**Method:** Subtracts hole areas and their area-weighted centre positions from the outer shape.

### GridVolume

**C#:** `ArchGeom.GridVolume(ReadOnlySpan<double> heights, uint columns, double dx, double dy, double datum)` gives `double`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Finds the volume above or below a chosen height from a grid of measured heights. Use it when site measurements are spaced equally in rows and columns. Heights below the chosen height subtract from the volume.

**Inputs:** `heights` (L), finite grid heights listed row by row; `columns` (count), at least 2, with an exact number of complete rows and at least 2 rows; `dx`, `dy` (L), positive column and row spacing; `datum` (L), finite reference height of either sign.

**Result:** Signed volume (L³).

**It fails when:** Heights or datum are not finite, the grid shape is invalid, spacing is not finite or positive, or the volume is not finite.

**Method:** Adds each cell area times the mean of its four corner heights above the datum.

### TruncatedPrismVolume

**C#:** `ArchGeom.TruncatedPrismVolume(ReadOnlySpan<double> vertices, ReadOnlySpan<double> heights)` gives `double`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Finds the volume over a triangular base with a height at each corner. Use it when a site surface is split into triangles. Negative heights subtract from the volume.

**Inputs:** `vertices` (exactly three x and y pairs, L), finite points forming a nonzero-area triangle; `heights` (exactly three values, L), finite heights at the corresponding corners, with either sign allowed.

**Result:** Signed volume (L³).

**It fails when:** A coordinate or height is not finite, the calculated triangle area is zero or NaN, or the volume is not finite.

**Method:** Multiplies the triangle area by the mean of its three corner heights.

### PolygonTriangulate

**C#:** `ArchGeom.PolygonTriangulate(ReadOnlySpan<double> vertices)` gives `int[]`. The `float` overload takes `float` values and gives the `F32` form of the result.

**In plain words:** Splits a polygon into triangles using its existing corners.

**Inputs:** `vertices`, x and y pairs in one length unit, at least three points, a simple ring.

**Result:** `int[]`: zero-based vertex indices in threes; each three is one triangle.

**It fails when:** The ring is invalid. The call throws `ArchGeomException`.

**Method:** Remove convex ears that contain no other active vertex.

### PolygonClipHalfPlane

**C#:** `ArchGeom.PolygonClipHalfPlane(ReadOnlySpan<double> vertices, ReadOnlySpan<double> lineStart, ReadOnlySpan<double> lineEnd)` gives `double[]`. The `float` overload takes `float` values and gives the `F32` form of the result.

**In plain words:** Keeps the part of a polygon on the left of a line.

**Inputs:** `vertices`, x and y pairs in one length unit; `lineStart` and `lineEnd`, two different points of the line (x, y), in the same unit.

**Result:** `double[]`: x and y pairs of the clipped ring. The array is empty for an empty or boundary-only contact.

**It fails when:** The ring or line is invalid, the result is disconnected or degenerate. The call throws `ArchGeomException`.

**Method:** Intersect edges using their signed distances from the line.

### PolygonClipConvex

**C#:** `ArchGeom.PolygonClipConvex(ReadOnlySpan<double> vertices, ReadOnlySpan<double> clip)` gives `double[]`. The `float` overload takes `float` values and gives the `F32` form of the result.

**In plain words:** Keeps the part of a polygon inside a convex polygon.

**Inputs:** `vertices`, x and y pairs in one length unit; `clip`, a strictly convex ring in the same unit.

**Result:** `double[]`: x and y pairs of the clipped ring. The array is empty for an empty or boundary-only contact.

**It fails when:** A ring is invalid, the clip is not strictly convex, a cut is disconnected or degenerate. The call throws `ArchGeomException`.

**Method:** Apply one closed half-plane cut for each clip edge.

### PolygonOffset

**C#:** `ArchGeom.PolygonOffset(ReadOnlySpan<double> vertices, double distance, double miterLimit)` gives `double[]`. The `float` overload takes `float` values and gives the `F32` form of the result.

**In plain words:** Grows or shrinks a polygon by a distance, with sharp corners cut at a limit.

**Inputs:** `vertices`, x and y pairs in one length unit; `distance` (L), positive outward, negative inward; `miterLimit` (no unit), at least 1.

**Result:** `double[]`: x and y pairs of the offset ring, in the same direction order as the input.

**It fails when:** The ring or a number is invalid, the polygon vanishes (`Vanished`), or the offset ring crosses or touches itself or splits (`SelfIntersecting`). The call throws `ArchGeomException`.

**Method:** Shift each edge line by the distance and meet neighbours at the mitre tip. Where the shifted lines diverge and the tip is farther than the limit times the distance from the vertex, use a bevel of two vertices instead.

**Example of the polygon calls:**

```csharp
double[] square = { 0, 0, 4, 0, 4, 4, 0, 4 };
double[] other = { 1, 1, 5, 1, 5, 5, 1, 5 };
string Show(IEnumerable<double> ring) =>
    string.Join(" ", ring.Select(v => v.ToString("F1", CultureInfo.InvariantCulture)));
Console.WriteLine("triangulate: " + string.Join(" ", ArchGeom.PolygonTriangulate(new double[] { 0, 0, 2, 0, 2, 2, 0, 2 })));
Console.WriteLine("clip half plane: " + Show(ArchGeom.PolygonClipHalfPlane(new double[] { 0, 0, 2, 0, 2, 2, 0, 2 }, new double[] { 1, 0 }, new double[] { 1, 2 })));
Console.WriteLine("clip convex: " + Show(ArchGeom.PolygonClipConvex(square, other)));
Console.WriteLine("offset: " + Show(ArchGeom.PolygonOffset(square, -0.5, 2.0)));
```

The output is:

```text
triangulate: 3 0 1 1 2 3
clip half plane: 0.0 0.0 1.0 0.0 1.0 2.0 0.0 2.0
clip convex: 4.0 1.0 4.0 4.0 1.0 4.0 1.0 1.0
offset: 0.5 0.5 3.5 0.5 3.5 3.5 0.5 3.5
```

## Solid volumes

### PrismoidalVolume

**C#:** `ArchGeom.PrismoidalVolume(double a1, double am, double a2, double length)` gives `double`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Finds a solid's volume from slices at its two ends and middle. Use it when the middle size helps describe a changing shape.

**Inputs:** `a1`, `am`, `a2` (L²), first-end, middle and second-end cross-section areas, nonnegative; `length` (L), distance between ends, positive.

**Result:** Volume (L³), exact for a prismoid.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Uses the prismoidal weighted average of the end and middle areas.

### AverageEndAreaVolume

**C#:** `ArchGeom.AverageEndAreaVolume(double a1, double a2, double length)` gives `double`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Estimates volume from the areas at two ends. Use it when you have end measurements but no middle measurement.

**Inputs:** `a1`, `a2` (L²), end cross-section areas, nonnegative; `length` (L), distance between ends, positive.

**Result:** Volume (L³), exact when cross-section area changes at a constant rate along the length.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Multiplies the mean of the end areas by the length.

### FrustumVolume

**C#:** `ArchGeom.FrustumVolume(double a1, double a2, double height)` gives `double`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Finds the volume of a pyramid with its tip cut off. Use it when the two parallel ends have the same shape at different sizes. One end may be a point.

**Inputs:** `a1`, `a2` (L²), areas of the similar parallel ends, nonnegative; `height` (L), perpendicular distance between ends, positive.

**Result:** Volume (L³).

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Uses the pyramid-frustum formula with the geometric mean of the end areas.

### ConeFrustumVolume

**C#:** `ArchGeom.ConeFrustumVolume(double r1, double r2, double height)` gives `double`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Finds the volume of a cone with its tip cut off. Use it for a solid with two circular parallel ends. One end may be a point.

**Inputs:** `r1`, `r2` (L), end radii, nonnegative; `height` (L), perpendicular distance between ends, positive.

**Result:** Volume (L³).

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Uses the circular cone-frustum formula.

### SphericalCapVolume

**C#:** `ArchGeom.SphericalCapVolume(double radius, double height)` gives `double`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Finds the volume of a rounded cap cut from a sphere. Use it when you know the sphere size and the cap height.

**Inputs:** `radius` (L), sphere radius, positive; `height` (L), distance from the cut plane to the cap top, from 0 through twice the radius, inclusive.

**Result:** Volume (L³); zero height gives zero volume.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Uses the spherical-cap formula.

## Roof surfaces and joins

### HipValley

**C#:** `ArchGeom.HipValley(double rise, double pitchA, double pitchB)` gives `HipValleyResult`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Finds the length and direction of a roof join above a right-angle corner. Use it for a hip or valley where two roof slopes meet.

**Inputs:** `rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), the two roof pitches, positive.

**Result:** `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

**It fails when:** An input is not finite or positive, or a result is not finite.

**Method:** Finds the intersection of two roof planes above a right-angle plan corner.

### HipValleyAtCorner

**C#:** `ArchGeom.HipValleyAtCorner(double rise, double pitchA, double pitchB, double corner)` gives `HipValleyResult`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Finds a roof join above a corner that need not be a right angle. Use it for a hip or valley above an angled building corner.

**Inputs:** `rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), roof pitches, positive; `corner` (radians), interior plan corner angle, greater than 0 and less than pi.

**Result:** `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

**It fails when:** An input is not finite or is outside its range, or a checked calculation is not finite.

**Method:** Solves the roof-plane intersection at the supplied corner angle.

### RoofSurfaceArea

**C#:** `ArchGeom.RoofSurfaceArea(double planArea, double pitch)` gives `double`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Finds how much sloping roof surface covers a horizontal area. Use it to estimate the area of roofing material for one roof plane.

**Inputs:** `plan_area` (L²), area seen from above, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Sloping surface area (L²).

**It fails when:** An input is not finite or is outside its range, or the area is not finite.

**Method:** Multiplies plan area by the slope factor.

### GableEndArea

**C#:** `ArchGeom.GableEndArea(double span, double pitch)` gives `double`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Finds the triangular wall area below a roof with two equal slopes. Use it when you know the full roof width and steepness.

**Inputs:** `span` (L), full width between the roof supports, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Gable triangle area (L²).

**It fails when:** An input is not finite or is outside its range, or the area is not finite.

**Method:** Uses the triangle area with the rise implied by half the span.

## Sun and window shade

### ShadowAngles

**C#:** `ArchGeom.ShadowAngles(double altitude, double azimuth, double wallAzimuth)` gives `ShadowAngles`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Tells you where the sun is relative to a wall. Use it before working out the shade from an overhang or fin. You supply the sun position.

**Inputs:** `altitude` (radians), sun angle above the horizon, from -pi/2 through pi/2; `azimuth` (radians), sun direction, from -TAU through TAU; `wall_azimuth` (radians), outward wall-normal direction in the same convention, from -TAU through TAU; all endpoints are included.

**Result:** `ShadowAngles`: horizontal angle in (-pi, pi] and vertical angle (radians), plus `facing`, true when the sun is above the horizon and in front of the wall. Check the flag before using shade functions.

**It fails when:** An input is not finite or is outside its range, or a result is not finite.

**Method:** Wraps the direction difference and projects the sun direction onto the wall's vertical plane.

### OverhangShade

**C#:** `ArchGeom.OverhangShade(double projection, double gap, double height, double verticalAngle)` gives `double`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Finds the part of a window's height shaded by an overhang. Use it when the overhang extends far enough on both sides that its ends do not affect the shade.

**Inputs:** `projection` (L), reach out from the wall, positive; `gap` (L), vertical distance above the window, nonnegative; `height` (L), window height, positive; `vertical_angle` (radians), vertical shadow angle, at least 0 and less than pi/2.

**Result:** Shaded height fraction, from 0 through 1, with no unit.

**It fails when:** An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows.

**Method:** Projects the overhang shadow down the wall and limits the covered height to the window.

### OverhangProjection

**C#:** `ArchGeom.OverhangProjection(double gap, double height, double verticalAngle, double fraction)` gives `double`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Finds how far an overhang must reach to shade a chosen part of a window. Use it when you have a shade target for a given sun direction.

**Inputs:** `gap` (L), vertical distance above the window, nonnegative; `height` (L), window height, positive; `vertical_angle` (radians), vertical shadow angle, greater than 0 and less than pi/2; `fraction` (no unit), wanted shaded height fraction, from 0 through 1, inclusive.

**Result:** Required projection (L) for an overhang whose side ends do not affect shade.

**It fails when:** An input is not finite or is outside its range, or the projection is not finite.

**Method:** Divides the required shadow drop by the tangent of the vertical shadow angle.

### FinShade

**C#:** `ArchGeom.FinShade(double projection, double gap, double width, double horizontalAngle)` gives `double`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Finds the part of a window's width shaded by a side fin. Use it for a fin on the sun side that is tall enough for its top and bottom ends to have no effect.

**Inputs:** `projection` (L), reach out from the wall, positive; `gap` (L), horizontal distance beside the window, nonnegative; `width` (L), window width, positive; `horizontal_angle` (radians), horizontal shadow angle, greater than -pi/2 and less than pi/2.

**Result:** Shaded width fraction, from 0 through 1, with no unit.

**It fails when:** An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows.

**Method:** Projects the fin shadow across the wall and limits the covered width to the window.

### FiniteOverhangShade

**C#:** `ArchGeom.FiniteOverhangShade(FiniteOverhang overhang, double width, double height, double verticalAngle, double horizontalAngle)` gives `double`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Finds the part of a window's area shaded by an overhang with a limited width. Use it when sunlight can pass around either end of the overhang.

**Inputs:** `overhang` (`FiniteOverhang`): `projection` (L), positive reach from the wall; `gap` (L), nonnegative height above the window; `left`, `right` (L), nonnegative extensions past the window edges. `width`, `height` (L), window sizes, positive; `vertical_angle` (radians), at least 0 and less than pi/2; `horizontal_angle` (radians), greater than -pi/2 and less than pi/2. Positive horizontal angles use the right extension; negative angles use the left.

**Result:** Shaded window area fraction, from 0 through 1, with no unit.

**It fails when:** An input or overhang field is not finite or is outside its range, or a checked calculation is not finite.

**Method:** Integrates the clipped shadow height across the window width.

### OverhangFinsShade

**C#:** `ArchGeom.OverhangFinsShade(FiniteOverhang overhang, double finProjection, double width, double height, double verticalAngle, double horizontalAngle)` gives `double`. The `float` overload takes `float` values and gives the `F32` form of the result.

**In plain words:** Finds the part of a window's area shaded by an overhang with side fins. Use it when fins stand at the window sides as well as the overhang above. With no fins the result equals the overhang alone.

**Inputs:** `overhang` (`FiniteOverhang`): `Projection` (L), positive reach from the wall; `Gap` (L), nonnegative height above the window; `Left`, `Right` (L), nonnegative extensions past the window edges. `finProjection` (L), fin depth, not negative; `width`, `height` (L), window sizes, positive; `verticalAngle` (radians), at least 0 and less than pi/2; `horizontalAngle` (radians), greater than -pi/2 and less than pi/2.

**Result:** Shaded window area fraction, from 0 through 1, with no unit. An overlap counts once.

**It fails when:** An input is not finite or is outside its range, or a result overflows. The call throws `ArchGeomException`.

**Method:** Takes the exact union of the overhang shadow and the fin shadow on the window plane.

### WindowGridShade

**C#:** `ArchGeom.WindowGridShade(FiniteOverhang overhang, double finProjection, WindowGrid grid, double verticalAngle, double horizontalAngle)` gives `WindowGridShadeResult`. The `float` overload takes `float` values and gives the `F32` form of the result.

**In plain words:** Finds the shaded area of a grid of equal windows under one overhang with fins. You give a buffer that receives the shaded area of each window.

**Inputs:** `overhang` (`FiniteOverhang`): `Projection` (L), positive reach from the wall; `Gap` (L), nonnegative height above the window; `Left`, `Right` (L), nonnegative extensions past the window edges. `finProjection` (L), not negative; `grid` (`WindowGrid`): `WindowWidth`, `WindowHeight` (L), positive; `SpacingX`, `SpacingY` (L), not negative; `Columns`, `Rows`, positive counts; `verticalAngle`, `horizontalAngle` (radians), as for `OverhangFinsShade`.

**Result:** `WindowGridShadeResult`: `Cells`, the shaded area of each window in row-major order (L squared), and `Total`, their sum (L squared).

**It fails when:** An input is outside its range, or a result overflows. The call throws `ArchGeomException`.

**Method:** Moves the window across the grid and sums the shaded area of each window.

### RafterCuts

**C#:** `ArchGeom.RafterCuts(double pitchA, double pitchB)` gives `RafterCutsResult`. The `float` overload takes `float` values and gives the `F32` form of the result.

**In plain words:** Finds the backing angle and side-cut angles of a hip or valley rafter at a right-angle corner. Use it to set saw cuts for the two roof pitches.

**Inputs:** `pitchA`, `pitchB` (rise over run, no unit), each finite and greater than 0.

**Result:** `RafterCutsResult`: `BackingA`, `BackingB`, `SideCutA` and `SideCutB` (radians).

**It fails when:** A pitch is not finite or not greater than 0, or a result is not finite. The call throws `ArchGeomException`.

**Method:** Measures the angles between the plane normals and the hip line direction.

### HipRoofFraming

**C#:** `ArchGeom.HipRoofFraming(double length, double width, double pitch, double spacing)` gives `RafterGroup[]`. The `float` overload takes `float` values and gives the `F32` form of the result.

**In plain words:** Lists the common, hip and jack rafters of a rectangular hip roof with their counts and lengths. You give a buffer for the list.

**Inputs:** `length`, `width` (L), plan size, positive, with `width` not above `length`; `pitch` (rise over run), positive; `spacing` (L), rafter spacing, positive.

**Result:** `RafterGroup[]`. Each group has `Kind` (0 common, 1 hip, 2 jack), `Count` and `Length` (L). Common and hip groups come before the jack groups.

**It fails when:** An input is not valid, too many spacings fit, or a result overflows. When the buffer is too small, the error holds the needed length. The call throws `ArchGeomException`.

**Method:** Places rafters at each spacing and takes each length from the plan run and the rise.

**Example of the stair, roof framing and shade calls:**

```csharp
var tread = ArchGeom.WinderTread(Math.PI / 2, 1.0, 3.0, 1.5);
Console.WriteLine($"winder tread narrow width: {tread.NarrowWidth:F4}");
var flight = ArchGeom.FlightClearHeight(3.0, 5.0, 1.0, 2.5);
Console.WriteLine($"flight clear height: {flight.Vertical:F4} {flight.Normal:F4}");
Console.WriteLine($"winder clear height: {ArchGeom.WinderClearHeight(Math.PI / 2, 1.5, Math.PI / 4, 2.5):F4}");
Console.WriteLine($"headroom opening start: {ArchGeom.HeadroomOpeningStart(3.0, 5.0, 2.5, 2.0):F4}");
var landings = ArchGeom.StairLandings(3.0, 0.25, 1.5, 0.3, 1.0);
Console.WriteLine($"stair landings: {landings.Risers} {landings.Flights} {landings.TotalRun:F4}");
var cuts = ArchGeom.RafterCuts(0.5, 0.75);
Console.WriteLine($"rafter cuts: {cuts.BackingA:F4} {cuts.SideCutA:F4}");
Console.WriteLine($"hip roof framing groups: {ArchGeom.HipRoofFraming(10.0, 6.0, 0.5, 0.6).Length}");
var plate = new FiniteOverhang(0.5, 0.2, 0.3, 0.3);
Console.WriteLine($"overhang fins shade: {ArchGeom.OverhangFinsShade(plate, 0.2, 2.0, 1.5, 0.8, 0.7):F4}");
var grid = new WindowGrid(1.0, 1.5, 0.2, 0.2, 2, 2);
Console.WriteLine($"window grid shade: {ArchGeom.WindowGridShade(plate, 0.2, grid, 0.8, 0.7).Total:F4}");
```

The output is:

```text
winder tread narrow width: 2.0000
flight clear height: 1.9000 1.6292
winder clear height: 1.7500
headroom opening start: 0.8333
stair landings: 12 2 4.0000
rafter cuts: 0.2507 1.0331
hip roof framing groups: 6
overhang fins shade: 0.2764
window grid shade: 1.0820
```

## Circular arcs

### ArcFromChordRise

**C#:** `ArchGeom.ArcFromChordRise(double chord, double rise)` gives `ArcSegment`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Finds the circle size and curved length of an arch from its width and rise. Use it when you can measure the straight distance between the ends and the greatest height above that line.

**Inputs:** `chord` (L), straight distance between arc ends, positive; `rise` (L), greatest distance from chord to arc, positive. Rise may exceed half the chord for an arc larger than a semicircle.

**Result:** `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

**It fails when:** An input is not finite or positive, or a result is not finite.

**Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

### ArcFromRadiusAngle

**C#:** `ArchGeom.ArcFromRadiusAngle(double radius, double angle)` gives `ArcSegment`. The `float` overload gives `float`; its record struct ends in `F32`.

**In plain words:** Finds the size of a circular arc when you know its circle radius and angle. Use it to find the curved length or the area between the arc and its straight chord.

**Inputs:** `radius` (L), circle radius, positive; `angle` (radians), central angle, greater than 0 and less than TAU.

**Result:** `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

**It fails when:** An input is not finite or is outside its range, or a result is not finite.

**Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.


Not in this language: prismoidal_volume_batch, average_end_area_volume_batch, frustum_volume_batch, cone_frustum_volume_batch, spherical_cap_volume_batch, batch_kernel

Not in this language: StairCheck::all_ok, RampCheck::all_ok, Float::from_f64, Float::from_u32, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::hypot, Float::sin, Float::cos, Float::tan, Float::atan, Float::atan2, Float::floor, Float::ceil, Float::to_count, Float::is_nan, Float::is_finite

### C functions without a C# method

The C header has two functions that have no method: `rm_archgeom_error_kind` and
`rm_archgeom_error_kind_name`. They turn a status code into a kind and its name. The assembly uses them
inside `ArchGeomException`, because a status code never goes back to you as a number. Use `Kind` and
`Message` instead.

## Uncertainty

Plain calls do not change: same signatures, same results bit for bit, no new argument and no new package.
This section is only for a call with a measured number, a value and its standard deviation (std_dev).

### Plain and uncertain calls side by side

To go from the plain call to the uncertain call, give one `Measured(value, stdDev)` for each input, in the
order of the plain call. `Measured.Exact(x)` is an input with std_dev 0. The method has the same name.

Plain call:

```csharp
double plain = ArchGeom.RafterLength(12.0, 0.5);
Console.WriteLine($"rafter length: {plain:F4}");
```

Uncertain call:

```csharp
PropagationResult rafter = ArchGeom.RafterLength(new Measured(12.0, 0.1), new Measured(0.5, 0.01));
Console.WriteLine($"rafter length: {rafter.Value:F4} +/- {rafter.StdDev:F4}");
```

The first call prints this:

```text
rafter length: 13.4164
```

The second call prints this:

```text
rafter length: 13.4164 +/- 0.1240
```

`Value` has the same bits as the plain result. A function with more than one output gives them in
`Outputs` and by name, for example `result["angle"]`. `Gradient` holds the partial derivatives, outputs by
inputs, and `Partial("length", "run")` reads one. A std_dev that is negative, infinite or NaN throws an
`ArchGeomException` of kind `BadStdDev` that names `std_dev`.

For inputs that share an error, call the method with the ending `Propagate`. It takes a
`ReadOnlySpan<Measured>` and a row-major correlation matrix (`ReadOnlySpan<double>`; none means independent
inputs). A bad matrix has the kind `BadCorrelation`.

### A warning

If an input plus or minus 2 std_dev leaves its range, you get the full result and a warning that names the
input. It is not a failure. `Warnings` holds the texts and `ToString()` shows them:

```csharp
PropagationResult near = ArchGeom.RafterLength(new Measured(0.1, 0.06), Measured.Exact(0.5));
Console.WriteLine(near);
```

```text
length = 0.1118033988749895 +/- 0.0670820393249937 [WARNING input run: near_limit: an input range limit or a seam is within two standard deviations (output length)]
```

An output that is unavailable (a jump across a place where the formula changes) has `IsAvailable` false;
to read its `Value` or `StdDev` throws an `ArchGeomException` of kind `Unavailable` with the reason. A call
with no usable output also throws that kind. A nominal value outside the range is an error, as in the plain call.

Every function marked as in scope in `docs/uncertainty-scope.md` has these forms. The overloads take
`double` values; the `float` calls are plain calls only.

## Number types

The `double` form uses 64-bit numbers and the `float` form uses 32-bit numbers.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-arch-geom/blob/main/CHANGELOG.md).

### C# 0.1.2

- NuGet package `RiceMath.ArchGeom` with the C library for five platforms (see Install).

### C# 0.1.0

- First C# release. Build it from a checkout, as in Install.
- It has every function of this page, in a `double` form and a `float` form.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-arch-geom/issues).
The C# files are in [the csharp folder](https://github.com/ricemath/ricemath-arch-geom/tree/main/csharp).

## Not callable

- `error_kind`: turns a status code into a kind; the assembly does this inside the exception, so no code reaches you.
- `error_kind_name`: turns a kind into its name; use the `ErrorKind` enum and `ToString()` instead.
- `stair_design`: It gives a record of several results; the single functions that it joins are in this language.
- `roof_areas`: It gives a record of several results; the single functions that it joins are in this language.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

# archgeom, for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-arch-geom/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-arch-geom/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-arch-geom/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-arch-geom/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-arch-geom/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-arch-geom/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-arch-geom/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-arch-geom/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-arch-geom/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-arch-geom/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-arch-geom/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-arch-geom/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-arch-geom/blob/main/cobol/README.md)

This library is a set of calculations for computer programs that work with building shapes.
It works out lengths, areas and volumes from numbers that you give.
Builders, designers and people who write calculation tools can use it.
For example, you can find the length of a sloping roof beam from its horizontal reach and roof steepness.
You can also find how much a roof shade covers a window.
You choose the units and the limits for each check.

The package `com.ricemath.archgeom` is the Java form of this library. It calls the C library of this
repository through the Foreign Function and Memory API of Java. It uses no JNI and no other package.

## Install

- Java 22 or newer. Run Java with `--enable-native-access=ALL-UNNAMED`.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-arch-geom</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-arch-geom:0.1.2'
```

If the registry does not have this version, build it from the source:

You need the C library `ricemath_arch_geom_capi` (`libricemath_arch_geom_capi.so` on Linux, `.dylib` on
macOS, `ricemath_arch_geom_capi.dll` on Windows). Build it with Rust:

```sh
git clone https://github.com/ricemath/ricemath-arch-geom
cd ricemath-arch-geom
cargo build --release -p ricemath-arch-geom-capi
javac --release 22 -d out $(find java/src/main/java -name '*.java')
jar --create --file ricemath-arch-geom.jar -C out .
```

Run your program with the jar and the path of the C library. The system property
`ricemath.arch-geom.lib` names the C library file:

```sh
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.arch-geom.lib=target/release/libricemath_arch_geom_capi.so \
  -cp ricemath-arch-geom.jar:. Rafter
```

- The library file is looked for in this order: the system property `ricemath.arch-geom.lib`, the
  environment variable `RICEMATH_ARCH_GEOM_LIB`, a copy packed in the jar, and then the system library
  path. If none works, the error names the property and the file name that it expected.

- Platforms in the jar of the package (`native/<os>-<arch>/`): `linux-x86_64`, `linux-aarch64`,
  `macos-x86_64`, `macos-aarch64` and `windows-x86_64`. The loader copies the file for your platform to
  a private temporary folder, loads it and removes it when the program ends. On another platform the
  error names the platform and the property `ricemath.arch-geom.lib`; set that property to your own build.

## Quick start

This is a complete program. It finds the length of a rafter that spans 4 units of horizontal reach on
a roof with a pitch (rise per run) of 0.75:

```java
import com.ricemath.archgeom.ArchGeom;

public final class Rafter {
    public static void main(String[] args) {
        double length = ArchGeom.rafterLength(4.0, 0.75);
        System.out.println("Rafter length: " + length);
    }
}
```

Its output:

```
Rafter length: 5.0
```

## Stair, framing and shading calls

| Plain call | Inputs and units | Result |
|---|---|---|
| `ArchGeom.winderTread(1.0,1.0,3.0,1.5)` | angle is in (0, pi) radians. inner_distance is nonnegative; stair_width is positive; walkline_distance is between zero and stair_width. Distances are L. Use double literals for double precision and float literals for single precision. Import `com.ricemath.archgeom.ArchGeom`. | narrow_width, walkline_width and wide_width are L; area is L². Framing returns `FramingList` with group records; window shading returns `WindowGridShade`. |
| `ArchGeom.flightClearHeight(3.0,4.0,2.0,5.0)` | total_rise and total_run are positive L. opening_start is in [0, total_run] L; opening_height is positive L. Use double literals for double precision and float literals for single precision. Import `com.ricemath.archgeom.ArchGeom`. | vertical and normal are clear heights in L; a negative value means the edge is below the nosing line. Framing returns `FramingList` with group records; window shading returns `WindowGridShade`. |
| `ArchGeom.winderClearHeight(2.0,3.0,1.0,5.0)` | turn is positive radians; opening_angle is in [0, turn] radians. winder_rise and opening_height are positive L. Use double literals for double precision and float literals for single precision. Import `com.ricemath.archgeom.ArchGeom`. | Vertical clear height in L. Framing returns `FramingList` with group records; window shading returns `WindowGridShade`. |
| `ArchGeom.headroomOpeningStart(3.0,4.0,5.0,2.0)` | total_rise, total_run and opening_height are positive L; min_clear is positive L and must not exceed opening_height. Use double literals for double precision and float literals for single precision. Import `com.ricemath.archgeom.ArchGeom`. | Distance from the first riser in L; it can exceed total_run. Framing returns `FramingList` with group records; window shading returns `WindowGridShade`. |
| `ArchGeom.stairLandings(3.0,0.2,1.6,0.3,1.0)` | total_rise, max_riser, max_flight_rise and tread_depth are positive L. landing_depth is nonnegative L. max_flight_rise must hold at least one riser. Use double literals for double precision and float literals for single precision. Import `com.ricemath.archgeom.ArchGeom`. | risers, flights, landings, risers_longest and risers_shortest are integer counts. riser, landing_height and total_run are L. Longer flights come first. Framing returns `FramingList` with group records; window shading returns `WindowGridShade`. |
| `ArchGeom.rafterCuts(0.5,0.75)` | pitch_a and pitch_b are positive rise/run ratios. Use double literals for double precision and float literals for single precision. Import `com.ricemath.archgeom.ArchGeom`. | backing_a, backing_b, side_cut_a and side_cut_b are radians. Framing returns `FramingList` with group records; window shading returns `WindowGridShade`. |
| `ArchGeom.hipRoofFraming(10.0,6.0,0.75,2.0)` | length, width and spacing are positive L; length must be at least width. pitch is a positive rise/run ratio. Use double literals for double precision and float literals for single precision. Import `com.ricemath.archgeom.ArchGeom`. | Each RafterGroup has integer kind (0 common, 1 hip, 2 jack), integer count and length in L. Common and hip groups precede the jack groups. Framing returns `FramingList` with group records; window shading returns `WindowGridShade`. |
| `ArchGeom.overhangFinsShade(new ArchGeom.FiniteOverhang(1.0,0.0,0.0,0.0),0.5,2.0,3.0,0.5,0.2)` | overhang is FiniteOverhang(projection, gap, left, right), in L, with positive projection and nonnegative other fields. fin_projection is nonnegative L. width and height are positive L. vertical_angle is in [0, pi/2) radians; abs(horizontal_angle) is less than pi/2. Use double literals for double precision and float literals for single precision. Import `com.ricemath.archgeom.ArchGeom`. | Shaded fraction in [0, 1], including overlap only once. Framing returns `FramingList` with group records; window shading returns `WindowGridShade`. |
| `ArchGeom.windowGridShade(new ArchGeom.FiniteOverhang(1.0,0.0,0.0,0.0),0.5,new ArchGeom.WindowGrid(2.0,3.0,0.2,0.2,2,1),0.5,0.2)` | overhang and fin_projection have the same units and ranges as overhang_fins_shade. grid is WindowGrid(window_width, window_height, spacing_x, spacing_y, columns, rows): positive window dimensions in L, nonnegative gaps in L, positive integer counts. Angles have the ranges of overhang_fins_shade. Use double literals for double precision and float literals for single precision. Import `com.ricemath.archgeom.ArchGeom`. | cells is a tuple of shaded areas in row-major order, in L². total is their sum in L². Framing returns `FramingList` with group records; window shading returns `WindowGridShade`. |

All numeric inputs must be finite. Invalid inputs and overflow use the error handling described on this page. The single precision forms take the same inputs and return the same fields.

### Examples

```java
System.out.println(java.util.Arrays.toString(ArchGeom.winderTread(1.0,1.0,3.0,1.5).toArray()));
System.out.println(java.util.Arrays.toString(ArchGeom.flightClearHeight(3.0,4.0,2.0,5.0).toArray()));
System.out.println(ArchGeom.winderClearHeight(2.0,3.0,1.0,5.0));
System.out.println(ArchGeom.headroomOpeningStart(3.0,4.0,5.0,2.0));
System.out.println(java.util.Arrays.toString(ArchGeom.stairLandings(3.0,0.2,1.6,0.3,1.0).toArray()));
System.out.println(java.util.Arrays.toString(ArchGeom.rafterCuts(0.5,0.75).toArray()));
System.out.println(java.util.Arrays.toString(ArchGeom.hipRoofFraming(10.0,6.0,0.75,2.0).toArray()));
System.out.println(ArchGeom.overhangFinsShade(new ArchGeom.FiniteOverhang(1.0,0.0,0.0,0.0),0.5,2.0,3.0,0.5,0.2));
System.out.println(java.util.Arrays.toString(ArchGeom.windowGridShade(new ArchGeom.FiniteOverhang(1.0,0.0,0.0,0.0),0.5,new ArchGeom.WindowGrid(2.0,3.0,0.2,0.2,2,1),0.5,0.2).toArray()));
```

```text
[1.092604979687581, 2.731512449218952, 4.370419918750324, 8.194537347656857]
[3.5, 2.8]
3.5
4.0
[15.0, 2.0, 1.0, 8.0, 7.0, 0.2, 1.6, 4.9]
[0.25068692312303453, 0.522710087975713, 1.0331130737016903, 0.6947382761967031]
[0.0, 4.0, 3.75, 1.0, 4.0, 4.802343178074636, 2.0, 8.0, 2.5]
0.22124281829231593
[1.092604979687581, 1.3274569097538955, 2.4200618894414765]
```

## Errors

When the library rejects an input, the method throws `ArchGeomException`. It is an unchecked exception.
The program does not stop and you can call the library again. The exception has these parts:

- `kind()`: an `ErrorKind`: `INVALID_INPUT`, `NOT_FINITE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
- `field()`: the name of the input that failed, for example `pitch`.
- `argument()`: the zero-based place of that input in the call, or -1.
- `reason()`: the reason in words.
- `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()`: extra details, empty when the
  library gives none.

A status code of the C library never reaches you as a number. Example with a pitch below zero:

```java
import com.ricemath.archgeom.ArchGeom;
import com.ricemath.archgeom.ArchGeomException;

public final class Bad {
    public static void main(String[] args) {
        try {
            ArchGeom.rafterLength(4.0, -1.0);
        } catch (ArchGeomException e) {
            System.out.println(e.kind() + " " + e.field() + " " + e.argument());
        }
    }
}
```

Its output:

```
INVALID_INPUT pitch 1
```

A wrong array size (for example an odd number of vertex values) throws `IllegalArgumentException`
before the library is called.

## Functions

Polygon tools: `polygonTriangulate`, `polygonClipHalfPlane`, `polygonClipConvex`,
and `polygonOffset` (double and float). See [Polygon tools](#polygon-tools).

Every function is a static method of `ArchGeom`. Use one length unit; areas use its square and volumes
its cube. Angles are in radians. Pitch is rise divided by run. The names below are the Java names in
lowerCamelCase. Where the text of an input says `plan_area`, the Java input is `planArea`.

- Each function has a `double` form and a `float` form. An integer literal picks the `float` form, so
  write `1.0` for the `double` form.
- A list of vertices is one array of x,y pairs: `new double[] {0, 0, 4, 0, 4, 3}`.
- A result with many numbers is a `record`, for example `HipValleyResult`. Its `toArray()` gives the
  numbers in order. A flag is a `boolean` and a count is a `long`.
- Limits are records that you fill: `StairLimits` and `FiniteOverhang`.
- `libraryVersion()` gives the version text of the C library.
- The C library has no callbacks, so no function is left out for that reason.

## Roof pitch and beam length

### pitchAngle

**Java:** `ArchGeom.pitchAngle(double rise, double run)` gives `double`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Tells you how steep a roof is as an angle. Use it when you know the height gained over a horizontal distance.

**Inputs:** `rise` (L), height gained, nonnegative; `run` (L), horizontal reach, positive.

**Result:** Slope angle in radians.

**It fails when:** An input is not finite or is outside its range.

**Method:** Uses the two-input inverse tangent of rise and run.

### pitchFromAngle

**Java:** `ArchGeom.pitchFromAngle(double angle)` gives `double`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Converts a roof angle to the height gained for each unit of horizontal distance. Use it when another tool gives you an angle.

**Inputs:** `angle` (radians), slope above horizontal, at least 0 and less than pi/2.

**Result:** Pitch as a ratio with no unit.

**It fails when:** The angle is not finite or is outside its range, or the result overflows.

**Method:** Takes the tangent of the angle.

### slopeFactor

**Java:** `ArchGeom.slopeFactor(double pitch)` gives `double`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Tells you how much longer a sloping line is than its horizontal reach. Use it to convert a horizontal length or area to one along the slope.

**Inputs:** `pitch` (ratio, no unit), rise per unit run, nonnegative.

**Result:** Length multiplier with no unit.

**It fails when:** Pitch is not finite or is negative, or the result overflows.

**Method:** Finds the length of a right triangle with sides one and pitch.

### rafterLength

**Java:** `ArchGeom.rafterLength(double run, double pitch)` gives `double`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. Add any overhang to the reach first. Make your own allowance for the ridge board.

**Inputs:** `run` (L), horizontal reach, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Length along the rafter (L).

**It fails when:** An input is not finite or is outside its range, or the length overflows.

**Method:** Multiplies the run by the slope factor.

## Stairs

### stairLayout

**Java:** `ArchGeom.stairLayout(double totalRise, double maxRiser, double tread)` gives `StairLayoutResult`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Splits a stair height into equal steps. Use it to find the number of steps and the floor space for a straight stair.

**Inputs:** `total_rise` (L), floor-to-floor height, positive; `max_riser` (L), your largest permitted step height, positive; `tread` (L), depth of each tread, positive.

**Result:** `StairLayout`: riser and tread counts; riser height, total horizontal run, nosing-line length and step sum (L); stair angle (radians). There is one fewer tread than risers. The upper floor is the last step.

**It fails when:** An input is not finite or is outside its range, more than 16,777,216 risers are needed, or a result overflows.

**Method:** Rounds the required riser count up, then divides the height equally.

### stairCheck

**Java:** `ArchGeom.stairCheck(double riser, double tread, StairLimits limits)` gives `StairCheckResult`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Checks a stair step against the limits you supply. Use it to see which of the height, depth and step-sum checks pass.

**Inputs:** `riser` (L), step height, positive; `tread` (L), step depth, positive; `limits` (`StairLimits`), your `riser_min`, `riser_max`, `tread_min`, `tread_max`, `step_sum_min` and `step_sum_max` (L), all nonnegative with each minimum at most its maximum.

**Result:** `StairCheck` with `riser_ok`, `tread_ok` and `step_sum_ok` flags. A value on a limit passes.

**It fails when:** An input or limit is not finite or is outside its range, or a minimum exceeds its maximum. A failed comparison returns a false flag, not an error.

**Method:** Compares the riser, tread and step sum with inclusive limits.

### spiralStairLayout

**Java:** `ArchGeom.spiralStairLayout(double totalRise, double maxRiser, double turn, double walklineRadius)` gives `SpiralStairLayoutResult`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Splits a turning stair into equal steps. Use it to find tread sizes along the path where a person walks.

**Inputs:** `total_rise` (L), total height, positive; `max_riser` (L), largest step height, positive; `turn` (radians), total rotation, positive with no upper bound; `walkline_radius` (L), distance from the centre to the walking path, positive.

**Result:** `SpiralStairLayout`: riser and tread counts; riser height (L); tread angle (radians); tread length along the walkline (L); walkline slope angle (radians); height gained per full turn (L).

**It fails when:** An input is not finite or positive, the count exceeds 16,777,216 risers, only one riser is needed, or a result overflows.

**Method:** Divides the height into equal risers and the turn among the treads.

## Ramps

### rampLayout

**Java:** `ArchGeom.rampLayout(double totalRise, double maxSlope, double maxRunRise, double landing)` gives `RampLayoutResult`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Splits a ramp into equal sloping runs with level landings between them. Use it to find how much horizontal space the ramp needs.

**Inputs:** `total_rise` (L), total height, positive; `max_slope` (ratio, no unit), your largest slope, positive; `max_run_rise` (L), your largest height gain per run, positive; `landing` (L), length of each intermediate landing, nonnegative.

**Result:** `RampLayout`: run count; rise, horizontal length and sloping length per run (L); total horizontal length including intermediate landings (L); slope angle (radians). End landings are not included.

**It fails when:** An input is not finite or is outside its range, more than 16,777,216 runs are needed, or a result overflows.

**Method:** Rounds the run count up and divides the rise equally at the supplied slope.

### rampCheck

**Java:** `ArchGeom.rampCheck(double rise, double run, double maxSlope, double maxRunRise)` gives `RampCheckResult`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Checks a ramp run against the slope and height limits you supply. Use it to see which limit a proposed run meets.

**Inputs:** `rise` (L), run height gain, positive; `run` (L), horizontal distance, positive; `max_slope` (ratio, no unit), your largest slope, positive; `max_run_rise` (L), your largest run height gain, positive.

**Result:** `RampCheck` with `slope_ok` and `rise_ok` flags. A value on a limit passes.

**It fails when:** An input is not finite or positive. A failed comparison returns a false flag, not an error.

**Method:** Compares rise divided by run and rise with the supplied upper limits.

### curvedRampSlopes

**Java:** `ArchGeom.curvedRampSlopes(double rise, double turn, double centreRadius, double width)` gives `CurvedRampSlopes`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Tells you how steep a curved ramp is at its inner edge, centre and outer edge. Use it because the shorter inner path is steeper than the outer path.

**Inputs:** `rise` (L), height gain, positive; `turn` (radians), rotation along the ramp, positive with no upper bound; `centre_radius` (L), radius of the centre path, positive; `width` (L), ramp width, positive and less than twice the centre radius.

**Result:** `CurvedRampSlopes`: `inner`, `centre` and `outer` slopes (ratios, no unit), and sloping `centre_length` (L).

**It fails when:** An input is not finite or is outside its range, or a result overflows.

**Method:** Divides rise by each horizontal arc length and finds the sloping centre length.

### resultantSlope

**Java:** `ArchGeom.resultantSlope(double running, double cross)` gives `double`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Combines steepness along a path with steepness across it. Use it to find the greatest slope on that surface.

**Inputs:** `running` (ratio, no unit), slope along the path; `cross` (ratio, no unit), slope across it; both finite, with either sign allowed.

**Result:** Nonnegative combined slope (ratio, no unit).

**It fails when:** An input is not finite or the result overflows.

**Method:** Finds the length of a right triangle whose sides are the two slopes.

## Flat shapes and volumes below surfaces

### polygonProps

**Java:** `ArchGeom.polygonProps(double[] vertices)` gives `PolygonProps`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Finds the area, edge length and balance point of a flat shape with straight sides. Use it for a floor outline or a site boundary.

**Inputs:** `vertices` (pairs of x and y coordinates, L), at least three finite points in boundary order, with nonzero area. Either direction is allowed. Edges must not cross; the function does not check crossings.

**Result:** `PolygonProps`: positive `area` and `signed_area` (L²), `perimeter` (L), and centroid coordinates `cx`, `cy` (L). Counterclockwise order gives positive signed area.

**It fails when:** There are fewer than three points, a coordinate is not finite, the calculated area is zero, or a result is not finite.

**Method:** Adds edge contributions relative to the first vertex using the shoelace method.

### polygonVolumeUnderPlane

**Java:** `ArchGeom.polygonVolumeUnderPlane(double[] vertices, double z0, double gx, double gy)` gives `double`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Finds how much space lies between a flat base shape and a sloping surface. Use it for a height that changes steadily across a site. Parts below zero height subtract from the volume.

**Inputs:** `vertices` (coordinate pairs, L), the same range as `polygon_props`; `z0` (L), surface height at the coordinate origin; `gx`, `gy` (ratios, no unit), height changes per unit x and y distance; these three values must be finite and may have either sign.

**Result:** Signed volume (L³).

**It fails when:** The boundary has fewer than three points, nonfinite coordinates or zero calculated area, another input is not finite, or the volume is not finite. Crossings are not checked.

**Method:** Multiplies the polygon area by the plane height at its centroid.

### polygonWithHolesProps

**Java:** `ArchGeom.polygonWithHolesProps(double[] outer, double[][] holes)` gives `PolygonProps`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Finds the usable area and balance point of a flat shape with openings. Use it for a floor with spaces to leave out. The edge length includes the edges of the openings.

**Inputs:** `outer` (coordinate pairs, L), the outer boundary; `holes` (list of boundaries, coordinate pairs, L), possibly empty. Each boundary needs at least three finite points and nonzero area, in either direction. The remaining area must be positive. Supply holes inside the outer boundary with no overlap or crossing; containment and intersections are not checked.

**Result:** `PolygonProps`: net area and signed area (L²), total boundary perimeter (L), and net centroid coordinates (L). Signed area follows the outer boundary direction.

**It fails when:** A boundary has too few points, a coordinate is not finite, a boundary has zero area, the net area is not positive, or a checked calculation is not finite.

**Method:** Subtracts hole areas and their area-weighted centre positions from the outer shape.

### gridVolume

**Java:** `ArchGeom.gridVolume(double[] heights, int columns, double dx, double dy, double datum)` gives `double`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Finds the volume above or below a chosen height from a grid of measured heights. Use it when site measurements are spaced equally in rows and columns. Heights below the chosen height subtract from the volume.

**Inputs:** `heights` (L), finite grid heights listed row by row; `columns` (count), at least 2, with an exact number of complete rows and at least 2 rows; `dx`, `dy` (L), positive column and row spacing; `datum` (L), finite reference height of either sign.

**Result:** Signed volume (L³).

**It fails when:** Heights or datum are not finite, the grid shape is invalid, spacing is not finite or positive, or the volume is not finite.

**Method:** Adds each cell area times the mean of its four corner heights above the datum.

### truncatedPrismVolume

**Java:** `ArchGeom.truncatedPrismVolume(double[] vertices, double[] heights)` gives `double`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Finds the volume over a triangular base with a height at each corner. Use it when a site surface is split into triangles. Negative heights subtract from the volume.

**Inputs:** `vertices` (exactly three x and y pairs, L), finite points forming a nonzero-area triangle; `heights` (exactly three values, L), finite heights at the corresponding corners, with either sign allowed.

**Result:** Signed volume (L³).

**It fails when:** A coordinate or height is not finite, the calculated triangle area is zero or NaN, or the volume is not finite.

**Method:** Multiplies the triangle area by the mean of its three corner heights.

## Solid volumes

### prismoidalVolume

**Java:** `ArchGeom.prismoidalVolume(double a1, double am, double a2, double length)` gives `double`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Finds a solid's volume from slices at its two ends and middle. Use it when the middle size helps describe a changing shape.

**Inputs:** `a1`, `am`, `a2` (L²), first-end, middle and second-end cross-section areas, nonnegative; `length` (L), distance between ends, positive.

**Result:** Volume (L³), exact for a prismoid.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Uses the prismoidal weighted average of the end and middle areas.

### averageEndAreaVolume

**Java:** `ArchGeom.averageEndAreaVolume(double a1, double a2, double length)` gives `double`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Estimates volume from the areas at two ends. Use it when you have end measurements but no middle measurement.

**Inputs:** `a1`, `a2` (L²), end cross-section areas, nonnegative; `length` (L), distance between ends, positive.

**Result:** Volume (L³), exact when cross-section area changes at a constant rate along the length.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Multiplies the mean of the end areas by the length.

### frustumVolume

**Java:** `ArchGeom.frustumVolume(double a1, double a2, double height)` gives `double`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Finds the volume of a pyramid with its tip cut off. Use it when the two parallel ends have the same shape at different sizes. One end may be a point.

**Inputs:** `a1`, `a2` (L²), areas of the similar parallel ends, nonnegative; `height` (L), perpendicular distance between ends, positive.

**Result:** Volume (L³).

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Uses the pyramid-frustum formula with the geometric mean of the end areas.

### coneFrustumVolume

**Java:** `ArchGeom.coneFrustumVolume(double r1, double r2, double height)` gives `double`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Finds the volume of a cone with its tip cut off. Use it for a solid with two circular parallel ends. One end may be a point.

**Inputs:** `r1`, `r2` (L), end radii, nonnegative; `height` (L), perpendicular distance between ends, positive.

**Result:** Volume (L³).

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Uses the circular cone-frustum formula.

### sphericalCapVolume

**Java:** `ArchGeom.sphericalCapVolume(double radius, double height)` gives `double`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Finds the volume of a rounded cap cut from a sphere. Use it when you know the sphere size and the cap height.

**Inputs:** `radius` (L), sphere radius, positive; `height` (L), distance from the cut plane to the cap top, from 0 through twice the radius, inclusive.

**Result:** Volume (L³); zero height gives zero volume.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

**Method:** Uses the spherical-cap formula.

## Roof surfaces and joins

### hipValley

**Java:** `ArchGeom.hipValley(double rise, double pitchA, double pitchB)` gives `HipValleyResult`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Finds the length and direction of a roof join above a right-angle corner. Use it for a hip or valley where two roof slopes meet.

**Inputs:** `rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), the two roof pitches, positive.

**Result:** `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

**It fails when:** An input is not finite or positive, or a result is not finite.

**Method:** Finds the intersection of two roof planes above a right-angle plan corner.

### hipValleyAtCorner

**Java:** `ArchGeom.hipValleyAtCorner(double rise, double pitchA, double pitchB, double corner)` gives `HipValleyResult`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Finds a roof join above a corner that need not be a right angle. Use it for a hip or valley above an angled building corner.

**Inputs:** `rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), roof pitches, positive; `corner` (radians), interior plan corner angle, greater than 0 and less than pi.

**Result:** `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

**It fails when:** An input is not finite or is outside its range, or a checked calculation is not finite.

**Method:** Solves the roof-plane intersection at the supplied corner angle.

### roofSurfaceArea

**Java:** `ArchGeom.roofSurfaceArea(double planArea, double pitch)` gives `double`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Finds how much sloping roof surface covers a horizontal area. Use it to estimate the area of roofing material for one roof plane.

**Inputs:** `plan_area` (L²), area seen from above, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Sloping surface area (L²).

**It fails when:** An input is not finite or is outside its range, or the area is not finite.

**Method:** Multiplies plan area by the slope factor.

### gableEndArea

**Java:** `ArchGeom.gableEndArea(double span, double pitch)` gives `double`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Finds the triangular wall area below a roof with two equal slopes. Use it when you know the full roof width and steepness.

**Inputs:** `span` (L), full width between the roof supports, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Gable triangle area (L²).

**It fails when:** An input is not finite or is outside its range, or the area is not finite.

**Method:** Uses the triangle area with the rise implied by half the span.

## Sun and window shade

### shadowAngles

**Java:** `ArchGeom.shadowAngles(double altitude, double azimuth, double wallAzimuth)` gives `ShadowAngles`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Tells you where the sun is relative to a wall. Use it before working out the shade from an overhang or fin. You supply the sun position.

**Inputs:** `altitude` (radians), sun angle above the horizon, from -pi/2 through pi/2; `azimuth` (radians), sun direction, from -TAU through TAU; `wall_azimuth` (radians), outward wall-normal direction in the same convention, from -TAU through TAU; all endpoints are included.

**Result:** `ShadowAngles`: horizontal angle in (-pi, pi] and vertical angle (radians), plus `facing`, true when the sun is above the horizon and in front of the wall. Check the flag before using shade functions.

**It fails when:** An input is not finite or is outside its range, or a result is not finite.

**Method:** Wraps the direction difference and projects the sun direction onto the wall's vertical plane.

### overhangShade

**Java:** `ArchGeom.overhangShade(double projection, double gap, double height, double verticalAngle)` gives `double`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Finds the part of a window's height shaded by an overhang. Use it when the overhang extends far enough on both sides that its ends do not affect the shade.

**Inputs:** `projection` (L), reach out from the wall, positive; `gap` (L), vertical distance above the window, nonnegative; `height` (L), window height, positive; `vertical_angle` (radians), vertical shadow angle, at least 0 and less than pi/2.

**Result:** Shaded height fraction, from 0 through 1, with no unit.

**It fails when:** An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows.

**Method:** Projects the overhang shadow down the wall and limits the covered height to the window.

### overhangProjection

**Java:** `ArchGeom.overhangProjection(double gap, double height, double verticalAngle, double fraction)` gives `double`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Finds how far an overhang must reach to shade a chosen part of a window. Use it when you have a shade target for a given sun direction.

**Inputs:** `gap` (L), vertical distance above the window, nonnegative; `height` (L), window height, positive; `vertical_angle` (radians), vertical shadow angle, greater than 0 and less than pi/2; `fraction` (no unit), wanted shaded height fraction, from 0 through 1, inclusive.

**Result:** Required projection (L) for an overhang whose side ends do not affect shade.

**It fails when:** An input is not finite or is outside its range, or the projection is not finite.

**Method:** Divides the required shadow drop by the tangent of the vertical shadow angle.

### finShade

**Java:** `ArchGeom.finShade(double projection, double gap, double width, double horizontalAngle)` gives `double`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Finds the part of a window's width shaded by a side fin. Use it for a fin on the sun side that is tall enough for its top and bottom ends to have no effect.

**Inputs:** `projection` (L), reach out from the wall, positive; `gap` (L), horizontal distance beside the window, nonnegative; `width` (L), window width, positive; `horizontal_angle` (radians), horizontal shadow angle, greater than -pi/2 and less than pi/2.

**Result:** Shaded width fraction, from 0 through 1, with no unit.

**It fails when:** An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows.

**Method:** Projects the fin shadow across the wall and limits the covered width to the window.

### finiteOverhangShade

**Java:** `ArchGeom.finiteOverhangShade(FiniteOverhang overhang, double width, double height, double verticalAngle, double horizontalAngle)` gives `double`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Finds the part of a window's area shaded by an overhang with a limited width. Use it when sunlight can pass around either end of the overhang.

**Inputs:** `overhang` (`FiniteOverhang`): `projection` (L), positive reach from the wall; `gap` (L), nonnegative height above the window; `left`, `right` (L), nonnegative extensions past the window edges. `width`, `height` (L), window sizes, positive; `vertical_angle` (radians), at least 0 and less than pi/2; `horizontal_angle` (radians), greater than -pi/2 and less than pi/2. Positive horizontal angles use the right extension; negative angles use the left.

**Result:** Shaded window area fraction, from 0 through 1, with no unit.

**It fails when:** An input or overhang field is not finite or is outside its range, or a checked calculation is not finite.

**Method:** Integrates the clipped shadow height across the window width.

## Circular arcs

### arcFromChordRise

**Java:** `ArchGeom.arcFromChordRise(double chord, double rise)` gives `ArcSegment`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Finds the circle size and curved length of an arch from its width and rise. Use it when you can measure the straight distance between the ends and the greatest height above that line.

**Inputs:** `chord` (L), straight distance between arc ends, positive; `rise` (L), greatest distance from chord to arc, positive. Rise may exceed half the chord for an arc larger than a semicircle.

**Result:** `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

**It fails when:** An input is not finite or positive, or a result is not finite.

**Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

### arcFromRadiusAngle

**Java:** `ArchGeom.arcFromRadiusAngle(double radius, double angle)` gives `ArcSegment`. A `float` call gives `float` (a record keeps `double` fields).

**In plain words:** Finds the size of a circular arc when you know its circle radius and angle. Use it to find the curved length or the area between the arc and its straight chord.

**Inputs:** `radius` (L), circle radius, positive; `angle` (radians), central angle, greater than 0 and less than TAU.

**Result:** `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

**It fails when:** An input is not finite or is outside its range, or a result is not finite.

**Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

Not in this language: prismoidal_volume_batch, average_end_area_volume_batch, frustum_volume_batch, cone_frustum_volume_batch, spherical_cap_volume_batch, batch_kernel

Not in this language: StairCheck::all_ok, RampCheck::all_ok, Float::from_f64, Float::from_u32, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::hypot, Float::sin, Float::cos, Float::tan, Float::atan, Float::atan2, Float::floor, Float::ceil, Float::to_count, Float::is_nan, Float::is_finite

### C functions without a Java method

The C header has two functions that have no method: `rm_archgeom_error_kind` and
`rm_archgeom_error_kind_name`. They turn a status code into a kind and its name. The package uses them
inside `ArchGeomException`, because a status code never goes back to you as a number. Use `kind()` and
`getMessage()` instead.


## Number types

The `double` form uses 64-bit numbers and the `float` form uses 32-bit numbers. A `float` result of a
record is given as a `double` with the same value. The `float` forms of `StairLimits` and
`FiniteOverhang` round the limits to `float`.

## Release notes

Newest first. These are the notes that a Java user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-arch-geom/blob/main/CHANGELOG.md).

### Java 0.1.2

- First Java release in this repository. Follow the Install steps to use it.
- It has every function of this page, in a `double` form and a `float` form.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-arch-geom/issues).
The Java files are in [the java folder](https://github.com/ricemath/ricemath-arch-geom/tree/main/java).

## Polygon tools

`ArchGeom.polygonTriangulate(vertices)` returns flat zero-based index triples.
`ArchGeom.polygonClipHalfPlane(vertices, lineStart, lineEnd)` returns flat x,y pairs
on the left of the directed line, including its boundary.
`ArchGeom.polygonClipConvex(vertices, clip)` returns the intersection with a strictly
convex clip ring. An empty intersection gives an empty array.
`ArchGeom.polygonOffset(vertices, distance, miterLimit)` returns a mitred or bevelled ring.
Positive distance grows the ring; negative distance shrinks it. The miter limit is positive.

Coordinates and distance use one length unit. Indices and the miter limit have no unit.
Each method also accepts float arrays (and float distance and limit), evaluating in float.
Java manages output and scratch buffers. Rings have at least three finite vertices, nonzero
area, no crossings, touches, repeated closing point or consecutive collinear corners.
Either orientation is accepted. Invalid rings, disconnected cuts, vanished offsets and
self-intersecting offsets raise `ArchGeomException`, with the C argument and error detail.

```java
long[] triangles = ArchGeom.polygonTriangulate(new double[] {0, 0, 4, 0, 0, 3});
// [0, 1, 2]
double[] grown = ArchGeom.polygonOffset(new double[] {0, 0, 4, 0, 4, 4, 0, 4}, 1.0, 2.0);
// [-1, -1, 5, -1, 5, 5, -1, 5]
double[] clipped = ArchGeom.polygonClipHalfPlane(new double[] {0, 0, 4, 0, 0, 3},
    new double[] {0, 0}, new double[] {4, 0});
// [0, 0, 4, 0, 0, 3]
double[] overlap = ArchGeom.polygonClipConvex(new double[] {0, 0, 4, 0, 0, 3},
    new double[] {0, 0, 4, 0, 0, 3});
// [0, 0, 4, 0, 0, 3]
```

`PolygonToolsTest` checks these examples and all four reference files in place.


## Uncertainty

Every in-scope function (see `docs/uncertainty-scope.md`) has an overload of the same name that takes one
`Measured` per plain input, in the plain order (`Measured.exact` for an exact input; a finite overhang is
an `ArchGeom.MeasuredFiniteOverhang`). A function with one output returns a `PropagationResult`; the
others return `PropagationOutputs` (read an output by name or place). The lower-level `...Propagate`
methods take the values, the standard deviations and a correlation matrix (`null` is the identity) and
call the C function `rm_arch_geom_<name>_propagate`. A near-limit result keeps all values and carries a
`near_limit` warning, shown by `warnings()`, `toString()` and one `System.Logger` WARNING. An output with
no usable uncertainty is unavailable; a call with no usable output throws `ArchGeomException` of kind
`OUTPUT_UNAVAILABLE`. A bad correlation matrix gives `INVALID_CORRELATION`. `truncated_prism_volume` has
no C `_propagate` export yet, so it has no uncertain overload.

## Plain and uncertain calls side by side

Plain calls do not change: the `double` and `float` methods keep their signatures, return types, errors
and result bits, and an uncertain call is a separate overload that takes `Measured` arguments.

```java
double plain = ArchGeom.pitchAngle(3.0, 12.0);
PropagationResult withUncertainty = ArchGeom.pitchAngle(new Measured(3.0, 0.1), Measured.exact(12.0));
// withUncertainty.value() is equal to plain; withUncertainty.stdDev() is the propagated spread
```

## Technical notes

For maintainers.

### Memory and threads

Each call makes its own confined `Arena`, and the arena is closed when the call ends. No memory is kept
after a call. The C library has no state, so the methods are safe to call from many threads.

### Tests

The tests in `java/src/test/java` are plain Java programs with a `main`. `tools/gate.sh` compiles and
runs them. They replay the shared case files of the repository at the same tolerance as the other
bindings, check that each function of the C header has a method or a reason on this page, check errors,
and call the library from 4 threads. Run them with `--enable-native-access=ALL-UNNAMED`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Whole task functions

`ArchGeom.roofAreas(int kind, double length, double width, double pitch, double overhang)`: Rectangular gable (kind 0) or hip (kind 1) roof; length, width and pitch must be positive, overhang nonnegative. A hip roof requires length at least width. Returns plan_area, roof_area, eave_length, ridge_length, rake_length, hip_length, gable_wall_area, rise and rafter_length.

`ArchGeom.stairDesign(double totalRise, double maxRiser, double tread, StairLimits limits, double openingHeight, double minClear)`: Combines stair layout, caller limit checks and opening position. Lengths use one unit. All six limits come from the caller. opening_height and min_clear are positive, with min_clear no greater than opening_height. The result includes layout values, check flags and an opening position with a presence flag (absent for a single riser). Both methods also accept float arguments. StairDesign has layout(), check(), allOk() and OptionalDouble openingStart().

# archgeom, for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-arch-geom/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-arch-geom/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-arch-geom/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-arch-geom/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-arch-geom/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-arch-geom/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-arch-geom/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-arch-geom/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-arch-geom/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-arch-geom/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-arch-geom/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-arch-geom/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-arch-geom/blob/main/cobol/README.md)

This library is a set of calculations for computer programs that work with building shapes.
It works out lengths, areas and volumes from numbers that you give.
Builders, designers and people who write calculation tools can use it.
For example, you can find the length of a sloping roof beam from its horizontal reach and roof steepness.
You can also find how much a roof shade covers a window.
You choose the units and the limits for each check.

The package `com.ricemath.archgeom.kotlin` is the Kotlin form of this library. It is a thin layer over the
Java package `com.ricemath.archgeom`. The layer gives named and default arguments and results with field
names. All calculation is in the C library of this repository.

## Install

- Use it on the desktop or on a server, with Java 22 or later. It does not run on Android.
- Run Java with `--enable-native-access=ALL-UNNAMED`.
- You need the C library `ricemath_arch_geom_capi` (`libricemath_arch_geom_capi.so` on Linux). Build it
  with Rust, then build the Java classes and the Kotlin classes from the source folders with `javac` and
  `kotlinc`:

```sh
git clone https://github.com/ricemath/ricemath-arch-geom
cd ricemath-arch-geom
cargo build --release -p ricemath-arch-geom-capi
javac --release 22 -d out/java $(find java/src/main/java -name '*.java')
kotlinc -jvm-target 22 -cp out/java -d out/kotlin $(find kotlin/src/main/kotlin -name '*.kt')
```

Run your program with `out/java`, `out/kotlin` and the Kotlin standard library on the class path. Set the
system property `ricemath.arch-geom.lib` to the path of the C library:

```sh
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.arch-geom.lib=target/release/libricemath_arch_geom_capi.so \
  -cp out/java:out/kotlin:kotlin-stdlib.jar RafterKt
```

## Quick start

This is a complete program. It finds the length of a rafter that spans 4 units of horizontal reach on
a roof with a pitch (rise per run) of 0.75:

```kotlin
import com.ricemath.archgeom.kotlin.rafterLength

fun main() {
    val length = rafterLength(run = 4.0, pitch = 0.75)
    println("Rafter length: $length")
}
```

Its output:

```
Rafter length: 5.0
```

## Errors

When the library rejects an input, the call throws `ArchGeomException`. It is an unchecked exception.
The program does not stop and you can call the library again. Read these parts of it:

- `kind()`: an `ErrorKind`, for example `INVALID_INPUT` or `NOT_FINITE`.
- `field()`: the name of the input that failed, for example `pitch`.
- `argument()`: the zero-based place of that input in the call, or -1.
- `reason()`: the reason in words.

Example with a pitch below zero:

```kotlin
import com.ricemath.archgeom.kotlin.ArchGeomException
import com.ricemath.archgeom.kotlin.rafterLength

fun main() {
    try {
        rafterLength(run = 4.0, pitch = -1.0)
    } catch (e: ArchGeomException) {
        println("${e.kind()} ${e.field()} ${e.argument()}")
    }
}
```

Its output:

```
INVALID_INPUT pitch 1
```

## Results with a standard deviation

A call that takes `Measured` values gives a standard deviation with the value. Make a measured value with
`measured(value, stdDev)`. Leave out `stdDev` for an exact value. A call with one output gives a
`PropagationResult`: read `value()` and `stdDev()`. A call with many outputs gives `PropagationOutputs`:
read an output by name or by place. `warnings()` lists the notes of a result, for example `near_limit`
when an input is near a limit. An output that has no usable standard deviation is unavailable: reading
it throws `ArchGeomException` of kind `OUTPUT_UNAVAILABLE`. The calls with `Propagate` in the name take
arrays of values and standard deviations, and a correlation matrix (leave it out for independent inputs).

```kotlin
import com.ricemath.archgeom.kotlin.measured
import com.ricemath.archgeom.kotlin.rafterLength

fun main() {
    val result = rafterLength(run = measured(4.0, 0.1), pitch = measured(0.75))
    println("value ${result.value()}")
    println("std dev ${result.stdDev()}")
    println("warnings ${result.warnings()}")
}
```

Its output:

```
value 5.0
std dev 0.125
warnings []
```

## Functions

Every function is a top-level function of the package. Use one length unit; areas use its square and volumes
its cube. Angles are in radians. Pitch is rise divided by run. The names below are the Kotlin names in
lowerCamelCase. Each function has a `Double` form and a `Float` form. A list of vertices is one array of
x,y pairs, for example `doubleArrayOf(0.0, 0.0, 4.0, 0.0, 4.0, 3.0)`. A result with many numbers is a
record, for example `HipValleyResult`; its `toArray()` gives the numbers in order.

<!-- functions:start -->

| Call | Inputs | Result |
|---|---|---|
| `pitchAngle(rise: Double, run: Double): Double` Also a `Float` form, a `Measured` form that gives a standard deviation, `pitchAnglePropagate`. | `rise` (L), height gained, nonnegative; `run` (L), horizontal reach, positive. | Slope angle in radians. |
| `pitchFromAngle(angle: Double): Double` Also a `Float` form, a `Measured` form that gives a standard deviation, `pitchFromAnglePropagate`. | `angle` (radians), slope above horizontal, at least 0 and less than pi/2. | Pitch as a ratio with no unit. |
| `slopeFactor(pitch: Double): Double` Also a `Float` form, a `Measured` form that gives a standard deviation, `slopeFactorPropagate`. | `pitch` (ratio, no unit), rise per unit run, nonnegative. | Length multiplier with no unit. |
| `rafterLength(run: Double, pitch: Double): Double` Also a `Float` form, a `Measured` form that gives a standard deviation, `rafterLengthPropagate`. | `run` (L), horizontal reach, positive; `pitch` (ratio, no unit), roof steepness, nonnegative. | Length along the rafter (L). |
| `stairLayout(totalRise: Double, maxRiser: Double, tread: Double): StairLayoutResult` Also a `Float` form, a `Measured` form that gives a standard deviation, `stairLayoutPropagate`. | `total_rise` (L), floor-to-floor height, positive; `max_riser` (L), your largest permitted step height, positive; `tread` (L), depth of each tread, positive. | `StairLayout`: riser and tread counts; riser height, total horizontal run, nosing-line length and step sum (L); stair angle (radians). There is one fewer tread than risers. The upper floor is the last step. |
| `stairCheck(riser: Double, tread: Double, limits: StairLimits): StairCheckResult` Also a `Float` form. | `riser` (L), step height, positive; `tread` (L), step depth, positive; `limits` (`StairLimits`), your `riser_min`, `riser_max`, `tread_min`, `tread_max`, `step_sum_min` and `step_sum_max` (L), all nonnegative with each minimum at most its maximum. | `StairCheck` with `riser_ok`, `tread_ok` and `step_sum_ok` flags. A value on a limit passes. |
| `spiralStairLayout(totalRise: Double, maxRiser: Double, turn: Double, walklineRadius: Double): SpiralStairLayoutResult` Also a `Float` form, a `Measured` form that gives a standard deviation, `spiralStairLayoutPropagate`. | `total_rise` (L), total height, positive; `max_riser` (L), largest step height, positive; `turn` (radians), total rotation, positive with no upper bound; `walkline_radius` (L), distance from the centre to the walking path, positive. | `SpiralStairLayout`: riser and tread counts; riser height (L); tread angle (radians); tread length along the walkline (L); walkline slope angle (radians); height gained per full turn (L). |
| `rampLayout(totalRise: Double, maxSlope: Double, maxRunRise: Double, landing: Double): RampLayoutResult` Also a `Float` form, a `Measured` form that gives a standard deviation, `rampLayoutPropagate`. | `total_rise` (L), total height, positive; `max_slope` (ratio, no unit), your largest slope, positive; `max_run_rise` (L), your largest height gain per run, positive; `landing` (L), length of each intermediate landing, nonnegative. | `RampLayout`: run count; rise, horizontal length and sloping length per run (L); total horizontal length including intermediate landings (L); slope angle (radians). End landings are not included. |
| `rampCheck(rise: Double, run: Double, maxSlope: Double, maxRunRise: Double): RampCheckResult` Also a `Float` form. | `rise` (L), run height gain, positive; `run` (L), horizontal distance, positive; `max_slope` (ratio, no unit), your largest slope, positive; `max_run_rise` (L), your largest run height gain, positive. | `RampCheck` with `slope_ok` and `rise_ok` flags. A value on a limit passes. |
| `curvedRampSlopes(rise: Double, turn: Double, centreRadius: Double, width: Double): CurvedRampSlopes` Also a `Float` form, a `Measured` form that gives a standard deviation, `curvedRampSlopesPropagate`. | `rise` (L), height gain, positive; `turn` (radians), rotation along the ramp, positive with no upper bound; `centre_radius` (L), radius of the centre path, positive; `width` (L), ramp width, positive and less than twice the centre radius. | `CurvedRampSlopes`: `inner`, `centre` and `outer` slopes (ratios, no unit), and sloping `centre_length` (L). |
| `resultantSlope(running: Double, cross: Double): Double` Also a `Float` form, a `Measured` form that gives a standard deviation, `resultantSlopePropagate`. | `running` (ratio, no unit), slope along the path; `cross` (ratio, no unit), slope across it; both finite, with either sign allowed. | Nonnegative combined slope (ratio, no unit). |
| `polygonProps(vertices: DoubleArray): PolygonProps` Also a `Float` form. | `vertices` (pairs of x and y coordinates, L), at least three finite points in boundary order, with nonzero area. Either direction is allowed. Edges must not cross; the function does not check crossings. | `PolygonProps`: positive `area` and `signed_area` (L²), `perimeter` (L), and centroid coordinates `cx`, `cy` (L). Counterclockwise order gives positive signed area. |
| `polygonVolumeUnderPlane(vertices: DoubleArray, z0: Double, gx: Double, gy: Double): Double` Also a `Float` form. | `vertices` (coordinate pairs, L), the same range as `polygon_props`; `z0` (L), surface height at the coordinate origin; `gx`, `gy` (ratios, no unit), height changes per unit x and y distance; these three values must be finite and may have either sign. | Signed volume (L³). |
| `polygonWithHolesProps(outer: DoubleArray, holes: Array<DoubleArray>): PolygonProps` Also a `Float` form. | `outer` (coordinate pairs, L), the outer boundary; `holes` (list of boundaries, coordinate pairs, L), possibly empty. Each boundary needs at least three finite points and nonzero area, in either direction. The remaining area must be positive. Supply holes inside the outer boundary with no overlap or crossing; containment and intersections are not checked. | `PolygonProps`: net area and signed area (L²), total boundary perimeter (L), and net centroid coordinates (L). Signed area follows the outer boundary direction. |
| `gridVolume(heights: DoubleArray, columns: Int, dx: Double, dy: Double, datum: Double): Double` Also a `Float` form. | `heights` (L), finite grid heights listed row by row; `columns` (count), at least 2, with an exact number of complete rows and at least 2 rows; `dx`, `dy` (L), positive column and row spacing; `datum` (L), finite reference height of either sign. | Signed volume (L³). |
| `truncatedPrismVolume(vertices: DoubleArray, heights: DoubleArray): Double` Also a `Float` form. | `vertices` (exactly three x and y pairs, L), finite points forming a nonzero-area triangle; `heights` (exactly three values, L), finite heights at the corresponding corners, with either sign allowed. | Signed volume (L³). |
| `prismoidalVolume(a1: Double, am: Double, a2: Double, length: Double): Double` Also a `Float` form, a `Measured` form that gives a standard deviation, `prismoidalVolumePropagate`. | `a1`, `am`, `a2` (L²), first-end, middle and second-end cross-section areas, nonnegative; `length` (L), distance between ends, positive. | Volume (L³), exact for a prismoid. |
| `averageEndAreaVolume(a1: Double, a2: Double, length: Double): Double` Also a `Float` form, a `Measured` form that gives a standard deviation, `averageEndAreaVolumePropagate`. | `a1`, `a2` (L²), end cross-section areas, nonnegative; `length` (L), distance between ends, positive. | Volume (L³), exact when cross-section area changes at a constant rate along the length. |
| `frustumVolume(a1: Double, a2: Double, height: Double): Double` Also a `Float` form, a `Measured` form that gives a standard deviation, `frustumVolumePropagate`. | `a1`, `a2` (L²), areas of the similar parallel ends, nonnegative; `height` (L), perpendicular distance between ends, positive. | Volume (L³). |
| `coneFrustumVolume(r1: Double, r2: Double, height: Double): Double` Also a `Float` form, a `Measured` form that gives a standard deviation, `coneFrustumVolumePropagate`. | `r1`, `r2` (L), end radii, nonnegative; `height` (L), perpendicular distance between ends, positive. | Volume (L³). |
| `sphericalCapVolume(radius: Double, height: Double): Double` Also a `Float` form, a `Measured` form that gives a standard deviation, `sphericalCapVolumePropagate`. | `radius` (L), sphere radius, positive; `height` (L), distance from the cut plane to the cap top, from 0 through twice the radius, inclusive. | Volume (L³); zero height gives zero volume. |
| `hipValley(rise: Double, pitchA: Double, pitchB: Double): HipValleyResult` Also a `Float` form, a `Measured` form that gives a standard deviation, `hipValleyPropagate`. | `rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), the two roof pitches, positive. | `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians). |
| `hipValleyAtCorner(rise: Double, pitchA: Double, pitchB: Double, corner: Double): HipValleyResult` Also a `Float` form, a `Measured` form that gives a standard deviation, `hipValleyAtCornerPropagate`. | `rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), roof pitches, positive; `corner` (radians), interior plan corner angle, greater than 0 and less than pi. | `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians). |
| `roofSurfaceArea(planArea: Double, pitch: Double): Double` Also a `Float` form, a `Measured` form that gives a standard deviation, `roofSurfaceAreaPropagate`. | `plan_area` (L²), area seen from above, positive; `pitch` (ratio, no unit), roof steepness, nonnegative. | Sloping surface area (L²). |
| `gableEndArea(span: Double, pitch: Double): Double` Also a `Float` form, a `Measured` form that gives a standard deviation, `gableEndAreaPropagate`. | `span` (L), full width between the roof supports, positive; `pitch` (ratio, no unit), roof steepness, nonnegative. | Gable triangle area (L²). |
| `shadowAngles(altitude: Double, azimuth: Double, wallAzimuth: Double): ShadowAngles` Also a `Float` form, a `Measured` form that gives a standard deviation, `shadowAnglesPropagate`. | `altitude` (radians), sun angle above the horizon, from -pi/2 through pi/2; `azimuth` (radians), sun direction, from -TAU through TAU; `wall_azimuth` (radians), outward wall-normal direction in the same convention, from -TAU through TAU; all endpoints are included. | `ShadowAngles`: horizontal angle in (-pi, pi] and vertical angle (radians), plus `facing`, true when the sun is above the horizon and in front of the wall. Check the flag before using shade functions. |
| `overhangShade(projection: Double, gap: Double, height: Double, verticalAngle: Double): Double` Also a `Float` form, a `Measured` form that gives a standard deviation, `overhangShadePropagate`. | `projection` (L), reach out from the wall, positive; `gap` (L), vertical distance above the window, nonnegative; `height` (L), window height, positive; `vertical_angle` (radians), vertical shadow angle, at least 0 and less than pi/2. | Shaded height fraction, from 0 through 1, with no unit. |
| `overhangProjection(gap: Double, height: Double, verticalAngle: Double, fraction: Double): Double` Also a `Float` form, a `Measured` form that gives a standard deviation, `overhangProjectionPropagate`. | `gap` (L), vertical distance above the window, nonnegative; `height` (L), window height, positive; `vertical_angle` (radians), vertical shadow angle, greater than 0 and less than pi/2; `fraction` (no unit), wanted shaded height fraction, from 0 through 1, inclusive. | Required projection (L) for an overhang whose side ends do not affect shade. |
| `finShade(projection: Double, gap: Double, width: Double, horizontalAngle: Double): Double` Also a `Float` form, a `Measured` form that gives a standard deviation, `finShadePropagate`. | `projection` (L), reach out from the wall, positive; `gap` (L), horizontal distance beside the window, nonnegative; `width` (L), window width, positive; `horizontal_angle` (radians), horizontal shadow angle, greater than -pi/2 and less than pi/2. | Shaded width fraction, from 0 through 1, with no unit. |
| `finiteOverhangShade(overhang: FiniteOverhang, width: Double, height: Double, verticalAngle: Double, horizontalAngle: Double): Double` Also a `Float` form, a `Measured` form that gives a standard deviation, `finiteOverhangShadePropagate`. | `overhang` (`FiniteOverhang`): `projection` (L), positive reach from the wall; `gap` (L), nonnegative height above the window; `left`, `right` (L), nonnegative extensions past the window edges. `width`, `height` (L), window sizes, positive; `vertical_angle` (radians), at least 0 and less than pi/2; `horizontal_angle` (radians), greater than -pi/2 and less than pi/2. Positive horizontal angles use the right extension; negative angles use the left. | Shaded window area fraction, from 0 through 1, with no unit. |
| `arcFromChordRise(chord: Double, rise: Double): ArcSegment` Also a `Float` form, a `Measured` form that gives a standard deviation, `arcFromChordRisePropagate`. | `chord` (L), straight distance between arc ends, positive; `rise` (L), greatest distance from chord to arc, positive. Rise may exceed half the chord for an arc larger than a semicircle. | `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²). |
| `arcFromRadiusAngle(radius: Double, angle: Double): ArcSegment` Also a `Float` form, a `Measured` form that gives a standard deviation, `arcFromRadiusAnglePropagate`. | `radius` (L), circle radius, positive; `angle` (radians), central angle, greater than 0 and less than TAU. | `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²). |
| `prismoidal_volume_batch` | Not in this package. | The Java package has no whole-column call. |
| `average_end_area_volume_batch` | Not in this package. | The Java package has no whole-column call. |
| `frustum_volume_batch` | Not in this package. | The Java package has no whole-column call. |
| `cone_frustum_volume_batch` | Not in this package. | The Java package has no whole-column call. |
| `spherical_cap_volume_batch` | Not in this package. | The Java package has no whole-column call. |
| `batch_kernel` | Not in this package. | The Java package has no whole-column call. |
| `libraryVersion(): String`  |  | the version text |
| `winderTread(angle: Double, innerDistance: Double, stairWidth: Double, walklineDistance: Double): WinderTread` Also a `Float` form, a `Measured` form that gives a standard deviation, `winderTreadPropagate`. | finite angle input; finite innerDistance input; finite stairWidth input; finite walklineDistance input | the computed result |
| `flightClearHeight(totalRise: Double, totalRun: Double, openingStart: Double, openingHeight: Double): FlightClearance` Also a `Float` form, a `Measured` form that gives a standard deviation, `flightClearHeightPropagate`. | finite totalRise input; finite totalRun input; finite openingStart input; finite openingHeight input | the computed result |
| `winderClearHeight(turn: Double, winderRise: Double, openingAngle: Double, openingHeight: Double): Double` Also a `Float` form, a `Measured` form that gives a standard deviation, `winderClearHeightPropagate`. | finite turn input; finite winderRise input; finite openingAngle input; finite openingHeight input | the computed result |
| `headroomOpeningStart(totalRise: Double, totalRun: Double, openingHeight: Double, minClear: Double): Double` Also a `Float` form, a `Measured` form that gives a standard deviation, `headroomOpeningStartPropagate`. | finite totalRise input; finite totalRun input; finite openingHeight input; finite minClear input | the computed result |
| `stairLandings(totalRise: Double, maxRiser: Double, maxFlightRise: Double, treadDepth: Double, landingDepth: Double): LandingLayout` Also a `Float` form, a `Measured` form that gives a standard deviation, `stairLandingsPropagate`. | finite totalRise input; finite maxRiser input; finite maxFlightRise input; finite treadDepth input; finite landingDepth input | the computed result |
| `rafterCuts(pitchA: Double, pitchB: Double): RafterCuts` Also a `Float` form, a `Measured` form that gives a standard deviation, `rafterCutsPropagate`. | finite pitchA input; finite pitchB input | the computed result |
| `hipRoofFraming(length: Double, width: Double, pitch: Double, spacing: Double): FramingList` Also a `Float` form. | the length input; the width input; the pitch input; the spacing input | the computed result |
| `overhangFinsShade(overhang: FiniteOverhang, finProjection: Double, width: Double, height: Double, verticalAngle: Double, horizontalAngle: Double): Double` Also a `Float` form, a `Measured` form that gives a standard deviation, `overhangFinsShadePropagate`. | the overhang input; the finProjection input; the width input; the height input; the verticalAngle input; the horizontalAngle input | the computed result |
| `windowGridShade(overhang: FiniteOverhang, finProjection: Double, grid: WindowGrid, verticalAngle: Double, horizontalAngle: Double): WindowGridShade` Also a `Float` form. | the overhang input; the finProjection input; the grid input; the verticalAngle input; the horizontalAngle input | the computed result |
| `polygonTriangulate(vertices: DoubleArray): LongArray` Also a `Float` form. | flat x,y pairs of a finite simple ring | flat zero-based triangle index triples |
| `polygonClipHalfPlane(vertices: DoubleArray, lineStart: DoubleArray, lineEnd: DoubleArray): DoubleArray` Also a `Float` form. | flat x,y pairs of a finite simple ring; two coordinates of the line start; two coordinates of the line end | flat x,y pairs; an empty array for an empty clip |
| `polygonClipConvex(vertices: DoubleArray, clip: DoubleArray): DoubleArray` Also a `Float` form. | flat x,y pairs of a finite simple ring; flat x,y pairs of the convex clip ring | flat x,y pairs; an empty array for an empty clip |
| `polygonOffset(vertices: DoubleArray, distance: Double, miterLimit: Double): DoubleArray` Also a `Float` form. | flat x,y pairs of a finite simple ring; signed offset distance; positive limit on the mitre ratio | flat x,y pairs; an empty array for an empty clip |
| `roofAreas(kind: Int, length: Double, width: Double, pitch: Double, overhang: Double): RoofAreas` Also a `Float` form. | 0 for gable, 1 for hip (requires length at least width); positive length; positive width; positive pitch; nonnegative overhang | areas and lengths |
| `stairDesign(totalRise: Double, maxRiser: Double, tread: Double, limits: StairLimits, openingHeight: Double, minClear: Double): StairDesign` Also a `Float` form. | positive total rise; positive largest riser; positive tread; caller limits; positive opening height; positive clearance no greater than opening height | layout, checks and optional opening position |

Not in this language: StairCheck::all_ok, RampCheck::all_ok, Float::from_f64, Float::from_u32, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::hypot, Float::sin, Float::cos, Float::tan, Float::atan, Float::atan2, Float::floor, Float::ceil, Float::to_count, Float::is_nan, Float::is_finite, prismoidal_volume_batch, average_end_area_volume_batch, frustum_volume_batch, cone_frustum_volume_batch, spherical_cap_volume_batch, batch_kernel

### pitchAngle

**Kotlin:** `pitchAngle(rise: Double, run: Double): Double`

**In plain words:** Tells you how steep a roof is as an angle. Use it when you know the height gained over a horizontal distance.

### pitchFromAngle

**Kotlin:** `pitchFromAngle(angle: Double): Double`

**In plain words:** Converts a roof angle to the height gained for each unit of horizontal distance. Use it when another tool gives you an angle.

### slopeFactor

**Kotlin:** `slopeFactor(pitch: Double): Double`

**In plain words:** Tells you how much longer a sloping line is than its horizontal reach. Use it to convert a horizontal length or area to one along the slope.

### rafterLength

**Kotlin:** `rafterLength(run: Double, pitch: Double): Double`

**In plain words:** Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. Add any overhang to the reach first. Make your own allowance for the ridge board.

### stairLayout

**Kotlin:** `stairLayout(totalRise: Double, maxRiser: Double, tread: Double): StairLayoutResult`

**In plain words:** Splits a stair height into equal steps. Use it to find the number of steps and the floor space for a straight stair.

### stairCheck

**Kotlin:** `stairCheck(riser: Double, tread: Double, limits: StairLimits): StairCheckResult`

**In plain words:** Checks a stair step against the limits you supply. Use it to see which of the height, depth and step-sum checks pass.

### spiralStairLayout

**Kotlin:** `spiralStairLayout(totalRise: Double, maxRiser: Double, turn: Double, walklineRadius: Double): SpiralStairLayoutResult`

**In plain words:** Splits a turning stair into equal steps. Use it to find tread sizes along the path where a person walks.

### rampLayout

**Kotlin:** `rampLayout(totalRise: Double, maxSlope: Double, maxRunRise: Double, landing: Double): RampLayoutResult`

**In plain words:** Splits a ramp into equal sloping runs with level landings between them. Use it to find how much horizontal space the ramp needs.

### rampCheck

**Kotlin:** `rampCheck(rise: Double, run: Double, maxSlope: Double, maxRunRise: Double): RampCheckResult`

**In plain words:** Checks a ramp run against the slope and height limits you supply. Use it to see which limit a proposed run meets.

### curvedRampSlopes

**Kotlin:** `curvedRampSlopes(rise: Double, turn: Double, centreRadius: Double, width: Double): CurvedRampSlopes`

**In plain words:** Tells you how steep a curved ramp is at its inner edge, centre and outer edge. Use it because the shorter inner path is steeper than the outer path.

### resultantSlope

**Kotlin:** `resultantSlope(running: Double, cross: Double): Double`

**In plain words:** Combines steepness along a path with steepness across it. Use it to find the greatest slope on that surface.

### polygonProps

**Kotlin:** `polygonProps(vertices: DoubleArray): PolygonProps`

**In plain words:** Finds the area, edge length and balance point of a flat shape with straight sides. Use it for a floor outline or a site boundary.

### polygonVolumeUnderPlane

**Kotlin:** `polygonVolumeUnderPlane(vertices: DoubleArray, z0: Double, gx: Double, gy: Double): Double`

**In plain words:** Finds how much space lies between a flat base shape and a sloping surface. Use it for a height that changes steadily across a site. Parts below zero height subtract from the volume.

### polygonWithHolesProps

**Kotlin:** `polygonWithHolesProps(outer: DoubleArray, holes: Array<DoubleArray>): PolygonProps`

**In plain words:** Finds the usable area and balance point of a flat shape with openings. Use it for a floor with spaces to leave out. The edge length includes the edges of the openings.

### gridVolume

**Kotlin:** `gridVolume(heights: DoubleArray, columns: Int, dx: Double, dy: Double, datum: Double): Double`

**In plain words:** Finds the volume above or below a chosen height from a grid of measured heights. Use it when site measurements are spaced equally in rows and columns. Heights below the chosen height subtract from the volume.

### truncatedPrismVolume

**Kotlin:** `truncatedPrismVolume(vertices: DoubleArray, heights: DoubleArray): Double`

**In plain words:** Finds the volume over a triangular base with a height at each corner. Use it when a site surface is split into triangles. Negative heights subtract from the volume.

### prismoidalVolume

**Kotlin:** `prismoidalVolume(a1: Double, am: Double, a2: Double, length: Double): Double`

**In plain words:** Finds a solid's volume from slices at its two ends and middle. Use it when the middle size helps describe a changing shape.

### averageEndAreaVolume

**Kotlin:** `averageEndAreaVolume(a1: Double, a2: Double, length: Double): Double`

**In plain words:** Estimates volume from the areas at two ends. Use it when you have end measurements but no middle measurement.

### frustumVolume

**Kotlin:** `frustumVolume(a1: Double, a2: Double, height: Double): Double`

**In plain words:** Finds the volume of a pyramid with its tip cut off. Use it when the two parallel ends have the same shape at different sizes. One end may be a point.

### coneFrustumVolume

**Kotlin:** `coneFrustumVolume(r1: Double, r2: Double, height: Double): Double`

**In plain words:** Finds the volume of a cone with its tip cut off. Use it for a solid with two circular parallel ends. One end may be a point.

### sphericalCapVolume

**Kotlin:** `sphericalCapVolume(radius: Double, height: Double): Double`

**In plain words:** Finds the volume of a rounded cap cut from a sphere. Use it when you know the sphere size and the cap height.

### hipValley

**Kotlin:** `hipValley(rise: Double, pitchA: Double, pitchB: Double): HipValleyResult`

**In plain words:** Finds the length and direction of a roof join above a right-angle corner. Use it for a hip or valley where two roof slopes meet.

### hipValleyAtCorner

**Kotlin:** `hipValleyAtCorner(rise: Double, pitchA: Double, pitchB: Double, corner: Double): HipValleyResult`

**In plain words:** Finds a roof join above a corner that need not be a right angle. Use it for a hip or valley above an angled building corner.

### roofSurfaceArea

**Kotlin:** `roofSurfaceArea(planArea: Double, pitch: Double): Double`

**In plain words:** Finds how much sloping roof surface covers a horizontal area. Use it to estimate the area of roofing material for one roof plane.

### gableEndArea

**Kotlin:** `gableEndArea(span: Double, pitch: Double): Double`

**In plain words:** Finds the triangular wall area below a roof with two equal slopes. Use it when you know the full roof width and steepness.

### shadowAngles

**Kotlin:** `shadowAngles(altitude: Double, azimuth: Double, wallAzimuth: Double): ShadowAngles`

**In plain words:** Tells you where the sun is relative to a wall. Use it before working out the shade from an overhang or fin. You supply the sun position.

### overhangShade

**Kotlin:** `overhangShade(projection: Double, gap: Double, height: Double, verticalAngle: Double): Double`

**In plain words:** Finds the part of a window's height shaded by an overhang. Use it when the overhang extends far enough on both sides that its ends do not affect the shade.

### overhangProjection

**Kotlin:** `overhangProjection(gap: Double, height: Double, verticalAngle: Double, fraction: Double): Double`

**In plain words:** Finds how far an overhang must reach to shade a chosen part of a window. Use it when you have a shade target for a given sun direction.

### finShade

**Kotlin:** `finShade(projection: Double, gap: Double, width: Double, horizontalAngle: Double): Double`

**In plain words:** Finds the part of a window's width shaded by a side fin. Use it for a fin on the sun side that is tall enough for its top and bottom ends to have no effect.

### finiteOverhangShade

**Kotlin:** `finiteOverhangShade(overhang: FiniteOverhang, width: Double, height: Double, verticalAngle: Double, horizontalAngle: Double): Double`

**In plain words:** Finds the part of a window's area shaded by an overhang with a limited width. Use it when sunlight can pass around either end of the overhang.

### arcFromChordRise

**Kotlin:** `arcFromChordRise(chord: Double, rise: Double): ArcSegment`

**In plain words:** Finds the circle size and curved length of an arch from its width and rise. Use it when you can measure the straight distance between the ends and the greatest height above that line.

### arcFromRadiusAngle

**Kotlin:** `arcFromRadiusAngle(radius: Double, angle: Double): ArcSegment`

**In plain words:** Finds the size of a circular arc when you know its circle radius and angle. Use it to find the curved length or the area between the arc and its straight chord.

<!-- functions:end -->

## C functions without a Kotlin call

The file `kotlin/not-in-this-package.tsv` lists each C function that has no call in this package, with
the reason. The package has no call for the status code functions, because a status code never reaches
you as a number. It has no call for `rm_archgeom_stair_design` and `rm_archgeom_roof_areas`, because
each of them gives a record of several results, and the single calls that it joins are in this package.
The uncertain calls are in a `Double` form only.

## Release notes

No release yet. Build the package from a checkout, as in Install.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

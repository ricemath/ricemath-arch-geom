# archgeom, for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-arch-geom/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-arch-geom/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-arch-geom/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-arch-geom/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-arch-geom/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-arch-geom/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-arch-geom/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-arch-geom/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-arch-geom/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-arch-geom/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-arch-geom/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-arch-geom/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-arch-geom/blob/main/cobol/README.md)

This library is a set of calculations for computer programs that work with building shapes.
It works out lengths, areas and volumes from numbers that you give.
Builders, designers and people who write calculation tools can use it.
For example, you can find the length of a sloping roof beam from its horizontal reach and roof steepness.
You can also find how much a roof shade covers a window.
You choose the units and the limits for each check.

The package `ricemath/arch-geom` is the PHP form of this library. It calls the C library of this
repository with the FFI extension of PHP. It needs PHP 8.2 or newer (tested on 8.2 to 8.5) and no other package.

## Install

The package is not on a package index. Build it from the source:

1. Copy the folder `php/` of the repository to your project.
2. Build the C library with Rust (`cargo`):

```sh
git clone https://github.com/ricemath/ricemath-arch-geom
cd ricemath-arch-geom
cargo build --release -p ricemath-arch-geom-capi
```

3. Tell the package where the C library is. The package looks in this order: the environment variable
   `RICEMATH_ARCH_GEOM_LIB` (the full path of the file), the folder `php/lib/` of the package, and then
   the system search path of your system. If none works, the error names each place that it tried.
   The file is `libricemath_arch_geom_capi.so` on Linux, `libricemath_arch_geom_capi.dylib` on macOS and
   `ricemath_arch_geom_capi.dll` on Windows.
4. Load the package. With Composer, add a path repository to the `composer.json` of your project and
   require the package from it:

```json
{
    "repositories": [{"type": "path", "url": "php"}],
    "require": {"ricemath/arch-geom": "*"}
}
```

   Without Composer, put `require 'php/src/autoload.php';` at the start of your program.

### The FFI extension

The package needs the PHP extension `ffi`. In the command line, run PHP with `-d ffi.enable=1`
(the default value `preload` does not allow FFI in a normal script of the command line).

For a web server, set `ffi.enable=preload` in `php.ini` and preload the C declarations once:

1. Copy `php/src/declarations.h` to a new file. Add these two lines at its start:
   `#define FFI_SCOPE "ricemath_arch_geom"` and `#define FFI_LIB "/full/path/to/libricemath_arch_geom_capi.so"`.
2. Make a preload script that calls `FFI::load('/path/to/that/file.h');` and set `opcache.preload` to it.

Preloading is the safe setting for a server because the web scripts then cannot define their own C
declarations. The loader of this package uses `FFI::cdef`, so with `ffi.enable=preload` it stops with an
error that names `ffi.enable`. To use the preloaded declarations, call `FFI::scope('ricemath_arch_geom')`
in your own code. For a server that you control, `ffi.enable=1` also works.

## Quick start

This is a complete program. It finds the length of a rafter that spans 4 units of horizontal reach on
a roof with a pitch (rise per run) of 0.75. Save it in the folder that holds `php/` and run it with
`php -d ffi.enable=1 rafter.php`:

```php
<?php

declare(strict_types=1);

require 'php/src/autoload.php';

use RiceMath\ArchGeom\ArchGeom;

$length = ArchGeom::rafterLength(4.0, 0.75);
echo "Rafter length: {$length}\n";
```

Its output:

```text
Rafter length: 5
```

All calls are static methods of `ArchGeom` (double precision) or `Uncertain` (numbers with a standard
deviation). A call that gives several numbers returns a `readonly` object, for example `HipValleyResult`,
with one property for each number. Its method `toArray()` gives the numbers as a list. The calls with the
ending `F32` use single precision (C `float`). A count is an `int`, a flag is a `bool`.
`ArchGeom::version()` gives the version of the C library.

## Errors

When the library rejects an input, the call throws `RiceMath\ArchGeom\ArchGeomException`. The program does
not stop and you can call the library again. The exception has these parts:

- `kind`: an `ErrorKind`: `InvalidInput`, `NotFinite`, `NullPointer`, `Panic`, `UnknownError`,
  `BadStdDev`, `BadCorrelation`, `Unavailable` or `LoadFailed` (the C library could not be loaded).
- `field`: the name of the input that failed, for example `pitch`.
- `argument`: the zero-based place of that input in the call, or -1.
- `reason`: the reason in words.
- `expected`, `found`, `index`, `expectedValue` and `foundValue`: extra details, `null` when the library
  gives none.

A status code of the C library never reaches you as a number. Example with a pitch below zero:

```php
<?php

declare(strict_types=1);

require 'php/src/autoload.php';

use RiceMath\ArchGeom\ArchGeom;
use RiceMath\ArchGeom\ArchGeomException;

try {
    ArchGeom::rafterLength(4.0, -0.75);
} catch (ArchGeomException $e) {
    echo "Kind: {$e->kind->name}\nInput: {$e->field}\nPlace: {$e->argument}\nReason: {$e->reason}\n";
}
```

Its output:

```text
Kind: InvalidInput
Input: pitch
Place: 1
Reason: must be finite and not negative
```

## Numbers with a standard deviation

Each function has a form with the ending `U` in the class `Uncertain` (for example
`Uncertain::rafterLengthU`). It takes each number as a `Measured` object (a value and a standard
deviation, in the unit of the value) and gives a `MeasuredOut` (a value, a standard deviation and a note).
A function that gives several numbers returns an object with one `MeasuredOut` for each number.
The form with the ending `Propagate` takes a list of `Measured` inputs and an optional correlation
matrix (a flat list, row by row), and gives a list of `MeasuredOut` results.

```php
<?php

declare(strict_types=1);

require 'php/src/autoload.php';

use RiceMath\ArchGeom\Measured;
use RiceMath\ArchGeom\Uncertain;

$length = Uncertain::rafterLengthU(new Measured(4.0, 0.1), new Measured(0.75, 0.01));
echo "Length: {$length->value}, standard deviation: {$length->stdDev}\n";
echo "Note: '{$length->noteText()}'\n";
```

Its output:

```text
Length: 5, standard deviation: 0.12728314892396
Note: ''
```

Always read the note of each result. A note of 0 means that there is nothing to report. `noteText()` gives
the note in words. A "near limit" note means that the value is valid but an input is within 2 standard
deviations of a limit or a corner, so the standard deviation may be too small. An "unavailable" note
means that the value and the standard deviation are `NAN` (`isUnavailable()` is then true).

## Functions

Each line of the table is one function. The inputs and results use these units: L is a length unit
that you choose, areas are L squared, volumes are L cubed, and angles are in radians. The forms with
`F32` use single precision. The forms in the class `Uncertain` take and give measured numbers.
Inputs are numbers; a list of vertices is a flat list `x1, y1, x2, y2, ...`.

<!-- php-functions:begin -->

| Calls | Inputs and units | Result and unit |
|---|---|---|
| `ArchGeom::pitchAngle`, `ArchGeom::pitchAngleF32`, `Uncertain::pitchAngleU`, `Uncertain::pitchAnglePropagate` | `rise` (L), height gained, nonnegative; `run` (L), horizontal reach, positive. | Slope angle in radians. |
| `ArchGeom::pitchFromAngle`, `ArchGeom::pitchFromAngleF32`, `Uncertain::pitchFromAngleU`, `Uncertain::pitchFromAnglePropagate` | `angle` (radians), slope above horizontal, at least 0 and less than pi/2. | Pitch as a ratio with no unit. |
| `ArchGeom::slopeFactor`, `ArchGeom::slopeFactorF32`, `Uncertain::slopeFactorU`, `Uncertain::slopeFactorPropagate` | `pitch` (ratio, no unit), rise per unit run, nonnegative. | Length multiplier with no unit. |
| `ArchGeom::rafterLength`, `ArchGeom::rafterLengthF32`, `Uncertain::rafterLengthU`, `Uncertain::rafterLengthPropagate` | `run` (L), horizontal reach, positive; `pitch` (ratio, no unit), roof steepness, nonnegative. | Length along the rafter (L). |
| `ArchGeom::stairLayout`, `ArchGeom::stairLayoutF32`, `Uncertain::stairLayoutU`, `Uncertain::stairLayoutPropagate` | `total_rise` (L), floor-to-floor height, positive; `max_riser` (L), your largest permitted step height, positive; `tread` (L), depth of each tread, positive. | `StairLayout`: riser and tread counts; riser height, total horizontal run, nosing-line length and step sum (L); stair angle (radians). There is one fewer tread than risers. The upper floor is the last step. |
| `ArchGeom::stairCheck`, `ArchGeom::stairCheckF32` | `riser` (L), step height, positive; `tread` (L), step depth, positive; `limits` (`StairLimits`), your `riser_min`, `riser_max`, `tread_min`, `tread_max`, `step_sum_min` and `step_sum_max` (L), all nonnegative with each minimum at most its maximum. | `StairCheck` with `riser_ok`, `tread_ok` and `step_sum_ok` flags. A value on a limit passes. |
| `ArchGeom::spiralStairLayout`, `ArchGeom::spiralStairLayoutF32`, `Uncertain::spiralStairLayoutU`, `Uncertain::spiralStairLayoutPropagate` | `total_rise` (L), total height, positive; `max_riser` (L), largest step height, positive; `turn` (radians), total rotation, positive with no upper bound; `walkline_radius` (L), distance from the centre to the walking path, positive. | `SpiralStairLayout`: riser and tread counts; riser height (L); tread angle (radians); tread length along the walkline (L); walkline slope angle (radians); height gained per full turn (L). |
| `ArchGeom::winderTread`, `ArchGeom::winderTreadF32`, `Uncertain::winderTreadU`, `Uncertain::winderTreadPropagate` | `angle` (radians), turn of the tread, above 0 and below PI; `inner_distance` (L), pivot to narrow end, not negative; `stair_width` (L), narrow end to wide end, positive; `walkline_distance` (L), narrow end to walking line, from 0 to `stair_width`. | `WinderTread`: narrow, walkline and wide widths (L); tread area (L squared). |
| `ArchGeom::flightClearHeight`, `ArchGeom::flightClearHeightF32`, `Uncertain::flightClearHeightU`, `Uncertain::flightClearHeightPropagate` | `total_rise` (L), positive; `total_run` (L), positive; `opening_start` (L), distance from the first riser to the opening edge, from 0 to `total_run`; `opening_height` (L), height of the edge above the lower floor, positive. | `FlightClearance`: clear height straight up (L), and square to the nosing line (L). |
| `ArchGeom::winderClearHeight`, `ArchGeom::winderClearHeightF32`, `Uncertain::winderClearHeightU`, `Uncertain::winderClearHeightPropagate` | `turn` (radians), positive; `winder_rise` (L), positive; `opening_angle` (radians), from 0 to `turn`; `opening_height` (L), positive. | Clear height (L). |
| `ArchGeom::headroomOpeningStart`, `ArchGeom::headroomOpeningStartF32`, `Uncertain::headroomOpeningStartU`, `Uncertain::headroomOpeningStartPropagate` | `total_rise` (L), `total_run` (L), `opening_height` (L) and `min_clear` (L), all positive; `min_clear` not above `opening_height`. | Distance (L). It can exceed `total_run`. |
| `ArchGeom::stairLandings`, `ArchGeom::stairLandingsF32`, `Uncertain::stairLandingsU`, `Uncertain::stairLandingsPropagate` | `total_rise` (L), `max_riser` (L), `max_flight_rise` (L) and `tread_depth` (L), positive; `landing_depth` (L), not negative. | `LandingLayout`: counts of risers, flights, landings, risers of the longest and the shortest flight; riser height (L); height of the first landing (L); total horizontal length (L). |
| `ArchGeom::rampLayout`, `ArchGeom::rampLayoutF32`, `Uncertain::rampLayoutU`, `Uncertain::rampLayoutPropagate` | `total_rise` (L), total height, positive; `max_slope` (ratio, no unit), your largest slope, positive; `max_run_rise` (L), your largest height gain per run, positive; `landing` (L), length of each intermediate landing, nonnegative. | `RampLayout`: run count; rise, horizontal length and sloping length per run (L); total horizontal length including intermediate landings (L); slope angle (radians). End landings are not included. |
| `ArchGeom::rampCheck`, `ArchGeom::rampCheckF32` | `rise` (L), run height gain, positive; `run` (L), horizontal distance, positive; `max_slope` (ratio, no unit), your largest slope, positive; `max_run_rise` (L), your largest run height gain, positive. | `RampCheck` with `slope_ok` and `rise_ok` flags. A value on a limit passes. |
| `ArchGeom::curvedRampSlopes`, `ArchGeom::curvedRampSlopesF32`, `Uncertain::curvedRampSlopesU`, `Uncertain::curvedRampSlopesPropagate` | `rise` (L), height gain, positive; `turn` (radians), rotation along the ramp, positive with no upper bound; `centre_radius` (L), radius of the centre path, positive; `width` (L), ramp width, positive and less than twice the centre radius. | `CurvedRampSlopes`: `inner`, `centre` and `outer` slopes (ratios, no unit), and sloping `centre_length` (L). |
| `ArchGeom::resultantSlope`, `ArchGeom::resultantSlopeF32`, `Uncertain::resultantSlopeU`, `Uncertain::resultantSlopePropagate` | `running` (ratio, no unit), slope along the path; `cross` (ratio, no unit), slope across it; both finite, with either sign allowed. | Nonnegative combined slope (ratio, no unit). |
| `ArchGeom::polygonProps`, `ArchGeom::polygonPropsF32` | `vertices` (pairs of x and y coordinates, L), at least three finite points in boundary order, with nonzero area. Either direction is allowed. Edges must not cross; the function does not check crossings. | `PolygonProps`: positive `area` and `signed_area` (L²), `perimeter` (L), and centroid coordinates `cx`, `cy` (L). Counterclockwise order gives positive signed area. |
| `ArchGeom::polygonVolumeUnderPlane`, `ArchGeom::polygonVolumeUnderPlaneF32` | `vertices` (coordinate pairs, L), the same range as `polygon_props`; `z0` (L), surface height at the coordinate origin; `gx`, `gy` (ratios, no unit), height changes per unit x and y distance; these three values must be finite and may have either sign. | Signed volume (L³). |
| `ArchGeom::gridVolume`, `ArchGeom::gridVolumeF32` | `heights` (L), finite grid heights listed row by row; `columns` (count), at least 2, with an exact number of complete rows and at least 2 rows; `dx`, `dy` (L), positive column and row spacing; `datum` (L), finite reference height of either sign. | Signed volume (L³). |
| `ArchGeom::truncatedPrismVolume`, `ArchGeom::truncatedPrismVolumeF32`, `Uncertain::truncatedPrismVolumeU`, `Uncertain::truncatedPrismVolumePropagate` | `vertices` (exactly three x and y pairs, L), finite points forming a nonzero-area triangle; `heights` (exactly three values, L), finite heights at the corresponding corners, with either sign allowed. | Signed volume (L³). |
| `ArchGeom::prismoidalVolume`, `ArchGeom::prismoidalVolumeF32`, `Uncertain::prismoidalVolumeU`, `Uncertain::prismoidalVolumePropagate` | `a1`, `am`, `a2` (L²), first-end, middle and second-end cross-section areas, nonnegative; `length` (L), distance between ends, positive. | Volume (L³), exact for a prismoid. |
| `ArchGeom::averageEndAreaVolume`, `ArchGeom::averageEndAreaVolumeF32`, `Uncertain::averageEndAreaVolumeU`, `Uncertain::averageEndAreaVolumePropagate` | `a1`, `a2` (L²), end cross-section areas, nonnegative; `length` (L), distance between ends, positive. | Volume (L³), exact when cross-section area changes at a constant rate along the length. |
| `ArchGeom::frustumVolume`, `ArchGeom::frustumVolumeF32`, `Uncertain::frustumVolumeU`, `Uncertain::frustumVolumePropagate` | `a1`, `a2` (L²), areas of the similar parallel ends, nonnegative; `height` (L), perpendicular distance between ends, positive. | Volume (L³). |
| `ArchGeom::coneFrustumVolume`, `ArchGeom::coneFrustumVolumeF32`, `Uncertain::coneFrustumVolumeU`, `Uncertain::coneFrustumVolumePropagate` | `r1`, `r2` (L), end radii, nonnegative; `height` (L), perpendicular distance between ends, positive. | Volume (L³). |
| `ArchGeom::sphericalCapVolume`, `ArchGeom::sphericalCapVolumeF32`, `Uncertain::sphericalCapVolumeU`, `Uncertain::sphericalCapVolumePropagate` | `radius` (L), sphere radius, positive; `height` (L), distance from the cut plane to the cap top, from 0 through twice the radius, inclusive. | Volume (L³); zero height gives zero volume. |
| `ArchGeom::hipValley`, `ArchGeom::hipValleyF32`, `Uncertain::hipValleyU`, `Uncertain::hipValleyPropagate` | `rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), the two roof pitches, positive. | `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians). |
| `ArchGeom::hipValleyAtCorner`, `ArchGeom::hipValleyAtCornerF32`, `Uncertain::hipValleyAtCornerU`, `Uncertain::hipValleyAtCornerPropagate` | `rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), roof pitches, positive; `corner` (radians), interior plan corner angle, greater than 0 and less than pi. | `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians). |
| `ArchGeom::roofSurfaceArea`, `ArchGeom::roofSurfaceAreaF32`, `Uncertain::roofSurfaceAreaU`, `Uncertain::roofSurfaceAreaPropagate` | `plan_area` (L²), area seen from above, positive; `pitch` (ratio, no unit), roof steepness, nonnegative. | Sloping surface area (L²). |
| `ArchGeom::gableEndArea`, `ArchGeom::gableEndAreaF32`, `Uncertain::gableEndAreaU`, `Uncertain::gableEndAreaPropagate` | `span` (L), full width between the roof supports, positive; `pitch` (ratio, no unit), roof steepness, nonnegative. | Gable triangle area (L²). |
| `ArchGeom::shadowAngles`, `ArchGeom::shadowAnglesF32`, `Uncertain::shadowAnglesU`, `Uncertain::shadowAnglesPropagate` | `altitude` (radians), sun angle above the horizon, from -pi/2 through pi/2; `azimuth` (radians), sun direction, from -TAU through TAU; `wall_azimuth` (radians), outward wall-normal direction in the same convention, from -TAU through TAU; all endpoints are included. | `ShadowAngles`: horizontal angle in (-pi, pi] and vertical angle (radians), plus `facing`, true when the sun is above the horizon and in front of the wall. Check the flag before using shade functions. |
| `ArchGeom::overhangShade`, `ArchGeom::overhangShadeF32`, `Uncertain::overhangShadeU`, `Uncertain::overhangShadePropagate` | `projection` (L), reach out from the wall, positive; `gap` (L), vertical distance above the window, nonnegative; `height` (L), window height, positive; `vertical_angle` (radians), vertical shadow angle, at least 0 and less than pi/2. | Shaded height fraction, from 0 through 1, with no unit. |
| `ArchGeom::overhangProjection`, `ArchGeom::overhangProjectionF32`, `Uncertain::overhangProjectionU`, `Uncertain::overhangProjectionPropagate` | `gap` (L), vertical distance above the window, nonnegative; `height` (L), window height, positive; `vertical_angle` (radians), vertical shadow angle, greater than 0 and less than pi/2; `fraction` (no unit), wanted shaded height fraction, from 0 through 1, inclusive. | Required projection (L) for an overhang whose side ends do not affect shade. |
| `ArchGeom::finShade`, `ArchGeom::finShadeF32`, `Uncertain::finShadeU`, `Uncertain::finShadePropagate` | `projection` (L), reach out from the wall, positive; `gap` (L), horizontal distance beside the window, nonnegative; `width` (L), window width, positive; `horizontal_angle` (radians), horizontal shadow angle, greater than -pi/2 and less than pi/2. | Shaded width fraction, from 0 through 1, with no unit. |
| `ArchGeom::finiteOverhangShade`, `ArchGeom::finiteOverhangShadeF32`, `Uncertain::finiteOverhangShadeU`, `Uncertain::finiteOverhangShadePropagate` | `overhang` (`FiniteOverhang`): `projection` (L), positive reach from the wall; `gap` (L), nonnegative height above the window; `left`, `right` (L), nonnegative extensions past the window edges. `width`, `height` (L), window sizes, positive; `vertical_angle` (radians), at least 0 and less than pi/2; `horizontal_angle` (radians), greater than -pi/2 and less than pi/2. Positive horizontal angles use the right extension; negative angles use the left. | Shaded window area fraction, from 0 through 1, with no unit. |
| `ArchGeom::overhangFinsShade`, `ArchGeom::overhangFinsShadeF32`, `Uncertain::overhangFinsShadeU`, `Uncertain::overhangFinsShadePropagate` | `overhang` (`FiniteOverhang`), as for the finite overhang; `fin_projection` (L), fin depth, not negative; `width`, `height` (L), window sizes, positive; `vertical_angle` (radians), at least 0 and less than pi/2; `horizontal_angle` (radians), greater than -pi/2 and less than pi/2. | Shaded window area fraction, from 0 through 1, with no unit. |
| `Buffers::windowGridShade`, `Buffers::windowGridShadeF32` | `overhang` (`FiniteOverhang`); `fin_projection` (L), not negative; `grid` (`WindowGrid`): window size, spacings and the number of columns and rows; `vertical_angle`, `horizontal_angle` (radians), as for `overhang_fins_shade`; `out`, a buffer with one slot per window. | Total shaded area (L squared). Each slot of `out` holds the shaded area of one window. |
| `ArchGeom::rafterCuts`, `ArchGeom::rafterCutsF32`, `Uncertain::rafterCutsU`, `Uncertain::rafterCutsPropagate` | `pitch_a`, `pitch_b` (rise over run, no unit), each finite and greater than 0. | `RafterCuts`: backing angles and side-cut angles for both roof planes (radians). |
| `Buffers::hipRoofFraming`, `Buffers::hipRoofFramingF32` | `length`, `width` (L), plan size with width not above length; `pitch` (rise over run), positive; `spacing` (L), rafter spacing, positive; `out`, a buffer of rafter groups. | The number of groups written. Each group has a kind, a count and a length (L). |
| `ArchGeom::arcFromChordRise`, `ArchGeom::arcFromChordRiseF32`, `Uncertain::arcFromChordRiseU`, `Uncertain::arcFromChordRisePropagate` | `chord` (L), straight distance between arc ends, positive; `rise` (L), greatest distance from chord to arc, positive. Rise may exceed half the chord for an arc larger than a semicircle. | `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²). |
| `ArchGeom::arcFromRadiusAngle`, `ArchGeom::arcFromRadiusAngleF32`, `Uncertain::arcFromRadiusAngleU`, `Uncertain::arcFromRadiusAnglePropagate` | `radius` (L), circle radius, positive; `angle` (radians), central angle, greater than 0 and less than TAU. | `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²). |
| `ArchGeom::stairDesign`, `ArchGeom::stairDesignF32` | `total_rise`, `max_riser`, `tread`, the limits, `opening_height` (lower side of the opening edge above the lower floor) and `min_clear`, in one length unit. | `StairDesign`: the layout, the check, `all_ok` and `opening_start`. **Example:** `stair_design(2800, 175, 280, limits, 2500, 2000)` gives 16 risers, a riser of 175 and an opening start of 750. |
| `ArchGeom::roofAreas`, `ArchGeom::roofAreasF32` | `kind` (gable or hip), `length`, `width` and `overhang` (L), `pitch` (rise over run, above 0). | `RoofAreas`. **Example:** `roof_areas(Gable, 10, 8, 0.5, 0.5)` gives a plan area of 99 and a roof area of 110.685. |

### pitch_angle

**In plain words:** Tells you how steep a roof is as an angle. Use it when you know the height gained over a horizontal distance.

### pitch_from_angle

**In plain words:** Converts a roof angle to the height gained for each unit of horizontal distance. Use it when another tool gives you an angle.

### slope_factor

**In plain words:** Tells you how much longer a sloping line is than its horizontal reach. Use it to convert a horizontal length or area to one along the slope.

### rafter_length

**In plain words:** Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. Add any overhang to the reach first. Make your own allowance for the ridge board.

### stair_layout

**In plain words:** Splits a stair height into equal steps. Use it to find the number of steps and the floor space for a straight stair.

### stair_check

**In plain words:** Checks a stair step against the limits you supply. Use it to see which of the height, depth and step-sum checks pass.

### spiral_stair_layout

**In plain words:** Splits a turning stair into equal steps. Use it to find tread sizes along the path where a person walks.

### winder_tread

**In plain words:** Gives the width of a wedge-shaped winder tread at its narrow end, at the walking line and at its wide end. Use it to compare tread widths with limits that you choose.

### flight_clear_height

**In plain words:** Gives the clear height between the nosing line of a straight flight and an opening or flight above.

### winder_clear_height

**In plain words:** Gives the clear height straight up under an opening above a winder flight.

### headroom_opening_start

**In plain words:** Gives the smallest distance from the first riser at which an opening edge keeps the clear height that you need.

### stair_landings

**In plain words:** Splits a tall stair into equal risers and into flights with landings between them.

### ramp_layout

**In plain words:** Splits a ramp into equal sloping runs with level landings between them. Use it to find how much horizontal space the ramp needs.

### ramp_check

**In plain words:** Checks a ramp run against the slope and height limits you supply. Use it to see which limit a proposed run meets.

### curved_ramp_slopes

**In plain words:** Tells you how steep a curved ramp is at its inner edge, centre and outer edge. Use it because the shorter inner path is steeper than the outer path.

### resultant_slope

**In plain words:** Combines steepness along a path with steepness across it. Use it to find the greatest slope on that surface.

### polygon_props

**In plain words:** Finds the area, edge length and balance point of a flat shape with straight sides. Use it for a floor outline or a site boundary.

### polygon_volume_under_plane

**In plain words:** Finds how much space lies between a flat base shape and a sloping surface. Use it for a height that changes steadily across a site. Parts below zero height subtract from the volume.

### grid_volume

**In plain words:** Finds the volume above or below a chosen height from a grid of measured heights. Use it when site measurements are spaced equally in rows and columns. Heights below the chosen height subtract from the volume.

### truncated_prism_volume

**In plain words:** Finds the volume over a triangular base with a height at each corner. Use it when a site surface is split into triangles. Negative heights subtract from the volume.

### prismoidal_volume

**In plain words:** Finds a solid's volume from slices at its two ends and middle. Use it when the middle size helps describe a changing shape.

### average_end_area_volume

**In plain words:** Estimates volume from the areas at two ends. Use it when you have end measurements but no middle measurement.

### frustum_volume

**In plain words:** Finds the volume of a pyramid with its tip cut off. Use it when the two parallel ends have the same shape at different sizes. One end may be a point.

### cone_frustum_volume

**In plain words:** Finds the volume of a cone with its tip cut off. Use it for a solid with two circular parallel ends. One end may be a point.

### spherical_cap_volume

**In plain words:** Finds the volume of a rounded cap cut from a sphere. Use it when you know the sphere size and the cap height.

### hip_valley

**In plain words:** Finds the length and direction of a roof join above a right-angle corner. Use it for a hip or valley where two roof slopes meet.

### hip_valley_at_corner

**In plain words:** Finds a roof join above a corner that need not be a right angle. Use it for a hip or valley above an angled building corner.

### roof_surface_area

**In plain words:** Finds how much sloping roof surface covers a horizontal area. Use it to estimate the area of roofing material for one roof plane.

### gable_end_area

**In plain words:** Finds the triangular wall area below a roof with two equal slopes. Use it when you know the full roof width and steepness.

### shadow_angles

**In plain words:** Tells you where the sun is relative to a wall. Use it before working out the shade from an overhang or fin. You supply the sun position.

### overhang_shade

**In plain words:** Finds the part of a window's height shaded by an overhang. Use it when the overhang extends far enough on both sides that its ends do not affect the shade.

### overhang_projection

**In plain words:** Finds how far an overhang must reach to shade a chosen part of a window. Use it when you have a shade target for a given sun direction.

### fin_shade

**In plain words:** Finds the part of a window's width shaded by a side fin. Use it for a fin on the sun side that is tall enough for its top and bottom ends to have no effect.

### finite_overhang_shade

**In plain words:** Finds the part of a window's area shaded by an overhang with a limited width. Use it when sunlight can pass around either end of the overhang.

### overhang_fins_shade

**In plain words:** Finds the part of a window's area shaded by an overhang with side fins. Use it when fins stand at the window sides as well as the overhang above. With no fins the result equals the overhang alone.

### window_grid_shade

**In plain words:** Finds the shaded area of a grid of equal windows under one overhang with fins. You give a buffer that receives the shaded area of each window.

### rafter_cuts

**In plain words:** Finds the backing angle and side-cut angles of a hip or valley rafter at a right-angle corner. Use it to set saw cuts for the two roof pitches.

### hip_roof_framing

**In plain words:** Lists the common, hip and jack rafters of a rectangular hip roof with their counts and lengths. You give a buffer for the list.

### arc_from_chord_rise

**In plain words:** Finds the circle size and curved length of an arch from its width and rise. Use it when you can measure the straight distance between the ends and the greatest height above that line.

### arc_from_radius_angle

**In plain words:** Finds the size of a circular arc when you know its circle radius and angle. Use it to find the curved length or the area between the arc and its straight chord.

### stair_design

**In plain words:** Gives a complete straight stair in one record. Use it to get the layout, the check against your own limits and the opening distance in one call.

### roof_areas

**In plain words:** Gives the areas and lengths of a gable or hip roof over a rectangle house. The areas have no waste for cutting: you add it.

Not in this language: StairCheck::all_ok, RampCheck::all_ok, polygon_with_holes_props, Float::from_f64, Float::from_u32, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::hypot, Float::sin, Float::cos, Float::tan, Float::atan, Float::atan2, Float::floor, Float::ceil, Float::to_count, Float::is_nan, Float::is_finite, prismoidal_volume_batch, average_end_area_volume_batch, frustum_volume_batch, cone_frustum_volume_batch, spherical_cap_volume_batch, batch_kernel

Not in this package (the C library has them): average_end_area_volume_i64, average_end_area_volume_ratio, cone_frustum_volume_i64, cone_frustum_volume_ratio, fin_shade_i64, fin_shade_ratio, frustum_volume_i64, frustum_volume_ratio, gable_end_area_i64, gable_end_area_ratio, headroom_opening_start_i64, headroom_opening_start_ratio, overhang_projection_i64, overhang_projection_ratio, overhang_shade_i64, overhang_shade_ratio, pitch_angle_i64, pitch_angle_ratio, pitch_from_angle_i64, pitch_from_angle_ratio, polygon_clip_convex, polygon_clip_half_plane, polygon_offset, polygon_triangulate, polygon_with_holes_props, prismoidal_volume_i64, prismoidal_volume_ratio, rafter_length_i64, rafter_length_ratio, resultant_slope_i64, resultant_slope_ratio, roof_surface_area_i64, roof_surface_area_ratio, slope_factor_i64, slope_factor_ratio, spherical_cap_volume_i64, spherical_cap_volume_ratio, winder_clear_height_i64, winder_clear_height_ratio

<!-- php-functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

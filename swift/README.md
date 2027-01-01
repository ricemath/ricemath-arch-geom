# archgeom, for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-arch-geom/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-arch-geom/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-arch-geom/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-arch-geom/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-arch-geom/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-arch-geom/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-arch-geom/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-arch-geom/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-arch-geom/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-arch-geom/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-arch-geom/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-arch-geom/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-arch-geom/blob/main/cobol/README.md)

## What it does

This package lets a Swift 6 program on Linux call the archgeom library. The library does the geometry of
buildings: roof pitch, rafter length, stairs, ramps, volumes, polygons and window shade. It has no
building-code limit. You give each limit to the call.

Each call has a `Double` form and a `Float` form. A call with `Measured` inputs also gives a standard
deviation. A call that fails throws an `ArchGeomError`.

This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release. The package
is not in a package index: use a path dependency.

## Install

1. Build the C library with cargo, from the root of the repository:

   ```text
   cargo build --release -p ricemath-arch-geom-capi
   ```

   This makes `target/release/libricemath_arch_geom_capi.so`.

2. Add the `swift/` folder as a path dependency in your `Package.swift`:

   ```text
   .package(path: "../ricemath-arch-geom/swift")
   ```

   Then add the product `RiceMathArchGeom` to your target.

3. Tell the linker where the C library is. Use the folder of step 1:

   ```text
   swift build -Xlinker -L -Xlinker /path/to/ricemath-arch-geom/target/release \
     -Xlinker -rpath -Xlinker /path/to/ricemath-arch-geom/target/release
   ```

Use one length unit in all inputs. Areas use its square and volumes use its cube. Angles are in radians.
A pitch is the rise divided by the run.

Write a number with a point, for example `3.0`, so that Swift picks the `Double` form.

## Example

This program is `swift/Sources/RiceMathArchGeomExample/main.swift`. The gate runs it and compares its
output with the output below.

```swift
import RiceMathArchGeom

// A roof with a rise of 3 and a run of 4: angle and rafter length.
let angle = try pitchAngle(rise: 3.0, run: 4.0)
let rafter = try rafterLength(run: 4.0, pitch: 0.75)
print("angle in radians: \(angle)")
print("rafter length: \(rafter)")

// A stair for a total rise of 2.8, with a largest riser of 0.18 and a tread of 0.28.
let stair = try stairLayout(totalRise: 2.8, maxRiser: 0.18, tread: 0.28)
print("risers: \(stair.risers), riser height: \(stair.riser)")

// The same slope with a standard deviation on each input.
let measured = try pitchAngle(
    rise: Measured(value: 3.0, stdDev: 0.01), run: Measured(value: 4.0, stdDev: 0.01))
print("measured angle: \(measured.value) +/- \(measured.stdDev), note: \(measured.noteText ?? "none")")

// An input that is not allowed gives an error with the name of the input.
do {
    _ = try pitchAngle(rise: -1.0, run: 4.0)
} catch let error as ArchGeomError {
    print("error kind: \(error.kind.name), field: \(error.field)")
}
```

Output:

```text
angle in radians: 0.6435011087932844
rafter length: 5.0
risers: 16, riser height: 0.175
measured angle: 0.6435011087932844 +/- 0.002, note: none
error kind: invalid_input, field: rise
```

## Errors

A call that fails throws an `ArchGeomError`. It has these parts:

- `kind`: an `ErrorKind`. It is `invalidInput` when an input is not allowed, `notFinite` when the result is
  not a finite number, `nullPointer`, `panic` or `unknown`. The kinds `badStdDev`, `badCorrelation` and
  `unavailable` are for calls with a standard deviation.
- `field`: the name of the input that caused the error, for example `rise`.
- `reason`: the reason in plain words.
- `code`: the raw code of the C library.

Use `do` and `catch`:

```text
do {
    _ = try pitchAngle(rise: -1.0, run: 4.0)
} catch let error as ArchGeomError {
    print(error.kind.name, error.field)
}
```

## Results with a standard deviation

A call whose inputs are `Measured` values takes a value and a standard deviation for each input. The
inputs are independent. The result is a `MeasuredOut` (or a record of `MeasuredOut` fields) with `value`,
`stdDev` and `note`. Always read `note`, also when the call succeeds. A note of 0 means nothing to report.
`noteText` gives the text of a note, or `nil` for no note. A note says that a value is valid but near a
limit of the method, or that a value or a standard deviation is not available (then both are not a
number). The `Float` form uses `MeasuredF32` and `MeasuredOutF32`.

The calls that take a correlation matrix and write a gradient are not in this package.
They have a line in the table with the words `not in this package`.

## Functions

The table has one line for each function. The `Float` form and the `Measured` form share the line of the
`Double` form. Lengths are L, areas are L squared and volumes are L cubed. Records that hold numbers have a
`values` property with the numbers in order.

<!-- functions:begin -->
### Function table

| Swift call | Inputs (unit) | Result (unit) | Forms |
|---|---|---|---|
| `arcFromChordRise` | `chord` (length), `rise` (length) | The arc geometry, in length units, radians and squared length units | Double, Float, Measured and MeasuredF32 |
| `arcFromChordRisePropagate` | `inputs` (number), `correlation` (number) | Arc from chord and rise with uncertainty. inputs: chord, rise; outputs: radius, angle, chord, rise, arc_length, area | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `arcFromRadiusAngle` | `radius` (length), `angle` (radian) | The arc geometry, in length units, radians and squared length units | Double, Float, Measured and MeasuredF32 |
| `arcFromRadiusAnglePropagate` | `inputs` (number), `correlation` (number) | Arc from radius and angle with uncertainty. inputs: radius, angle; outputs: radius, angle, chord, rise, arc_length, area | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `averageEndAreaVolume` | `a1` (area), `a2` (area), `length` (length) | The average end area volume, in cubed length units | Double, Float, Measured and MeasuredF32 |
| `averageEndAreaVolumeI64` | `a1` (area), `a2` (area), `length` (length) | The i64 form of rm_archgeom_average_end_area_volume: The average end area volume, in cubed length units | not in this package: The forms of this language come with its own task. |
| `averageEndAreaVolumePropagate` | `inputs` (number), `correlation` (number) | Average end area volume with uncertainty. inputs: a1, a2, length; outputs: volume | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `averageEndAreaVolumeRatio` | `a1` (area), `a2` (area), `length` (length) | The ratio form of rm_archgeom_average_end_area_volume: The average end area volume, in cubed length units | not in this package: The forms of this language come with its own task. |
| `coneFrustumVolume` | `r1` (length), `r2` (length), `height` (length) | The cone frustum volume, in cubed length units | Double, Float, Measured and MeasuredF32 |
| `coneFrustumVolumeI64` | `r1` (length), `r2` (length), `height` (length) | The i64 form of rm_archgeom_cone_frustum_volume: The cone frustum volume, in cubed length units | not in this package: The forms of this language come with its own task. |
| `coneFrustumVolumePropagate` | `inputs` (number), `correlation` (number) | Cone frustum volume with uncertainty. inputs: r1, r2, height; outputs: volume | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `coneFrustumVolumeRatio` | `r1` (length), `r2` (length), `height` (length) | The ratio form of rm_archgeom_cone_frustum_volume: The cone frustum volume, in cubed length units | not in this package: The forms of this language come with its own task. |
| `curvedRampSlopes` | `rise` (length), `turn` (radian), `centreRadius` (length), `width` (length) | The running slopes and centreline length of a curved ramp | Double, Float, Measured and MeasuredF32 |
| `curvedRampSlopesPropagate` | `inputs` (number), `correlation` (number) | Curved ramp slopes with uncertainty. inputs: rise, turn, centre_radius, width; outputs: inner, centre, outer, centre_length | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `finShade` | `projection` (length), `gap` (length), `width` (length), `horizontalAngle` (radian) | Fraction of window width shaded by a fin | Double, Float, Measured and MeasuredF32 |
| `finShadeI64` | `projection` (length), `gap` (length), `width` (length), `horizontalAngle` (radian) | The i64 form of rm_archgeom_fin_shade: Fraction of window width shaded by a fin | not in this package: The forms of this language come with its own task. |
| `finShadePropagate` | `inputs` (number), `correlation` (number) | Fin shade fraction with uncertainty. inputs: projection, gap, width, horizontal_angle; outputs: fraction | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `finShadeRatio` | `projection` (length), `gap` (length), `width` (length), `horizontalAngle` (radian) | The ratio form of rm_archgeom_fin_shade: Fraction of window width shaded by a fin | not in this package: The forms of this language come with its own task. |
| `finiteOverhangShade` | `overhang` (length), `width` (length), `height` (length), `verticalAngle` (radian), `horizontalAngle` (radian) | Shaded window fraction for a finite overhang | Double, Float, Measured and MeasuredF32 |
| `finiteOverhangShadePropagate` | `inputs` (number), `correlation` (number) | Finite overhang shade with uncertainty; the plate fields come first. inputs: projection, gap, left, right, width, height, vertical_angle, horizontal_angle; outputs: fraction | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `flightClearHeight` | `totalRise` (length), `totalRun` (length), `openingStart` (length), `openingHeight` (length) | Clear heights over a straight flight, in length units | Double, Float, Measured and MeasuredF32 |
| `flightClearHeightPropagate` | `inputs` (number), `correlation` (number) | Flight clear height with uncertainty. inputs: total_rise, total_run, opening_start, opening_height; outputs: vertical, normal | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `frustumVolume` | `a1` (area), `a2` (area), `height` (length) | The frustum volume, in cubed length units | Double, Float, Measured and MeasuredF32 |
| `frustumVolumeI64` | `a1` (area), `a2` (area), `height` (length) | The i64 form of rm_archgeom_frustum_volume: The frustum volume, in cubed length units | not in this package: The forms of this language come with its own task. |
| `frustumVolumePropagate` | `inputs` (number), `correlation` (number) | Frustum volume with uncertainty. inputs: a1, a2, height; outputs: volume | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `frustumVolumeRatio` | `a1` (area), `a2` (area), `height` (length) | The ratio form of rm_archgeom_frustum_volume: The frustum volume, in cubed length units | not in this package: The forms of this language come with its own task. |
| `gableEndArea` | `span` (length), `pitch` (rise per run) | The gable area, in squared length units | Double, Float, Measured and MeasuredF32 |
| `gableEndAreaI64` | `span` (length), `pitch` (rise per run) | The i64 form of rm_archgeom_gable_end_area: The gable area, in squared length units | not in this package: The forms of this language come with its own task. |
| `gableEndAreaPropagate` | `inputs` (number), `correlation` (number) | Gable area with uncertainty. inputs: span, pitch; outputs: area | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `gableEndAreaRatio` | `span` (length), `pitch` (rise per run) | The ratio form of rm_archgeom_gable_end_area: The gable area, in squared length units | not in this package: The forms of this language come with its own task. |
| `gridVolume` | `heights` (length), `columns` (number), `dx` (length), `dy` (length), `datum` (length) | Signed grid volume; heights holds `heights_len` row-major numbers, with columns per row | Double, Float |
| `headroomOpeningStart` | `totalRise` (length), `totalRun` (length), `openingHeight` (length), `minClear` (length) | Start of a floor opening that keeps a minimum clear height, in length units | Double, Float, Measured and MeasuredF32 |
| `headroomOpeningStartI64` | `totalRise` (length), `totalRun` (length), `openingHeight` (length), `minClear` (length) | The i64 form of rm_archgeom_headroom_opening_start: Start of a floor opening that keeps a minimum clear height, in length units | not in this package: The forms of this language come with its own task. |
| `headroomOpeningStartPropagate` | `inputs` (number), `correlation` (number) | Headroom opening start with uncertainty. inputs: total_rise, total_run, opening_height, min_clear; outputs: opening_start | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `headroomOpeningStartRatio` | `totalRise` (length), `totalRun` (length), `openingHeight` (length), `minClear` (length) | The ratio form of rm_archgeom_headroom_opening_start: Start of a floor opening that keeps a minimum clear height, in length units | not in this package: The forms of this language come with its own task. |
| `hipRoofFraming` | `length` (length), `width` (length), `pitch` (rise per run), `spacing` (length) | Rafter groups of a hip roof over a rectangle; `groups` holds `out_len` groups (at most 1024 are listed), written gets the count; kind is 0 common, 1 hip, 2 jack. A short buffer gives invalid input at `out_len` with the needed count in expected | not in this package: The call writes into caller-owned buffers and has a size protocol. It is not in this release. |
| `hipValley` | `rise` (length), `pitchA` (rise per run), `pitchB` (rise per run) | The hip or valley geometry, in length units and radians | Double, Float, Measured and MeasuredF32 |
| `hipValleyAtCorner` | `rise` (length), `pitchA` (rise per run), `pitchB` (rise per run), `corner` (radian) | The hip or valley geometry at a corner angle in radians | Double, Float, Measured and MeasuredF32 |
| `hipValleyAtCornerPropagate` | `inputs` (number), `correlation` (number) | Hip or valley at a corner with uncertainty. inputs: rise, pitch_a, pitch_b, corner; outputs: plan_length, length, pitch, plan_angle, dihedral | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `hipValleyPropagate` | `inputs` (number), `correlation` (number) | Hip or valley with uncertainty. inputs: rise, pitch_a, pitch_b; outputs: plan_length, length, pitch, plan_angle, dihedral | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `overhangFinsShade` | `overhang` (length), `finProjection` (length), `width` (length), `height` (length), `verticalAngle` (radian), `horizontalAngle` (radian) | Fraction of a window shaded by an overhang and a fin on each side | Double, Float, Measured and MeasuredF32 |
| `overhangFinsShadePropagate` | `inputs` (number), `correlation` (number) | Overhang and fins shade with uncertainty; the plate fields come first. inputs: projection, gap, left, right, fin_projection, width, height, vertical_angle, horizontal_angle; outputs: fraction | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `overhangProjection` | `gap` (length), `height` (length), `verticalAngle` (radian), `fraction` (none) | Overhang projection in length units for a shading fraction | Double, Float, Measured and MeasuredF32 |
| `overhangProjectionI64` | `gap` (length), `height` (length), `verticalAngle` (radian), `fraction` (none) | The i64 form of rm_archgeom_overhang_projection: Overhang projection in length units for a shading fraction | not in this package: The forms of this language come with its own task. |
| `overhangProjectionPropagate` | `inputs` (number), `correlation` (number) | Overhang projection with uncertainty. inputs: gap, height, vertical_angle, fraction; outputs: projection | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `overhangProjectionRatio` | `gap` (length), `height` (length), `verticalAngle` (radian), `fraction` (none) | The ratio form of rm_archgeom_overhang_projection: Overhang projection in length units for a shading fraction | not in this package: The forms of this language come with its own task. |
| `overhangShade` | `projection` (length), `gap` (length), `height` (length), `verticalAngle` (radian) | Fraction of window height shaded by an overhang | Double, Float, Measured and MeasuredF32 |
| `overhangShadeI64` | `projection` (length), `gap` (length), `height` (length), `verticalAngle` (radian) | The i64 form of rm_archgeom_overhang_shade: Fraction of window height shaded by an overhang | not in this package: The forms of this language come with its own task. |
| `overhangShadePropagate` | `inputs` (number), `correlation` (number) | Overhang shade fraction with uncertainty. inputs: projection, gap, height, vertical_angle; outputs: fraction | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `overhangShadeRatio` | `projection` (length), `gap` (length), `height` (length), `verticalAngle` (radian) | The ratio form of rm_archgeom_overhang_shade: Fraction of window height shaded by an overhang | not in this package: The forms of this language come with its own task. |
| `pitchAngle` | `rise` (length), `run` (length) | The angle of a slope, in radians | Double, Float, Measured and MeasuredF32 |
| `pitchAngleI64` | `rise` (length), `run` (length) | The i64 form of rm_archgeom_pitch_angle: The angle of a slope, in radians | not in this package: The forms of this language come with its own task. |
| `pitchAnglePropagate` | `inputs` (number), `correlation` (number) | Pitch angle with uncertainty. inputs: rise, run; outputs: angle | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `pitchAngleRatio` | `rise` (length), `run` (length) | The ratio form of rm_archgeom_pitch_angle: The angle of a slope, in radians | not in this package: The forms of this language come with its own task. |
| `pitchFromAngle` | `angle` (radian) | The pitch from an angle in radians, as rise per unit run | Double, Float, Measured and MeasuredF32 |
| `pitchFromAngleI64` | `angle` (radian) | The i64 form of rm_archgeom_pitch_from_angle: The pitch from an angle in radians, as rise per unit run | not in this package: The forms of this language come with its own task. |
| `pitchFromAnglePropagate` | `inputs` (number), `correlation` (number) | Pitch from angle with uncertainty. inputs: angle; outputs: pitch | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `pitchFromAngleRatio` | `angle` (radian) | The ratio form of rm_archgeom_pitch_from_angle: The pitch from an angle in radians, as rise per unit run | not in this package: The forms of this language come with its own task. |
| `polygonClipConvex` | `vertices` (length, x and y pairs), `clip` (number) | Clips a ring to a strictly convex ring; each buffer holds twice its length in numbers, `count` gets the vertex count. On a buffer error `count` gets the needed length | not in this package: The call writes into caller-owned buffers and has a size protocol. It is not in this release. |
| `polygonClipHalfPlane` | `vertices` (length, x and y pairs), `lineStart` (number), `lineEnd` (number) | Clips a ring to the left of the line from `line_start` to `line_end` (two numbers each); `output` holds `2 * output_len` numbers, `count` gets the vertex count. On a buffer error `count` gets the needed length | not in this package: The call writes into caller-owned buffers and has a size protocol. It is not in this release. |
| `polygonOffset` | `vertices` (length, x and y pairs), `distance` (length), `miterLimit` (none) | Offsets a simple ring by signed distance in coordinate units, with a positive unitless miter limit; output holds twice `output_len` numbers. Count is vertices written, or vertices needed on a buffer error | not in this package: The call writes into caller-owned buffers and has a size protocol. It is not in this release. |
| `polygonProps` | `vertices` (length, x and y pairs) | Polygon properties; `vertices` holds `2 * vertices_len` numbers as x,y pairs | Double, Float |
| `polygonTriangulate` | `vertices` (length, x and y pairs) | Triangulates a simple ring; `output` holds `3 * output_len` indices, `scratch` holds `scratch_len` indices, `count` gets the triangle count. On a buffer error `count` gets the needed length | not in this package: The call writes into caller-owned buffers and has a size protocol. It is not in this release. |
| `polygonVolumeUnderPlane` | `vertices` (length, x and y pairs), `z0` (length), `gx` (rise per length), `gy` (rise per length) | Volume in cubed units; `vertices` holds `2 * vertices_len` numbers as x,y pairs | Double, Float |
| `polygonWithHolesProps` | `outer` (length, x and y pairs), `holes` (number), `holeLens` (number) | Polygon properties of an outer ring minus holes; `outer` holds `2 * outer_len` numbers, `holes` holds `hole_count` ring pointers and `hole_lens` their vertex counts, at most 64 holes | not in this package: The call takes a list of ring pointers. It is not in this release. |
| `prismoidalVolume` | `a1` (area), `am` (area), `a2` (area), `length` (length) | The prismoidal volume, in cubed length units | Double, Float, Measured and MeasuredF32 |
| `prismoidalVolumeI64` | `a1` (area), `am` (area), `a2` (area), `length` (length) | The i64 form of rm_archgeom_prismoidal_volume: The prismoidal volume, in cubed length units | not in this package: The forms of this language come with its own task. |
| `prismoidalVolumePropagate` | `inputs` (number), `correlation` (number) | Prismoidal volume with uncertainty. inputs: a1, am, a2, length; outputs: volume | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `prismoidalVolumeRatio` | `a1` (area), `am` (area), `a2` (area), `length` (length) | The ratio form of rm_archgeom_prismoidal_volume: The prismoidal volume, in cubed length units | not in this package: The forms of this language come with its own task. |
| `rafterCuts` | `pitchA` (rise per run), `pitchB` (rise per run) | Backing and side cut angles of a hip or valley rafter, in radians | Double, Float, Measured and MeasuredF32 |
| `rafterCutsPropagate` | `inputs` (number), `correlation` (number) | Rafter cuts with uncertainty. inputs: pitch_a, pitch_b; outputs: backing_a, backing_b, side_cut_a, side_cut_b | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `rafterLength` | `run` (length), `pitch` (rise per run) | The rafter length, in length units | Double, Float, Measured and MeasuredF32 |
| `rafterLengthI64` | `run` (length), `pitch` (rise per run) | The i64 form of rm_archgeom_rafter_length: The rafter length, in length units | not in this package: The forms of this language come with its own task. |
| `rafterLengthPropagate` | `inputs` (number), `correlation` (number) | Rafter length with uncertainty. inputs: run, pitch; outputs: length | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `rafterLengthRatio` | `run` (length), `pitch` (rise per run) | The ratio form of rm_archgeom_rafter_length: The rafter length, in length units | not in this package: The forms of this language come with its own task. |
| `rampCheck` | `rise` (length), `run` (length), `maxSlope` (rise per run), `maxRunRise` (length) | Checks a ramp against caller-supplied limits | Double, Float |
| `rampLayout` | `totalRise` (length), `maxSlope` (rise per run), `maxRunRise` (length), `landing` (length) | A ramp layout, in length units and radians | Double, Float, Measured and MeasuredF32 |
| `rampLayoutPropagate` | `inputs` (number), `correlation` (number) | Ramp layout with uncertainty; runs is an exact count. inputs: total_rise, max_slope, max_run_rise, landing; outputs: runs, run_rise, run_length, slope_length, total_length, angle | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `resultantSlope` | `running` (rise per run), `cross` (rise per run) | The resultant of perpendicular running and cross slopes | Double, Float, Measured and MeasuredF32 |
| `resultantSlopeI64` | `running` (rise per run), `cross` (rise per run) | The i64 form of rm_archgeom_resultant_slope: The resultant of perpendicular running and cross slopes | not in this package: The forms of this language come with its own task. |
| `resultantSlopePropagate` | `inputs` (number), `correlation` (number) | Resultant slope with uncertainty. inputs: running, cross; outputs: slope | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `resultantSlopeRatio` | `running` (rise per run), `cross` (rise per run) | The ratio form of rm_archgeom_resultant_slope: The resultant of perpendicular running and cross slopes | not in this package: The forms of this language come with its own task. |
| `roofAreas` | `kind` (roof kind), `length` (length), `width` (length), `pitch` (rise per run), `overhang` (length) | Areas and lengths of a rectangle roof; `kind` is `RM_ARCHGEOM_ROOF_GABLE` or `RM_ARCHGEOM_ROOF_HIP` | Double, Float |
| `roofSurfaceArea` | `planArea` (area), `pitch` (rise per run) | The roof area, in squared length units | Double, Float, Measured and MeasuredF32 |
| `roofSurfaceAreaI64` | `planArea` (area), `pitch` (rise per run) | The i64 form of rm_archgeom_roof_surface_area: The roof area, in squared length units | not in this package: The forms of this language come with its own task. |
| `roofSurfaceAreaPropagate` | `inputs` (number), `correlation` (number) | Roof area with uncertainty. inputs: plan_area, pitch; outputs: area | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `roofSurfaceAreaRatio` | `planArea` (area), `pitch` (rise per run) | The ratio form of rm_archgeom_roof_surface_area: The roof area, in squared length units | not in this package: The forms of this language come with its own task. |
| `shadowAngles` | `altitude` (radian), `azimuth` (radian), `wallAzimuth` (radian) | Shadow angles in radians relative to the wall normal | Double, Float, Measured and MeasuredF32 |
| `shadowAnglesPropagate` | `inputs` (number), `correlation` (number) | Shadow angles with uncertainty; facing is an exact 0 or 1. inputs: altitude, azimuth, wall_azimuth; outputs: horizontal, vertical, facing | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `slopeFactor` | `pitch` (rise per run) | The dimensionless slope factor | Double, Float, Measured and MeasuredF32 |
| `slopeFactorI64` | `pitch` (rise per run) | The i64 form of rm_archgeom_slope_factor: The dimensionless slope factor | not in this package: The forms of this language come with its own task. |
| `slopeFactorPropagate` | `inputs` (number), `correlation` (number) | Slope factor with uncertainty. inputs: pitch; outputs: slope_factor | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `slopeFactorRatio` | `pitch` (rise per run) | The ratio form of rm_archgeom_slope_factor: The dimensionless slope factor | not in this package: The forms of this language come with its own task. |
| `sphericalCapVolume` | `radius` (length), `height` (length) | The spherical cap volume, in cubed length units | Double, Float, Measured and MeasuredF32 |
| `sphericalCapVolumeI64` | `radius` (length), `height` (length) | The i64 form of rm_archgeom_spherical_cap_volume: The spherical cap volume, in cubed length units | not in this package: The forms of this language come with its own task. |
| `sphericalCapVolumePropagate` | `inputs` (number), `correlation` (number) | Spherical cap volume with uncertainty. inputs: radius, height; outputs: volume | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `sphericalCapVolumeRatio` | `radius` (length), `height` (length) | The ratio form of rm_archgeom_spherical_cap_volume: The spherical cap volume, in cubed length units | not in this package: The forms of this language come with its own task. |
| `spiralStairLayout` | `totalRise` (length), `maxRiser` (length), `turn` (radian), `walklineRadius` (length) | A spiral stair layout in length units and radians | Double, Float, Measured and MeasuredF32 |
| `spiralStairLayoutPropagate` | `inputs` (number), `correlation` (number) | Spiral stair layout with uncertainty; risers and treads are exact counts. inputs: total_rise, max_riser, turn, walkline_radius; outputs: risers, riser, treads, tread_angle, walkline_tread, walkline_angle, rise_per_turn | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `stairCheck` | `riser` (length), `tread` (length), `limits` (limits record) | Checks a stair against caller-supplied limits | Double, Float |
| `stairDesign` | `totalRise` (length), `maxRiser` (length), `tread` (length), `limits` (limits record), `openingHeight` (length), `minClear` (length) | A complete straight stair: layout, three checks and the opening start; `has_opening_start` is 0 when absent | Double, Float |
| `stairLandings` | `totalRise` (length), `maxRiser` (length), `maxFlightRise` (length), `treadDepth` (length), `landingDepth` (length) | A stair layout with landings, in length units | Double, Float, Measured and MeasuredF32 |
| `stairLandingsPropagate` | `inputs` (number), `correlation` (number) | Stair landings with uncertainty; risers and flights are exact counts. inputs: total_rise, max_riser, max_flight_rise, tread_depth, landing_depth; outputs: risers, flights, riser, landing_height, total_run | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `stairLayout` | `totalRise` (length), `maxRiser` (length), `tread` (length) | A straight stair layout, in length units and radians | Double, Float, Measured and MeasuredF32 |
| `stairLayoutPropagate` | `inputs` (number), `correlation` (number) | Stair layout with uncertainty; risers and treads are exact counts. inputs: total_rise, max_riser, tread; outputs: risers, riser, treads, total_run, angle, nosing_line, step_sum | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `truncatedPrismVolume` | `vertices` (length, x and y pairs), `heights` (length) | Signed triangular prism volume; vertices holds three x,y pairs and heights holds three numbers | Double, Float, Measured and MeasuredF32 |
| `truncatedPrismVolumePropagate` | `inputs` (number), `correlation` (number) | Truncated prism volume with uncertainty. inputs: x1, y1, x2, y2, x3, y3, h1, h2, h3; outputs: volume | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `winderClearHeight` | `turn` (radian), `winderRise` (length), `openingAngle` (radian), `openingHeight` (length) | Clear height over a winder, in length units | Double, Float, Measured and MeasuredF32 |
| `winderClearHeightI64` | `turn` (radian), `winderRise` (length), `openingAngle` (radian), `openingHeight` (length) | The i64 form of rm_archgeom_winder_clear_height: Clear height over a winder, in length units | not in this package: The forms of this language come with its own task. |
| `winderClearHeightPropagate` | `inputs` (number), `correlation` (number) | Winder clear height with uncertainty. inputs: turn, winder_rise, opening_angle, opening_height; outputs: clear_height | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `winderClearHeightRatio` | `turn` (radian), `winderRise` (length), `openingAngle` (radian), `openingHeight` (length) | The ratio form of rm_archgeom_winder_clear_height: Clear height over a winder, in length units | not in this package: The forms of this language come with its own task. |
| `winderTread` | `angle` (radian), `innerDistance` (length), `stairWidth` (length), `walklineDistance` (length) | A winder tread: widths at three lines and the plan area, in length units | Double, Float, Measured and MeasuredF32 |
| `winderTreadPropagate` | `inputs` (number), `correlation` (number) | Winder tread with uncertainty. inputs: angle, inner_distance, stair_width, walkline_distance; outputs: narrow_width, walkline_width, wide_width, area | not in this package: The call takes a correlation matrix and writes a gradient. Use the call with Measured inputs for independent inputs. |
| `windowGridShade` | `overhang` (length), `finProjection` (length), `grid` (number), `verticalAngle` (radian), `horizontalAngle` (radian) | Shaded areas of a window grid, in squared length units; `cells` holds `out_len` numbers (rows * columns are written, row-major from the top row), out gets the sum. A short buffer gives invalid input at `out_len` with the needed count in expected | not in this package: The call writes into caller-owned buffers and has a size protocol. It is not in this release. |

### Function sections

### arcFromChordRise

**Swift:** `arcFromChordRise` has a `Double` form and a `Float` form.

**In plain words:** Finds the circle size and curved length of an arch from its width and rise. Use it when you can measure the straight distance between the ends and the greatest height above that line.

**Inputs:** `chord` (L), straight distance between arc ends, positive; `rise` (L), greatest distance from chord to arc, positive. Rise may exceed half the chord for an arc larger than a semicircle.

**Result:** `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

**It fails when:** An input is not finite or positive, or a result is not finite.

### arcFromRadiusAngle

**Swift:** `arcFromRadiusAngle` has a `Double` form and a `Float` form.

**In plain words:** Finds the size of a circular arc when you know its circle radius and angle. Use it to find the curved length or the area between the arc and its straight chord.

**Inputs:** `radius` (L), circle radius, positive; `angle` (radians), central angle, greater than 0 and less than TAU.

**Result:** `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

**It fails when:** An input is not finite or is outside its range, or a result is not finite.

### averageEndAreaVolume

**Swift:** `averageEndAreaVolume` has a `Double` form and a `Float` form.

**In plain words:** Estimates volume from the areas at two ends. Use it when you have end measurements but no middle measurement.

**Inputs:** `a1`, `a2` (L²), end cross-section areas, nonnegative; `length` (L), distance between ends, positive.

**Result:** Volume (L³), exact when cross-section area changes at a constant rate along the length.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

### coneFrustumVolume

**Swift:** `coneFrustumVolume` has a `Double` form and a `Float` form.

**In plain words:** Finds the volume of a cone with its tip cut off. Use it for a solid with two circular parallel ends. One end may be a point.

**Inputs:** `r1`, `r2` (L), end radii, nonnegative; `height` (L), perpendicular distance between ends, positive.

**Result:** Volume (L³).

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

### curvedRampSlopes

**Swift:** `curvedRampSlopes` has a `Double` form and a `Float` form.

**In plain words:** Tells you how steep a curved ramp is at its inner edge, centre and outer edge. Use it because the shorter inner path is steeper than the outer path.

**Inputs:** `rise` (L), height gain, positive; `turn` (radians), rotation along the ramp, positive with no upper bound; `centre_radius` (L), radius of the centre path, positive; `width` (L), ramp width, positive and less than twice the centre radius.

**Result:** `CurvedRampSlopes`: `inner`, `centre` and `outer` slopes (ratios, no unit), and sloping `centre_length` (L).

**It fails when:** An input is not finite or is outside its range, or a result overflows.

### finShade

**Swift:** `finShade` has a `Double` form and a `Float` form.

**In plain words:** Finds the part of a window's width shaded by a side fin. Use it for a fin on the sun side that is tall enough for its top and bottom ends to have no effect.

**Inputs:** `projection` (L), reach out from the wall, positive; `gap` (L), horizontal distance beside the window, nonnegative; `width` (L), window width, positive; `horizontal_angle` (radians), horizontal shadow angle, greater than -pi/2 and less than pi/2.

**Result:** Shaded width fraction, from 0 through 1, with no unit.

**It fails when:** An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows.

### finiteOverhangShade

**Swift:** `finiteOverhangShade` has a `Double` form and a `Float` form.

**In plain words:** Finds the part of a window's area shaded by an overhang with a limited width. Use it when sunlight can pass around either end of the overhang.

**Inputs:** `overhang` (`FiniteOverhang`): `projection` (L), positive reach from the wall; `gap` (L), nonnegative height above the window; `left`, `right` (L), nonnegative extensions past the window edges. `width`, `height` (L), window sizes, positive; `vertical_angle` (radians), at least 0 and less than pi/2; `horizontal_angle` (radians), greater than -pi/2 and less than pi/2. Positive horizontal angles use the right extension; negative angles use the left.

**Result:** Shaded window area fraction, from 0 through 1, with no unit.

**It fails when:** An input or overhang field is not finite or is outside its range, or a checked calculation is not finite.

### frustumVolume

**Swift:** `frustumVolume` has a `Double` form and a `Float` form.

**In plain words:** Finds the volume of a pyramid with its tip cut off. Use it when the two parallel ends have the same shape at different sizes. One end may be a point.

**Inputs:** `a1`, `a2` (L²), areas of the similar parallel ends, nonnegative; `height` (L), perpendicular distance between ends, positive.

**Result:** Volume (L³).

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

### gableEndArea

**Swift:** `gableEndArea` has a `Double` form and a `Float` form.

**In plain words:** Finds the triangular wall area below a roof with two equal slopes. Use it when you know the full roof width and steepness.

**Inputs:** `span` (L), full width between the roof supports, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Gable triangle area (L²).

**It fails when:** An input is not finite or is outside its range, or the area is not finite.

### gridVolume

**Swift:** `gridVolume` has a `Double` form and a `Float` form.

**In plain words:** Finds the volume above or below a chosen height from a grid of measured heights. Use it when site measurements are spaced equally in rows and columns. Heights below the chosen height subtract from the volume.

**Inputs:** `heights` (L), finite grid heights listed row by row; `columns` (count), at least 2, with an exact number of complete rows and at least 2 rows; `dx`, `dy` (L), positive column and row spacing; `datum` (L), finite reference height of either sign.

**Result:** Signed volume (L³).

**It fails when:** Heights or datum are not finite, the grid shape is invalid, spacing is not finite or positive, or the volume is not finite.

### hipValley

**Swift:** `hipValley` has a `Double` form and a `Float` form.

**In plain words:** Finds the length and direction of a roof join above a right-angle corner. Use it for a hip or valley where two roof slopes meet.

**Inputs:** `rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), the two roof pitches, positive.

**Result:** `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

**It fails when:** An input is not finite or positive, or a result is not finite.

### hipValleyAtCorner

**Swift:** `hipValleyAtCorner` has a `Double` form and a `Float` form.

**In plain words:** Finds a roof join above a corner that need not be a right angle. Use it for a hip or valley above an angled building corner.

**Inputs:** `rise` (L), height of the join, positive; `pitch_a`, `pitch_b` (ratios, no unit), roof pitches, positive; `corner` (radians), interior plan corner angle, greater than 0 and less than pi.

**Result:** `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

**It fails when:** An input is not finite or is outside its range, or a checked calculation is not finite.

### overhangProjection

**Swift:** `overhangProjection` has a `Double` form and a `Float` form.

**In plain words:** Finds how far an overhang must reach to shade a chosen part of a window. Use it when you have a shade target for a given sun direction.

**Inputs:** `gap` (L), vertical distance above the window, nonnegative; `height` (L), window height, positive; `vertical_angle` (radians), vertical shadow angle, greater than 0 and less than pi/2; `fraction` (no unit), wanted shaded height fraction, from 0 through 1, inclusive.

**Result:** Required projection (L) for an overhang whose side ends do not affect shade.

**It fails when:** An input is not finite or is outside its range, or the projection is not finite.

### overhangShade

**Swift:** `overhangShade` has a `Double` form and a `Float` form.

**In plain words:** Finds the part of a window's height shaded by an overhang. Use it when the overhang extends far enough on both sides that its ends do not affect the shade.

**Inputs:** `projection` (L), reach out from the wall, positive; `gap` (L), vertical distance above the window, nonnegative; `height` (L), window height, positive; `vertical_angle` (radians), vertical shadow angle, at least 0 and less than pi/2.

**Result:** Shaded height fraction, from 0 through 1, with no unit.

**It fails when:** An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows.

### pitchAngle

**Swift:** `pitchAngle` has a `Double` form and a `Float` form.

**In plain words:** Tells you how steep a roof is as an angle. Use it when you know the height gained over a horizontal distance.

**Inputs:** `rise` (L), height gained, nonnegative; `run` (L), horizontal reach, positive.

**Result:** Slope angle in radians.

**It fails when:** An input is not finite or is outside its range.

### pitchFromAngle

**Swift:** `pitchFromAngle` has a `Double` form and a `Float` form.

**In plain words:** Converts a roof angle to the height gained for each unit of horizontal distance. Use it when another tool gives you an angle.

**Inputs:** `angle` (radians), slope above horizontal, at least 0 and less than pi/2.

**Result:** Pitch as a ratio with no unit.

**It fails when:** The angle is not finite or is outside its range, or the result overflows.

### polygonProps

**Swift:** `polygonProps` has a `Double` form and a `Float` form.

**In plain words:** Finds the area, edge length and balance point of a flat shape with straight sides. Use it for a floor outline or a site boundary.

**Inputs:** `vertices` (pairs of x and y coordinates, L), at least three finite points in boundary order, with nonzero area. Either direction is allowed. Edges must not cross; the function does not check crossings.

**Result:** `PolygonProps`: positive `area` and `signed_area` (L²), `perimeter` (L), and centroid coordinates `cx`, `cy` (L). Counterclockwise order gives positive signed area.

**It fails when:** There are fewer than three points, a coordinate is not finite, the calculated area is zero, or a result is not finite.

### polygonVolumeUnderPlane

**Swift:** `polygonVolumeUnderPlane` has a `Double` form and a `Float` form.

**In plain words:** Finds how much space lies between a flat base shape and a sloping surface. Use it for a height that changes steadily across a site. Parts below zero height subtract from the volume.

**Inputs:** `vertices` (coordinate pairs, L), the same range as `polygon_props`; `z0` (L), surface height at the coordinate origin; `gx`, `gy` (ratios, no unit), height changes per unit x and y distance; these three values must be finite and may have either sign.

**Result:** Signed volume (L³).

**It fails when:** The boundary has fewer than three points, nonfinite coordinates or zero calculated area, another input is not finite, or the volume is not finite. Crossings are not checked.

### prismoidalVolume

**Swift:** `prismoidalVolume` has a `Double` form and a `Float` form.

**In plain words:** Finds a solid's volume from slices at its two ends and middle. Use it when the middle size helps describe a changing shape.

**Inputs:** `a1`, `am`, `a2` (L²), first-end, middle and second-end cross-section areas, nonnegative; `length` (L), distance between ends, positive.

**Result:** Volume (L³), exact for a prismoid.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

### rafterLength

**Swift:** `rafterLength` has a `Double` form and a `Float` form.

**In plain words:** Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. Add any overhang to the reach first. Make your own allowance for the ridge board.

**Inputs:** `run` (L), horizontal reach, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Length along the rafter (L).

**It fails when:** An input is not finite or is outside its range, or the length overflows.

### rampCheck

**Swift:** `rampCheck` has a `Double` form and a `Float` form.

**In plain words:** Checks a ramp run against the slope and height limits you supply. Use it to see which limit a proposed run meets.

**Inputs:** `rise` (L), run height gain, positive; `run` (L), horizontal distance, positive; `max_slope` (ratio, no unit), your largest slope, positive; `max_run_rise` (L), your largest run height gain, positive.

**Result:** `RampCheck` with `slope_ok` and `rise_ok` flags. A value on a limit passes.

**It fails when:** An input is not finite or positive. A failed comparison returns a false flag, not an error.

### rampLayout

**Swift:** `rampLayout` has a `Double` form and a `Float` form.

**In plain words:** Splits a ramp into equal sloping runs with level landings between them. Use it to find how much horizontal space the ramp needs.

**Inputs:** `total_rise` (L), total height, positive; `max_slope` (ratio, no unit), your largest slope, positive; `max_run_rise` (L), your largest height gain per run, positive; `landing` (L), length of each intermediate landing, nonnegative.

**Result:** `RampLayout`: run count; rise, horizontal length and sloping length per run (L); total horizontal length including intermediate landings (L); slope angle (radians). End landings are not included.

**It fails when:** An input is not finite or is outside its range, more than 16,777,216 runs are needed, or a result overflows.

### resultantSlope

**Swift:** `resultantSlope` has a `Double` form and a `Float` form.

**In plain words:** Combines steepness along a path with steepness across it. Use it to find the greatest slope on that surface.

**Inputs:** `running` (ratio, no unit), slope along the path; `cross` (ratio, no unit), slope across it; both finite, with either sign allowed.

**Result:** Nonnegative combined slope (ratio, no unit).

**It fails when:** An input is not finite or the result overflows.

### roofSurfaceArea

**Swift:** `roofSurfaceArea` has a `Double` form and a `Float` form.

**In plain words:** Finds how much sloping roof surface covers a horizontal area. Use it to estimate the area of roofing material for one roof plane.

**Inputs:** `plan_area` (L²), area seen from above, positive; `pitch` (ratio, no unit), roof steepness, nonnegative.

**Result:** Sloping surface area (L²).

**It fails when:** An input is not finite or is outside its range, or the area is not finite.

### shadowAngles

**Swift:** `shadowAngles` has a `Double` form and a `Float` form.

**In plain words:** Tells you where the sun is relative to a wall. Use it before working out the shade from an overhang or fin. You supply the sun position.

**Inputs:** `altitude` (radians), sun angle above the horizon, from -pi/2 through pi/2; `azimuth` (radians), sun direction, from -TAU through TAU; `wall_azimuth` (radians), outward wall-normal direction in the same convention, from -TAU through TAU; all endpoints are included.

**Result:** `ShadowAngles`: horizontal angle in (-pi, pi] and vertical angle (radians), plus `facing`, true when the sun is above the horizon and in front of the wall. Check the flag before using shade functions.

**It fails when:** An input is not finite or is outside its range, or a result is not finite.

### slopeFactor

**Swift:** `slopeFactor` has a `Double` form and a `Float` form.

**In plain words:** Tells you how much longer a sloping line is than its horizontal reach. Use it to convert a horizontal length or area to one along the slope.

**Inputs:** `pitch` (ratio, no unit), rise per unit run, nonnegative.

**Result:** Length multiplier with no unit.

**It fails when:** Pitch is not finite or is negative, or the result overflows.

### sphericalCapVolume

**Swift:** `sphericalCapVolume` has a `Double` form and a `Float` form.

**In plain words:** Finds the volume of a rounded cap cut from a sphere. Use it when you know the sphere size and the cap height.

**Inputs:** `radius` (L), sphere radius, positive; `height` (L), distance from the cut plane to the cap top, from 0 through twice the radius, inclusive.

**Result:** Volume (L³); zero height gives zero volume.

**It fails when:** An input is not finite or is outside its range, or the volume is not finite.

### spiralStairLayout

**Swift:** `spiralStairLayout` has a `Double` form and a `Float` form.

**In plain words:** Splits a turning stair into equal steps. Use it to find tread sizes along the path where a person walks.

**Inputs:** `total_rise` (L), total height, positive; `max_riser` (L), largest step height, positive; `turn` (radians), total rotation, positive with no upper bound; `walkline_radius` (L), distance from the centre to the walking path, positive.

**Result:** `SpiralStairLayout`: riser and tread counts; riser height (L); tread angle (radians); tread length along the walkline (L); walkline slope angle (radians); height gained per full turn (L).

**It fails when:** An input is not finite or positive, the count exceeds 16,777,216 risers, only one riser is needed, or a result overflows.

### stairCheck

**Swift:** `stairCheck` has a `Double` form and a `Float` form.

**In plain words:** Checks a stair step against the limits you supply. Use it to see which of the height, depth and step-sum checks pass.

**Inputs:** `riser` (L), step height, positive; `tread` (L), step depth, positive; `limits` (`StairLimits`), your `riser_min`, `riser_max`, `tread_min`, `tread_max`, `step_sum_min` and `step_sum_max` (L), all nonnegative with each minimum at most its maximum.

**Result:** `StairCheck` with `riser_ok`, `tread_ok` and `step_sum_ok` flags. A value on a limit passes.

**It fails when:** An input or limit is not finite or is outside its range, or a minimum exceeds its maximum. A failed comparison returns a false flag, not an error.

### stairLayout

**Swift:** `stairLayout` has a `Double` form and a `Float` form.

**In plain words:** Splits a stair height into equal steps. Use it to find the number of steps and the floor space for a straight stair.

**Inputs:** `total_rise` (L), floor-to-floor height, positive; `max_riser` (L), your largest permitted step height, positive; `tread` (L), depth of each tread, positive.

**Result:** `StairLayout`: riser and tread counts; riser height, total horizontal run, nosing-line length and step sum (L); stair angle (radians). There is one fewer tread than risers. The upper floor is the last step.

**It fails when:** An input is not finite or is outside its range, more than 16,777,216 risers are needed, or a result overflows.

### truncatedPrismVolume

**Swift:** `truncatedPrismVolume` has a `Double` form and a `Float` form.

**In plain words:** Finds the volume over a triangular base with a height at each corner. Use it when a site surface is split into triangles. Negative heights subtract from the volume.

**Inputs:** `vertices` (exactly three x and y pairs, L), finite points forming a nonzero-area triangle; `heights` (exactly three values, L), finite heights at the corresponding corners, with either sign allowed.

**Result:** Signed volume (L³).

**It fails when:** A coordinate or height is not finite, the calculated triangle area is zero or NaN, or the volume is not finite.

Not in this language: Float::abs, Float::atan, Float::atan2, Float::ceil, Float::cos, Float::floor, Float::from_f64, Float::from_u32, Float::hypot, Float::is_finite, Float::is_nan, Float::max, Float::min, Float::sin, Float::sqrt, Float::tan, Float::to_count, Float::to_f64, RampCheck::all_ok, StairCheck::all_ok, average_end_area_volume_batch, batch_kernel, cone_frustum_volume_batch, frustum_volume_batch, polygon_with_holes_props, prismoidal_volume_batch, spherical_cap_volume_batch
<!-- functions:end -->

## Release notes

### Swift 0.1.2

First release of the Swift package, for Swift 6 on Linux. It wraps the C library with `Double`, `Float` and
`Measured` calls. The calls with caller-owned output buffers and the calls with a correlation matrix are
not in this package. The parts for iPhone and Mac are not in this release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

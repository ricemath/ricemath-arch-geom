# archgeom, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-arch-geom/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-arch-geom/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-arch-geom/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-arch-geom/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-arch-geom/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-arch-geom/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-arch-geom/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-arch-geom/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-arch-geom/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-arch-geom/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-arch-geom/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-arch-geom/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-arch-geom/blob/main/cobol/README.md)

This library is a set of calculations for computer programs that work with building shapes.
It works out lengths, areas and volumes from numbers that you give.
Builders, designers and people who write calculation tools can use it.
For example, you can find the length of a sloping roof beam from its horizontal reach and roof steepness.
You can also find how much a roof shade covers a window.
You choose the units and the limits for each check.

`archgeom` is the Go package of this library. It is written in pure Go and uses the standard library only.
It works with `float32` and `float64` through one generic API.

## Install

- Go 1.24 or newer. The package uses no cgo and needs no other module.
- Platforms: any platform that Go supports. The checks build it for Linux (amd64 and arm64), macOS (arm64), Windows (amd64) and WebAssembly (`GOOS=js`), and vet it for a big-endian target (s390x).
- Install the released module with `go get ricemath.com/arch-geom@v0.1.2`. To build it from a checkout instead:

```sh
git clone https://github.com/ricemath/ricemath-arch-geom
cd ricemath-arch-geom/go
go test ./...
```

- To use it in your own module, point your `go.mod` at the checkout:

```gomod
require ricemath.com/arch-geom v0.0.0

replace ricemath.com/arch-geom => /path/to/ricemath-arch-geom/go
```

- Import line:

```
import archgeom "ricemath.com/arch-geom"
```

## Quick start

This program gets a result. It runs as it is:

```go
package main

import (
	"fmt"

	archgeom "ricemath.com/arch-geom"
)

func main() {
	angle, err := archgeom.PitchAngle(0.0, 1.0)
	fmt.Printf("pitch_angle(0, 1): angle=%.10g err=%v\n", angle, err)
}
```

```text
pitch_angle(0, 1): angle=0 err=<nil>
```

This program shows an error. It tests the kind with `errors.Is` and reads the fields with `errors.As`:

```go
package main

import (
	"errors"
	"fmt"

	archgeom "ricemath.com/arch-geom"
)

func main() {
	_, err := archgeom.PitchAngle(-1.0, 1.0)
	var invalid *archgeom.InvalidInputError
	fmt.Println(errors.Is(err, archgeom.ErrInvalidInput), errors.Is(err, archgeom.ErrNotFinite))
	if errors.As(err, &invalid) {
		fmt.Printf("name=%s reason=%q\n", invalid.Name, invalid.Reason)
	}
	fmt.Println(err)
}
```

```text
true false
name=rise reason="must be finite and not negative"
invalid input rise: must be finite and not negative
```

## Functions

Every function is generic over `Float` (`~float32 | ~float64`). Lengths share one unit that you choose. Areas use the square of that unit and volumes use the cube. Angles are in radians. A pitch or slope is a ratio: rise divided by run. Each function returns a value and an `error`. A function that returns a struct has the prefix `New`.

| Function | Use |
|---|---|
| [`PitchAngle`](#pitchangle) | Tells you how steep a roof is as an angle. |
| [`PitchFromAngle`](#pitchfromangle) | Converts a roof angle to the height gained for each unit of horizontal distance. |
| [`SlopeFactor`](#slopefactor) | Tells you how much longer a sloping line is than its horizontal reach. |
| [`RafterLength`](#rafterlength) | Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. |
| [`NewStairLayout`](#newstairlayout) | Splits a stair height into equal steps. |
| [`NewStairCheck`](#newstaircheck) | Checks a stair step against the limits you supply. |
| [`StairCheck::AllOk`](#staircheckallok) | Tells you whether all three stair checks pass. |
| [`NewSpiralStairLayout`](#newspiralstairlayout) | Splits a turning stair into equal steps. |
| [`NewRampLayout`](#newramplayout) | Splits a ramp into equal sloping runs with level landings between them. |
| [`NewRampCheck`](#newrampcheck) | Checks a ramp run against the slope and height limits you supply. |
| [`RampCheck::AllOk`](#rampcheckallok) | Tells you whether both ramp checks pass. |
| [`NewCurvedRampSlopes`](#newcurvedrampslopes) | Tells you how steep a curved ramp is at its inner edge, centre and outer edge. |
| [`ResultantSlope`](#resultantslope) | Combines steepness along a path with steepness across it. |
| [`NewPolygonProps`](#newpolygonprops) | Finds the area, edge length and balance point of a flat shape with straight sides. |
| [`PolygonVolumeUnderPlane`](#polygonvolumeunderplane) | Finds how much space lies between a flat base shape and a sloping surface. |
| [`PolygonOffset`](#polygonoffset) | Moves every edge of a flat shape out or in by a set distance. |
| [`PolygonClipHalfPlane`](#polygoncliphalfplane) | Keeps the part of a flat shape on the left of a directed line. |
| [`PolygonClipConvex`](#polygonclipconvex) | Keeps the part of a flat shape inside a convex shape. |
| [`PolygonTriangulate`](#polygontriangulate) | Splits a flat shape into triangles. |
| [`PolygonWithHolesProps`](#polygonwithholesprops) | Finds the usable area and balance point of a flat shape with openings. |
| [`GridVolume`](#gridvolume) | Finds the volume above or below a chosen height from a grid of measured heights. |
| [`TruncatedPrismVolume`](#truncatedprismvolume) | Finds the volume over a triangular base with a height at each corner. |
| [`PrismoidalVolume`](#prismoidalvolume) | Finds a solid's volume from slices at its two ends and middle. |
| [`AverageEndAreaVolume`](#averageendareavolume) | Estimates volume from the areas at two ends. |
| [`FrustumVolume`](#frustumvolume) | Finds the volume of a pyramid with its tip cut off. |
| [`ConeFrustumVolume`](#conefrustumvolume) | Finds the volume of a cone with its tip cut off. |
| [`SphericalCapVolume`](#sphericalcapvolume) | Finds the volume of a rounded cap cut from a sphere. |
| [`NewHipValley`](#newhipvalley) | Finds the length and direction of a roof join above a right-angle corner. |
| [`HipValleyAtCorner`](#hipvalleyatcorner) | Finds a roof join above a corner that need not be a right angle. |
| [`RoofSurfaceArea`](#roofsurfacearea) | Finds how much sloping roof surface covers a horizontal area. |
| [`GableEndArea`](#gableendarea) | Finds the triangular wall area below a roof with two equal slopes. |
| [`NewShadowAngles`](#newshadowangles) | Tells you where the sun is relative to a wall. |
| [`OverhangShade`](#overhangshade) | Finds the part of a window's height shaded by an overhang. |
| [`OverhangProjection`](#overhangprojection) | Finds how far an overhang must reach to shade a chosen part of a window. |
| [`FinShade`](#finshade) | Finds the part of a window's width shaded by a side fin. |
| [`FiniteOverhangShade`](#finiteoverhangshade) | Finds the part of a window's area shaded by an overhang with a limited width. |
| [`ArcFromChordRise`](#arcfromchordrise) | Finds the circle size and curved length of an arch from its width and rise. |
| [`ArcFromRadiusAngle`](#arcfromradiusangle) | Finds the size of a circular arc when you know its circle radius and angle. |
The batch functions are in the Rust library only.
Not in this language: prismoidal_volume_batch, average_end_area_volume_batch, frustum_volume_batch, cone_frustum_volume_batch, spherical_cap_volume_batch, batch_kernel

Not in this language: Float::from_f64, Float::from_u32, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::hypot, Float::sin, Float::cos, Float::tan, Float::atan, Float::atan2, Float::floor, Float::ceil, Float::to_count, Float::is_nan, Float::is_finite

The Rust number methods are not functions in Go. The generic constraint `Float` and the Go conversion `T(x)` do their work.

### Words to know

- Geometry means the sizes and shapes of lines, surfaces and solids.
- A function is a named calculation that you call with input values.
- A method is a function that belongs to a type or a value.
- A crate is a Rust library package.
- A plane is a flat surface that can extend without an edge.
- A plan is a view from directly above.
- Rise is vertical height; run is horizontal distance.
- Pitch or slope is rise divided by run, with no unit.
- A ratio compares two numbers by division.
- A radian is an angle unit; pi radians is half a turn.
- Pi is the circle circumference divided by its diameter; TAU is twice pi.
- A rafter is a roof beam that follows the roof slope.
- A riser is the vertical part of a stair step.
- A tread is the horizontal part of a stair step.
- A nosing is the front edge of a tread.
- The step sum is twice the riser height plus the tread depth.
- A landing is a level part between ramp runs.
- A walkline is the path used to measure stair treads.
- Cross slope is steepness across a path rather than along it.
- A polygon is a flat shape with straight sides.
- A vertex is a corner point of a shape; vertices means more than one vertex.
- Coordinates give a point's position along the x and y directions.
- A perimeter is the length around a shape.
- A centroid is the balance point of a flat shape with even thickness.
- Signed area records the direction in which vertices go around a shape.
- A datum is a chosen height from which other heights are measured.
- A cross-section is a flat slice through a solid.
- A prismoid is a solid whose corner points all lie in two parallel planes.
- A frustum is the part of a cone or pyramid left after a parallel cut removes its tip.
- A spherical cap is the part of a sphere cut off by a plane.
- A hip is an outward roof ridge; a valley is an inward roof join.
- A gable is the triangular wall below a roof with two equal slopes.
- A normal is a line at a right angle to a plane.
- A dihedral here is the angle between the normals of two roof planes.
- Altitude is the sun's angle above the horizon.
- Azimuth is a direction angle measured around the horizon.
- A shadow angle describes the sun's direction relative to a wall.
- An overhang is a horizontal shade above a window.
- A fin is a vertical shade beside a window.
- Projection is the distance a shade extends out from the wall.
- A fraction is a part of a whole; 0 means none and 1 means all.
- An arc is part of a circle's edge.
- A chord is the straight line between an arc's ends.
- Arc rise is the greatest distance from the chord to the arc.
- A circular segment is the region between a chord and its arc.
- A radius is the distance from a circle's centre to its edge.
- A central angle is the angle between the radii to an arc's ends.
- A finite number is neither infinity nor NaN, the value that means “not a number”.
- A floating-point type stores numbers with limited precision; Rust offers f32 and f64 here.
- Overflow means a number is too large for the chosen number type.
- A flag is a true or false result.
- libm is the maths library used for roots and angle calculations.
- A square root is a number that gives the original value when multiplied by itself.
- Sine and cosine give the vertical and horizontal parts of a line of length one at an angle.
- Tangent is sine divided by cosine; for a slope angle it gives rise divided by run.
- Inverse tangent converts that ratio back to an angle.
- A geometric mean of two nonnegative values is the square root of their product.
- A weighted average gives some values more influence than others.
- A series adds a sequence of terms to calculate a value.
- Integration adds small contributions across a length, area or volume.
- Clipping limits a value or shape to a chosen boundary.
- Inclusive limits accept values on the limits.
- Counterclockwise means the direction opposite to a clock's hands.
- Perpendicular lines meet at a right angle; parallel lines stay the same distance apart.
- Logical AND is true only when every input flag is true.
- A bit is one binary digit; f32 uses 32 bits and f64 uses 64 bits.
- An unsigned integer is a whole number with no negative values.
- Rounding selects a nearby value that the number type can store.
- A conversion changes the type used to store a value.
- Some holds a value in Rust; None means that no value was returned.

Use one length unit throughout a call.
Below, L means that length unit, L² means its square and L³ means its cube.
Angles use radians, never degrees.
All numeric geometry inputs must be finite.
“Positive” means greater than 0; “nonnegative” means 0 or greater.
Geometry functions return a value or an Error.
InvalidInput names an input that fails a check.
NotFinite means a checked calculation produces a nonfinite value.
The library supplies no building or design limits.

### `PitchAngle`

- **In plain words:** Tells you how steep a roof is as an angle. Use it when you know the height gained over a horizontal distance.

- **Call:** `archgeom.PitchAngle(...)`. Signature: `func PitchAngle[T Float](rise, run T) (T, error)`. Single precision: `archgeom.PitchAngle[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rise` | `T` | L | height gained | nonnegative |
  | `run` | `T` | L | horizontal reach | positive |

- **Result:** `float64` (or `float32`). Slope angle in radians.

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or is outside its range. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  value, err := archgeom.PitchAngle(3.0, 12.0)
  fmt.Printf("value=%.6f err=%v\n", value, err)
  ```

  ```text
  value=0.244979 err=<nil>
  ```

- **Method:** Uses the two-input inverse tangent of rise and run.

### `PitchFromAngle`

- **In plain words:** Converts a roof angle to the height gained for each unit of horizontal distance. Use it when another tool gives you an angle.

- **Call:** `archgeom.PitchFromAngle(...)`. Signature: `func PitchFromAngle[T Float](angle T) (T, error)`. Single precision: `archgeom.PitchFromAngle[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `angle` | `T` | radians | slope above horizontal | at least 0 and less than pi/2 |

- **Result:** `float64` (or `float32`). Pitch as a ratio with no unit.

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: The angle is not finite or is outside its range, or the result overflows. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  value, err := archgeom.PitchFromAngle(0.4)
  fmt.Printf("value=%.6f err=%v\n", value, err)
  ```

  ```text
  value=0.422793 err=<nil>
  ```

- **Method:** Takes the tangent of the angle.

### `SlopeFactor`

- **In plain words:** Tells you how much longer a sloping line is than its horizontal reach. Use it to convert a horizontal length or area to one along the slope.

- **Call:** `archgeom.SlopeFactor(...)`. Signature: `func SlopeFactor[T Float](pitch T) (T, error)`. Single precision: `archgeom.SlopeFactor[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pitch` | `T` | ratio, no unit | rise per unit run | nonnegative |

- **Result:** `float64` (or `float32`). Length multiplier with no unit.

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: Pitch is not finite or is negative, or the result overflows. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  value, err := archgeom.SlopeFactor(0.5)
  fmt.Printf("value=%.6f err=%v\n", value, err)
  ```

  ```text
  value=1.118034 err=<nil>
  ```

- **Method:** Finds the length of a right triangle with sides one and pitch.

### `RafterLength`

- **In plain words:** Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. Add any overhang to the reach first. Make your own allowance for the ridge board.

- **Call:** `archgeom.RafterLength(...)`. Signature: `func RafterLength[T Float](run, pitch T) (T, error)`. Single precision: `archgeom.RafterLength[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `run` | `T` | L | horizontal reach | positive |
  | `pitch` | `T` | ratio, no unit | roof steepness | nonnegative |

- **Result:** `float64` (or `float32`). Length along the rafter (L).

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or is outside its range, or the length overflows. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  value, err := archgeom.RafterLength(4.0, 0.75)
  fmt.Printf("value=%.6f err=%v\n", value, err)
  ```

  ```text
  value=5.000000 err=<nil>
  ```

- **Method:** Multiplies the run by the slope factor.

### `NewStairLayout`

- **In plain words:** Splits a stair height into equal steps. Use it to find the number of steps and the floor space for a straight stair.

- **Call:** `archgeom.NewStairLayout(...)`. Signature: `func NewStairLayout[T Float](totalRise, maxRiser, tread T) (StairLayout[T], error)`. Single precision: `archgeom.NewStairLayout[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `totalRise` | `T` | L | floor-to-floor height | positive |
  | `maxRiser` | `T` | L | your largest permitted step height | positive |
  | `tread` | `T` | L | depth of each tread | positive |

- **Result:** a struct value with these fields: `Risers`, `Riser`, `Treads`, `TotalRun`, `Angle`, `NosingLine`, `StepSum`. `StairLayout`: riser and tread counts; riser height, total horizontal run, nosing-line length and step sum (L); stair angle (radians). There is one fewer tread than risers. The upper floor is the last step.

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or is outside its range, more than 16,777,216 risers are needed, or a result overflows. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  result, err := archgeom.NewStairLayout(2.8, 0.18, 0.28)
  fmt.Printf("risers=%d riser=%.4f treads=%d total_run=%.4f angle=%.4f nosing_line=%.4f step_sum=%.4f err=%v\n", result.Risers, result.Riser, result.Treads, result.TotalRun, result.Angle, result.NosingLine, result.StepSum, err)
  ```

  ```text
  risers=16 riser=0.1750 treads=15 total_run=4.2000 angle=0.5586 nosing_line=4.9528 step_sum=0.6300 err=<nil>
  ```

- **Method:** Rounds the required riser count up, then divides the height equally.

### `NewStairCheck`

- **In plain words:** Checks a stair step against the limits you supply. Use it to see which of the height, depth and step-sum checks pass.

- **Call:** `archgeom.NewStairCheck(...)`. Signature: `func NewStairCheck[T Float](riser, tread T, limits *StairLimits[T]) (StairCheck, error)`. Single precision: `archgeom.NewStairCheck[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `riser` | `T` | L | step height | positive |
  | `tread` | `T` | L | step depth | positive |
  | `limits` | `*StairLimits[T]` | `StairLimits` | your `riser_min` | `riser_max`, `tread_min`, `tread_max`, `step_sum_min` and `step_sum_max` (L), all nonnegative with each minimum at most its maximum |

- **Result:** a struct value with these fields: `RiserOk`, `TreadOk`, `StepSumOk`, `AllOk`. `StairCheck` with `riser_ok`, `tread_ok` and `step_sum_ok` flags. A value on a limit passes.

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input or limit is not finite or is outside its range, or a minimum exceeds its maximum. A failed comparison returns a false flag, not an error. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  result, err := archgeom.NewStairCheck(0.175, 0.28, &archgeom.StairLimits[float64]{RiserMin: 0.1, RiserMax: 0.2, TreadMin: 0.25, TreadMax: 0.4, StepSumMin: 0.6, StepSumMax: 0.65})
  fmt.Printf("riser_ok=%t tread_ok=%t step_sum_ok=%t all_ok=%t err=%v\n", result.RiserOk, result.TreadOk, result.StepSumOk, result.AllOk(), err)
  ```

  ```text
  riser_ok=true tread_ok=true step_sum_ok=true all_ok=true err=<nil>
  ```

- **Method:** Compares the riser, tread and step sum with inclusive limits.

### `StairCheck::AllOk`

- **In plain words:** Tells you whether all three stair checks pass. Use it when you need one answer for the whole step.

- **Call:** `func (s StairCheck) AllOk() bool`. Go writes `StairCheck.AllOk`; this page writes `StairCheck::AllOk` in the heading.

- **Inputs:** the receiver, a `StairCheck` value. It has no unit and no numeric limit.

- **Result:** `bool`. It is `true` when every flag in the value is `true`.

- **Errors:** none. Every combination of flags is valid.

- **Example:** see the `Stair` check section; its example prints `all_ok`.

- **Method:** joins the flags with logical AND.

### `NewSpiralStairLayout`

- **In plain words:** Splits a turning stair into equal steps. Use it to find tread sizes along the path where a person walks.

- **Call:** `archgeom.NewSpiralStairLayout(...)`. Signature: `func NewSpiralStairLayout[T Float](totalRise, maxRiser, turn, walklineRadius T) (SpiralStairLayout[T], error)`. Single precision: `archgeom.NewSpiralStairLayout[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `totalRise` | `T` | L | total height | positive |
  | `maxRiser` | `T` | L | largest step height | positive |
  | `turn` | `T` | radians | total rotation | positive with no upper bound |
  | `walklineRadius` | `T` | L | distance from the centre to the walking path | positive |

- **Result:** a struct value with these fields: `Risers`, `Riser`, `Treads`, `TreadAngle`, `WalklineTread`, `WalklineAngle`, `RisePerTurn`. `SpiralStairLayout`: riser and tread counts; riser height (L); tread angle (radians); tread length along the walkline (L); walkline slope angle (radians); height gained per full turn (L).

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or positive, the count exceeds 16,777,216 risers, only one riser is needed, or a result overflows. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  result, err := archgeom.NewSpiralStairLayout(2.8, 0.2, 6.2832, 0.6)
  fmt.Printf("risers=%d riser=%.4f treads=%d tread_angle=%.4f walkline_tread=%.4f walkline_angle=%.4f rise_per_turn=%.4f err=%v\n", result.Risers, result.Riser, result.Treads, result.TreadAngle, result.WalklineTread, result.WalklineAngle, result.RisePerTurn, err)
  ```

  ```text
  risers=14 riser=0.2000 treads=13 tread_angle=0.4833 walkline_tread=0.2900 walkline_angle=0.6038 rise_per_turn=2.6000 err=<nil>
  ```

- **Method:** Divides the height into equal risers and the turn among the treads.

### `NewRampLayout`

- **In plain words:** Splits a ramp into equal sloping runs with level landings between them. Use it to find how much horizontal space the ramp needs.

- **Call:** `archgeom.NewRampLayout(...)`. Signature: `func NewRampLayout[T Float](totalRise, maxSlope, maxRunRise, landing T) (RampLayout[T], error)`. Single precision: `archgeom.NewRampLayout[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `totalRise` | `T` | L | total height | positive |
  | `maxSlope` | `T` | ratio, no unit | your largest slope | positive |
  | `maxRunRise` | `T` | L | your largest height gain per run | positive |
  | `landing` | `T` | L | length of each intermediate landing | nonnegative |

- **Result:** a struct value with these fields: `Runs`, `RunRise`, `RunLength`, `SlopeLength`, `TotalLength`, `Angle`. `RampLayout`: run count; rise, horizontal length and sloping length per run (L); total horizontal length including intermediate landings (L); slope angle (radians). End landings are not included.

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or is outside its range, more than 16,777,216 runs are needed, or a result overflows. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  result, err := archgeom.NewRampLayout(1.2, 0.0833, 0.76, 1.5)
  fmt.Printf("runs=%d run_rise=%.4f run_length=%.4f slope_length=%.4f total_length=%.4f angle=%.4f err=%v\n", result.Runs, result.RunRise, result.RunLength, result.SlopeLength, result.TotalLength, result.Angle, err)
  ```

  ```text
  runs=2 run_rise=0.6000 run_length=7.2029 slope_length=7.2278 total_length=15.9058 angle=0.0831 err=<nil>
  ```

- **Method:** Rounds the run count up and divides the rise equally at the supplied slope.

### `NewRampCheck`

- **In plain words:** Checks a ramp run against the slope and height limits you supply. Use it to see which limit a proposed run meets.

- **Call:** `archgeom.NewRampCheck(...)`. Signature: `func NewRampCheck[T Float](rise, run, maxSlope, maxRunRise T) (RampCheck, error)`. Single precision: `archgeom.NewRampCheck[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rise` | `T` | L | run height gain | positive |
  | `run` | `T` | L | horizontal distance | positive |
  | `maxSlope` | `T` | ratio, no unit | your largest slope | positive |
  | `maxRunRise` | `T` | L | your largest run height gain | positive |

- **Result:** a struct value with these fields: `SlopeOk`, `RiseOk`, `AllOk`. `RampCheck` with `slope_ok` and `rise_ok` flags. A value on a limit passes.

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or positive. A failed comparison returns a false flag, not an error. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  result, err := archgeom.NewRampCheck(0.5, 6.0, 0.0833, 0.76)
  fmt.Printf("slope_ok=%t rise_ok=%t all_ok=%t err=%v\n", result.SlopeOk, result.RiseOk, result.AllOk(), err)
  ```

  ```text
  slope_ok=false rise_ok=true all_ok=false err=<nil>
  ```

- **Method:** Compares rise divided by run and rise with the supplied upper limits.

### `RampCheck::AllOk`

- **In plain words:** Tells you whether both ramp checks pass. Use it when you need one answer for a ramp run.

- **Call:** `func (s RampCheck) AllOk() bool`. Go writes `RampCheck.AllOk`; this page writes `RampCheck::AllOk` in the heading.

- **Inputs:** the receiver, a `RampCheck` value. It has no unit and no numeric limit.

- **Result:** `bool`. It is `true` when every flag in the value is `true`.

- **Errors:** none. Every combination of flags is valid.

- **Example:** see the `Ramp` check section; its example prints `all_ok`.

- **Method:** joins the flags with logical AND.

### `NewCurvedRampSlopes`

- **In plain words:** Tells you how steep a curved ramp is at its inner edge, centre and outer edge. Use it because the shorter inner path is steeper than the outer path.

- **Call:** `archgeom.NewCurvedRampSlopes(...)`. Signature: `func NewCurvedRampSlopes[T Float](rise, turn, centreRadius, width T) (CurvedRampSlopes[T], error)`. Single precision: `archgeom.NewCurvedRampSlopes[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rise` | `T` | L | height gain | positive |
  | `turn` | `T` | radians | rotation along the ramp | positive with no upper bound |
  | `centreRadius` | `T` | L | radius of the centre path | positive |
  | `width` | `T` | L | ramp width | positive and less than twice the centre radius |

- **Result:** a struct value with these fields: `Inner`, `Centre`, `Outer`, `CentreLength`. `CurvedRampSlopes`: `inner`, `centre` and `outer` slopes (ratios, no unit), and sloping `centre_length` (L).

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or is outside its range, or a result overflows. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  result, err := archgeom.NewCurvedRampSlopes(0.6, 1.5708, 5.0, 1.5)
  fmt.Printf("inner=%.4f centre=%.4f outer=%.4f centre_length=%.4f err=%v\n", result.Inner, result.Centre, result.Outer, result.CentreLength, err)
  ```

  ```text
  inner=0.0899 centre=0.0764 outer=0.0664 centre_length=7.8769 err=<nil>
  ```

- **Method:** Divides rise by each horizontal arc length and finds the sloping centre length.

### `ResultantSlope`

- **In plain words:** Combines steepness along a path with steepness across it. Use it to find the greatest slope on that surface.

- **Call:** `archgeom.ResultantSlope(...)`. Signature: `func ResultantSlope[T Float](running, cross T) (T, error)`. Single precision: `archgeom.ResultantSlope[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `running` | `T` | ratio, no unit | slope along the path | none stated |
  | `cross` | `T` | ratio, no unit | slope across it; both finite | with either sign allowed |

- **Result:** `float64` (or `float32`). Nonnegative combined slope (ratio, no unit).

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or the result overflows. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  value, err := archgeom.ResultantSlope(0.05, 0.02)
  fmt.Printf("value=%.6f err=%v\n", value, err)
  ```

  ```text
  value=0.053852 err=<nil>
  ```

- **Method:** Finds the length of a right triangle whose sides are the two slopes.

### `NewPolygonProps`

- **In plain words:** Finds the area, edge length and balance point of a flat shape with straight sides. Use it for a floor outline or a site boundary.

- **Call:** `archgeom.NewPolygonProps(...)`. Signature: `func NewPolygonProps[T Float](vertices [][2]T) (PolygonProps[T], error)`. Single precision: `archgeom.NewPolygonProps[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | `[][2]T` | pairs of x and y coordinates, L | at least three finite points in boundary order | with nonzero area. Either direction is allowed. Edges must not cross; the function does not check crossings |

- **Result:** a struct value with these fields: `Area`, `SignedArea`, `Perimeter`, `Cx`, `Cy`. `PolygonProps`: positive `area` and `signed_area` (L²), `perimeter` (L), and centroid coordinates `cx`, `cy` (L). Counterclockwise order gives positive signed area.

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: There are fewer than three points, a coordinate is not finite, the calculated area is zero, or a result is not finite. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  result, err := archgeom.NewPolygonProps([][2]float64{{0, 0}, {4, 0}, {4, 3}, {0, 3}})
  fmt.Printf("area=%.4f signed_area=%.4f perimeter=%.4f cx=%.4f cy=%.4f err=%v\n", result.Area, result.SignedArea, result.Perimeter, result.Cx, result.Cy, err)
  ```

  ```text
  area=12.0000 signed_area=12.0000 perimeter=14.0000 cx=2.0000 cy=1.5000 err=<nil>
  ```

- **Method:** Adds edge contributions relative to the first vertex using the shoelace method.

### `PolygonVolumeUnderPlane`

- **In plain words:** Finds how much space lies between a flat base shape and a sloping surface. Use it for a height that changes steadily across a site. Parts below zero height subtract from the volume.

- **Call:** `archgeom.PolygonVolumeUnderPlane(...)`. Signature: `func PolygonVolumeUnderPlane[T Float](vertices [][2]T, z0, gx, gy T) (T, error)`. Single precision: `archgeom.PolygonVolumeUnderPlane[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | `[][2]T` | coordinate pairs, L | the same range as `polygon_props` | none stated |
  | `z0` | `T` | L | surface height at the coordinate origin | none stated |
  | `gx` | `T` | none | `gy` (ratios | no unit), height changes per unit x and y distance; these three values must be finite and may have either sign |

- **Result:** `float64` (or `float32`). Signed volume (L³).

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: The boundary has fewer than three points, nonfinite coordinates or zero calculated area, another input is not finite, or the volume is not finite. Crossings are not checked. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  value, err := archgeom.PolygonVolumeUnderPlane([][2]float64{{0, 0}, {4, 0}, {4, 3}, {0, 3}}, 1.0, 0.1, 0.0)
  fmt.Printf("value=%.6f err=%v\n", value, err)
  ```

  ```text
  value=14.400000 err=<nil>
  ```

- **Method:** Multiplies the polygon area by the plane height at its centroid.

### `PolygonOffset`

- **In plain words:** Moves every edge of a flat shape out or in by a set distance. Use it for a wall thickness or a setback.

- **Call:** `archgeom.PolygonOffset(...)`. Signature: `func PolygonOffset[T Float](vertices [][2]T, distance, miterLimit T) ([][2]T, error)`. Single precision: `archgeom.PolygonOffset[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
| `vertices` | `[][2]T` | coordinate pairs, L | the ring, either direction, no repeated closing point | at least 3 points, no crossing edges |
  | `distance` | `T` | L | positive grows the shape, negative shrinks it | finite |
  | `miterLimit` | `T` | none | longest corner tip, as a multiple of the distance | at least 1 |

- **Result:** `[][2]T`. The new ring, with the same direction, of `len(vertices)` to `2*len(vertices)` points (L).

- **Errors:** the function returns an `error` as its last value. `*archgeom.InvalidInputError` for bad input or a limit below 1. `archgeom.ErrVanished` when an edge reverses or shrinks to a point. `archgeom.ErrSelfIntersecting` when the result crosses itself or splits. `*archgeom.NotFiniteError` on overflow. The Go function allocates its result, so it has no buffer-too-small error.

- **Example:**

  ```go
  ring, err := archgeom.PolygonOffset([][2]float64{{0, 0}, {4, 0}, {4, 4}, {0, 4}}, -1.0, 2.0)
  fmt.Printf("ring=%v err=%v\n", ring, err)
  ```

  ```text
  ring=[[1 1] [3 1] [3 3] [1 3]] err=<nil>
  ```

- **Method:** Shifts each edge and joins neighbours at the mitre tip, or at two bevel points when the tip is beyond the limit.

### `PolygonClipHalfPlane`

- **In plain words:** Keeps the part of a flat shape on the left of a directed line. Use it to cut a shape at a boundary.

- **Call:** `archgeom.PolygonClipHalfPlane(...)`. Signature: `func PolygonClipHalfPlane[T Float](vertices [][2]T, lineStart, lineEnd [2]T) ([][2]T, error)`. Single precision: `archgeom.PolygonClipHalfPlane[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
| `vertices` | `[][2]T` | coordinate pairs, L | the ring, either direction, no repeated closing point | at least 3 points, no crossing edges |
  | `lineStart`, `lineEnd` | `[2]T` | point, L | the directed line; the kept side is on its left, the line is kept | finite, different |

- **Result:** `[][2]T`. The kept ring (L), empty when the shape only touches the line.

- **Errors:** the function returns an `error` as its last value. `*archgeom.InvalidInputError` for bad input. `archgeom.ErrDisconnected` when the cut leaves several pieces. `*archgeom.NotFiniteError` on overflow. The Go function allocates its result, so it has no buffer-too-small error.

- **Example:**

  ```go
  ring, err := archgeom.PolygonClipHalfPlane([][2]float64{{0, 0}, {4, 0}, {4, 4}, {0, 4}}, [2]float64{2, -1}, [2]float64{2, 5})
  fmt.Printf("ring=%v err=%v\n", ring, err)
  ```

  ```text
  ring=[[0 0] [2 0] [2 4] [0 4]] err=<nil>
  ```

- **Method:** Uses the signed distance of each vertex to the line and finds the crossing of each edge that changes side.

### `PolygonClipConvex`

- **In plain words:** Keeps the part of a flat shape inside a convex shape. Use it to cut a shape to a window.

- **Call:** `archgeom.PolygonClipConvex(...)`. Signature: `func PolygonClipConvex[T Float](vertices, clip [][2]T) ([][2]T, error)`. Single precision: `archgeom.PolygonClipConvex[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
| `vertices` | `[][2]T` | coordinate pairs, L | the ring, either direction, no repeated closing point | at least 3 points, no crossing edges |
  | `clip` | `[][2]T` | coordinate pairs, L | the convex window, either direction | strictly convex |

- **Result:** `[][2]T`. The kept ring (L), empty when nothing is inside.

- **Errors:** the function returns an `error` as its last value. `*archgeom.InvalidInputError` for bad input or a window that is not strictly convex. `archgeom.ErrDisconnected` when a cut leaves several pieces. `*archgeom.NotFiniteError` on overflow. The Go function allocates its result, so it has no buffer-too-small error.

- **Example:**

  ```go
  ring, err := archgeom.PolygonClipConvex([][2]float64{{0, 0}, {4, 0}, {4, 4}, {0, 4}}, [][2]float64{{1, 1}, {5, 1}, {5, 5}, {1, 5}})
  fmt.Printf("ring=%v err=%v\n", ring, err)
  ```

  ```text
  ring=[[4 1] [4 4] [1 4] [1 1]] err=<nil>
  ```

- **Method:** Cuts the shape in turn by the left side of each window edge.

### `PolygonTriangulate`

- **In plain words:** Splits a flat shape into triangles. Use it for a shape with a corner that points inward.

- **Call:** `archgeom.PolygonTriangulate(...)`. Signature: `func PolygonTriangulate[T Float](vertices [][2]T) ([][3]int, error)`. Single precision: `archgeom.PolygonTriangulate[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
| `vertices` | `[][2]T` | coordinate pairs, L | the ring, either direction, no repeated closing point | at least 3 points, no crossing edges |

- **Result:** `[][3]int`. `len(vertices)-2` triangles; each holds three indices into `vertices` (counts, no unit).

- **Errors:** the function returns an `error` as its last value. `*archgeom.InvalidInputError` for bad input. `*archgeom.NotFiniteError` on overflow. The Go function allocates its result, so it has no buffer-too-small error.

- **Example:**

  ```go
  tris, err := archgeom.PolygonTriangulate([][2]float64{{0, 0}, {4, 0}, {4, 4}, {0, 4}})
  fmt.Printf("triangles=%v err=%v\n", tris, err)
  ```

  ```text
  triangles=[[3 0 1] [1 2 3]] err=<nil>
  ```

- **Method:** Removes one ear (a corner triangle with no other point inside) at a time.

### `PolygonWithHolesProps`

- **In plain words:** Finds the usable area and balance point of a flat shape with openings. Use it for a floor with spaces to leave out. The edge length includes the edges of the openings.

- **Call:** `archgeom.PolygonWithHolesProps(...)`. Signature: `func PolygonWithHolesProps[T Float](outer [][2]T, holes [][][2]T) (PolygonProps[T], error)`. Single precision: `archgeom.PolygonWithHolesProps[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `outer` | `[][2]T` | coordinate pairs, L | the outer boundary | none stated |
  | `holes` | `[][][2]T` | list of boundaries, coordinate pairs, L | possibly empty. Each boundary needs at least three finite points and nonzero area | in either direction. The remaining area must be positive. Supply holes inside the outer boundary with no overlap or crossing; containment and intersections are not checked |

- **Result:** a struct value with these fields: `Area`, `SignedArea`, `Perimeter`, `Cx`, `Cy`. `PolygonProps`: net area and signed area (L²), total boundary perimeter (L), and net centroid coordinates (L). Signed area follows the outer boundary direction.

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: A boundary has too few points, a coordinate is not finite, a boundary has zero area, the net area is not positive, or a checked calculation is not finite. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  result, err := archgeom.PolygonWithHolesProps([][2]float64{{0, 0}, {10, 0}, {10, 10}, {0, 10}}, [][][2]float64{{{4, 4}, {6, 4}, {6, 6}, {4, 6}}})
  fmt.Printf("area=%.4f signed_area=%.4f perimeter=%.4f cx=%.4f cy=%.4f err=%v\n", result.Area, result.SignedArea, result.Perimeter, result.Cx, result.Cy, err)
  ```

  ```text
  area=96.0000 signed_area=96.0000 perimeter=48.0000 cx=5.0000 cy=5.0000 err=<nil>
  ```

- **Method:** Subtracts hole areas and their area-weighted centre positions from the outer shape.

### `GridVolume`

- **In plain words:** Finds the volume above or below a chosen height from a grid of measured heights. Use it when site measurements are spaced equally in rows and columns. Heights below the chosen height subtract from the volume.

- **Call:** `archgeom.GridVolume(...)`. Signature: `func GridVolume[T Float](heights []T, columns int, dx, dy, datum T) (T, error)`. Single precision: `archgeom.GridVolume[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `heights` | `[]T` | L | finite grid heights listed row by row | none stated |
  | `columns` | `int` | count | at least 2 | with an exact number of complete rows and at least 2 rows |
  | `dx` | `T` | none | `dy` (L) | positive column and row spacing |
  | `datum` | `T` | L | finite reference height of either sign | none stated |

- **Result:** `float64` (or `float32`). Signed volume (L³).

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: Heights or datum are not finite, the grid shape is invalid, spacing is not finite or positive, or the volume is not finite. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  value, err := archgeom.GridVolume([]float64{1, 2, 3, 4}, 2, 1.0, 1.0, 0.0)
  fmt.Printf("value=%.6f err=%v\n", value, err)
  ```

  ```text
  value=2.500000 err=<nil>
  ```

- **Method:** Adds each cell area times the mean of its four corner heights above the datum.

### `TruncatedPrismVolume`

- **In plain words:** Finds the volume over a triangular base with a height at each corner. Use it when a site surface is split into triangles. Negative heights subtract from the volume.

- **Call:** `archgeom.TruncatedPrismVolume(...)`. Signature: `func TruncatedPrismVolume[T Float](vertices [3][2]T, heights [3]T) (T, error)`. Single precision: `archgeom.TruncatedPrismVolume[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | `[3][2]T` | exactly three x and y pairs, L | finite points forming a nonzero-area triangle | none stated |
  | `heights` | `[3]T` | exactly three values, L | finite heights at the corresponding corners | with either sign allowed |

- **Result:** `float64` (or `float32`). Signed volume (L³).

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: A coordinate or height is not finite, the calculated triangle area is zero or NaN, or the volume is not finite. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  value, err := archgeom.TruncatedPrismVolume([3][2]float64{{0, 0}, {4, 0}, {0, 3}}, [3]float64{1, 2, 3})
  fmt.Printf("value=%.6f err=%v\n", value, err)
  ```

  ```text
  value=12.000000 err=<nil>
  ```

- **Method:** Multiplies the triangle area by the mean of its three corner heights.

### `PrismoidalVolume`

- **In plain words:** Finds a solid's volume from slices at its two ends and middle. Use it when the middle size helps describe a changing shape.

- **Call:** `archgeom.PrismoidalVolume(...)`. Signature: `func PrismoidalVolume[T Float](a1, am, a2, length T) (T, error)`. Single precision: `archgeom.PrismoidalVolume[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a1` | `T` | none | `am` | `a2` (L²), first-end, middle and second-end cross-section areas, nonnegative |
  | `length` | `T` | L | distance between ends | positive |

- **Result:** `float64` (or `float32`). Volume (L³), exact for a prismoid.

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or is outside its range, or the volume is not finite. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  value, err := archgeom.PrismoidalVolume(10.0, 12.0, 14.0, 6.0)
  fmt.Printf("value=%.6f err=%v\n", value, err)
  ```

  ```text
  value=72.000000 err=<nil>
  ```

- **Method:** Uses the prismoidal weighted average of the end and middle areas.

### `AverageEndAreaVolume`

- **In plain words:** Estimates volume from the areas at two ends. Use it when you have end measurements but no middle measurement.

- **Call:** `archgeom.AverageEndAreaVolume(...)`. Signature: `func AverageEndAreaVolume[T Float](a1, a2, length T) (T, error)`. Single precision: `archgeom.AverageEndAreaVolume[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a1` | `T` | none | `a2` (L²) | end cross-section areas, nonnegative |
  | `length` | `T` | L | distance between ends | positive |

- **Result:** `float64` (or `float32`). Volume (L³), exact when cross-section area changes at a constant rate along the length.

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or is outside its range, or the volume is not finite. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  value, err := archgeom.AverageEndAreaVolume(10.0, 14.0, 6.0)
  fmt.Printf("value=%.6f err=%v\n", value, err)
  ```

  ```text
  value=72.000000 err=<nil>
  ```

- **Method:** Multiplies the mean of the end areas by the length.

### `FrustumVolume`

- **In plain words:** Finds the volume of a pyramid with its tip cut off. Use it when the two parallel ends have the same shape at different sizes. One end may be a point.

- **Call:** `archgeom.FrustumVolume(...)`. Signature: `func FrustumVolume[T Float](a1, a2, height T) (T, error)`. Single precision: `archgeom.FrustumVolume[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a1` | `T` | none | `a2` (L²) | areas of the similar parallel ends, nonnegative |
  | `height` | `T` | L | perpendicular distance between ends | positive |

- **Result:** `float64` (or `float32`). Volume (L³).

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or is outside its range, or the volume is not finite. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  value, err := archgeom.FrustumVolume(4.0, 9.0, 3.0)
  fmt.Printf("value=%.6f err=%v\n", value, err)
  ```

  ```text
  value=19.000000 err=<nil>
  ```

- **Method:** Uses the pyramid-frustum formula with the geometric mean of the end areas.

### `ConeFrustumVolume`

- **In plain words:** Finds the volume of a cone with its tip cut off. Use it for a solid with two circular parallel ends. One end may be a point.

- **Call:** `archgeom.ConeFrustumVolume(...)`. Signature: `func ConeFrustumVolume[T Float](r1, r2, height T) (T, error)`. Single precision: `archgeom.ConeFrustumVolume[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r1` | `T` | none | `r2` (L) | end radii, nonnegative |
  | `height` | `T` | L | perpendicular distance between ends | positive |

- **Result:** `float64` (or `float32`). Volume (L³).

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or is outside its range, or the volume is not finite. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  value, err := archgeom.ConeFrustumVolume(1.0, 2.0, 3.0)
  fmt.Printf("value=%.6f err=%v\n", value, err)
  ```

  ```text
  value=21.991149 err=<nil>
  ```

- **Method:** Uses the circular cone-frustum formula.

### `SphericalCapVolume`

- **In plain words:** Finds the volume of a rounded cap cut from a sphere. Use it when you know the sphere size and the cap height.

- **Call:** `archgeom.SphericalCapVolume(...)`. Signature: `func SphericalCapVolume[T Float](radius, height T) (T, error)`. Single precision: `archgeom.SphericalCapVolume[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `radius` | `T` | L | sphere radius | positive |
  | `height` | `T` | L | distance from the cut plane to the cap top | from 0 through twice the radius, inclusive |

- **Result:** `float64` (or `float32`). Volume (L³); zero height gives zero volume.

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or is outside its range, or the volume is not finite. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  value, err := archgeom.SphericalCapVolume(2.0, 1.0)
  fmt.Printf("value=%.6f err=%v\n", value, err)
  ```

  ```text
  value=5.235988 err=<nil>
  ```

- **Method:** Uses the spherical-cap formula.

### `NewHipValley`

- **In plain words:** Finds the length and direction of a roof join above a right-angle corner. Use it for a hip or valley where two roof slopes meet.

- **Call:** `archgeom.NewHipValley(...)`. Signature: `func NewHipValley[T Float](rise, pitchA, pitchB T) (HipValley[T], error)`. Single precision: `archgeom.NewHipValley[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rise` | `T` | L | height of the join | positive |
  | `pitchA` | `T` | none | `pitch_b` (ratios | no unit), the two roof pitches, positive |

- **Result:** a struct value with these fields: `PlanLength`, `Length`, `Pitch`, `PlanAngle`, `Dihedral`. `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or positive, or a result is not finite. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  result, err := archgeom.NewHipValley(3.0, 0.5, 0.5)
  fmt.Printf("plan_length=%.4f length=%.4f pitch=%.4f plan_angle=%.4f dihedral=%.4f err=%v\n", result.PlanLength, result.Length, result.Pitch, result.PlanAngle, result.Dihedral, err)
  ```

  ```text
  plan_length=8.4853 length=9.0000 pitch=0.3536 plan_angle=0.7854 dihedral=0.6435 err=<nil>
  ```

- **Method:** Finds the intersection of two roof planes above a right-angle plan corner.

### `HipValleyAtCorner`

- **In plain words:** Finds a roof join above a corner that need not be a right angle. Use it for a hip or valley above an angled building corner.

- **Call:** `archgeom.HipValleyAtCorner(...)`. Signature: `func HipValleyAtCorner[T Float](rise, pitchA, pitchB, corner T) (HipValley[T], error)`. Single precision: `archgeom.HipValleyAtCorner[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rise` | `T` | L | height of the join | positive |
  | `pitchA` | `T` | none | `pitch_b` (ratios | no unit), roof pitches, positive |
  | `corner` | `T` | radians | interior plan corner angle | greater than 0 and less than pi |

- **Result:** a struct value with these fields: `PlanLength`, `Length`, `Pitch`, `PlanAngle`, `Dihedral`. `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or is outside its range, or a checked calculation is not finite. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  result, err := archgeom.HipValleyAtCorner(3.0, 0.5, 0.75, 1.5708)
  fmt.Printf("plan_length=%.4f length=%.4f pitch=%.4f plan_angle=%.4f dihedral=%.4f err=%v\n", result.PlanLength, result.Length, result.Pitch, result.PlanAngle, result.Dihedral, err)
  ```

  ```text
  plan_length=7.2111 length=7.8102 pitch=0.4160 plan_angle=0.9828 dihedral=0.7734 err=<nil>
  ```

- **Method:** Solves the roof-plane intersection at the supplied corner angle.

### `RoofSurfaceArea`

- **In plain words:** Finds how much sloping roof surface covers a horizontal area. Use it to estimate the area of roofing material for one roof plane.

- **Call:** `archgeom.RoofSurfaceArea(...)`. Signature: `func RoofSurfaceArea[T Float](planArea, pitch T) (T, error)`. Single precision: `archgeom.RoofSurfaceArea[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `planArea` | `T` | L² | area seen from above | positive |
  | `pitch` | `T` | ratio, no unit | roof steepness | nonnegative |

- **Result:** `float64` (or `float32`). Sloping surface area (L²).

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or is outside its range, or the area is not finite. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  value, err := archgeom.RoofSurfaceArea(100.0, 0.5)
  fmt.Printf("value=%.6f err=%v\n", value, err)
  ```

  ```text
  value=111.803399 err=<nil>
  ```

- **Method:** Multiplies plan area by the slope factor.

### `GableEndArea`

- **In plain words:** Finds the triangular wall area below a roof with two equal slopes. Use it when you know the full roof width and steepness.

- **Call:** `archgeom.GableEndArea(...)`. Signature: `func GableEndArea[T Float](span, pitch T) (T, error)`. Single precision: `archgeom.GableEndArea[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `span` | `T` | L | full width between the roof supports | positive |
  | `pitch` | `T` | ratio, no unit | roof steepness | nonnegative |

- **Result:** `float64` (or `float32`). Gable triangle area (L²).

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or is outside its range, or the area is not finite. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  value, err := archgeom.GableEndArea(8.0, 0.5)
  fmt.Printf("value=%.6f err=%v\n", value, err)
  ```

  ```text
  value=8.000000 err=<nil>
  ```

- **Method:** Uses the triangle area with the rise implied by half the span.

### `NewShadowAngles`

- **In plain words:** Tells you where the sun is relative to a wall. Use it before working out the shade from an overhang or fin. You supply the sun position.

- **Call:** `archgeom.NewShadowAngles(...)`. Signature: `func NewShadowAngles[T Float](altitude, azimuth, wallAzimuth T) (ShadowAngles[T], error)`. Single precision: `archgeom.NewShadowAngles[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `altitude` | `T` | radians | sun angle above the horizon | from -pi/2 through pi/2 |
  | `azimuth` | `T` | radians | sun direction | from -TAU through TAU |
  | `wallAzimuth` | `T` | radians | outward wall-normal direction in the same convention | from -TAU through TAU; all endpoints are included |

- **Result:** a struct value with these fields: `Horizontal`, `Vertical`, `Facing`. `ShadowAngles`: horizontal angle in (-pi, pi] and vertical angle (radians), plus `facing`, true when the sun is above the horizon and in front of the wall. Check the flag before using shade functions.

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or is outside its range, or a result is not finite. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  result, err := archgeom.NewShadowAngles(0.6, 0.5, 0.0)
  fmt.Printf("horizontal=%.4f vertical=%.4f facing=%t err=%v\n", result.Horizontal, result.Vertical, result.Facing, err)
  ```

  ```text
  horizontal=0.5000 vertical=0.6622 facing=true err=<nil>
  ```

- **Method:** Wraps the direction difference and projects the sun direction onto the wall's vertical plane.

### `OverhangShade`

- **In plain words:** Finds the part of a window's height shaded by an overhang. Use it when the overhang extends far enough on both sides that its ends do not affect the shade.

- **Call:** `archgeom.OverhangShade(...)`. Signature: `func OverhangShade[T Float](projection, gap, height, verticalAngle T) (T, error)`. Single precision: `archgeom.OverhangShade[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `projection` | `T` | L | reach out from the wall | positive |
  | `gap` | `T` | L | vertical distance above the window | nonnegative |
  | `height` | `T` | L | window height | positive |
  | `verticalAngle` | `T` | radians | vertical shadow angle | at least 0 and less than pi/2 |

- **Result:** `float64` (or `float32`). Shaded height fraction, from 0 through 1, with no unit.

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  value, err := archgeom.OverhangShade(1.0, 0.2, 2.0, 0.8)
  fmt.Printf("value=%.6f err=%v\n", value, err)
  ```

  ```text
  value=0.414819 err=<nil>
  ```

- **Method:** Projects the overhang shadow down the wall and limits the covered height to the window.

### `OverhangProjection`

- **In plain words:** Finds how far an overhang must reach to shade a chosen part of a window. Use it when you have a shade target for a given sun direction.

- **Call:** `archgeom.OverhangProjection(...)`. Signature: `func OverhangProjection[T Float](gap, height, verticalAngle, fraction T) (T, error)`. Single precision: `archgeom.OverhangProjection[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gap` | `T` | L | vertical distance above the window | nonnegative |
  | `height` | `T` | L | window height | positive |
  | `verticalAngle` | `T` | radians | vertical shadow angle | greater than 0 and less than pi/2 |
  | `fraction` | `T` | no unit | wanted shaded height fraction | from 0 through 1, inclusive |

- **Result:** `float64` (or `float32`). Required projection (L) for an overhang whose side ends do not affect shade.

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or is outside its range, or the projection is not finite. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  value, err := archgeom.OverhangProjection(0.2, 2.0, 0.8, 0.5)
  fmt.Printf("value=%.6f err=%v\n", value, err)
  ```

  ```text
  value=1.165458 err=<nil>
  ```

- **Method:** Divides the required shadow drop by the tangent of the vertical shadow angle.

### `FinShade`

- **In plain words:** Finds the part of a window's width shaded by a side fin. Use it for a fin on the sun side that is tall enough for its top and bottom ends to have no effect.

- **Call:** `archgeom.FinShade(...)`. Signature: `func FinShade[T Float](projection, gap, width, horizontalAngle T) (T, error)`. Single precision: `archgeom.FinShade[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `projection` | `T` | L | reach out from the wall | positive |
  | `gap` | `T` | L | horizontal distance beside the window | nonnegative |
  | `width` | `T` | L | window width | positive |
  | `horizontalAngle` | `T` | radians | horizontal shadow angle | greater than -pi/2 and less than pi/2 |

- **Result:** `float64` (or `float32`). Shaded width fraction, from 0 through 1, with no unit.

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  value, err := archgeom.FinShade(0.5, 0.1, 1.5, 0.6)
  fmt.Printf("value=%.6f err=%v\n", value, err)
  ```

  ```text
  value=0.161379 err=<nil>
  ```

- **Method:** Projects the fin shadow across the wall and limits the covered width to the window.

### `FiniteOverhangShade`

- **In plain words:** Finds the part of a window's area shaded by an overhang with a limited width. Use it when sunlight can pass around either end of the overhang.

- **Call:** `archgeom.FiniteOverhangShade(...)`. Signature: `func FiniteOverhangShade[T Float](overhang *FiniteOverhang[T], width, height, verticalAngle, horizontalAngle T) (T, error)`. Single precision: `archgeom.FiniteOverhangShade[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `overhang` | `*FiniteOverhang[T]` | `FiniteOverhang` | : `projection` (L) | positive reach from the wall |
  | `gap` | `?` | L | nonnegative height above the window | none stated |
  | `left` | `?` | none | `right` (L) | nonnegative extensions past the window edges. `width`, `height` (L), window sizes, positive |
  | `verticalAngle` | `T` | radians | at least 0 and less than pi/2 | none stated |
  | `horizontalAngle` | `T` | radians | greater than -pi/2 and less than pi/2. Positive horizontal angles use the right extension; negative angles use the left | none stated |

- **Result:** `float64` (or `float32`). Shaded window area fraction, from 0 through 1, with no unit.

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input or overhang field is not finite or is outside its range, or a checked calculation is not finite. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  value, err := archgeom.FiniteOverhangShade(&archgeom.FiniteOverhang[float64]{Projection: 1, Gap: 0.2, Left: 0.3, Right: 0.3}, 2.0, 2.0, 0.8, 0.3)
  fmt.Printf("value=%.6f err=%v\n", value, err)
  ```

  ```text
  value=0.414783 err=<nil>
  ```

- **Method:** Integrates the clipped shadow height across the window width.

### `ArcFromChordRise`

- **In plain words:** Finds the circle size and curved length of an arch from its width and rise. Use it when you can measure the straight distance between the ends and the greatest height above that line.

- **Call:** `archgeom.ArcFromChordRise(...)`. Signature: `func ArcFromChordRise[T Float](chord, rise T) (ArcSegment[T], error)`. Single precision: `archgeom.ArcFromChordRise[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `chord` | `T` | L | straight distance between arc ends | positive |
  | `rise` | `T` | L | greatest distance from chord to arc | positive. Rise may exceed half the chord for an arc larger than a semicircle |

- **Result:** a struct value with these fields: `Radius`, `Angle`, `Chord`, `Rise`, `ArcLength`, `Area`. `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or positive, or a result is not finite. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  result, err := archgeom.ArcFromChordRise(6.0, 1.0)
  fmt.Printf("radius=%.4f angle=%.4f chord=%.4f rise=%.4f arc_length=%.4f area=%.4f err=%v\n", result.Radius, result.Angle, result.Chord, result.Rise, result.ArcLength, result.Area, err)
  ```

  ```text
  radius=5.0000 angle=1.2870 chord=6.0000 rise=1.0000 arc_length=6.4350 area=4.0875 err=<nil>
  ```

- **Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

### `ArcFromRadiusAngle`

- **In plain words:** Finds the size of a circular arc when you know its circle radius and angle. Use it to find the curved length or the area between the arc and its straight chord.

- **Call:** `archgeom.ArcFromRadiusAngle(...)`. Signature: `func ArcFromRadiusAngle[T Float](radius, angle T) (ArcSegment[T], error)`. Single precision: `archgeom.ArcFromRadiusAngle[float32](...)`, or pass `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `radius` | `T` | L | circle radius | positive |
  | `angle` | `T` | radians | central angle | greater than 0 and less than TAU |

- **Result:** a struct value with these fields: `Radius`, `Angle`, `Chord`, `Rise`, `ArcLength`, `Area`. `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

- **Errors:** the function returns an `error` as its second value. `*archgeom.InvalidInputError` (test: `errors.Is(err, archgeom.ErrInvalidInput)`) with `Name` set to the input name. Cause: An input is not finite or is outside its range, or a result is not finite. Correct: give finite values inside the limits of the Inputs table. `*archgeom.NotFiniteError` (test: `errors.Is(err, archgeom.ErrNotFinite)`) means that the result is too large for the number type. Correct: use smaller values or `float64`.

- **Example:**

  ```go
  result, err := archgeom.ArcFromRadiusAngle(5.0, 1.0)
  fmt.Printf("radius=%.4f angle=%.4f chord=%.4f rise=%.4f arc_length=%.4f area=%.4f err=%v\n", result.Radius, result.Angle, result.Chord, result.Rise, result.ArcLength, result.Area, err)
  ```

  ```text
  radius=5.0000 angle=1.0000 chord=4.7943 rise=0.6121 arc_length=5.0000 area=1.9816 err=<nil>
  ```

- **Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.


## Errors

A function returns a value and an `error`. If the error is not `nil`, ignore the value.

- `ErrInvalidInput` is a sentinel. `*InvalidInputError` has the fields `Name` (the input that was wrong) and `Reason` (why). Its text is `invalid input <name>: <reason>`.
- `ErrNotFinite` is a sentinel. `*NotFiniteError` has no field. Its text is `the result is not finite in the type`. It means that the result is too large for the number type, for example in `float32`.
- Test the kind with `errors.Is(err, archgeom.ErrInvalidInput)`. Read the fields with `errors.As(err, &invalid)`, where `invalid` is a `*archgeom.InvalidInputError`.

## Number types

- `Float` is the constraint `~float32 | ~float64`. Use `float64` for most work. Use `float32` when you need single precision: the same call with `float32` values, or with the explicit form `archgeom.PitchAngle[float32](...)`.
- A count in a result, such as the number of risers, is a `uint32`.
- `GridVolume` takes the column count as an `int`.
- A flag, such as `SlopeOk`, is a `bool`.
- All values in one call have the same `Float` type.

## Accuracy

The Go functions take the same steps as the Rust code of this library. The `math` functions of Go are not the same code as the C maths library, and Go computes `float32` results in `float64`. So a Go result can differ from the Rust result in the last bits. It is not bit-identical.

What was compared: the Go tests replay the shared case files of this library, `float64` and `float32` rows with their expected results, and fail if one result leaves the tolerance of its row. These are the same bounds as the Rust tests. A product that feeds a sum is written `T(x*y) + z`, so that no processor fuses it into one step with a different rounding.

## Winders, headroom, landings, framing and window shading

### NewWinderTread

```go
v, err := archgeom.NewWinderTread(1.5707963267948966, 1.0, 3.0, 1.5)
fmt.Printf("%.1f %.1f %.1f %.1f %v\n", v.NarrowWidth, v.WalklineWidth, v.WideWidth, v.Area, err)
```

```text
2.0 5.0 8.0 15.0 <nil>
```

**In plain words:** Gives the width of a wedge-shaped winder tread at its narrow end, at the walking line and at its wide end. Use it to compare tread widths with limits that you choose.

**Inputs:** `angle` (radians), turn of the tread, above 0 and below PI; `inner_distance` (L), pivot to narrow end, not negative; `stair_width` (L), narrow end to wide end, positive; `walkline_distance` (L), narrow end to walking line, from 0 to `stair_width`.

**Result:** `WinderTread`: narrow, walkline and wide widths (L); tread area (L squared).

**It fails when:** An input is not finite or is outside its range, or a result overflows.

**Method:** The width at a distance d from the pivot is 2 d tan(angle / 2).




### FlightClearHeight

```go
v, err := archgeom.FlightClearHeight(3.0, 4.0, 2.0, 5.0)
fmt.Printf("%.1f %.1f %v\n", v.Vertical, v.Normal, err)
```

```text
3.5 2.8 <nil>
```

**In plain words:** Gives the clear height between the nosing line of a straight flight and an opening or flight above.

**Inputs:** `total_rise` (L), positive; `total_run` (L), positive; `opening_start` (L), distance from the first riser to the opening edge, from 0 to `total_run`; `opening_height` (L), height of the edge above the lower floor, positive.

**Result:** `FlightClearance`: clear height straight up (L), and square to the nosing line (L).

**It fails when:** An input is not finite or is outside its range, or a result overflows.

**Method:** Height of the edge minus the height of the nosing line at that distance.




### WinderClearHeight

```go
v, err := archgeom.WinderClearHeight(1.5, 1.0, 0.75, 4.0)
fmt.Printf("%.1f %v\n", v, err)
```

```text
3.5 <nil>
```

**In plain words:** Gives the clear height straight up under an opening above a winder flight.

**Inputs:** `turn` (radians), positive; `winder_rise` (L), positive; `opening_angle` (radians), from 0 to `turn`; `opening_height` (L), positive.

**Result:** Clear height (L).

**It fails when:** An input is not finite or is outside its range, or the result overflows.

**Method:** Nosing height is taken as proportional to the turn angle.




### HeadroomOpeningStart

```go
v, err := archgeom.HeadroomOpeningStart(3.0, 4.0, 5.0, 3.5)
fmt.Printf("%.1f %v\n", v, err)
```

```text
2.0 <nil>
```

**In plain words:** Gives the smallest distance from the first riser at which an opening edge keeps the clear height that you need.

**Inputs:** `total_rise` (L), `total_run` (L), `opening_height` (L) and `min_clear` (L), all positive; `min_clear` not above `opening_height`.

**Result:** Distance (L). It can exceed `total_run`.

**It fails when:** An input is not finite or is outside its range, or the result overflows.

**Method:** Solves the clear-height line for the distance.




### StairLandings

```go
v, err := archgeom.StairLandings(3.0, 0.25, 1.5, 0.25, 1.0)
fmt.Printf("%d %d %d %.1f %v\n", v.Risers, v.Flights, v.Landings, v.TotalRun, err)
```

```text
12 2 1 3.5 <nil>
```

**In plain words:** Splits a tall stair into equal risers and into flights with landings between them.

**Inputs:** `total_rise` (L), `max_riser` (L), `max_flight_rise` (L) and `tread_depth` (L), positive; `landing_depth` (L), not negative.

**Result:** `LandingLayout`: counts of risers, flights, landings, risers of the longest and the shortest flight; riser height (L); height of the first landing (L); total horizontal length (L).

**It fails when:** An input is not finite or is outside its range, a count exceeds 16,777,216, there are more flights than risers, or a result overflows.

**Method:** Rounds both counts up; each landing takes the place of the last tread of a flight.




### NewRafterCuts

```go
v, err := archgeom.NewRafterCuts(1.0, 1.0)
fmt.Printf("%.6f %.6f %.6f %.6f %v\n", v.BackingA, v.BackingB, v.SideCutA, v.SideCutB, err)
```

```text
0.523599 0.523599 0.955317 0.955317 <nil>
```

**In plain words:** Finds the backing angle and side-cut angles of a hip or valley rafter at a right-angle corner. Use it to set saw cuts for the two roof pitches.


**Inputs:** `pitch_a`, `pitch_b` (rise over run, no unit), each finite and greater than 0.

**Result:** `RafterCuts`: backing angles and side-cut angles for both roof planes (radians).

**It fails when:** A pitch is not finite or not greater than 0, or a result is not finite.

**Method:** Measures the angles between the plane normals and the hip line direction.


### HipRoofFraming

```go
out := make([]archgeom.RafterGroup[float64], 3)
n, err := archgeom.HipRoofFraming(10.0, 6.0, 0.75, 2.0, out)
fmt.Printf("%d %d %.2f %v\n", n, out[0].Count, out[0].Length, err)
```

```text
3 4 3.75 <nil>
```

**In plain words:** Lists the common, hip and jack rafters of a rectangular hip roof with their counts and lengths. You give a buffer for the list.


**Inputs:** `length`, `width` (L), plan size with width not above length; `pitch` (rise over run), positive; `spacing` (L), rafter spacing, positive; `out`, a buffer of rafter groups.

**Result:** The number of groups written. Each group has a kind, a count and a length (L).

**It fails when:** An input is not valid, too many spacings fit, or a result overflows. When the buffer is too small, the error holds the needed length.

**Method:** Places rafters at each spacing and takes each length from the plan run and the rise.


### OverhangFinsShade

```go
p := &archgeom.FiniteOverhang[float64]{Projection: 1}
v, err := archgeom.OverhangFinsShade(p, 0.5, 2.0, 3.0, 0.0, 0.7853981633974483)
fmt.Printf("%.2f %v\n", v, err)
```

```text
0.25 <nil>
```

**In plain words:** Finds the part of a window's area shaded by an overhang with side fins. Use it when fins stand at the window sides as well as the overhang above. With no fins the result equals the overhang alone.


**Inputs:** `overhang` (`FiniteOverhang`), as for the finite overhang; `fin_projection` (L), fin depth, not negative; `width`, `height` (L), window sizes, positive; `vertical_angle` (radians), at least 0 and less than pi/2; `horizontal_angle` (radians), greater than -pi/2 and less than pi/2.

**Result:** Shaded window area fraction, from 0 through 1, with no unit.

**It fails when:** An input is not finite or is outside its range, or a result overflows.

**Method:** Takes the exact union of the overhang shadow and the fin shadow on the window plane.


### WindowGridShade

```go
p := &archgeom.FiniteOverhang[float64]{Projection: 1}
g := &archgeom.WindowGrid[float64]{WindowWidth: 2, WindowHeight: 3, Columns: 1, Rows: 1}
out := make([]float64, 1)
v, err := archgeom.WindowGridShade(p, 0.5, g, 0.0, 0.7853981633974483, out)
fmt.Printf("%.2f %.2f %v\n", v, out[0], err)
```

```text
1.50 1.50 <nil>
```

**In plain words:** Finds the shaded area of a grid of equal windows under one overhang with fins. You give a buffer that receives the shaded area of each window.


**Inputs:** `overhang` (`FiniteOverhang`); `fin_projection` (L), not negative; `grid` (`WindowGrid`): window size, spacings and the number of columns and rows; `vertical_angle`, `horizontal_angle` (radians), as for `overhang_fins_shade`; `out`, a buffer with one slot per window.

**Result:** Total shaded area (L squared). Each slot of `out` holds the shaded area of one window.

**It fails when:** An input is outside its range, the buffer is too small (the error holds the needed length and nothing is written), or a result overflows.

**Method:** Moves the window across the grid and sums the shaded area of each window.


A short output slice returns `*BufferTooSmallError`; `Needed` gives the required length.
Use `errors.Is(err, archgeom.ErrBufferTooSmall)` to check its kind.
No output is written for a short slice. Other errors can leave a partial result.

## Release notes

Newest first. These are the notes that a Go user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-arch-geom/blob/main/CHANGELOG.md).

### Go 0.1.2

- First Go release in this repository. Install it with `go get ricemath.com/arch-geom@v0.1.2`, or build it from a checkout, as in Install.
- It has the pitch, polygon, ramp, roof, shade, stair, volume and arc functions of this page.
- It is generic over `float32` and `float64`. It uses the standard library only.

### Rust 0.1.1, 2026-12-08

- Go support is in this repository. Install the Go module with `go get ricemath.com/arch-geom@v0.1.2`.

### Rust 0.1.0, 2026-12-07

- First release of the calculations that this package ports to Go.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-arch-geom/issues).

## Whole-task geometry

`NewStairDesign(totalRise, maxRiser, tread, limits, openingHeight, minClear)`
returns `StairDesign[T]` and an error. It combines `NewStairLayout`,
`NewStairCheck` and `HeadroomOpeningStart` in that validation order.
`Layout` holds counts and lengths; `Check` holds the three comparison flags;
`AllOk` is their conjunction. With no tread, `HasOpeningStart` is false and
`OpeningStart` is zero. All lengths share caller units; angles are radians.
Opening height and minimum clearance must be positive and clearance must not
exceed height, including for a single riser.

`NewRoofAreas(kind, length, width, pitch, overhang)` returns `RoofAreas[T]`
and an error. Use `RoofGable` or `RoofHip`. Length, width and pitch must be
positive; overhang may be zero. A hip needs length at least width. The result
includes `PlanArea`, `RoofArea`, `GableWallArea` (squared units), edge lengths,
`Rise` and `RafterLength` (length units), including overhang on all sides.
Both calls report `InvalidInputError` for bad inputs and `NotFiniteError` for
overflow. The same generic functions accept float32 and float64.


## Technical notes

For maintainers.

### Results and bits

The Go functions take the steps of the Rust code. But the transcendental functions of Go's `math`
are not the libm algorithms, and Go computes the `float32` ones in `float64`. So a Go result can
differ from the Rust result in the last bits: it is not bit-identical. The Go tests hold every
result within the tolerance of each fixture row, the same bounds as the Rust tests.
A product that feeds a sum is written `T(x*y) + z`, so that no architecture fuses it into an FMA.

### Tests

The Go tests replay the fixture files `tests/fixtures/cases.tsv`, `tests/fixtures/cases_f32.tsv`
and the files of `tests/data/`. `tools/gate.sh` runs these Go steps:

```sh
gofumpt -l .
goimports -l .
go vet ./...
staticcheck ./...
golangci-lint run ./...        # with go/.golangci.yml
go test -race ./...
GOOS=linux GOARCH=arm64 go build ./...
GOOS=darwin GOARCH=arm64 go build ./...
GOOS=windows GOARCH=amd64 go build ./...
GOOS=js GOARCH=wasm go build ./...
GOOS=linux GOARCH=s390x go vet ./...   # big-endian
```

Run them from `go/`. `go/example_test.go` and `go/docs_test.go` keep the example below equal to
this document.

### cgo package

Import `ricemath.com/arch-geom/cgo` as `archgeomcgo`.
Build the Rust static library from the repository root before using this package:

```sh
cargo build --release -p ricemath-arch-geom-capi
```

The package requires cgo and a C compiler. It covers all 24 computing functions in the current C header,
with `float64` functions and `F32` variants, using result and limit types from `archgeom`.
The wrappers are exported function values with the corresponding Go call signatures.
Each call has its own error detail record; typed errors support `errors.Is` and `errors.As`.
It returns the Rust results through the C library, including its libm results.
With `CGO_ENABLED=0`, only the package documentation builds; computing functions are unavailable.

One smoke run of `go test -run '^$' -bench . -benchtime 1x ./cgo/` on Intel(R) Xeon(R) CPU @ 2.80GHz:

| Benchmark | ns/op |
|---|---:|
| PitchAngleGo | 9305 |
| PitchAngleCgo | 12286 |
| PrismoidalVolumeGo | 1394 |
| PrismoidalVolumeCgo | 4142 |

Single-iteration measurements include cold-call overhead. Choose pure Go by default for the complete
API without native linking. Choose `archgeomcgo` for exact Rust results with native linking.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

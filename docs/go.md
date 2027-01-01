# Go library

`go/` is a pure Go port of every public function of the Rust crate, in the package `archgeom`.
It uses the standard library only. It works with `float32` and `float64` through one generic API.

## Status

| Part | Content | State |
|---|---|---|
| 1 | Module, `Float`, errors, fixture reader | done |
| 2 | Pitch functions (`src/pitch.rs`) | done |
| 3 | Polygon functions (`src/polygon.rs`) | done |
| 4 | Ramp functions (`src/ramp.rs`) and roof functions (`src/roof.rs`) | done |
| 5 | Shade functions (`src/shade.rs`) | done |
| 6 | Stair functions (`src/stair.rs`) and arc functions (`src/arc.rs`) | done |
| 7 | Volume functions (`src/volume.rs`) | done |
| 8 | This document, the checked example, the README line | done |
| 9 | cgo package | done |

## Use

- Module path: `ricemath.com/arch-geom`; package: `archgeom`.
- Go 1.24 or newer. Standard library only.
- Install from the module proxy:

```sh
go get ricemath.com/arch-geom@latest
```

See [go/README.md](../go/README.md) for the short guide.

## API

Every function is generic over the type set `Float` (`~float32 | ~float64`). Lengths share one unit,
areas are the square and volumes the cube of it, angles are in radians, a pitch or slope is a ratio.
A function returns a value and an `error`. A constructor of a result struct has the prefix `New`.

| Rust | Go |
|---|---|
| `pitch_angle` | `PitchAngle` |
| `pitch_from_angle` | `PitchFromAngle` |
| `slope_factor` | `SlopeFactor` |
| `rafter_length` | `RafterLength` |
| `polygon_props` (`PolygonProps`) | `NewPolygonProps` (`PolygonProps`) |
| `polygon_volume_under_plane` | `PolygonVolumeUnderPlane` |
| `polygon_offset` | `PolygonOffset` |
| `polygon_clip_half_plane` | `PolygonClipHalfPlane` |
| `polygon_clip_convex` | `PolygonClipConvex` |
| `polygon_triangulate` | `PolygonTriangulate` |
| `polygon_with_holes_props` | `PolygonWithHolesProps` |
| `ramp_layout` (`RampLayout`) | `NewRampLayout` (`RampLayout`) |
| `ramp_check` (`RampCheck`) | `NewRampCheck` (`RampCheck`) |
| `curved_ramp_slopes` (`CurvedRampSlopes`) | `NewCurvedRampSlopes` (`CurvedRampSlopes`) |
| `resultant_slope` | `ResultantSlope` |
| `hip_valley` (`HipValley`) | `NewHipValley` (`HipValley`) |
| `hip_valley_at_corner` | `HipValleyAtCorner` |
| `roof_surface_area` | `RoofSurfaceArea` |
| `gable_end_area` | `GableEndArea` |
| `shadow_angles` (`ShadowAngles`) | `NewShadowAngles` (`ShadowAngles`) |
| `overhang_shade` | `OverhangShade` |
| `overhang_projection` | `OverhangProjection` |
| `fin_shade` | `FinShade` |
| `finite_overhang_shade` (`FiniteOverhang`) | `FiniteOverhangShade` (`FiniteOverhang`) |
| `stair_layout` (`StairLayout`) | `NewStairLayout` (`StairLayout`) |
| `stair_check` (`StairCheck`, `StairLimits`) | `NewStairCheck` (`StairCheck`, `StairLimits`) |
| `spiral_stair_layout` (`SpiralStairLayout`) | `NewSpiralStairLayout` (`SpiralStairLayout`) |
| `prismoidal_volume` | `PrismoidalVolume` |
| `average_end_area_volume` | `AverageEndAreaVolume` |
| `frustum_volume` | `FrustumVolume` |
| `cone_frustum_volume` | `ConeFrustumVolume` |
| `spherical_cap_volume` | `SphericalCapVolume` |
| `grid_volume` | `GridVolume` |
| `truncated_prism_volume` | `TruncatedPrismVolume` |
| `arc_from_chord_rise` (`ArcSegment`) | `ArcFromChordRise` (`ArcSegment`) |
| `arc_from_radius_angle` | `ArcFromRadiusAngle` |
| `Error::InvalidInput` | `InvalidInputError`, sentinel `ErrInvalidInput` |
| `Error::NotFinite` | `NotFiniteError`, sentinel `ErrNotFinite` |

`StairCheck::all_ok` and `RampCheck::all_ok` are the methods `AllOk`.

## Errors

There are 2 sentinels, `ErrInvalidInput` and `ErrNotFinite`, and 2 types, `*InvalidInputError`
(fields `Name` and `Reason`) and `*NotFiniteError`. Test the kind with `errors.Is`, and read the
fields with `errors.As`. The texts are those of the Rust `Display`:

- `invalid input <name>: <reason>`
- `the result is not finite in the type`

## Results and bits

The Go functions take the steps of the Rust code. But the transcendental functions of Go's `math`
are not the libm algorithms, and Go computes the `float32` ones in `float64`. So a Go result can
differ from the Rust result in the last bits: it is not bit-identical. The Go tests hold every
result within the tolerance of each fixture row, the same bounds as the Rust tests.
A product that feeds a sum is written `T(x*y) + z`, so that no architecture fuses it into an FMA.

## Tests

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

## Example

The code of `ExamplePitchAngle` and `Example_errors` in `go/example_test.go`:

```go
angle, err := archgeom.PitchAngle(0.0, 1.0)
fmt.Printf("pitch_angle(0, 1): angle=%.10g err=%v\n", angle, err)
```

```go
_, err := archgeom.PitchAngle(-1.0, 1.0)
var invalid *archgeom.InvalidInputError
fmt.Println(errors.Is(err, archgeom.ErrInvalidInput), errors.Is(err, archgeom.ErrNotFinite))
if errors.As(err, &invalid) {
	fmt.Printf("name=%s reason=%q\n", invalid.Name, invalid.Reason)
}
fmt.Println(err)
```

<!-- expected output of go/example_test.go -->
```text
pitch_angle(0, 1): angle=0 err=<nil>
true false
name=rise reason="must be finite and not negative"
invalid input rise: must be finite and not negative
```

## cgo package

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

## Uncertainty calls

Each function that has an uncertain form has a second call with the suffix `U`. It takes `Measured`
values (a value and a standard deviation) and gives an `Uncertain` result with `Value`, `StdDev` and
`Gradient`. Here is the plain call and the uncertain call side by side:

```go
plain, err := archgeom.PitchAngle(3.0, 12.0)
fmt.Printf("plain: %.6f %v\n", plain, err)

rise := archgeom.Measured[float64]{Value: 3.0, StdDev: 0.1}
run := archgeom.Measured[float64]{Value: 12.0, StdDev: 0.2}
u, err := archgeom.PitchAngleU(rise, run)
fmt.Printf("uncertain: %.6f std_dev=%.6f %v\n", u.Value, u.StdDev, err)
```

```text
plain: 0.244979 <nil>
uncertain: 0.244979 std_dev=0.008769 <nil>
```

Plain calls do not change: their signatures and results are as before, and the nominal value of an
uncertain call has the same bits as the plain result. The code is `ExamplePitchAngleU` in
`go/example_uncertain_test.go`. The functions that have an uncertain form are listed in
[uncertainty-scope.md](uncertainty-scope.md).


These calls also have an uncertain form: `ShadowAnglesU`, `OverhangShadeU`, `OverhangProjectionU`,
`FinShadeU`, `StairLayoutU`, `SpiralStairLayoutU`, `TruncatedPrismVolumeU`,
`FiniteOverhangShadeU`, `OverhangFinsShadeU` and `StairLandingsU`. Each has a
`Propagate` call with a correlation matrix. They are native Go code.

## Forms with uncertainty that are not in this language yet

| Name | Reason |
| --- | --- |
| `grid_volume_u` | not in this language yet |


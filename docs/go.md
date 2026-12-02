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

- Module path: `github.com/ricemath/ricemath-arch-geom-rust/go`; package: `archgeom`.
- Go 1.24 or newer. Standard library only.
- It is not published. Use it from a clone, with a `replace` line in your `go.mod`:

```text
require github.com/ricemath/ricemath-arch-geom-rust/go v0.0.0
replace github.com/ricemath/ricemath-arch-geom-rust/go => ../ricemath-arch-geom-rust/go
```

Change the path to the folder of your clone.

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

Import `github.com/ricemath/ricemath-arch-geom-rust/go/cgo` as `archgeomcgo`.
Build the Rust static library from the repository root before using this package:

```sh
cargo build --release -p ricemath-arch-geom-capi
```

The package requires cgo and a C compiler. It covers all 24 computing functions in the current C
header, with `float64` functions and `F32` variants. It uses the result and limit types from
`archgeom`. Each call has its own error detail record; typed errors support `errors.Is` and
`errors.As`. It returns the Rust results through the C library, including its libm results.
With `CGO_ENABLED=0`, only the package documentation builds; computing functions are unavailable.
The supplied linker flags target a Unix host with the static library at the path above.

One smoke benchmark run with `go test -run '^$' -bench . -benchtime 1x ./cgo/`, on
Intel(R) Xeon(R) CPU @ 2.80GHz, produced these results:

| Benchmark | ns/op |
|---|---:|
| PitchAngleGo | 1841 |
| PitchAngleCgo | 18991 |
| PrismoidalVolumeGo | 1460 |
| PrismoidalVolumeCgo | 4941 |

These single-iteration measurements include cold-call overhead and are not steady-state estimates.
Choose the pure Go package by default: it avoids native linking and has the complete API. Choose
`archgeomcgo` when the exact Rust floating-point results are needed and native linking is acceptable.

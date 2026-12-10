# archgeom

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/arch-geom.svg)](https://pkg.go.dev/ricemath.com/arch-geom)

`archgeom` calculates the geometry of buildings: roof pitch and rafter length, stair and ramp layouts, polygon area, volumes, sun shadow angles and circular arcs. It is a port of the Rust crate of this repository.

## Install

```sh
go get ricemath.com/arch-geom@latest
```

The module needs Go 1.24 or later. It uses no cgo. It needs no other module.

## Example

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

## Functions

Every function is generic over `Float` (`~float32 | ~float64`).

| Name | Use |
|---|---|
| `PitchAngle` | Roof pitch angle from rise and run. |
| `PitchFromAngle` | Pitch ratio from an angle. |
| `SlopeFactor` | Slope factor of a pitch. |
| `RafterLength` | Rafter length. |
| `NewPolygonProps` | Area, perimeter and centroid of a polygon. |
| `PolygonVolumeUnderPlane` | Volume under a sloped plane. |
| `PolygonWithHolesProps` | Properties of a polygon with holes. |
| `NewRampLayout` | Ramp runs and landings. |
| `NewRampCheck` | Ramp check against given limits. |
| `NewCurvedRampSlopes` | Slopes of a curved ramp. |
| `ResultantSlope` | Resultant slope of two slopes. |
| `NewHipValley` | Hip and valley lengths. |
| `HipValleyAtCorner` | Hip or valley length at a corner. |
| `RoofSurfaceArea` | Roof surface area. |
| `GableEndArea` | Gable end area. |
| `NewShadowAngles` | Sun shadow angles. |
| `OverhangShade` | Shade of an overhang. |
| `OverhangProjection` | Projection of an overhang. |
| `FinShade` | Shade of a fin. |
| `FiniteOverhangShade` | Shade of a finite overhang. |
| `NewStairLayout` | Stair rise, run and tread layout. |
| `NewStairCheck` | Stair check against given limits. |
| `NewSpiralStairLayout` | Spiral stair layout. |
| `PrismoidalVolume` | Prismoidal volume. |
| `AverageEndAreaVolume` | Average end area volume. |
| `FrustumVolume` | Pyramid frustum volume. |
| `ConeFrustumVolume` | Cone frustum volume. |
| `SphericalCapVolume` | Spherical cap volume. |
| `GridVolume` | Grid volume. |
| `TruncatedPrismVolume` | Truncated prism volume. |
| `ArcFromChordRise` | Arc from chord and rise. |
| `ArcFromRadiusAngle` | Arc from radius and angle. |

## Errors

A function returns a value and an `error`. There are 2 sentinels, `ErrInvalidInput` and `ErrNotFinite`. There are 2 types, `*InvalidInputError` (fields `Name` and `Reason`) and `*NotFiniteError`. Test the kind with `errors.Is`. Read the fields with `errors.As`.

## Accuracy

The Go functions take the steps of the Rust code. The functions of Go `math` are not the libm algorithms. So a Go result can differ from the Rust result in the last bits. The tests hold every result within the tolerance of each fixture row.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/arch-geom
- https://github.com/ricemath/ricemath-arch-geom/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).

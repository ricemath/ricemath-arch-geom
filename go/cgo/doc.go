// Package archgeomcgo calls the Rust geometry library through its C ABI.
// It needs cgo and target/release/libricemath_arch_geom_capi.a. Pure Go archgeom is the default.
// It covers float64 and F32 functions with archgeom result and limit types. Pure-Go-only functions:
// PolygonWithHolesProps, NewCurvedRampSlopes, ResultantSlope, HipValleyAtCorner, FiniteOverhangShade,
// NewSpiralStairLayout, GridVolume, and TruncatedPrismVolume.
//
// This package is for tests in a clone of this repository. Build the C library first
// (cargo build --release of the capi crate, as tools/gate.sh does). Then run
// go test -tags ricemath_capi ./cgo/... in go/. It does not work from the module cache.
package archgeomcgo

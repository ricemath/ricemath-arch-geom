// Package archgeomcgo calls the Rust geometry library through its C ABI.
// It needs cgo and target/release/libricemath_arch_geom_capi.a. Pure Go archgeom is the default.
// It covers float64 and F32 functions with archgeom result and limit types. Pure-Go-only functions:
// PolygonWithHolesProps, NewCurvedRampSlopes, ResultantSlope, HipValleyAtCorner, FiniteOverhangShade,
// NewSpiralStairLayout, GridVolume, and TruncatedPrismVolume.
package archgeomcgo

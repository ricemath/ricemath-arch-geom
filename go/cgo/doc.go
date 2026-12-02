// Package archgeomcgo calls the Rust geometry library through its C ABI. It needs cgo, a C compiler,
// and target/release/libricemath_arch_geom_capi.a, built with cargo build --release -p ricemath-arch-geom-capi.
// Functions use float64, with F32 variants for float32. Results, limits, and typed errors come from archgeom:
// HipValley, ArcSegment, StairLayout, StairLimits, StairCheck, RampLayout, RampCheck, PolygonProps, ShadowAngles.
// The pure Go package archgeom is the default. These functions have no C exports and remain pure Go only:
// PolygonWithHolesProps, NewCurvedRampSlopes, ResultantSlope, HipValleyAtCorner, FiniteOverhangShade,
// NewSpiralStairLayout, GridVolume, and TruncatedPrismVolume.
package archgeomcgo

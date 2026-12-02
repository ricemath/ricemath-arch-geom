// Package archgeomcgo calls the Rust geometry library through its C ABI.
// It requires cgo, a C compiler, and target/release/libricemath_arch_geom_capi.a;
// build the library with cargo build --release -p ricemath-arch-geom-capi first.
// Functions use float64, with F32 variants for float32. Result and limit types
// are those of package archgeom: HipValley, ArcSegment, StairLayout, StairLimits,
// StairCheck, RampLayout, RampCheck, PolygonProps, and ShadowAngles.
// Errors use archgeom.InvalidInputError and archgeom.NotFiniteError.
//
// The pure Go package archgeom is the default. Its additional functions
// PolygonWithHolesProps, NewCurvedRampSlopes, ResultantSlope, HipValleyAtCorner,
// FiniteOverhangShade, NewSpiralStairLayout, GridVolume, and TruncatedPrismVolume
// have no C exports and remain available only in the pure Go package.
package archgeomcgo

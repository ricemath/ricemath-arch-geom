// Package archgeom provides architectural geometry, porting the Rust crate
// ricemath-arch-geom in this repository. Lengths share one caller-chosen unit;
// areas and volumes use its square and cube. Angles are radians; pitch is rise/run.
package archgeom

// Version is the library release version.
const Version = "0.1.1"

// Float permits either floating-point width, including named types.
type Float interface{ ~float32 | ~float64 }

package archgeom

// Version is the library release version.
const Version = "0.1.2"

// Float permits either floating-point width, including named types.
type Float interface{ ~float32 | ~float64 }

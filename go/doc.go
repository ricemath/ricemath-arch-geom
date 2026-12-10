// Package archgeom calculates the geometry of buildings: roof pitch and
// rafter length, stair and ramp layouts, polygon area, volumes, sun shadow
// angles and circular arcs.
//
// It is a port of the Rust crate ricemath-arch-geom of the same repository.
// It is pure Go and uses the standard library only.
//
// # Types
//
// Every function is generic over the type set [Float], which is
// ~float32 | ~float64. All lengths share one unit that the caller chooses.
// Areas are the square and volumes are the cube of that unit. Angles are in
// radians. A pitch or slope is the ratio rise / run. A constructor of a
// result struct has the prefix New, for example [NewStairLayout].
//
// # Errors
//
// A function returns a value and an error. The error is an
// [*InvalidInputError] or a [*NotFiniteError]. Test the kind with errors.Is
// and the sentinels [ErrInvalidInput] and [ErrNotFinite]. Read the fields
// with errors.As.
//
// # Accuracy
//
// The transcendental functions of the Go math package are not the libm
// algorithms of the Rust crate. A Go result can differ from the Rust result
// in the last bits. The tests hold every result within the tolerance of its
// fixture row.
//
// # Examples
//
// See the examples of this package, for example [PitchAngle] and
// [ArcFromChordRise], and the file docs/go.md of the repository.
package archgeom

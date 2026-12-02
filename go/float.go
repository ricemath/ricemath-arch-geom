// Package archgeom uses math.Abs, Floor and Ceil exactly, and Sqrt correctly rounded
// (including float32), matching the Rust libm results for these operations.
// Hypot and the trigonometric wrappers use Go math algorithms rather than libm;
// float32 inputs are computed in float64 and rounded back. Fixture tolerances
// cover these algorithm differences; transcendental results need not share bits.
package archgeom

import "math"

func is32[T Float]() bool { v := T(1 + 0x1p-24); return v == 1 }
func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](0x1p-23)
	}
	return fromF64[T](0x1p-52)
}
func fromF64[T Float](v float64) T { return T(v) }
func fromU32[T Float](v uint32) T  { return T(v) }
func toF64[T Float](v T) float64   { return float64(v) }
func isNaN[T Float](v T) bool      { return math.IsNaN(float64(v)) }
func isFinite[T Float](v T) bool   { return !isNaN(v) && !math.IsInf(float64(v), 0) }
func fmin[T Float](a, b T) T {
	if a < b {
		return a
	}
	return b
}

func fmax[T Float](a, b T) T {
	if a > b {
		return a
	}
	return b
}
func abs[T Float](x T) T      { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T     { return T(math.Sqrt(float64(x))) }
func hypot[T Float](x, y T) T { return T(math.Hypot(float64(x), float64(y))) }
func sin[T Float](x T) T      { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T      { return T(math.Cos(float64(x))) }
func tan[T Float](x T) T      { return T(math.Tan(float64(x))) }
func atan[T Float](x T) T     { return T(math.Atan(float64(x))) }
func atan2[T Float](y, x T) T { return T(math.Atan2(float64(y), float64(x))) }
func floor[T Float](x T) T    { return T(math.Floor(float64(x))) }
func ceil[T Float](x T) T     { return T(math.Ceil(float64(x))) }
func toCount[T Float](x T) (uint32, bool) {
	v := float64(x)
	if v >= 0 && v <= 16777216 && math.Float64bits(math.Floor(v)) == math.Float64bits(v) {
		return uint32(v), true
	}
	return 0, false
}

func checkFinite[T Float](name string, v T) error {
	if !isFinite(v) {
		return &InvalidInputError{Name: name, Reason: "must be finite"}
	}
	return nil
}

func checkPositive[T Float](name string, v T) error {
	if e := checkFinite(name, v); e != nil {
		return e
	}
	if v <= 0 {
		return &InvalidInputError{Name: name, Reason: "must be finite and greater than 0"}
	}
	return nil
}

func checkNonnegative[T Float](name string, v T) error {
	if e := checkFinite(name, v); e != nil {
		return e
	}
	if v < 0 {
		return &InvalidInputError{Name: name, Reason: "must be finite and not negative"}
	}
	return nil
}

func finite[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &NotFiniteError{}
	}
	return v, nil
}

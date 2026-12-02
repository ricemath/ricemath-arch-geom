package archgeom

import "math"

// PitchAngle returns atan2(rise, run) in radians; lengths share one unit.
// InvalidInputError names rise unless finite and nonnegative, or run unless finite and positive.
func PitchAngle[T Float](rise T, run T) (T, error) {
	if e := checkNonnegative("rise", rise); e != nil {
		return 0, e
	}
	if e := checkPositive("run", run); e != nil {
		return 0, e
	}
	return atan2(rise, run) * (1 + fromF64[T](0x1p-40)), nil
}

// PitchFromAngle returns the unitless rise/run = tan(angle), with angle in radians.
// InvalidInputError names angle unless finite and in [0, pi/2) of T;
// NotFiniteError reports a result that overflows T.
func PitchFromAngle[T Float](angle T) (T, error) {
	if e := checkFinite("angle", angle); e != nil {
		return 0, e
	}
	if angle < 0 || angle >= fromF64[T](math.Pi/2) {
		return 0, &InvalidInputError{Name: "angle", Reason: "must be in [0, pi/2)"}
	}
	return finite(tan(angle))
}

// SlopeFactor returns hypot(1, pitch) = sqrt(1+pitch²), a unitless length ratio.
// InvalidInputError names pitch unless finite and nonnegative;
// NotFiniteError reports a result that overflows T.
func SlopeFactor[T Float](pitch T) (T, error) {
	if e := checkNonnegative("pitch", pitch); e != nil {
		return 0, e
	}
	return finite(hypot(T(1), pitch))
}

// RafterLength returns run*hypot(1, pitch), in the length unit of run.
// InvalidInputError names run unless finite and positive, then pitch unless
// finite and nonnegative. NotFiniteError reports a result that overflows T.
func RafterLength[T Float](run T, pitch T) (T, error) {
	if e := checkPositive("run", run); e != nil {
		return 0, e
	}
	if e := checkNonnegative("pitch", pitch); e != nil {
		return 0, e
	}
	return finite(run * hypot(T(1), pitch))
}

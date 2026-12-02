package archgeom

import "math"

// ShadowAngles holds the sun angles relative to the outward normal of a wall.
// Horizontal is the azimuth difference in radians in (-pi, pi]; Vertical is the
// profile angle in radians; Facing is true when the sun is above the horizon and in front of the wall.
type ShadowAngles[T Float] struct {
	Horizontal, Vertical T
	Facing               bool
}

// FiniteOverhang is a horizontal plate that extends past both sides of a window, in one length unit.
// Projection is the depth from the wall (greater than 0); Gap is the distance above the window,
// and Left and Right are the extensions past the window edges (all not negative).
type FiniteOverhang[T Float] struct{ Projection, Gap, Left, Right T }

func invalidInput(name, reason string) error {
	return &InvalidInputError{Name: name, Reason: reason}
}

func checkRange[T Float](name string, v, lo, hi T, reason string) error {
	if e := checkFinite(name, v); e != nil {
		return e
	}
	if v < lo || v > hi {
		return invalidInput(name, reason)
	}
	return nil
}

// NewShadowAngles computes horizontal=wrap(azimuth-wallAzimuth) and the profile angle
// atan2(sin(altitude), cos(altitude)*cos(horizontal)). Angles are radians. Altitude is in [-pi/2, pi/2];
// both azimuths are in [-2pi, 2pi]; the wall azimuth is that of its outward normal.
// It returns InvalidInputError for the first invalid name (altitude, azimuth, wall_azimuth)
// and NotFiniteError if a result is not finite.
func NewShadowAngles[T Float](altitude T, azimuth T, wallAzimuth T) (ShadowAngles[T], error) {
	pi, tau := T(math.Pi), T(2*math.Pi)
	if e := checkRange("altitude", altitude, -T(math.Pi/2), T(math.Pi/2), "must be in [-pi/2, pi/2]"); e != nil {
		return ShadowAngles[T]{}, e
	}
	if e := checkRange("azimuth", azimuth, -tau, tau, "must be in [-TAU, TAU]"); e != nil {
		return ShadowAngles[T]{}, e
	}
	if e := checkRange("wall_azimuth", wallAzimuth, -tau, tau, "must be in [-TAU, TAU]"); e != nil {
		return ShadowAngles[T]{}, e
	}
	d := azimuth - wallAzimuth
	for range 2 {
		if d > pi {
			d -= tau
		}
	}
	for range 2 {
		if d <= -pi {
			d += tau
		}
	}
	cd := cos(d)
	vertical := atan2(sin(altitude), T(cos(altitude)*cd))
	h, e := finite(d)
	if e != nil {
		return ShadowAngles[T]{}, e
	}
	v, e := finite(vertical)
	if e != nil {
		return ShadowAngles[T]{}, e
	}
	return ShadowAngles[T]{h, v, altitude > 0 && cd > 0}, nil
}

func clampFraction[T Float](v T) T {
	if v <= 0 || isNaN(v) {
		v = 0
	}
	if v >= 1 || isNaN(v) {
		v = 1
	}
	return v
}

func checkVerticalAngle[T Float](v T) error {
	if e := checkFinite("vertical_angle", v); e != nil {
		return e
	}
	if v < 0 || v >= T(math.Pi/2) {
		return invalidInput("vertical_angle", "must be in [0, pi/2)")
	}
	return nil
}

func checkHorizontalAngle[T Float](v T) error {
	if e := checkFinite("horizontal_angle", v); e != nil {
		return e
	}
	if abs(v) >= T(math.Pi/2) {
		return invalidInput("horizontal_angle", "must have absolute value less than pi/2")
	}
	return nil
}

// OverhangShade returns the fraction of window height shaded by an infinitely long overhang:
// clamp((projection*tan(verticalAngle)-gap)/height, 0, 1). Lengths share one unit; the angle is in radians.
// Projection and height are greater than 0, gap is not negative, verticalAngle is in [0, pi/2).
// It returns InvalidInputError for the first invalid name in argument order and NotFiniteError for a nonfinite result.
func OverhangShade[T Float](projection T, gap T, height T, verticalAngle T) (T, error) {
	if e := checkPositive("projection", projection); e != nil {
		return 0, e
	}
	if e := checkNonnegative("gap", gap); e != nil {
		return 0, e
	}
	if e := checkPositive("height", height); e != nil {
		return 0, e
	}
	if e := checkVerticalAngle(verticalAngle); e != nil {
		return 0, e
	}
	return finite(clampFraction((T(projection*tan(verticalAngle)) - gap) / height))
}

// OverhangProjection returns the projection (gap+fraction*height)/tan(verticalAngle) that shades a fraction
// of the window height. Lengths share one unit; the angle is in radians. Gap is not negative, height is greater
// than 0, verticalAngle is in (0, pi/2), fraction is in [0, 1]. It returns InvalidInputError for the first
// invalid name (gap, height, vertical_angle, fraction) and NotFiniteError if the result overflows.
func OverhangProjection[T Float](gap T, height T, verticalAngle T, fraction T) (T, error) {
	if e := checkNonnegative("gap", gap); e != nil {
		return 0, e
	}
	if e := checkPositive("height", height); e != nil {
		return 0, e
	}
	if e := checkFinite("vertical_angle", verticalAngle); e != nil {
		return 0, e
	}
	if verticalAngle <= 0 || verticalAngle >= T(math.Pi/2) {
		return 0, invalidInput("vertical_angle", "must be in (0, pi/2)")
	}
	if e := checkRange("fraction", fraction, 0, 1, "must be in [0, 1]"); e != nil {
		return 0, e
	}
	return finite((gap + T(fraction*height)) / tan(verticalAngle))
}

// FinShade returns the fraction of window width shaded by an infinitely tall fin on the sun side:
// clamp((projection*abs(tan(horizontalAngle))-gap)/width, 0, 1). Lengths share one unit; the angle is in radians.
// Projection and width are greater than 0, gap is not negative, abs(horizontalAngle) is below pi/2.
// It returns InvalidInputError for the first invalid name in argument order and NotFiniteError for a nonfinite result.
func FinShade[T Float](projection T, gap T, width T, horizontalAngle T) (T, error) {
	if e := checkPositive("projection", projection); e != nil {
		return 0, e
	}
	if e := checkNonnegative("gap", gap); e != nil {
		return 0, e
	}
	if e := checkPositive("width", width); e != nil {
		return 0, e
	}
	if e := checkHorizontalAngle(horizontalAngle); e != nil {
		return 0, e
	}
	return finite(clampFraction((T(projection*abs(tan(horizontalAngle))) - gap) / width))
}

func checkFiniteOverhang[T Float](o *FiniteOverhang[T], width, height, vertical, horizontal T) error {
	for _, c := range []struct {
		name string
		v    T
		pos  bool
	}{{"projection", o.Projection, true}, {"width", width, true}, {"height", height, true}, {"gap", o.Gap, false}, {"left", o.Left, false}, {"right", o.Right, false}} {
		check := checkNonnegative[T]
		if c.pos {
			check = checkPositive[T]
		}
		if e := check(c.name, c.v); e != nil {
			return e
		}
	}
	if e := checkVerticalAngle(vertical); e != nil {
		return e
	}
	return checkHorizontalAngle(horizontal)
}

// FiniteOverhangShade returns the fraction of window area shaded by a finite horizontal overhang.
// The window is [0,width] by [0,height]; the plate is at y=height+gap over x=-left..width+right.
// A depth d moves the shadow d*tan(verticalAngle) down and d*tan(horizontalAngle) toward negative x;
// the piecewise linear shaded height is integrated exactly by trapezoids. Lengths share one unit; angles are radians.
// verticalAngle is in [0, pi/2); horizontalAngle is in (-pi/2, pi/2). It returns InvalidInputError in the order
// projection, width, height, gap, left, right, vertical_angle, horizontal_angle, and NotFiniteError for overflow.
func FiniteOverhangShade[T Float](overhang *FiniteOverhang[T], width T, height T, verticalAngle T, horizontalAngle T) (T, error) {
	if e := checkFiniteOverhang(overhang, width, height, verticalAngle, horizontalAngle); e != nil {
		return 0, e
	}
	v := tan(verticalAngle)
	reach, e := finite(T(overhang.Projection * v))
	if e != nil {
		return 0, e
	}
	gap := overhang.Gap
	if reach <= gap {
		return 0, nil
	}
	t := abs(tan(horizontalAngle))
	plateau := clampFraction((reach - gap) / height)
	if t == 0 {
		return plateau, nil
	}
	ext := overhang.Left
	if horizontalAngle > 0 {
		ext = overhang.Right
	}
	span, e := finite(width + ext)
	if e != nil {
		return 0, e
	}
	bottom, e := finite(gap + height)
	if e != nil {
		return 0, e
	}
	clip := func(x T) T { return fmin(fmax(x, 0), width) }
	depth, e := finite(T(fmin(overhang.Projection, bottom/v) * t))
	if e != nil {
		return 0, e
	}
	full := clip(span - depth)
	end := clip(span - T(gap/v*t))
	shaded := func(x T) T {
		return clampFraction((T(fmin(overhang.Projection, (span-x)/t)*v) - gap) / height)
	}
	trap := T(shaded(full)*0.5) + T(shaded(end)*0.5)
	return finite(clampFraction(T(full/width*plateau) + T((end-full)/width*trap)))
}

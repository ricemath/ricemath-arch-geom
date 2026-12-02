package archgeom

import "math"

// ArcSegment holds radius, angle, chord, rise, radius*angle, and radius²*(angle-sin(angle))/2.
// Lengths share one unit, Area uses its square, and Angle uses radians. Constructors report errors.
type ArcSegment[T Float] struct{ Radius, Angle, Chord, Rise, ArcLength, Area T }

func segmentSeries[T Float](a T) T {
	q := a * a
	term := a * q / 6
	sum := term
	for k := 1; k <= 12; k++ {
		term = -term * q / T((2*k+2)*(2*k+3))
		sum += term
		if abs(term) <= epsilon[T]()*abs(sum) {
			break
		}
	}
	return sum
}

func arcSegment[T Float](radius, angle, chord, rise T) (ArcSegment[T], error) {
	factor := angle - sin(angle)
	if angle < 1 {
		factor = segmentSeries(angle)
	}
	p := ArcSegment[T]{radius, angle, chord, rise, radius * angle, T(T(radius*factor)*radius) * .5}
	return p, finiteFields(p.Radius, p.Angle, p.Chord, p.Rise, p.ArcLength, p.Area)
}

// ArcFromChordRise returns radius=(h*(h/rise)+rise)/2 and angle=4*atan(rise/h), h=chord/2.
// Lengths share one unit; area is squared units and angle radians. InvalidInputError checks
// positive finite chord then rise; NotFiniteError reports a nonfinite result.
func ArcFromChordRise[T Float](chord T, rise T) (ArcSegment[T], error) {
	if e := checkPositive("chord", chord); e != nil {
		return ArcSegment[T]{}, e
	}
	if e := checkPositive("rise", rise); e != nil {
		return ArcSegment[T]{}, e
	}
	h := chord * T(.5)
	radius := T(T(h*(h/rise))+rise) * .5
	return arcSegment(radius, 4*atan(rise/h), chord, rise)
}

// ArcFromRadiusAngle returns chord=2*radius*sin(angle/2), rise=2*radius*sin(angle/4)².
// Radius is a length, angle is radians, and area is squared units. InvalidInputError checks
// positive finite radius then angle in (0,2*pi); NotFiniteError reports a nonfinite result.
func ArcFromRadiusAngle[T Float](radius T, angle T) (ArcSegment[T], error) {
	if e := checkPositive("radius", radius); e != nil {
		return ArcSegment[T]{}, e
	}
	if e := checkFinite("angle", angle); e != nil {
		return ArcSegment[T]{}, e
	}
	if angle <= 0 || angle >= fromF64[T](2*math.Pi) {
		return ArcSegment[T]{}, &InvalidInputError{Name: "angle", Reason: "must be in (0, 2 pi)"}
	}
	s := sin(angle * T(.25))
	return arcSegment(radius, angle, T(2*radius)*sin(angle*T(.5)), T(T(2*radius)*s)*s)
}

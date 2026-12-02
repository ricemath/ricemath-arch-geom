package archgeom

import "math"

// HipValley holds plan hypot(rise/pitchA,rise/pitchB), true length hypot(plan,rise),
// Pitch=rise/plan, PlanAngle, and Dihedral between plane normals. Lengths share units,
// pitch is dimensionless, angles are radians. Constructors report errors.
type HipValley[T Float] struct{ PlanLength, Length, Pitch, PlanAngle, Dihedral T }

// NewHipValley gives a right-corner hip: plan=hypot(rise/pitchA,rise/pitchB), length=hypot(plan,rise),
// pitch=rise/plan, angle=atan2(pitchB,pitchA), dihedral=atan(hypot(hypot(pitchA,pitchB),pitchA*pitchB)).
// Lengths share units, angles are radians. InvalidInputError checks positive finite rise, pitch_a,
// pitch_b in order; NotFiniteError reports nonfinite result fields.
func NewHipValley[T Float](rise T, pitchA T, pitchB T) (HipValley[T], error) {
	if e := positiveInputs([]string{"rise", "pitch_a", "pitch_b"}, rise, pitchA, pitchB); e != nil {
		return HipValley[T]{}, e
	}
	plan := hypot(rise/pitchA, rise/pitchB)
	r := HipValley[T]{plan, hypot(plan, rise), rise / plan, atan2(pitchB, pitchA), atan(hypot(hypot(pitchA, pitchB), T(pitchA*pitchB)))}
	return r, finiteFields(r.PlanLength, r.Length, r.Pitch, r.PlanAngle, r.Dihedral)
}

// HipValleyAtCorner uses ra=rise/pitchA, rb=rise/pitchB, x=(rb+ra*cos(corner))/sin(corner),
// plan=hypot(x,ra), length=hypot(plan,rise), pitch=rise/plan, angle=atan2(ra,x).
// Dihedral=atan2(hypot(hypot(pitchA+pitchB*cos(corner),pitchB*sin(corner)),pitchA*pitchB*sin(corner)),1-pitchA*pitchB*cos(corner)).
// Lengths share units, pitches are dimensionless, angles radians. InvalidInputError checks positive
// finite rise, pitch_a, pitch_b then corner in (0,pi); NotFiniteError reports nonfinite intermediates or fields.
func HipValleyAtCorner[T Float](rise T, pitchA T, pitchB T, corner T) (HipValley[T], error) {
	if e := positiveInputs([]string{"rise", "pitch_a", "pitch_b"}, rise, pitchA, pitchB); e != nil {
		return HipValley[T]{}, e
	}
	if !isFinite(corner) || corner <= 0 || corner >= T(math.Pi) {
		return HipValley[T]{}, &InvalidInputError{Name: "corner", Reason: "must be finite and between 0 and pi"}
	}
	ra, rb, s, c := rise/pitchA, rise/pitchB, sin(corner), cos(corner)
	x := (rb + T(ra*c)) / s
	plan, product := hypot(x, ra), pitchA*pitchB
	cross := hypot(hypot(pitchA+T(pitchB*c), T(pitchB*s)), T(product*s))
	dot := T(1) - T(product*c)
	if e := finiteFields(ra, rb, x, plan, product, cross, dot); e != nil {
		return HipValley[T]{}, e
	}
	r := HipValley[T]{plan, hypot(plan, rise), rise / plan, atan2(ra, x), atan2(cross, dot)}
	return r, finiteFields(r.Length, r.Pitch, r.PlanAngle, r.Dihedral)
}

// RoofSurfaceArea returns planArea*hypot(1,pitch) in squared length units; pitch is dimensionless.
// InvalidInputError checks positive finite plan_area then nonnegative finite pitch; NotFiniteError reports overflow.
func RoofSurfaceArea[T Float](planArea T, pitch T) (T, error) {
	if e := checkPositive("plan_area", planArea); e != nil {
		return 0, e
	}
	if e := checkNonnegative("pitch", pitch); e != nil {
		return 0, e
	}
	return finite(planArea * hypot(T(1), pitch))
}

// GableEndArea returns a*a*pitch, a=span/2, in squared length units; pitch is dimensionless.
// InvalidInputError checks positive finite span then nonnegative finite pitch; NotFiniteError reports overflow.
func GableEndArea[T Float](span T, pitch T) (T, error) {
	if e := checkPositive("span", span); e != nil {
		return 0, e
	}
	if e := checkNonnegative("pitch", pitch); e != nil {
		return 0, e
	}
	a := span * T(.5)
	return finite(T(a*a) * pitch)
}

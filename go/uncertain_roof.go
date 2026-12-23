package archgeom

import "math"

func roofSurfaceAreaCalc[T Float](m []Measured[T], corr [][]T) (Uncertain[T], error) {
	nominal, err := RoofSurfaceArea(m[0].Value, m[1].Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	d := dualInputs(toF64(m[0].Value), toF64(m[1].Value))
	r := d[0].times(dualC(2, 1).hypot(d[1]))
	return calc[T]{nominal, []string{"plan_area", "pitch"}, m, corr, [][2]float64{nonneg, nonneg}, r.g, "", noSlope, true, nil}.run()
}

// RoofSurfaceAreaU is RoofSurfaceArea with measured inputs.
func RoofSurfaceAreaU[T Float](planArea, pitch Measured[T]) (Uncertain[T], error) {
	return roofSurfaceAreaCalc([]Measured[T]{planArea, pitch}, nil)
}

// RoofSurfaceAreaPropagate is RoofSurfaceArea with a correlation matrix.
func RoofSurfaceAreaPropagate[T Float](values, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	m, err := zipMeasured(values, stdDev, 2)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return roofSurfaceAreaCalc(m, correlation)
}

func gableEndAreaCalc[T Float](m []Measured[T], corr [][]T) (Uncertain[T], error) {
	nominal, err := GableEndArea(m[0].Value, m[1].Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	d := dualInputs(toF64(m[0].Value), toF64(m[1].Value))
	r := d[0].times(d[0]).times(d[1]).over(dualC(2, 4))
	return calc[T]{nominal, []string{"span", "pitch"}, m, corr, [][2]float64{nonneg, nonneg}, r.g, "", noSlope, true, nil}.run()
}

// GableEndAreaU is GableEndArea with measured inputs.
func GableEndAreaU[T Float](span, pitch Measured[T]) (Uncertain[T], error) {
	return gableEndAreaCalc([]Measured[T]{span, pitch}, nil)
}

// GableEndAreaPropagate is GableEndArea with a correlation matrix.
func GableEndAreaPropagate[T Float](values, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	m, err := zipMeasured(values, stdDev, 2)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return gableEndAreaCalc(m, correlation)
}

// HipValleyUncertainty holds one uncertain output for each field of HipValley. An
// unavailable field has NaN and Err; the others stay normal.
type HipValleyUncertainty[T Float] struct{ PlanLength, Length, Pitch, PlanAngle, Dihedral Uncertain[T] }

func hipFields[T Float](nominal HipValley[T], names []string, m []Measured[T], corr [][]T, b [][2]float64, plan, length, pitch, planAngle, dihedral dual) (HipValleyUncertainty[T], error) {
	mk := func(nom T, d dual) (Uncertain[T], error) {
		return fieldCalc(calc[T]{nom, names, m, corr, b, d.g, "", noSlope, true, nil})
	}
	var r HipValleyUncertainty[T]
	var err error
	if r.PlanLength, err = mk(nominal.PlanLength, plan); err != nil {
		return HipValleyUncertainty[T]{}, err
	}
	if r.Length, err = mk(nominal.Length, length); err != nil {
		return HipValleyUncertainty[T]{}, err
	}
	if r.Pitch, err = mk(nominal.Pitch, pitch); err != nil {
		return HipValleyUncertainty[T]{}, err
	}
	if r.PlanAngle, err = mk(nominal.PlanAngle, planAngle); err != nil {
		return HipValleyUncertainty[T]{}, err
	}
	if r.Dihedral, err = mk(nominal.Dihedral, dihedral); err != nil {
		return HipValleyUncertainty[T]{}, err
	}
	if e := allUnavailable(r.PlanLength, r.Length, r.Pitch, r.PlanAngle, r.Dihedral); e != nil {
		return r, e
	}
	return r, nil
}

func hipValleyCalc[T Float](m []Measured[T], corr [][]T) (HipValleyUncertainty[T], error) {
	nominal, err := NewHipValley(m[0].Value, m[1].Value, m[2].Value)
	if err != nil {
		return HipValleyUncertainty[T]{}, err
	}
	d := dualInputs(toF64(m[0].Value), toF64(m[1].Value), toF64(m[2].Value))
	rise, pa, pb := d[0], d[1], d[2]
	ra, rb := rise.over(pa), rise.over(pb)
	plan := ra.hypot(rb)
	b := [][2]float64{nonneg, nonneg, nonneg}
	return hipFields(nominal, []string{"rise", "pitch_a", "pitch_b"}, m, corr, b,
		plan, plan.hypot(rise), rise.over(plan), pb.atan2(pa), pa.hypot(pb).hypot(pa.times(pb)).atan())
}

// HipValleyU is NewHipValley with measured inputs.
func HipValleyU[T Float](rise, pitchA, pitchB Measured[T]) (HipValleyUncertainty[T], error) {
	return hipValleyCalc([]Measured[T]{rise, pitchA, pitchB}, nil)
}

// HipValleyPropagate is NewHipValley with a correlation matrix.
func HipValleyPropagate[T Float](values, stdDev []T, correlation [][]T) (HipValleyUncertainty[T], error) {
	m, err := zipMeasured(values, stdDev, 3)
	if err != nil {
		return HipValleyUncertainty[T]{}, err
	}
	return hipValleyCalc(m, correlation)
}

func hipValleyAtCornerCalc[T Float](m []Measured[T], corr [][]T) (HipValleyUncertainty[T], error) {
	nominal, err := HipValleyAtCorner(m[0].Value, m[1].Value, m[2].Value, m[3].Value)
	if err != nil {
		return HipValleyUncertainty[T]{}, err
	}
	d := dualInputs(toF64(m[0].Value), toF64(m[1].Value), toF64(m[2].Value), toF64(m[3].Value))
	rise, pa, pb, corner := d[0], d[1], d[2], d[3]
	ra, rb := rise.over(pa), rise.over(pb)
	s, c := corner.sin(), corner.cos()
	x := rb.plus(ra.times(c)).over(s)
	plan := x.hypot(ra)
	cross := pa.plus(pb.times(c)).hypot(pb.times(s)).hypot(pa.times(pb).times(s))
	b := [][2]float64{nonneg, nonneg, nonneg, {0, math.Pi}}
	return hipFields(nominal, []string{"rise", "pitch_a", "pitch_b", "corner"}, m, corr, b,
		plan, plan.hypot(rise), rise.over(plan), ra.atan2(x), cross.atan2(dualC(4, 1).minus(pa.times(pb).times(c))))
}

// HipValleyAtCornerU is HipValleyAtCorner with measured inputs.
func HipValleyAtCornerU[T Float](rise, pitchA, pitchB, corner Measured[T]) (HipValleyUncertainty[T], error) {
	return hipValleyAtCornerCalc([]Measured[T]{rise, pitchA, pitchB, corner}, nil)
}

// HipValleyAtCornerPropagate is HipValleyAtCorner with a correlation matrix.
func HipValleyAtCornerPropagate[T Float](values, stdDev []T, correlation [][]T) (HipValleyUncertainty[T], error) {
	m, err := zipMeasured(values, stdDev, 4)
	if err != nil {
		return HipValleyUncertainty[T]{}, err
	}
	return hipValleyAtCornerCalc(m, correlation)
}

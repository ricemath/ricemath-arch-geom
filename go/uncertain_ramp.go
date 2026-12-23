package archgeom

import "math"

// CurvedRampSlopesUncertainty holds one uncertain output for each field of CurvedRampSlopes.
type CurvedRampSlopesUncertainty[T Float] struct{ Inner, Centre, Outer, CentreLength Uncertain[T] }

func curvedRampCalc[T Float](m []Measured[T], corr [][]T) (CurvedRampSlopesUncertainty[T], error) {
	nom, err := NewCurvedRampSlopes(m[0].Value, m[1].Value, m[2].Value, m[3].Value)
	if err != nil {
		return CurvedRampSlopesUncertainty[T]{}, err
	}
	names, b := []string{"rise", "turn", "centre_radius", "width"}, positive4()
	f, err := newContext(names, m, corr, b)
	if err != nil {
		return CurvedRampSlopesUncertainty[T]{}, err
	}
	d := dualInputs(toF64(m[0].Value), toF64(m[1].Value), toF64(m[2].Value), toF64(m[3].Value))
	rise, turn, radius, width := d[0], d[1], d[2], d[3]
	half := width.over(dualC(4, 2))
	clearance := radius.minus(half)
	extra := ""
	if clearance.v <= 2*f.sigma(clearance.g) {
		extra = "width"
	}
	rate := rise.over(turn)
	mk := func(nv T, x dual) (Uncertain[T], error) {
		return fieldCalc(calc[T]{nv, names, m, corr, b, x.g, extra, noSlope, true, nil})
	}
	var r CurvedRampSlopesUncertainty[T]
	if r.Inner, err = mk(nom.Inner, rate.over(radius.minus(half))); err != nil {
		return r, err
	}
	if r.Centre, err = mk(nom.Centre, rate.over(radius)); err != nil {
		return r, err
	}
	if r.Outer, err = mk(nom.Outer, rate.over(radius.plus(half))); err != nil {
		return r, err
	}
	if r.CentreLength, err = mk(nom.CentreLength, radius.times(turn).hypot(rise)); err != nil {
		return r, err
	}
	if e := allUnavailable(r.Inner, r.Centre, r.Outer, r.CentreLength); e != nil {
		return r, e
	}
	return r, nil
}

// CurvedRampSlopesU is NewCurvedRampSlopes with measured inputs.
func CurvedRampSlopesU[T Float](rise, turn, centreRadius, width Measured[T]) (CurvedRampSlopesUncertainty[T], error) {
	return curvedRampCalc([]Measured[T]{rise, turn, centreRadius, width}, nil)
}

// CurvedRampSlopesPropagate is NewCurvedRampSlopes with a correlation matrix.
func CurvedRampSlopesPropagate[T Float](values, stdDev []T, correlation [][]T) (CurvedRampSlopesUncertainty[T], error) {
	m, err := zipMeasured(values, stdDev, 4)
	if err != nil {
		return CurvedRampSlopesUncertainty[T]{}, err
	}
	return curvedRampCalc(m, correlation)
}

func resultantSlopeCalc[T Float](m []Measured[T], corr [][]T) (Uncertain[T], error) {
	nominal, err := ResultantSlope(m[0].Value, m[1].Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	names, b := []string{"running", "cross"}, [][2]float64{{math.Inf(-1), math.Inf(1)}, {math.Inf(-1), math.Inf(1)}}
	f, err := newContext(names, m, corr, b)
	if err != nil {
		return Uncertain[T]{}, err
	}
	d := dualInputs(toF64(m[0].Value), toF64(m[1].Value))
	h := d[0].hypot(d[1])
	spread := math.Hypot(f.std[0], f.std[1])
	if h.v == 0 || (spread > 0 && h.v <= 2*spread) {
		return unavailableErr(nominal, "slope of `running` and `cross` depends on direction at the origin")
	}
	return calc[T]{nominal, names, m, corr, b, h.g, "", noSlope, true, nil}.run()
}

// ResultantSlopeU is ResultantSlope with measured inputs. Exact inputs never reach the origin check.
func ResultantSlopeU[T Float](running, cross Measured[T]) (Uncertain[T], error) {
	if running.StdDev == 0 && cross.StdDev == 0 {
		v, err := ResultantSlope(running.Value, cross.Value)
		if err != nil {
			return Uncertain[T]{}, err
		}
		return Uncertain[T]{Value: v, Gradient: make([]T, 2)}, nil
	}
	return resultantSlopeCalc([]Measured[T]{running, cross}, nil)
}

// ResultantSlopePropagate is ResultantSlope with a correlation matrix.
func ResultantSlopePropagate[T Float](values, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	m, err := zipMeasured(values, stdDev, 2)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return resultantSlopeCalc(m, correlation)
}

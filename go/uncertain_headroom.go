package archgeom

// newContext builds the correlation factor after the standard deviation checks, as the
// shared Rust context does, so that a branch warning can use a spread.
func newContext[T Float](names []string, m []Measured[T], corr [][]T, bounds [][2]float64) (*factorSet, error) {
	in := make([]Input[T], len(m))
	for i := range in {
		in[i] = Input[T]{Name: names[i], Value: m[i], Lo: bounds[i][0], Hi: bounds[i][1]}
		if !isFinite(m[i].StdDev) || m[i].StdDev < 0 {
			return nil, &BadStdDevError{Input: names[i]}
		}
	}
	return newFactor(in, corr)
}

// dependent names the input when the spread of a difference of two inputs reaches zero.
func dependent[T Float](f *factorSet, m []Measured[T], g []float64, name string, left, right int) string {
	spread := 2 * f.sigma(g)
	if spread > 0 && toF64(m[left].Value)-toF64(m[right].Value)+spread >= 0 {
		return name
	}
	return ""
}

func positive4() [][2]float64 { return [][2]float64{nonneg, nonneg, nonneg, nonneg} }

// FlightClearanceUncertainty holds one uncertain output for each field of FlightClearance.
type FlightClearanceUncertainty[T Float] struct{ Vertical, Normal Uncertain[T] }

func flightClearCalc[T Float](m []Measured[T], corr [][]T, strict bool) (FlightClearanceUncertainty[T], error) {
	nom, err := FlightClearHeight(m[0].Value, m[1].Value, m[2].Value, m[3].Value)
	if err != nil {
		return FlightClearanceUncertainty[T]{}, err
	}
	names, b := []string{"total_rise", "total_run", "opening_start", "opening_height"}, positive4()
	f, err := newContext(names, m, corr, b)
	if err != nil {
		return FlightClearanceUncertainty[T]{}, err
	}
	extra := dependent(f, m, []float64{0, -1, 1, 0}, "opening_start", 2, 1)
	d := dualInputs(toF64(m[0].Value), toF64(m[1].Value), toF64(m[2].Value), toF64(m[3].Value))
	r, l, s, h := d[0], d[1], d[2], d[3]
	vertical := h.minus(r.times(s).over(l))
	normal := vertical.times(l).over(r.hypot(l))
	var out FlightClearanceUncertainty[T]
	if out.Vertical, err = fieldCalc(calc[T]{nom.Vertical, names, m, corr, b, vertical.g, extra, noSlope, strict, nil}); err != nil {
		return FlightClearanceUncertainty[T]{}, err
	}
	if out.Normal, err = fieldCalc(calc[T]{nom.Normal, names, m, corr, b, normal.g, extra, noSlope, strict, nil}); err != nil {
		return FlightClearanceUncertainty[T]{}, err
	}
	return out, nil
}

// FlightClearHeightU is FlightClearHeight with measured inputs.
func FlightClearHeightU[T Float](totalRise, totalRun, openingStart, openingHeight Measured[T]) (FlightClearanceUncertainty[T], error) {
	return flightClearCalc([]Measured[T]{totalRise, totalRun, openingStart, openingHeight}, nil, false)
}

// FlightClearHeightPropagate is FlightClearHeight with a correlation matrix.
func FlightClearHeightPropagate[T Float](values, stdDev []T, correlation [][]T) (FlightClearanceUncertainty[T], error) {
	m, err := zipMeasured(values, stdDev, 4)
	if err != nil {
		return FlightClearanceUncertainty[T]{}, err
	}
	return flightClearCalc(m, correlation, true)
}

func winderClearCalc[T Float](m []Measured[T], corr [][]T, strict bool) (Uncertain[T], error) {
	nominal, err := WinderClearHeight(m[0].Value, m[1].Value, m[2].Value, m[3].Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	names, b := []string{"turn", "winder_rise", "opening_angle", "opening_height"}, positive4()
	f, err := newContext(names, m, corr, b)
	if err != nil {
		return Uncertain[T]{}, err
	}
	extra := dependent(f, m, []float64{-1, 0, 1, 0}, "opening_angle", 2, 0)
	d := dualInputs(toF64(m[0].Value), toF64(m[1].Value), toF64(m[2].Value), toF64(m[3].Value))
	t, r, a, h := d[0], d[1], d[2], d[3]
	return calc[T]{nominal, names, m, corr, b, h.minus(r.times(a).over(t)).g, extra, noSlope, strict, nil}.run()
}

// WinderClearHeightU is WinderClearHeight with measured inputs.
func WinderClearHeightU[T Float](turn, winderRise, openingAngle, openingHeight Measured[T]) (Uncertain[T], error) {
	return winderClearCalc([]Measured[T]{turn, winderRise, openingAngle, openingHeight}, nil, false)
}

// WinderClearHeightPropagate is WinderClearHeight with a correlation matrix.
func WinderClearHeightPropagate[T Float](values, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	m, err := zipMeasured(values, stdDev, 4)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return winderClearCalc(m, correlation, true)
}

func headroomStartCalc[T Float](m []Measured[T], corr [][]T, strict bool) (Uncertain[T], error) {
	nominal, err := HeadroomOpeningStart(m[0].Value, m[1].Value, m[2].Value, m[3].Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	names, b := []string{"total_rise", "total_run", "opening_height", "min_clear"}, positive4()
	f, err := newContext(names, m, corr, b)
	if err != nil {
		return Uncertain[T]{}, err
	}
	extra := dependent(f, m, []float64{0, 0, -1, 1}, "min_clear", 3, 2)
	d := dualInputs(toF64(m[0].Value), toF64(m[1].Value), toF64(m[2].Value), toF64(m[3].Value))
	r, l, h, c := d[0], d[1], d[2], d[3]
	return calc[T]{nominal, names, m, corr, b, h.minus(c).times(l).over(r).g, extra, noSlope, strict, nil}.run()
}

// HeadroomOpeningStartU is HeadroomOpeningStart with measured inputs.
func HeadroomOpeningStartU[T Float](totalRise, totalRun, openingHeight, minClear Measured[T]) (Uncertain[T], error) {
	return headroomStartCalc([]Measured[T]{totalRise, totalRun, openingHeight, minClear}, nil, false)
}

// HeadroomOpeningStartPropagate is HeadroomOpeningStart with a correlation matrix.
func HeadroomOpeningStartPropagate[T Float](values, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	m, err := zipMeasured(values, stdDev, 4)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return headroomStartCalc(m, correlation, true)
}

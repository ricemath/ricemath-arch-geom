package archgeom

import "math"

// RampLayoutUncertainty holds one uncertain output for each real field of RampLayout.
// Runs is an integer and never uncertain.
type RampLayoutUncertainty[T Float] struct {
	Runs                                                uint32
	RunRise, RunLength, SlopeLength, TotalLength, Angle Uncertain[T]
}

func rampLayoutCalc[T Float](m []Measured[T], corr [][]T) (RampLayoutUncertainty[T], error) {
	nom, err := NewRampLayout(m[0].Value, m[1].Value, m[2].Value, m[3].Value)
	if err != nil {
		return RampLayoutUncertainty[T]{}, err
	}
	names, b := []string{"total_rise", "max_slope", "max_run_rise", "landing"}, positive4()
	f, err := newContext(names, m, corr, b)
	if err != nil {
		return RampLayoutUncertainty[T]{}, err
	}
	d := dualInputs(toF64(m[0].Value), toF64(m[1].Value), toF64(m[2].Value), toF64(m[3].Value))
	rise, slope, limit, land := d[0], d[1], d[2], d[3]
	q := rise.over(limit)
	spread := 2 * f.sigma(q.g)
	count := func(x float64) float64 { return math.Max(math.Ceil(x), 1) }
	seam := math.Float64bits(count(q.v-spread)) != math.Float64bits(count(q.v+spread))
	n := dualC(4, float64(nom.Runs))
	runRise := rise.over(n)
	runLength := runRise.over(slope)
	slopeLength := runLength.hypot(runRise)
	totalLength := n.times(runLength).plus(n.minus(dualC(4, 1)).times(land))
	pick := func(nv T, x dual) (Uncertain[T], error) {
		if seam {
			return unavailable(nv, "run count changes within two standard deviations of total_rise / max_run_rise"), nil
		}
		return fieldCalc(calc[T]{nv, names, m, corr, b, x.g, "", noSlope, true, nil})
	}
	r := RampLayoutUncertainty[T]{Runs: nom.Runs}
	if r.RunRise, err = pick(nom.RunRise, runRise); err != nil {
		return r, err
	}
	if r.RunLength, err = pick(nom.RunLength, runLength); err != nil {
		return r, err
	}
	if r.SlopeLength, err = pick(nom.SlopeLength, slopeLength); err != nil {
		return r, err
	}
	if r.TotalLength, err = pick(nom.TotalLength, totalLength); err != nil {
		return r, err
	}
	if r.Angle, err = fieldCalc(calc[T]{nom.Angle, names, m, corr, b, slope.atan().g, "", noSlope, true, nil}); err != nil {
		return r, err
	}
	return r, nil
}

// RampLayoutU is NewRampLayout with measured inputs.
func RampLayoutU[T Float](totalRise, maxSlope, maxRunRise, landing Measured[T]) (RampLayoutUncertainty[T], error) {
	return rampLayoutCalc([]Measured[T]{totalRise, maxSlope, maxRunRise, landing}, nil)
}

// RampLayoutPropagate is NewRampLayout with a correlation matrix.
func RampLayoutPropagate[T Float](values, stdDev []T, correlation [][]T) (RampLayoutUncertainty[T], error) {
	m, err := zipMeasured(values, stdDev, 4)
	if err != nil {
		return RampLayoutUncertainty[T]{}, err
	}
	return rampLayoutCalc(m, correlation)
}

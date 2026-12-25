package archgeom

import "math"

const stairSeam = "riser count changes within two standard deviations of total_rise / max_riser"

// riserSeam reports whether the riser count changes within two standard deviations of rise / limit.
func riserSeam(f *factorSet, q dual) bool {
	spread := 2 * f.sigma(q.g)
	count := func(x float64) float64 { return math.Max(math.Ceil(x), 1) }
	return math.Float64bits(count(q.v-spread)) != math.Float64bits(count(q.v+spread))
}

// StairLayoutUncertainty holds one uncertain output for each real field of StairLayout.
// Risers and Treads are integers and never uncertain.
type StairLayoutUncertainty[T Float] struct {
	Risers, Treads                              uint32
	Riser, TotalRun, Angle, NosingLine, StepSum Uncertain[T]
}

func stairLayoutCalc[T Float](m []Measured[T], corr [][]T, strict bool) (StairLayoutUncertainty[T], error) {
	nom, err := NewStairLayout(m[0].Value, m[1].Value, m[2].Value)
	if err != nil {
		return StairLayoutUncertainty[T]{}, err
	}
	names, b := []string{"total_rise", "max_riser", "tread"}, [][2]float64{nonneg, nonneg, nonneg}
	f, err := newContext(names, m, corr, b)
	if err != nil {
		return StairLayoutUncertainty[T]{}, err
	}
	d := dualInputs(toF64(m[0].Value), toF64(m[1].Value), toF64(m[2].Value))
	rise, run := d[0], d[2]
	if riserSeam(f, rise.over(d[1])) {
		return StairLayoutUncertainty[T]{}, &UnavailableError{Reason: stairSeam}
	}
	n := dualC(3, float64(nom.Risers))
	t := n.minus(dualC(3, 1))
	riser := rise.over(n)
	pick := func(nv T, x dual) (Uncertain[T], error) {
		return fieldCalc(calc[T]{nv, names, m, corr, b, x.g, "", noSlope, strict, nil})
	}
	r := StairLayoutUncertainty[T]{Risers: nom.Risers, Treads: nom.Treads}
	if r.Riser, err = pick(nom.Riser, riser); err != nil {
		return r, err
	}
	if r.TotalRun, err = pick(nom.TotalRun, t.times(run)); err != nil {
		return r, err
	}
	if r.Angle, err = pick(nom.Angle, riser.atan2(run)); err != nil {
		return r, err
	}
	if r.NosingLine, err = pick(nom.NosingLine, t.times(riser.hypot(run))); err != nil {
		return r, err
	}
	if r.StepSum, err = pick(nom.StepSum, dualC(3, 2).times(riser).plus(run)); err != nil {
		return r, err
	}
	return r, nil
}

// StairLayoutU is NewStairLayout with measured inputs.
func StairLayoutU[T Float](totalRise, maxRiser, tread Measured[T]) (StairLayoutUncertainty[T], error) {
	return stairLayoutCalc([]Measured[T]{totalRise, maxRiser, tread}, nil, false)
}

// StairLayoutPropagate is NewStairLayout with a correlation matrix.
func StairLayoutPropagate[T Float](values, stdDev []T, correlation [][]T) (StairLayoutUncertainty[T], error) {
	m, err := zipMeasured(values, stdDev, 3)
	if err != nil {
		return StairLayoutUncertainty[T]{}, err
	}
	return stairLayoutCalc(m, correlation, true)
}

// SpiralStairLayoutUncertainty holds one uncertain output for each real field of SpiralStairLayout.
// Risers and Treads are integers and never uncertain.
type SpiralStairLayoutUncertainty[T Float] struct {
	Risers, Treads                                               uint32
	Riser, TreadAngle, WalklineTread, WalklineAngle, RisePerTurn Uncertain[T]
}

func spiralStairCalc[T Float](m []Measured[T], corr [][]T, strict bool) (SpiralStairLayoutUncertainty[T], error) {
	nom, err := NewSpiralStairLayout(m[0].Value, m[1].Value, m[2].Value, m[3].Value)
	if err != nil {
		return SpiralStairLayoutUncertainty[T]{}, err
	}
	names, b := []string{"total_rise", "max_riser", "turn", "walkline_radius"}, positive4()
	f, err := newContext(names, m, corr, b)
	if err != nil {
		return SpiralStairLayoutUncertainty[T]{}, err
	}
	d := dualInputs(toF64(m[0].Value), toF64(m[1].Value), toF64(m[2].Value), toF64(m[3].Value))
	rise, turn, radius := d[0], d[2], d[3]
	if riserSeam(f, rise.over(d[1])) {
		return SpiralStairLayoutUncertainty[T]{}, &UnavailableError{Reason: stairSeam}
	}
	n := dualC(4, float64(nom.Risers))
	riser := rise.over(n)
	treadAngle := turn.over(n.minus(dualC(4, 1)))
	walk := radius.times(treadAngle)
	perTurn := riser.times(dualC(4, 2*math.Pi).over(treadAngle))
	pick := func(nv T, x dual) (Uncertain[T], error) {
		return fieldCalc(calc[T]{nv, names, m, corr, b, x.g, "", noSlope, strict, nil})
	}
	r := SpiralStairLayoutUncertainty[T]{Risers: nom.Risers, Treads: nom.Treads}
	if r.Riser, err = pick(nom.Riser, riser); err != nil {
		return r, err
	}
	if r.TreadAngle, err = pick(nom.TreadAngle, treadAngle); err != nil {
		return r, err
	}
	if r.WalklineTread, err = pick(nom.WalklineTread, walk); err != nil {
		return r, err
	}
	if r.WalklineAngle, err = pick(nom.WalklineAngle, riser.atan2(walk)); err != nil {
		return r, err
	}
	if r.RisePerTurn, err = pick(nom.RisePerTurn, perTurn); err != nil {
		return r, err
	}
	return r, nil
}

// SpiralStairLayoutU is NewSpiralStairLayout with measured inputs.
func SpiralStairLayoutU[T Float](totalRise, maxRiser, turn, walklineRadius Measured[T]) (SpiralStairLayoutUncertainty[T], error) {
	return spiralStairCalc([]Measured[T]{totalRise, maxRiser, turn, walklineRadius}, nil, false)
}

// SpiralStairLayoutPropagate is NewSpiralStairLayout with a correlation matrix.
func SpiralStairLayoutPropagate[T Float](values, stdDev []T, correlation [][]T) (SpiralStairLayoutUncertainty[T], error) {
	m, err := zipMeasured(values, stdDev, 4)
	if err != nil {
		return SpiralStairLayoutUncertainty[T]{}, err
	}
	return spiralStairCalc(m, correlation, true)
}

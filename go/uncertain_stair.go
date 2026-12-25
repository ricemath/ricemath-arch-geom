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

const landingJump = "a riser or flight count changes within two standard deviations"

// LandingLayoutUncertainty holds one uncertain output for each length of StairLandings.
// The counts are integers and never uncertain.
type LandingLayoutUncertainty[T Float] struct {
	Risers, Flights                uint32
	Riser, LandingHeight, TotalRun Uncertain[T]
}

// landingLengths gives the three lengths for n risers and g flights.
func landingLengths(raw []float64, n, g float64) [3]dual {
	d := dualInputs(raw...)
	riser := d[0].over(dualC(5, n))
	height := riser.times(dualC(5, math.Ceil(n/g)))
	run := dualC(5, n-g).times(d[3]).plus(dualC(5, g-1).times(d[4]))
	return [3]dual{riser, height, run}
}

func landingCounts(raw []float64) (n, g float64, ok bool) {
	if !(raw[0] > 0 && raw[1] > 0 && raw[2] > 0) {
		return 0, 0, false
	}
	n = math.Max(math.Ceil(raw[0]/raw[1]), 1)
	g = math.Max(math.Ceil(raw[0]/raw[2]), 1)
	return n, g, g <= n && !nonFinite(n) && !nonFinite(g)
}

func stairLandingsCalc[T Float](m []Measured[T], corr [][]T, strict bool) (LandingLayoutUncertainty[T], error) {
	nom, err := StairLandings(m[0].Value, m[1].Value, m[2].Value, m[3].Value, m[4].Value)
	if err != nil {
		return LandingLayoutUncertainty[T]{}, err
	}
	names := []string{"total_rise", "max_riser", "max_flight_rise", "tread_depth", "landing_depth"}
	b := [][2]float64{nonneg, nonneg, nonneg, nonneg, nonneg}
	f, err := newContext(names, m, corr, b)
	if err != nil {
		return LandingLayoutUncertainty[T]{}, err
	}
	raw, sd := make([]float64, 5), make([]float64, 5)
	var moving []int
	near := ""
	for i := range m {
		raw[i], sd[i] = toF64(m[i].Value), toF64(m[i].StdDev)
		if sd[i] > 0 {
			moving = append(moving, i)
			if near == "" {
				near = names[i]
			}
		}
	}
	unit := landingLengths(raw, float64(nom.Risers), float64(nom.Flights))
	sides := landingSides(raw, sd, moving, float64(nom.Risers), float64(nom.Flights))
	extra := ""
	if len(sides) > 0 {
		extra = near
	}
	make1 := func(k int, value T) (Uncertain[T], error) {
		grad, ok := landingGradient(f, raw, unit[k], k, sides)
		if !ok {
			return unavailable(value, landingJump), nil
		}
		return fieldCalc(calc[T]{value, names, m, corr, b, grad, extra, landingJump, strict, nil})
	}
	r := LandingLayoutUncertainty[T]{Risers: nom.Risers, Flights: nom.Flights}
	if r.Riser, err = make1(0, nom.Riser); err != nil {
		return r, err
	}
	if r.LandingHeight, err = make1(1, nom.LandingHeight); err != nil {
		return r, err
	}
	if r.TotalRun, err = make1(2, nom.TotalRun); err != nil {
		return r, err
	}
	if e := allUnavailable(r.Riser, r.LandingHeight, r.TotalRun); e != nil {
		return r, &UnavailableError{Reason: landingJump}
	}
	return r, nil
}

// StairLandingsU is StairLandings with measured inputs.
func StairLandingsU[T Float](totalRise, maxRiser, maxFlightRise, treadDepth, landingDepth Measured[T]) (LandingLayoutUncertainty[T], error) {
	return stairLandingsCalc([]Measured[T]{totalRise, maxRiser, maxFlightRise, treadDepth, landingDepth}, nil, false)
}

// StairLandingsPropagate is StairLandings with a correlation matrix.
func StairLandingsPropagate[T Float](values, stdDev []T, correlation [][]T) (LandingLayoutUncertainty[T], error) {
	m, err := zipMeasured(values, stdDev, 5)
	if err != nil {
		return LandingLayoutUncertainty[T]{}, err
	}
	return stairLandingsCalc(m, correlation, true)
}

// landingSides lists the other count pairs that a point within two standard deviations gives.
func landingSides(raw, sd []float64, moving []int, pn, pg float64) [][2]float64 {
	var sides [][2]float64
	for c := 0; c < 1<<len(moving); c++ {
		x := append([]float64(nil), raw...)
		for k, i := range moving {
			if (c>>k)&1 == 1 {
				x[i] += 2 * sd[i]
			} else {
				x[i] -= 2 * sd[i]
			}
		}
		n, g, ok := landingCounts(x)
		if !ok || (n == pn && g == pg) {
			continue
		}
		dup := false
		for _, s := range sides {
			dup = dup || (s[0] == n && s[1] == g)
		}
		if !dup {
			sides = append(sides, [2]float64{n, g})
		}
	}
	return sides
}

// landingGradient is the gradient of one length after the seam rule: the side with the largest
// standard deviation, scaled by (u + s) / u at a corner. It is not ok at a jump.
func landingGradient(f *factorSet, raw []float64, unit dual, k int, sides [][2]float64) ([]float64, bool) {
	grad := unit.g
	u, step := f.sigma(grad), 0.0
	for _, s := range sides {
		side := landingLengths(raw, s[0], s[1])[k]
		step = math.Max(step, math.Abs(side.v-unit.v))
		if su := f.sigma(side.g); su > u {
			u, grad = su, side.g
		}
	}
	if len(sides) == 0 {
		return grad, true
	}
	if step > 0.01*u {
		return nil, false
	}
	scale := 1.0
	if u > 0 {
		scale = (u + step) / u
	}
	scaled := make([]float64, len(grad))
	for i := range grad {
		scaled[i] = grad[i] * scale
	}
	return scaled, true
}

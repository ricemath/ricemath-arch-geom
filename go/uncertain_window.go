package archgeom

import "math"

// This file ports the traced window fraction of the Rust crate: each comparison is a numbered
// choice, so one side of a seam can be forced and its full gradient read.

const windowKink = "horizontal_angle has no single slope near 0"

type winTrace struct {
	forced  uint64
	isForce bool
	bits    uint64
	n       uint
}

func (t *winTrace) pick(natural bool) bool {
	chosen := natural
	if t.isForce {
		chosen = (t.forced>>t.n)&1 == 1
	}
	if chosen {
		t.bits |= 1 << t.n
	}
	t.n++
	return chosen
}

func (t *winTrace) min(a, b dual) dual {
	if t.pick(a.v <= b.v) {
		return a
	}
	return b
}

func (t *winTrace) fraction(x dual) dual {
	low := t.pick(x.v <= 0)
	high := t.pick(x.v >= 1)
	switch {
	case low:
		return dualC(len(x.g), 0)
	case high:
		return dualC(len(x.g), 1)
	}
	return x
}

func (t *winTrace) clip(x, limit dual) dual {
	low := t.pick(x.v < 0)
	m := x
	if low {
		m = dualC(len(x.g), 0)
	}
	if t.pick(m.v > limit.v) {
		return limit
	}
	return m
}

// windowIn holds the inputs of the window fraction as derivative numbers.
type windowIn struct{ projection, gap, far, width, height, vertical, horizontal, fin dual }

func windowFraction(t *winTrace, w windowIn) dual {
	n := len(w.gap.g)
	c := func(v float64) dual { return dualC(n, v) }
	p, g, wd, h := w.projection, w.gap, w.width, w.height
	v := w.vertical.sin().over(w.vertical.cos())
	sign := 1.0
	if w.horizontal.v < 0 {
		sign = -1
	}
	tn := w.horizontal.sin().over(w.horizontal.cos()).times(c(sign))
	reach := p.times(v)
	none := t.pick(reach.v <= g.v)
	plateau := t.fraction(reach.minus(g).over(h))
	flat := t.pick(tn.v == 0)
	span := wd.plus(w.far)
	bottom := g.plus(h)
	low := t.min(p, bottom.over(v))
	full := t.clip(span.minus(low.times(tn)), wd)
	end := t.clip(span.minus(g.over(v).times(tn)), wd)
	start := t.clip(wd.minus(w.fin.times(tn)), wd)
	strip := wd.minus(start)
	left := t.pick(start.v <= full.v)
	upperEnd := t.pick(start.v < end.v)
	upper := end
	if upperEnd {
		upper = start
	}
	shaded := func(u dual) dual {
		m := t.min(p, span.minus(u).over(tn))
		return t.fraction(m.times(v).minus(g).over(h))
	}
	sFull := shaded(full)
	sUpper := shaded(upper)
	var integral dual
	switch {
	case none:
		integral = c(0)
	case flat || left:
		integral = plateau.times(start)
	default:
		half := c(0.5)
		integral = plateau.times(full).plus(upper.minus(full).times(sFull.times(half).plus(sUpper.times(half))))
	}
	return t.fraction(integral.plus(strip).over(wd))
}

type windowEval func(t *winTrace, raw []float64) dual

func runOnce(eval windowEval, raw []float64, forced *uint64) (dual, uint64) {
	t := &winTrace{}
	if forced != nil {
		t.forced, t.isForce = *forced, true
	}
	d := eval(t, raw)
	return d, t.bits
}

func usable(d dual) bool {
	if nonFinite(d.v) {
		return false
	}
	for _, g := range d.g {
		if nonFinite(g) {
			return false
		}
	}
	return true
}

// windowCalc is the shared driver: the full gradient of the active side, the corner side at a
// change of choice, and no slope for the horizontal angle at its corner.
func windowCalc[T Float](nominal T, names []string, m []Measured[T], corr [][]T, b [][2]float64, strict bool, hIndex int, eval windowEval) (Uncertain[T], error) {
	f, err := newContext(names, m, corr, b)
	if err != nil {
		return Uncertain[T]{}, err
	}
	n := len(m)
	raw, sd := make([]float64, n), make([]float64, n)
	var moving []int
	for i := range m {
		raw[i], sd[i] = toF64(m[i].Value), toF64(m[i].StdDev)
		if sd[i] > 0 {
			moving = append(moving, i)
		}
	}
	d0, sig0 := runOnce(eval, raw, nil)
	grad := append([]float64(nil), d0.g...)
	best := f.sigma(grad)
	warn := ""
	visit := func(x []float64, who int) {
		dx, sig := runOnce(eval, x, nil)
		if !usable(dx) || sig == sig0 {
			return
		}
		side, _ := runOnce(eval, raw, &sig)
		if !usable(side) {
			return
		}
		if warn == "" {
			warn = names[who]
		}
		if u := f.sigma(side.g); u > best {
			best = u
			grad = append(grad[:0], side.g...)
		}
	}
	probeCorners(raw, sd, moving, visit)
	reason := noSlope
	if windowKinked(eval, raw, sd, hIndex) {
		grad[hIndex] = math.NaN()
		reason = windowKink
	}
	return calc[T]{nominal, names, m, corr, b, grad, warn, reason, strict, nil}.run()
}

func finiteOverhangShadeCalc[T Float](m []Measured[T], corr [][]T, strict bool) (Uncertain[T], error) {
	nominal, err := FiniteOverhangShade(&FiniteOverhang[T]{Projection: m[0].Value, Gap: m[1].Value, Left: m[2].Value, Right: m[3].Value}, m[4].Value, m[5].Value, m[6].Value, m[7].Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	names := []string{"projection", "gap", "left", "right", "width", "height", "vertical_angle", "horizontal_angle"}
	b := [][2]float64{nonneg, nonneg, nonneg, nonneg, nonneg, nonneg, {0, math.Pi / 2}, {-math.Pi / 2, math.Pi / 2}}
	eval := func(t *winTrace, raw []float64) dual {
		d := dualInputs(raw...)
		far := d[2]
		if raw[7] > 0 {
			far = d[3]
		}
		return windowFraction(t, windowIn{d[0], d[1], far, d[4], d[5], d[6], d[7], dualC(8, 0)})
	}
	return windowCalc(nominal, names, m, corr, b, strict, 7, eval)
}

// FiniteOverhangShadeU is FiniteOverhangShade with measured inputs: the plate fields
// projection, gap, left and right first.
func FiniteOverhangShadeU[T Float](projection, gap, left, right, width, height, verticalAngle, horizontalAngle Measured[T]) (Uncertain[T], error) {
	return finiteOverhangShadeCalc([]Measured[T]{projection, gap, left, right, width, height, verticalAngle, horizontalAngle}, nil, false)
}

// FiniteOverhangShadePropagate is FiniteOverhangShade with a correlation matrix.
func FiniteOverhangShadePropagate[T Float](values, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	m, err := zipMeasured(values, stdDev, 8)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return finiteOverhangShadeCalc(m, correlation, true)
}

func overhangFinsShadeCalc[T Float](m []Measured[T], corr [][]T, strict bool) (Uncertain[T], error) {
	nominal, err := OverhangFinsShade(&FiniteOverhang[T]{Projection: m[0].Value, Gap: m[1].Value, Left: m[2].Value, Right: m[3].Value}, m[4].Value, m[5].Value, m[6].Value, m[7].Value, m[8].Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	names := []string{"projection", "gap", "left", "right", "fin_projection", "width", "height", "vertical_angle", "horizontal_angle"}
	b := [][2]float64{nonneg, nonneg, nonneg, nonneg, nonneg, nonneg, nonneg, {0, math.Pi / 2}, {-math.Pi / 2, math.Pi / 2}}
	eval := func(t *winTrace, raw []float64) dual {
		d := dualInputs(raw...)
		far := d[2]
		if raw[8] > 0 {
			far = d[3]
		}
		return windowFraction(t, windowIn{d[0], d[1], far, d[5], d[6], d[7], d[8], d[4]})
	}
	return windowCalc(nominal, names, m, corr, b, strict, 8, eval)
}

// OverhangFinsShadeU is OverhangFinsShade with measured inputs: the plate fields
// projection, gap, left and right first.
func OverhangFinsShadeU[T Float](projection, gap, left, right, finProjection, width, height, verticalAngle, horizontalAngle Measured[T]) (Uncertain[T], error) {
	return overhangFinsShadeCalc([]Measured[T]{projection, gap, left, right, finProjection, width, height, verticalAngle, horizontalAngle}, nil, false)
}

// OverhangFinsShadePropagate is OverhangFinsShade with a correlation matrix.
func OverhangFinsShadePropagate[T Float](values, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	m, err := zipMeasured(values, stdDev, 9)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return overhangFinsShadeCalc(m, correlation, true)
}

// probeCorners calls visit with the points at plus or minus two standard deviations of the
// moving inputs (all combinations when there are at most 10 of them, and each axis alone).
func probeCorners(raw, sd []float64, moving []int, visit func(x []float64, who int)) {
	first := 0
	if len(moving) > 0 {
		first = moving[0]
	}
	if len(moving) <= 10 {
		for c := 0; c < 1<<len(moving); c++ {
			x := append([]float64(nil), raw...)
			for k, i := range moving {
				step := 2 * sd[i]
				if (c>>k)&1 == 1 {
					x[i] += step
				} else {
					x[i] -= step
				}
			}
			visit(x, first)
		}
	}
	for _, i := range moving {
		for _, s := range []float64{-2, 2} {
			x := append([]float64(nil), raw...)
			x[i] += s * sd[i]
			visit(x, i)
		}
	}
}

// windowKinked is true when the slope for the horizontal angle depends on the direction.
func windowKinked(eval windowEval, raw, sd []float64, hIndex int) bool {
	h := raw[hIndex]
	if !(h == 0 || (sd[hIndex] > 0 && math.Abs(h) <= 2*sd[hIndex])) {
		return false
	}
	slope := func(shift float64) float64 {
		x := append([]float64(nil), raw...)
		x[hIndex] = shift
		d, _ := runOnce(eval, x, nil)
		return d.g[hIndex]
	}
	a, c := slope(1e-9), slope(-1e-9)
	return math.Abs(a-c) > 1e-9*(1+math.Abs(a)+math.Abs(c))
}

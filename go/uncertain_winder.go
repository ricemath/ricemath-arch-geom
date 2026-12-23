package archgeom

import "math"

// WinderTreadUncertainty holds one uncertain output for each field of WinderTread.
type WinderTreadUncertainty[T Float] struct{ NarrowWidth, WalklineWidth, WideWidth, Area Uncertain[T] }

func winderTreadCalc[T Float](m []Measured[T], corr [][]T, strict bool) (WinderTreadUncertainty[T], error) {
	nom, err := NewWinderTread(m[0].Value, m[1].Value, m[2].Value, m[3].Value)
	if err != nil {
		return WinderTreadUncertainty[T]{}, err
	}
	names := []string{"angle", "inner_distance", "stair_width", "walkline_distance"}
	bounds := [][2]float64{{0, math.Pi}, nonneg, nonneg, nonneg}
	in := make([]Input[T], 4)
	for i := range in {
		in[i] = Input[T]{Name: names[i], Value: m[i], Lo: bounds[i][0], Hi: bounds[i][1]}
		if !isFinite(m[i].StdDev) || m[i].StdDev < 0 {
			return WinderTreadUncertainty[T]{}, &BadStdDevError{Input: names[i]}
		}
	}
	f, err := newFactor(in, corr)
	if err != nil {
		return WinderTreadUncertainty[T]{}, err
	}
	a, d, w, k := toF64(m[0].Value), toF64(m[1].Value), toF64(m[2].Value), toF64(m[3].Value)
	t := math.Tan(a / 2)
	dt := midpoint(1, t*t)
	// The walking line cannot pass the wide end: compare with the spread of walkline - width.
	spread := 2 * f.sigma([]float64{0, 0, -1, 1})
	extra := ""
	if spread > 0 && k-w+spread >= 0 {
		extra = "walkline_distance"
	}
	mk := func(nv T, g []float64) (Uncertain[T], error) {
		return fieldCalc(calc[T]{nv, names, m, corr, bounds, g, extra, noSlope, strict, nil})
	}
	var r WinderTreadUncertainty[T]
	if r.NarrowWidth, err = mk(nom.NarrowWidth, []float64{2 * d * dt, 2 * t, 0, 0}); err != nil {
		return WinderTreadUncertainty[T]{}, err
	}
	if r.WalklineWidth, err = mk(nom.WalklineWidth, []float64{2 * (d + k) * dt, 2 * t, 0, 2 * t}); err != nil {
		return WinderTreadUncertainty[T]{}, err
	}
	if r.WideWidth, err = mk(nom.WideWidth, []float64{2 * (d + w) * dt, 2 * t, 2 * t, 0}); err != nil {
		return WinderTreadUncertainty[T]{}, err
	}
	if r.Area, err = mk(nom.Area, []float64{dt * w * (2*d + w), 2 * t * w, t * (2*d + 2*w), 0}); err != nil {
		return WinderTreadUncertainty[T]{}, err
	}
	return r, nil
}

// WinderTreadU is NewWinderTread with measured inputs.
func WinderTreadU[T Float](angle, innerDistance, stairWidth, walklineDistance Measured[T]) (WinderTreadUncertainty[T], error) {
	return winderTreadCalc([]Measured[T]{angle, innerDistance, stairWidth, walklineDistance}, nil, false)
}

// WinderTreadPropagate is NewWinderTread with a correlation matrix.
func WinderTreadPropagate[T Float](values, stdDev []T, correlation [][]T) (WinderTreadUncertainty[T], error) {
	m, err := zipMeasured(values, stdDev, 4)
	if err != nil {
		return WinderTreadUncertainty[T]{}, err
	}
	return winderTreadCalc(m, correlation, true)
}

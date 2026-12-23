package archgeom

import "math"

func pitchAngleCalc[T Float](m []Measured[T], corr [][]T, strict bool) (Uncertain[T], error) {
	nominal, err := PitchAngle(m[0].Value, m[1].Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	rise, run := toF64(m[0].Value), toF64(m[1].Value)
	scale := math.Max(rise, run)
	norm := (rise/scale)*(rise/scale) + (run/scale)*(run/scale)
	return calc[T]{
		nominal,
		[]string{"rise", "run"},
		m, corr,
		[][2]float64{nonneg, nonneg},
		[]float64{run / scale / norm / scale, -rise / scale / norm / scale},
		"", noSlope, strict, nil,
	}.run()
}

// PitchAngleU is PitchAngle with measured inputs.
func PitchAngleU[T Float](rise, run Measured[T]) (Uncertain[T], error) {
	return pitchAngleCalc([]Measured[T]{rise, run}, nil, false)
}

// PitchAnglePropagate is PitchAngle with a correlation matrix (nil means independent).
func PitchAnglePropagate[T Float](values, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	m, err := zipMeasured(values, stdDev, 2)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return pitchAngleCalc(m, correlation, true)
}

func pitchFromAngleCalc[T Float](m []Measured[T], corr [][]T, strict bool) (Uncertain[T], error) {
	nominal, err := PitchFromAngle(m[0].Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	a := toF64(m[0].Value)
	return calc[T]{
		nominal,
		[]string{"angle"},
		m, corr,
		[][2]float64{{0, math.Pi / 2}},
		[]float64{1 / (math.Cos(a) * math.Cos(a))},
		"", noSlope, strict, nil,
	}.run()
}

// PitchFromAngleU is PitchFromAngle with a measured input.
func PitchFromAngleU[T Float](angle Measured[T]) (Uncertain[T], error) {
	return pitchFromAngleCalc([]Measured[T]{angle}, nil, false)
}

// PitchFromAnglePropagate is PitchFromAngle with a correlation matrix.
func PitchFromAnglePropagate[T Float](values, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	m, err := zipMeasured(values, stdDev, 1)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return pitchFromAngleCalc(m, correlation, true)
}

func slopeFactorCalc[T Float](m []Measured[T], corr [][]T, strict bool) (Uncertain[T], error) {
	nominal, err := SlopeFactor(m[0].Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	p := toF64(m[0].Value)
	return calc[T]{
		nominal,
		[]string{"pitch"},
		m, corr,
		[][2]float64{nonneg},
		[]float64{p / math.Hypot(1, p)},
		"", noSlope, strict, nil,
	}.run()
}

// SlopeFactorU is SlopeFactor with a measured input.
func SlopeFactorU[T Float](pitch Measured[T]) (Uncertain[T], error) {
	return slopeFactorCalc([]Measured[T]{pitch}, nil, false)
}

// SlopeFactorPropagate is SlopeFactor with a correlation matrix.
func SlopeFactorPropagate[T Float](values, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	m, err := zipMeasured(values, stdDev, 1)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return slopeFactorCalc(m, correlation, true)
}

func rafterLengthCalc[T Float](m []Measured[T], corr [][]T, strict bool) (Uncertain[T], error) {
	nominal, err := RafterLength(m[0].Value, m[1].Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	run, p := toF64(m[0].Value), toF64(m[1].Value)
	return calc[T]{
		nominal,
		[]string{"run", "pitch"},
		m, corr,
		[][2]float64{nonneg, nonneg},
		[]float64{math.Hypot(1, p), run * (p / math.Hypot(1, p))},
		"", noSlope, strict, nil,
	}.run()
}

// RafterLengthU is RafterLength with measured inputs.
func RafterLengthU[T Float](run, pitch Measured[T]) (Uncertain[T], error) {
	return rafterLengthCalc([]Measured[T]{run, pitch}, nil, false)
}

// RafterLengthPropagate is RafterLength with a correlation matrix.
func RafterLengthPropagate[T Float](values, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	m, err := zipMeasured(values, stdDev, 2)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return rafterLengthCalc(m, correlation, true)
}

func prismoidalCalc[T Float](m []Measured[T], corr [][]T, strict bool) (Uncertain[T], error) {
	nominal, err := PrismoidalVolume(m[0].Value, m[1].Value, m[2].Value, m[3].Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	a1, am, a2, l := toF64(m[0].Value), toF64(m[1].Value), toF64(m[2].Value), toF64(m[3].Value)
	return calc[T]{
		nominal,
		[]string{"a1", "am", "a2", "length"},
		m, corr,
		[][2]float64{nonneg, nonneg, nonneg, nonneg},
		[]float64{l / 6, 4 * l / 6, l / 6, (a1 + 4*am + a2) / 6},
		"", noSlope, strict, nil,
	}.run()
}

// PrismoidalVolumeU is PrismoidalVolume with measured inputs.
func PrismoidalVolumeU[T Float](a1, am, a2, length Measured[T]) (Uncertain[T], error) {
	return prismoidalCalc([]Measured[T]{a1, am, a2, length}, nil, false)
}

// PrismoidalVolumePropagate is PrismoidalVolume with a correlation matrix.
func PrismoidalVolumePropagate[T Float](values, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	m, err := zipMeasured(values, stdDev, 4)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return prismoidalCalc(m, correlation, true)
}

func averageEndAreaCalc[T Float](m []Measured[T], corr [][]T, strict bool) (Uncertain[T], error) {
	nominal, err := AverageEndAreaVolume(m[0].Value, m[1].Value, m[2].Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	a1, a2, l := toF64(m[0].Value), toF64(m[1].Value), toF64(m[2].Value)
	return calc[T]{
		nominal,
		[]string{"a1", "a2", "length"},
		m, corr,
		[][2]float64{nonneg, nonneg, nonneg},
		[]float64{l / 2, l / 2, midpoint(a1, a2)},
		"", noSlope, strict, nil,
	}.run()
}

// AverageEndAreaVolumeU is AverageEndAreaVolume with measured inputs.
func AverageEndAreaVolumeU[T Float](a1, a2, length Measured[T]) (Uncertain[T], error) {
	return averageEndAreaCalc([]Measured[T]{a1, a2, length}, nil, false)
}

// AverageEndAreaVolumePropagate is AverageEndAreaVolume with a correlation matrix.
func AverageEndAreaVolumePropagate[T Float](values, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	m, err := zipMeasured(values, stdDev, 3)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return averageEndAreaCalc(m, correlation, true)
}

func frustumCalc[T Float](m []Measured[T], corr [][]T, strict bool) (Uncertain[T], error) {
	nominal, err := FrustumVolume(m[0].Value, m[1].Value, m[2].Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	a1, a2, h := toF64(m[0].Value), toF64(m[1].Value), toF64(m[2].Value)
	return calc[T]{
		nominal,
		[]string{"a1", "a2", "height"},
		m, corr,
		[][2]float64{nonneg, nonneg, nonneg},
		[]float64{
			(1 + math.Sqrt(a2)/(2*math.Sqrt(a1))) * h / 3, (1 + math.Sqrt(a1)/(2*math.Sqrt(a2))) * h / 3,
			(a1 + a2 + math.Sqrt(a1)*math.Sqrt(a2)) / 3,
		},
		"", noSlope, strict, nil,
	}.run()
}

// FrustumVolumeU is FrustumVolume with measured inputs.
func FrustumVolumeU[T Float](a1, a2, height Measured[T]) (Uncertain[T], error) {
	return frustumCalc([]Measured[T]{a1, a2, height}, nil, false)
}

// FrustumVolumePropagate is FrustumVolume with a correlation matrix.
func FrustumVolumePropagate[T Float](values, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	m, err := zipMeasured(values, stdDev, 3)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return frustumCalc(m, correlation, true)
}

func coneFrustumCalc[T Float](m []Measured[T], corr [][]T, strict bool) (Uncertain[T], error) {
	nominal, err := ConeFrustumVolume(m[0].Value, m[1].Value, m[2].Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	r1, r2, h := toF64(m[0].Value), toF64(m[1].Value), toF64(m[2].Value)
	pi := math.Pi
	return calc[T]{
		nominal,
		[]string{"r1", "r2", "height"},
		m, corr,
		[][2]float64{nonneg, nonneg, nonneg},
		[]float64{(2*r1 + r2) * h / 3 * pi, (r1 + 2*r2) * h / 3 * pi, (r1*r1 + r1*r2 + r2*r2) / 3 * pi},
		"", noSlope, strict, nil,
	}.run()
}

// ConeFrustumVolumeU is ConeFrustumVolume with measured inputs.
func ConeFrustumVolumeU[T Float](r1, r2, height Measured[T]) (Uncertain[T], error) {
	return coneFrustumCalc([]Measured[T]{r1, r2, height}, nil, false)
}

// ConeFrustumVolumePropagate is ConeFrustumVolume with a correlation matrix.
func ConeFrustumVolumePropagate[T Float](values, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	m, err := zipMeasured(values, stdDev, 3)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return coneFrustumCalc(m, correlation, true)
}

func sphericalCapCalc[T Float](m []Measured[T], corr [][]T, strict bool) (Uncertain[T], error) {
	nominal, err := SphericalCapVolume(m[0].Value, m[1].Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	r, h := toF64(m[0].Value), toF64(m[1].Value)
	spread := 2 * math.Hypot(toF64(m[0].StdDev)*-2, toF64(m[1].StdDev))
	extra := ""
	if spread > 0 && h+spread >= 2*r {
		extra = "height"
	}
	return calc[T]{
		nominal,
		[]string{"radius", "height"},
		m, corr,
		[][2]float64{nonneg, nonneg},
		[]float64{math.Pi * h * h, math.Pi * h * (2*r - h)},
		extra, noSlope, strict, nil,
	}.run()
}

// SphericalCapVolumeU is SphericalCapVolume with measured inputs.
func SphericalCapVolumeU[T Float](radius, height Measured[T]) (Uncertain[T], error) {
	return sphericalCapCalc([]Measured[T]{radius, height}, nil, false)
}

// SphericalCapVolumePropagate is SphericalCapVolume with a correlation matrix.
func SphericalCapVolumePropagate[T Float](values, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	m, err := zipMeasured(values, stdDev, 2)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return sphericalCapCalc(m, correlation, true)
}

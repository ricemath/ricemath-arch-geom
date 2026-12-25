package archgeom

import "math"

const sunSeam = "azimuth difference wraps within two standard deviations"
const sunFlat = "vertical angle has no single slope where altitude and the horizontal cosine are both near 0"

// ShadowAnglesUncertainty holds one uncertain output for each angle of ShadowAngles.
// Facing is exact and never uncertain.
type ShadowAnglesUncertainty[T Float] struct {
	Horizontal, Vertical Uncertain[T]
	Facing               bool
}

func shadowAnglesCalc[T Float](m []Measured[T], corr [][]T, strict bool) (ShadowAnglesUncertainty[T], error) {
	nom, err := NewShadowAngles(m[0].Value, m[1].Value, m[2].Value)
	if err != nil {
		return ShadowAnglesUncertainty[T]{}, err
	}
	names := []string{"altitude", "azimuth", "wall_azimuth"}
	b := [][2]float64{{-math.Pi / 2, math.Pi / 2}, {-2 * math.Pi, 2 * math.Pi}, {-2 * math.Pi, 2 * math.Pi}}
	f, err := newContext(names, m, corr, b)
	if err != nil {
		return ShadowAnglesUncertainty[T]{}, err
	}
	d := dualInputs(toF64(m[0].Value), toF64(m[1].Value), toF64(m[2].Value))
	alt, az, wall := d[0], d[1], d[2]
	raw := az.minus(wall)
	wrap := (math.Round((raw.v/math.Pi-1)/2)*2 + 1) * math.Pi
	out := ShadowAnglesUncertainty[T]{Facing: nom.Facing}
	if s := f.sigma(raw.g); s > 0 && math.Abs(raw.v-wrap) <= 2*s {
		out.Horizontal = unavailable(nom.Horizontal, sunSeam)
	} else if out.Horizontal, err = fieldCalc(calc[T]{nom.Horizontal, names, m, corr, b, raw.g, "", noSlope, strict, nil}); err != nil {
		return ShadowAnglesUncertainty[T]{}, err
	}
	y := alt.sin()
	x := alt.cos().times(raw.cos())
	spread := math.Hypot(f.sigma(y.g), f.sigma(x.g))
	if reach := math.Hypot(y.v, x.v); reach == 0 || (spread > 0 && reach <= 2*spread) {
		out.Vertical = unavailable(nom.Vertical, sunFlat)
	} else if out.Vertical, err = fieldCalc(calc[T]{nom.Vertical, names, m, corr, b, y.atan2(x).g, "", noSlope, strict, nil}); err != nil {
		return ShadowAnglesUncertainty[T]{}, err
	}
	if e := allUnavailable(out.Horizontal, out.Vertical); e != nil {
		return ShadowAnglesUncertainty[T]{}, e
	}
	return out, nil
}

// ShadowAnglesU is NewShadowAngles with measured inputs.
func ShadowAnglesU[T Float](altitude, azimuth, wallAzimuth Measured[T]) (ShadowAnglesUncertainty[T], error) {
	return shadowAnglesCalc([]Measured[T]{altitude, azimuth, wallAzimuth}, nil, false)
}

// ShadowAnglesPropagate is NewShadowAngles with a correlation matrix.
func ShadowAnglesPropagate[T Float](values, stdDev []T, correlation [][]T) (ShadowAnglesUncertainty[T], error) {
	m, err := zipMeasured(values, stdDev, 3)
	if err != nil {
		return ShadowAnglesUncertainty[T]{}, err
	}
	return shadowAnglesCalc(m, correlation, true)
}

// fractionGradient keeps the slope of a clamped fraction v and returns the extra warning name.
func fractionGradient(f *factorSet, v dual) ([]float64, string) {
	spread := 2 * f.sigma(v.g)
	low, high := v.v-spread, v.v+spread
	near := spread > 0 && ((low <= 0 && high >= 0) || (low <= 1 && high >= 1))
	g := make([]float64, len(v.g))
	if (v.v >= 0 && v.v <= 1) || near {
		copy(g, v.g)
	}
	if near {
		return g, "projection"
	}
	return g, ""
}

func overhangShadeCalc[T Float](m []Measured[T], corr [][]T, strict bool) (Uncertain[T], error) {
	nominal, err := OverhangShade(m[0].Value, m[1].Value, m[2].Value, m[3].Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	names := []string{"projection", "gap", "height", "vertical_angle"}
	b := [][2]float64{nonneg, nonneg, nonneg, {0, math.Pi / 2}}
	f, err := newContext(names, m, corr, b)
	if err != nil {
		return Uncertain[T]{}, err
	}
	d := dualInputs(toF64(m[0].Value), toF64(m[1].Value), toF64(m[2].Value), toF64(m[3].Value))
	v := d[0].times(d[3].sin().over(d[3].cos())).minus(d[1]).over(d[2])
	g, extra := fractionGradient(f, v)
	return calc[T]{nominal, names, m, corr, b, g, extra, noSlope, strict, nil}.run()
}

// OverhangShadeU is OverhangShade with measured inputs.
func OverhangShadeU[T Float](projection, gap, height, verticalAngle Measured[T]) (Uncertain[T], error) {
	return overhangShadeCalc([]Measured[T]{projection, gap, height, verticalAngle}, nil, false)
}

// OverhangShadePropagate is OverhangShade with a correlation matrix.
func OverhangShadePropagate[T Float](values, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	m, err := zipMeasured(values, stdDev, 4)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return overhangShadeCalc(m, correlation, true)
}

func overhangProjectionCalc[T Float](m []Measured[T], corr [][]T, strict bool) (Uncertain[T], error) {
	nominal, err := OverhangProjection(m[0].Value, m[1].Value, m[2].Value, m[3].Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	names := []string{"gap", "height", "vertical_angle", "fraction"}
	b := [][2]float64{nonneg, nonneg, {0, math.Pi / 2}, {0, 1}}
	d := dualInputs(toF64(m[0].Value), toF64(m[1].Value), toF64(m[2].Value), toF64(m[3].Value))
	out := d[0].plus(d[3].times(d[1])).times(d[2].cos().over(d[2].sin()))
	return calc[T]{nominal, names, m, corr, b, out.g, "", noSlope, strict, nil}.run()
}

// OverhangProjectionU is OverhangProjection with measured inputs.
func OverhangProjectionU[T Float](gap, height, verticalAngle, fraction Measured[T]) (Uncertain[T], error) {
	return overhangProjectionCalc([]Measured[T]{gap, height, verticalAngle, fraction}, nil, false)
}

// OverhangProjectionPropagate is OverhangProjection with a correlation matrix.
func OverhangProjectionPropagate[T Float](values, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	m, err := zipMeasured(values, stdDev, 4)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return overhangProjectionCalc(m, correlation, true)
}

func finShadeCalc[T Float](m []Measured[T], corr [][]T, strict bool) (Uncertain[T], error) {
	nominal, err := FinShade(m[0].Value, m[1].Value, m[2].Value, m[3].Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	names := []string{"projection", "gap", "width", "horizontal_angle"}
	b := [][2]float64{nonneg, nonneg, nonneg, {-math.Pi / 2, math.Pi / 2}}
	f, err := newContext(names, m, corr, b)
	if err != nil {
		return Uncertain[T]{}, err
	}
	raw := []float64{toF64(m[0].Value), toF64(m[1].Value), toF64(m[2].Value), toF64(m[3].Value)}
	d := dualInputs(raw...)
	sign := 1.0
	if raw[3] < 0 {
		sign = -1
	}
	absTan := d[3].sin().over(d[3].cos()).times(dualC(4, sign))
	v := d[0].times(absTan).minus(d[1]).over(d[2])
	g, extra := fractionGradient(f, v)
	// |tan| has a corner at 0: where the output is not flat there, the slope depends on the direction.
	sigmaH := toF64(m[3].StdDev)
	reach := raw[0] * math.Tan(math.Abs(raw[3])+2*sigmaH)
	if (raw[3] == 0 && raw[1] == 0) || (sigmaH > 0 && math.Abs(raw[3]) <= 2*sigmaH && raw[1] < reach) {
		g[3] = math.NaN()
	}
	return calc[T]{nominal, names, m, corr, b, g, extra, "horizontal_angle has no single slope near 0", strict, nil}.run()
}

// FinShadeU is FinShade with measured inputs.
func FinShadeU[T Float](projection, gap, width, horizontalAngle Measured[T]) (Uncertain[T], error) {
	return finShadeCalc([]Measured[T]{projection, gap, width, horizontalAngle}, nil, false)
}

// FinShadePropagate is FinShade with a correlation matrix.
func FinShadePropagate[T Float](values, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	m, err := zipMeasured(values, stdDev, 4)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return finShadeCalc(m, correlation, true)
}

func truncatedPrismCalc[T Float](m []Measured[T], corr [][]T, strict bool) (Uncertain[T], error) {
	nominal, err := TruncatedPrismVolume([3][2]T{{m[0].Value, m[1].Value}, {m[2].Value, m[3].Value}, {m[4].Value, m[5].Value}}, [3]T{m[6].Value, m[7].Value, m[8].Value})
	if err != nil {
		return Uncertain[T]{}, err
	}
	names := []string{"x1", "y1", "x2", "y2", "x3", "y3", "h1", "h2", "h3"}
	b := make([][2]float64, 9)
	for i := range b {
		b[i] = [2]float64{math.Inf(-1), math.Inf(1)}
	}
	r := make([]float64, 9)
	for i := range r {
		r[i] = toF64(m[i].Value)
	}
	det := (r[2]-r[0])*(r[5]-r[1]) - (r[4]-r[0])*(r[3]-r[1])
	sign := 1.0
	if det < 0 {
		sign = -1
	}
	k := sign * (r[6] + r[7] + r[8]) / 6
	wh := math.Abs(det) / 6
	g := []float64{k * (r[3] - r[5]), k * (r[4] - r[2]), k * (r[5] - r[1]), k * (r[0] - r[4]), k * (r[1] - r[3]), k * (r[2] - r[0]), wh, wh, wh}
	return calc[T]{nominal, names, m, corr, b, g, "", noSlope, strict, nil}.run()
}

// TruncatedPrismVolumeU is TruncatedPrismVolume with measured inputs: the corner
// coordinates x1, y1, x2, y2, x3, y3, then the heights h1, h2, h3.
func TruncatedPrismVolumeU[T Float](x1, y1, x2, y2, x3, y3, h1, h2, h3 Measured[T]) (Uncertain[T], error) {
	return truncatedPrismCalc([]Measured[T]{x1, y1, x2, y2, x3, y3, h1, h2, h3}, nil, false)
}

// TruncatedPrismVolumePropagate is TruncatedPrismVolume with a correlation matrix.
func TruncatedPrismVolumePropagate[T Float](values, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	m, err := zipMeasured(values, stdDev, 9)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return truncatedPrismCalc(m, correlation, true)
}

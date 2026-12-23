package archgeom

import "math"

const noSlope = "input has no finite single slope here"

var nonneg = [2]float64{0, math.Inf(1)}

// zipMeasured pairs values with standard deviations for the Propagate forms.
func zipMeasured[T Float](values, std []T, n int) ([]Measured[T], error) {
	if len(values) != n || len(std) != n {
		return nil, &InvalidInputError{Name: "values", Reason: "needs one value and one standard deviation for each input"}
	}
	m := make([]Measured[T], n)
	for i := range m {
		m[i] = Measured[T]{Value: values[i], StdDev: std[i]}
	}
	return m, nil
}

// midpoint is the overflow-safe mean of two numbers.
func midpoint(a, b float64) float64 {
	if math.Abs(a) < math.MaxFloat64/2 && math.Abs(b) < math.MaxFloat64/2 {
		return (a + b) / 2
	}
	return a/2 + b/2
}

// calc is the shared tail of every one-output U and Propagate form.
type calc[T Float] struct {
	nominal T
	names   []string
	m       []Measured[T]
	corr    [][]T
	bounds  [][2]float64
	grad    []float64
	extra   string
	reason  string
	strict  bool
	seams   []Seam[T]
}

func (c calc[T]) run() (Uncertain[T], error) {
	n := len(c.m)
	g := make([]T, n)
	in := make([]Input[T], n)
	for i := range in {
		in[i] = Input[T]{Name: c.names[i], Value: c.m[i], Lo: c.bounds[i][0], Hi: c.bounds[i][1]}
		gv := c.grad[i]
		if nonFinite(gv) {
			if c.strict {
				return unavailableErr[T](c.nominal, "input has no finite single derivative")
			}
			if c.m[i].StdDev != 0 && isFinite(c.m[i].StdDev) {
				return unavailableErr[T](c.nominal, c.reason)
			}
			gv = 0
		}
		g[i] = fromF64[T](gv)
	}
	u, err := Propagate(Request[T]{Nominal: c.nominal, Inputs: in, Gradient: g, Correlation: c.corr, Seams: c.seams})
	if err != nil {
		return u, err
	}
	if u.Warning == nil && c.extra != "" {
		u.Warning = &Warning{Kind: NearLimit, Input: c.extra}
	}
	return u, nil
}

func unavailableErr[T Float](value T, reason string) (Uncertain[T], error) {
	u := unavailable(value, reason)
	return u, u.Err
}

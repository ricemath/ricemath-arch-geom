package archgeom

import (
	"errors"
	"fmt"
	"math"
)

// Measured is a nominal number and its nonnegative standard deviation, in the same units.
type Measured[T Float] struct {
	Value  T
	StdDev T
}

// NewMeasured checks the standard deviation; the receiving calculation checks the nominal value.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	if !isFinite(stdDev) || stdDev < 0 {
		return Measured[T]{}, &BadStdDevError{}
	}
	return Measured[T]{Value: value, StdDev: stdDev}, nil
}

// Exact builds a number with zero standard deviation.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// WarningKind classifies a condition that does not prevent returning a result.
type WarningKind int

// NearLimit means an input interval of two standard deviations reaches a limit or a seam.
const NearLimit WarningKind = iota + 1

// Warning identifies the input or branch quantity responsible for a warning.
type Warning struct {
	Kind  WarningKind
	Input string
}

// String shows the kind and the input name.
func (w Warning) String() string { return "near_limit: " + w.Input }

// ErrBadStdDev identifies a negative, infinite or NaN standard deviation.
var ErrBadStdDev = errors.New("std_dev is negative, infinite or NaN")

// ErrBadCorrelation identifies an invalid correlation matrix.
var ErrBadCorrelation = errors.New("invalid correlation matrix")

// ErrUnavailable identifies an output without a meaningful first-order uncertainty.
var ErrUnavailable = errors.New("unavailable")

// BadStdDevError names the input whose std_dev is invalid; Input is empty for a constructor.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// Is matches ErrBadStdDev.
func (e *BadStdDevError) Is(target error) bool { return target == ErrBadStdDev }

// BadCorrelationError explains the failed matrix property.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is matches ErrBadCorrelation.
func (e *BadCorrelationError) Is(target error) bool { return target == ErrBadCorrelation }

// UnavailableError names the input or seam that prevents propagation.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Is matches ErrUnavailable.
func (e *UnavailableError) Is(target error) bool { return target == ErrUnavailable }

// Uncertain is a nominal output, its standard deviation and its complete gradient.
// When Err is not nil, StdDev is NaN and the output is unavailable.
type Uncertain[T Float] struct {
	Value    T
	StdDev   T
	Gradient []T
	Warning  *Warning
	Err      error
}

// String shows the value, the deviation and a warning.
func (u Uncertain[T]) String() string {
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Err != nil {
		return s + " (" + u.Err.Error() + ")"
	}
	if u.Warning != nil {
		s += " (warning: " + u.Warning.String() + ")"
	}
	return s
}

// Input is one measured input with its name and the nominal range [Lo, Hi].
// Use -Inf and +Inf for a missing limit.
type Input[T Float] struct {
	Name   string
	Value  Measured[T]
	Lo, Hi float64
}

// Seam is a branch boundary of the function. Distance is the distance from the
// branch-deciding quantity to the seam and DecisionStd its standard deviation, both
// in the units of that quantity. Sides holds one complete gradient for each side.
// Jump is the runtime step s of the output across the seam. The gradient of a
// combination is the nominal gradient plus, for each seam, the difference between
// the chosen side gradient and the nominal gradient.
type Seam[T Float] struct {
	Name        string
	Distance    float64
	DecisionStd float64
	Jump        float64
	Sides       [][]T
}

// Request holds everything one output needs. A nil Correlation means identity.
type Request[T Float] struct {
	Nominal     T
	Inputs      []Input[T]
	Gradient    []T
	Correlation [][]T
	Seams       []Seam[T]
}

type factorSet struct {
	std    []float64
	factor [][]float64
}

func newFactor[T Float](in []Input[T], corr [][]T) (*factorSet, error) {
	n := len(in)
	f := &factorSet{std: make([]float64, n), factor: make([][]float64, n)}
	for i := range f.factor {
		f.factor[i] = make([]float64, n)
		f.std[i] = toF64(in[i].Value.StdDev)
	}
	m := make([][]float64, n)
	for i := range m {
		m[i] = make([]float64, n)
		if corr == nil {
			m[i][i] = 1
			continue
		}
		if len(corr) != n || len(corr[i]) != n {
			return nil, &BadCorrelationError{Reason: "must be square with one row for each input"}
		}
		for j := range m[i] {
			m[i][j] = toF64(corr[i][j])
		}
	}
	tol := 64 * 0x1p-52
	for i := 0; i < n; i++ {
		for j := 0; j <= i; j++ {
			e := m[i][j]
			if math.IsNaN(e) || math.IsInf(e, 0) || math.Abs(e) > 1 || m[j][i] != e {
				return nil, &BadCorrelationError{Reason: "must be finite, symmetric, with entries in [-1, 1]"}
			}
			if i == j && e != 1 {
				return nil, &BadCorrelationError{Reason: "must have diagonal 1"}
			}
			sum := 0.0
			for k := 0; k < j; k++ {
				sum += f.factor[i][k] * f.factor[j][k]
			}
			r := e - sum
			switch {
			case i == j:
				if r < -tol {
					return nil, &BadCorrelationError{Reason: "must be positive semidefinite"}
				}
				f.factor[i][j] = math.Sqrt(math.Max(r, 0))
			case f.factor[j][j] == 0:
				if math.Abs(r) > tol {
					return nil, &BadCorrelationError{Reason: "must be positive semidefinite"}
				}
			default:
				f.factor[i][j] = r / f.factor[j][j]
			}
		}
	}
	return f, nil
}

// sigma is sqrt(sum g[i] g[j] u[i] u[j] r[i][j]) through the Cholesky factor.
func (f *factorSet) sigma(g []float64) float64 {
	norm := 0.0
	for j := range f.std {
		c := 0.0
		for i := range g {
			if f.std[i] != 0 {
				c += g[i] * f.std[i] * f.factor[i][j]
			}
		}
		norm = math.Hypot(norm, c)
	}
	return norm
}

func unavailable[T Float](value T, reason string) Uncertain[T] {
	nan := T(math.NaN())
	return Uncertain[T]{Value: value, StdDev: nan, Err: &UnavailableError{Reason: reason}}
}

// Propagate evaluates one output. Hard failures (a bad standard deviation, a bad
// correlation matrix, an invalid nominal value) return an error. An unavailable
// output returns the result with NaN and Err, and also returns that error.
func Propagate[T Float](r Request[T]) (Uncertain[T], error) {
	u, err := propagate(r)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return u, u.Err
}

// PropagateAll evaluates several outputs of one call. Unavailable outputs keep NaN
// and Err while the others stay available; it returns an error if no output remains.
func PropagateAll[T Float](rs []Request[T]) ([]Uncertain[T], error) {
	out := make([]Uncertain[T], len(rs))
	ok := 0
	var last error
	for i, r := range rs {
		u, err := propagate(r)
		if err != nil {
			return nil, err
		}
		out[i] = u
		if u.Err == nil {
			ok++
		} else {
			last = u.Err
		}
	}
	if ok == 0 && len(rs) > 0 {
		return out, last
	}
	return out, nil
}

func nonFinite(v float64) bool { return math.IsNaN(v) || math.IsInf(v, 0) }

func checkInputs[T Float](inputs []Input[T]) (*Warning, error) {
	var warn *Warning
	for _, in := range inputs {
		v, u := toF64(in.Value.Value), toF64(in.Value.StdDev)
		if !isFinite(in.Value.StdDev) || u < 0 {
			return nil, &BadStdDevError{Input: in.Name}
		}
		if nonFinite(v) || v < in.Lo || v > in.Hi {
			return nil, &InvalidInputError{Name: in.Name, Reason: "must be finite and inside its range"}
		}
		if u > 0 && warn == nil && (v-2*u <= in.Lo || v+2*u >= in.Hi) {
			warn = &Warning{Kind: NearLimit, Input: in.Name}
		}
	}
	return warn, nil
}

// baseGradient returns the gradient as float64; msg is not empty when the result is unavailable.
func baseGradient[T Float](r Request[T], f *factorSet) (base []float64, msg string) {
	base = make([]float64, len(r.Gradient))
	for i, g := range r.Gradient {
		gv := toF64(g)
		if nonFinite(gv) {
			if f.std[i] != 0 {
				return nil, "input `" + r.Inputs[i].Name + "` has no finite single derivative"
			}
			gv = 0
		}
		base[i] = gv
	}
	return base, ""
}

func activeSeams[T Float](all []Seam[T], n int) ([]Seam[T], error) {
	var seams []Seam[T]
	for _, s := range all {
		if s.Distance <= 2*s.DecisionStd {
			for _, side := range s.Sides {
				if len(side) != n {
					return nil, &InvalidInputError{Name: s.Name, Reason: "side gradient needs one partial derivative for each input"}
				}
			}
			seams = append(seams, s)
		}
	}
	return seams, nil
}

// seamCombos returns every gradient that the near seams allow, and the largest jump.
func seamCombos[T Float](seams []Seam[T], base []float64) (out [][]float64, top float64) {
	jump := 0.0
	combos := [][]float64{base}
	for _, s := range seams {
		jump = math.Max(jump, s.Jump)
		var next [][]float64
		for _, c := range combos {
			for _, side := range s.Sides {
				g := make([]float64, len(base))
				for i := range g {
					g[i] = c[i] + toF64(side[i]) - base[i]
				}
				next = append(next, g)
			}
		}
		if len(next) > 0 {
			combos = next
		}
	}
	return combos, jump
}

// applySeams picks the worst gradient; msg is not empty when the result is unavailable.
func applySeams[T Float](f *factorSet, seams []Seam[T], base []float64, sigma float64) (used []float64, out float64, msg string) {
	combos, jump := seamCombos(seams, base)
	best, bestU := base, sigma
	for _, c := range combos {
		for _, g := range c {
			if nonFinite(g) {
				return nil, 0, "seam `" + seams[0].Name + "` has no finite derivative"
			}
		}
		if u := f.sigma(c); u > bestU {
			best, bestU = c, u
		}
	}
	if jump > 0.01*bestU {
		return nil, 0, "seam `" + seams[0].Name + "` is near and the output jumps"
	}
	scale := 1.0
	if bestU > 0 {
		scale = (bestU + jump) / bestU
	}
	used = make([]float64, len(base))
	for i := range used {
		used[i] = best[i] * scale
	}
	return used, bestU + jump, ""
}

func propagate[T Float](r Request[T]) (Uncertain[T], error) {
	n := len(r.Inputs)
	if len(r.Gradient) != n {
		return Uncertain[T]{}, &InvalidInputError{Name: "gradient", Reason: "needs one partial derivative for each input"}
	}
	warn, err := checkInputs(r.Inputs)
	if err != nil {
		return Uncertain[T]{}, err
	}
	f, err := newFactor(r.Inputs, r.Correlation)
	if err != nil {
		return Uncertain[T]{}, err
	}
	base, msg := baseGradient(r, f)
	if msg != "" {
		return unavailable(r.Nominal, msg), nil
	}
	used := base
	sigma := f.sigma(base)
	seams, err := activeSeams(r.Seams, n)
	if err != nil {
		return Uncertain[T]{}, err
	}
	if len(seams) > 0 {
		used, sigma, msg = applySeams(f, seams, base, sigma)
		if msg != "" {
			return unavailable(r.Nominal, msg), nil
		}
		warn = &Warning{Kind: NearLimit, Input: seams[0].Name}
	}
	std := fromF64[T](sigma)
	grad := make([]T, n)
	for i, g := range used {
		grad[i] = fromF64[T](g)
		if !isFinite(grad[i]) {
			return unavailable(r.Nominal, "propagated uncertainty or gradient overflows"), nil
		}
	}
	if !isFinite(std) {
		return unavailable(r.Nominal, "propagated uncertainty or gradient overflows"), nil
	}
	return Uncertain[T]{Value: r.Nominal, StdDev: std, Gradient: grad, Warning: warn}, nil
}

package archgeom

import (
	"errors"
	"math"
	"strings"
	"testing"
)

var posInf = math.Inf(1)

func ins(vals, us []float64) []Input[float64] {
	names := []string{"a", "b", "c"}
	out := make([]Input[float64], len(vals))
	for i := range vals {
		out[i] = Input[float64]{Name: names[i], Value: Measured[float64]{vals[i], us[i]}, Lo: -posInf, Hi: posInf}
	}
	return out
}

func closeTo(a, b float64) bool { return math.Abs(a-b) <= 1e-12*(1+math.Abs(b)) }

func TestIndependentAndCorrelatedPropagation(t *testing.T) {
	g := []float64{2, -3}
	r := Request[float64]{Nominal: 1, Inputs: ins([]float64{1, 2}, []float64{0.1, 0.2}), Gradient: g}
	u, err := Propagate(r)
	if err != nil || !closeTo(u.StdDev, math.Sqrt(0.04+0.36)) {
		t.Fatalf("independent %v %v", u, err)
	}
	r.Correlation = [][]float64{{1, 0.5}, {0.5, 1}}
	u, err = Propagate(r)
	want := math.Sqrt(0.04 + 0.36 + 2*2*-3*0.1*0.2*0.5)
	if err != nil || !closeTo(u.StdDev, want) {
		t.Fatalf("correlated %v want %v %v", u.StdDev, want, err)
	}
	r.Correlation = [][]float64{{1, 2}, {2, 1}}
	if _, err = Propagate(r); !errors.Is(err, ErrBadCorrelation) {
		t.Fatalf("bad correlation %v", err)
	}
}

func TestExactInputs(t *testing.T) {
	r := Request[float64]{Inputs: ins([]float64{1, 2}, []float64{0, 0.5}), Gradient: []float64{7, 2}}
	u := must(Propagate(r))
	if !closeTo(u.StdDev, 1) || u.Gradient[0] != 7 {
		t.Fatalf("%v", u)
	}
	r.Inputs = ins([]float64{1, 2}, []float64{0, 0})
	if u = must(Propagate(r)); u.StdDev != 0 {
		t.Fatalf("%v", u)
	}
	if Exact(3.0).StdDev != 0 {
		t.Fatal("exact")
	}
}

func TestInvalidStandardDeviations(t *testing.T) {
	for _, s := range []float64{-1, posInf, math.NaN()} {
		_, err := Propagate(Request[float64]{Inputs: ins([]float64{1}, []float64{s}), Gradient: []float64{1}})
		var b *BadStdDevError
		if !errors.As(err, &b) || !strings.Contains(err.Error(), "std_dev") || b.Input != "a" {
			t.Fatalf("%v: %v", s, err)
		}
		if _, err = NewMeasured(1.0, s); !errors.Is(err, ErrBadStdDev) {
			t.Fatal(err)
		}
	}
}

func TestRangeBoundaries(t *testing.T) {
	in := ins([]float64{1}, []float64{0.6})
	in[0].Lo, in[0].Hi = 0, 10
	u, err := Propagate(Request[float64]{Inputs: in, Gradient: []float64{1}})
	if err != nil || u.Warning == nil || u.Warning.Kind != NearLimit || u.Warning.String() != "near_limit: a" || !strings.Contains(u.String(), "near_limit: a") {
		t.Fatalf("%v %v", u, err)
	}
	in[0].Value.Value = -1
	var ie *InvalidInputError
	if _, err = Propagate(Request[float64]{Inputs: in, Gradient: []float64{1}}); !errors.As(err, &ie) {
		t.Fatal(err)
	}
}

func seamReq(jump, dist float64) Request[float64] {
	return Request[float64]{
		Inputs: ins([]float64{1, 2}, []float64{0.1, 0.1}), Gradient: []float64{1, 1},
		Seams: []Seam[float64]{
			{Name: "s1", Distance: dist, DecisionStd: 0.1, Jump: jump, Sides: [][]float64{{1, 1}, {3, 0}}},
			{Name: "s2", Distance: 0, DecisionStd: 0.1, Jump: 0, Sides: [][]float64{{1, 1}, {0, 4}}},
		},
	}
}

func TestCornersAndSimultaneousSeams(t *testing.T) {
	// Combinations are base + (side1-base) + (side2-base): (1,1), (3,0), (0,4), (2,3).
	r := seamReq(0, 0)
	u, err := Propagate(r)
	if err != nil {
		t.Fatal(err)
	}
	best := 0.0
	for _, g := range [][]float64{{1, 1}, {3, 0}, {0, 4}, {2, 3}} {
		best = math.Max(best, 0.1*math.Hypot(g[0], g[1]))
	}
	if !closeTo(u.StdDev, best) || u.Warning == nil || u.Warning.Input != "s1" {
		t.Fatalf("%v want %v", u, best)
	}
	r = seamReq(0.001, 0)
	u = must(Propagate(r))
	if !closeTo(u.StdDev, best+0.001) {
		t.Fatalf("%v", u.StdDev)
	}
	f := must(newFactor(r.Inputs, nil))
	if !closeTo(f.sigma([]float64{u.Gradient[0], u.Gradient[1]}), u.StdDev) {
		t.Fatal("gradient scale")
	}
	// correlated inputs still select the largest uncertainty
	r.Correlation = [][]float64{{1, -0.9}, {-0.9, 1}}
	if u, err = Propagate(r); err != nil || u.Warning == nil {
		t.Fatal(err)
	}
	// zero uncertainty with zero jump does not divide by zero
	z := Request[float64]{
		Inputs: ins([]float64{1}, []float64{0}), Gradient: []float64{1},
		Seams: []Seam[float64]{{Name: "z", Sides: [][]float64{{2}}}},
	}
	if u, err = Propagate(z); err != nil || u.StdDev != 0 || math.IsNaN(u.Gradient[0]) {
		t.Fatal(u, err)
	}
}

func TestJumpAvailability(t *testing.T) {
	bad := seamReq(1, 0)
	u, err := Propagate(bad)
	if !errors.Is(err, ErrUnavailable) || !math.IsNaN(u.StdDev) || u.Err == nil {
		t.Fatalf("%v %v", u, err)
	}
	ok := Request[float64]{Nominal: 5, Inputs: ins([]float64{1}, []float64{0.1}), Gradient: []float64{2}}
	out, err := PropagateAll([]Request[float64]{bad, ok})
	if err != nil || out[0].Err == nil || out[1].Err != nil || !closeTo(out[1].StdDev, 0.2) {
		t.Fatalf("%v %v", out, err)
	}
	if _, err = PropagateAll([]Request[float64]{bad, bad}); !errors.Is(err, ErrUnavailable) {
		t.Fatal(err)
	}
	far := seamReq(1, 5) // s1 is not nearby; s2 is nearby with zero jump
	if _, err = Propagate(far); err != nil {
		t.Fatal(err)
	}
}

func TestFloat32(t *testing.T) {
	in := []Input[float32]{{Name: "a", Value: Measured[float32]{1, 0.5}, Lo: -1, Hi: 100}}
	u, err := Propagate(Request[float32]{Inputs: in, Gradient: []float32{2}})
	if err != nil || u.StdDev != 1 {
		t.Fatal(u, err)
	}
}

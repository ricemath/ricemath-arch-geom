package archgeom

import (
	"fmt"
	"math"
	"os/exec"
	"strings"
	"testing"

	"ricemath.com/arch-geom/internal/fixture"
)

func rampValues[T Float](a []T) ([]T, error) {
	r, e := NewRampLayout(a[0], a[1], a[2], a[3])
	return []T{T(r.Runs), r.RunRise, r.RunLength, r.SlopeLength, r.TotalLength, r.Angle}, e
}

func checkValues[T Float](a []T) ([]T, error) {
	r, e := NewRampCheck(a[0], a[1], a[2], a[3])
	flags := map[bool]T{false: 0, true: 1}
	return []T{flags[r.SlopeOk], flags[r.RiseOk], flags[r.AllOk()]}, e
}

func curvedValues[T Float](a []T) ([]T, error) {
	r, e := NewCurvedRampSlopes(a[0], a[1], a[2], a[3])
	return []T{r.Inner, r.Centre, r.Outer, r.CentreLength}, e
}

func TestNewRampLayoutNewRampCheckCurvedRampSlopesReplay(t *testing.T) {
	rampReplay[float64](t)
	rampReplay[float32](t)
}

func rampReplay[T Float](t *testing.T) {
	for i, f := range []func([]T) ([]T, error){rampValues[T], checkValues[T]} {
		r := replay(t, []string{"ramp_layout", "ramp_check"}[i], "-", f)
		t.Logf("ramp %T: %+v", T(0), r)
		counts := map[bool][2][2]int{false: {{59, 5}, {22, 4}}, true: {{54, 6}, {22, 4}}}[is32[T]()]
		replayAssert(t, r.rows == counts[i][0] && r.errorRows == counts[i][1], "ramp counts")
	}
	extraReplay[T](t, "curved_ramp", 28)
}

func extraReplay[T Float](t *testing.T, name string, rows int) {
	suffix := map[bool]string{false: ".tsv", true: "_f32.tsv"}[is32[T]()]
	table, e := fixture.Read(repoPath(t, "tests/data/"+name+suffix))
	replayAssert(t, e == nil, fmt.Sprint(e))
	replayAssert(t, strings.Join(table.Columns, " ") == "function method case args index error o scale k x", "columns")
	var r replayReport
	for _, f := range table.Rows {
		args, e := fixture.Floats(f[3], ",")
		replayAssert(t, e == nil, fmt.Sprint(e))
		a := make([]T, len(args))
		for i, v := range args {
			a[i] = T(v)
		}
		v, e := map[string]func([]T) ([]T, error){"curved_ramp_slopes": curvedValues[T], "resultant_slope": binary(ResultantSlope[T]), "hip_valley_at_corner": cornerValues[T]}[f[0]](a)
		r.rows++
		if f[5] != "-" {
			r.errorRows++
			replayAssert(t, replayErrorMatches(f[5], e), fmt.Sprint(f, e))
			continue
		}
		replayAssert(t, e == nil, fmt.Sprint(f, e))
		c := replayCase{index: int(fixtureNumber(t, f[4])), oracle: fixtureNumber(t, f[6]), scale: fixtureNumber(t, f[7]), k: fixtureNumber(t, f[8]), x: fixtureNumber(t, f[9])}
		replayAssert(t, len(checkReplayValue(&c, v, &r)) == 0, fmt.Sprint(f, v))
	}
	t.Logf("%s %T: %+v", name, T(0), r)
	replayAssert(t, r.rows == rows && r.errorRows == map[string]int{"curved_ramp": 5, "roof_corner": 6}[name], "extra counts")
}

func TestNewRampLayoutProperties(t *testing.T) {
	for _, c := range [][4]float64{{3, .75, 3, 0}, {4, .5, 2, 1}, {2.25, .07, .4, 1.2}, {5, .2, 1.5, 0}, {1e-6, .1, 1, 0}, {9, .25, 2, 3}, {7.5, .4, 2, 1.5}} {
		r, e := NewRampLayout(c[0], c[1], c[2], c[3])
		replayAssert(t, e == nil, fmt.Sprint(e))
		near(t, float64(r.Runs)*r.RunRise, c[0])
		near(t, r.SlopeLength*r.SlopeLength, float64(r.RunLength*r.RunLength)+float64(r.RunRise*r.RunRise))
	}
	for _, c := range [][3]float64{{3, .75, 3}, {4, .5, 4}, {8, .25, 2}, {1, .5, 1}, {16, .5, 4}, {2, .125, 2}} {
		r, e := NewRampLayout(c[0], c[1], c[2], 0)
		replayAssert(t, e == nil, fmt.Sprint(e))
		near(t, r.TotalLength, c[0]/c[1])
	}
}

func TestNewRampCheckFlagsAndDocs(t *testing.T) {
	for _, c := range [][6]float64{{.4, 5, .1, .5, 1, 1}, {.5, 4, .1, .5, 0, 1}, {.4, 5, .1, .3, 1, 0}, {3, 4, .75, 3, 1, 1}, {3, 4, .75, 2.9, 1, 0}, {1, 1, .5, 1, 0, 1}} {
		r, e := NewRampCheck(c[0], c[1], c[2], c[3])
		replayAssert(t, e == nil && r.SlopeOk == (c[4] == 1) && r.RiseOk == (c[5] == 1) && r.AllOk() == (c[4]*c[5] == 1), "flags")
	}
}

func TestFunctionDocsTool(t *testing.T) {
	repoFile(t, "tools/lint/check_fn_docs.py")
	python := pythonOrSkip(t)
	for _, cmd := range []*exec.Cmd{exec.Command(python, "-I", "tools/lint/check_fn_docs.py"), exec.Command(python, "-I", "tools/lint/check_fn_docs.py", "--self-test")} {
		cmd.Dir = ".."
		out, e := cmd.CombinedOutput()
		replayAssert(t, e == nil, string(out))
	}
}

// pythonOrSkip returns a Python 3 that runs. It skips the test when there is none.
func pythonOrSkip(t *testing.T) string {
	t.Helper()
	for _, name := range []string{"python3", "python"} {
		if exec.Command(name, "-c", "import sys; sys.exit(sys.version_info[0] != 3)").Run() == nil {
			return name
		}
	}
	t.Skip("Python 3 is missing, and this test checks a repository tool")
	return ""
}

func TestNewCurvedRampSlopesPropertiesAndErrors(t *testing.T) {
	for _, a := range [][4]float64{{3, 1.2, 5, 2}, {1, .5, 2, .5}, {8, 3, 10, 6}} {
		r, e := NewCurvedRampSlopes(a[0], a[1], a[2], a[3])
		replayAssert(t, e == nil && r.Inner > r.Centre && r.Centre > r.Outer, "slope order")
		near(t, r.Centre, (a[0]/a[1])/a[2])
	}
	a, e := ResultantSlope(-2., 0)
	replayAssert(t, e == nil && math.Float64bits(a) == math.Float64bits(2), "signed slope")
	a, e = ResultantSlope(3., 4)
	b, f := ResultantSlope(4., 3)
	replayAssert(t, e == nil && f == nil && a == b && a >= 4, "resultant symmetry")
	rampInvalid[float64](t)
	rampInvalid[float32](t)
}

func rampInvalid[T Float](t *testing.T) {
	for _, bad := range []T{0, -1, T(math.NaN()), T(math.Inf(1))} {
		for i, name := range []string{"rise", "turn", "centre_radius", "width"} {
			a := []T{1, 1, 1, 1}
			for j := i; j < 4; j++ {
				a[j] = bad
			}
			_, e := NewCurvedRampSlopes(a[0], a[1], a[2], a[3])
			replayAssert(t, replayErrorMatches("InvalidInput:"+name, e), name)
		}
		for i, name := range []string{"rise", "run", "max_slope", "max_run_rise"} {
			a := []T{1, 1, 1, 1}
			a[i] = bad
			_, e := NewRampCheck(a[0], a[1], a[2], a[3])
			replayAssert(t, replayErrorMatches("InvalidInput:"+name, e), name)
		}
		for i, name := range []string{"total_rise", "max_slope", "max_run_rise", "landing"} {
			if i == 3 && bad == 0 {
				continue
			}
			a := []T{1, 1, 1, 0}
			a[i] = bad
			_, e := NewRampLayout(a[0], a[1], a[2], a[3])
			replayAssert(t, replayErrorMatches("InvalidInput:"+name, e), name)
		}
	}
	_, e := NewCurvedRampSlopes(T(1), 1, 1, 2)
	replayAssert(t, replayErrorMatches("InvalidInput:width", e), "width boundary")
	for i, name := range []string{"running", "cross"} {
		a := []T{0, 0}
		a[i] = T(math.Inf(1))
		_, e = ResultantSlope(a[0], a[1])
		replayAssert(t, replayErrorMatches("InvalidInput:"+name, e), name)
	}
	_, e = NewRampLayout(16777217., .1, 1, 0)
	replayAssert(t, replayErrorMatches("InvalidInput:max_run_rise", e), "count")
	_, e = NewRampLayout(float32(1e30), 1e-10, 1e30, 0)
	replayAssert(t, replayErrorMatches("NotFinite", e), "overflow")
}

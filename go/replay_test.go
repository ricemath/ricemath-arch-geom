package archgeom

import (
	"errors"
	"fmt"
	"math"
	"slices"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-arch-geom-rust/go/internal/fixture"
)

type replayReport struct {
	rows, errorRows, xRows int
	worst                  float64
}
type replayCase struct {
	function, method, label, want string
	args                          []float64
	index                         int
	oracle, scale, k, x           float64
}

func fixtureNumber(t *testing.T, s string) float64 {
	t.Helper()
	v, ok, e := fixture.Float(s)
	replayAssert(t, e == nil, fmt.Sprint(e))
	if !ok {
		return math.NaN()
	}
	return v
}

func readReplay[T Float](t *testing.T) []replayCase {
	t.Helper()
	name := "cases.tsv"
	if is32[T]() {
		name = "cases_f32.tsv"
	}
	table, e := fixture.Read("../tests/fixtures/" + name)
	replayAssert(t, e == nil, fmt.Sprint(e))
	replayAssert(t, slices.Equal(table.Columns, strings.Fields("function method case args index error o scale k x")), "fixture columns")
	cases := make([]replayCase, 0, len(table.Rows))
	for _, r := range table.Rows {
		args, e := fixture.Floats(r[3], ",")
		replayAssert(t, e == nil && len(args) > 0, fmt.Sprintf("fixture arguments: %v", e))
		i, e := strconv.Atoi(r[4])
		replayAssert(t, e == nil && i >= 0, fmt.Sprintf("fixture index: %v", e))
		c := replayCase{r[0], r[1], r[2], r[5], args, i, fixtureNumber(t, r[6]), fixtureNumber(t, r[7]), fixtureNumber(t, r[8]), fixtureNumber(t, r[9])}
		if c.want == "-" {
			replayAssert(t, c.k >= 16 && c.scale > 0 && isFinite(c.oracle), fmt.Sprintf("invalid bound: %+v", c))
		} else {
			replayAssert(t, math.IsNaN(c.oracle) && math.IsNaN(c.k) && r[9] == "-", fmt.Sprintf("error row has bound: %+v", c))
		}
		cases = append(cases, c)
	}
	for _, name := range strings.Fields("pitch_angle pitch_from_angle slope_factor rafter_length stair_layout stair_check ramp_layout ramp_check polygon_props polygon_volume_under_plane prismoidal_volume average_end_area_volume frustum_volume cone_frustum_volume spherical_cap_volume hip_valley roof_surface_area gable_end_area shadow_angles overhang_shade overhang_projection fin_shade arc_from_chord_rise arc_from_radius_angle") {
		replayAssert(t, slices.ContainsFunc(cases, func(c replayCase) bool { return c.function == name && c.method == "-" }), fmt.Sprintf("no rows of %s", name))
	}
	return cases
}

func replayErrorMatches(want string, e error) bool {
	var invalid *InvalidInputError
	var nonfinite *NotFiniteError
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		return errors.As(e, &invalid) && invalid.Name == name
	}
	return want == "NotFinite" && errors.As(e, &nonfinite)
}

// checkReplayValue uses the Rust route O bound k*eps*scale and route X bound
// k*eps*scale+abs(x-o). Worst is measured in eps*scale, without rounding o to T.
func checkReplayValue[T Float](c replayCase, values []T, r *replayReport) []string {
	if c.index >= len(values) {
		return []string{fmt.Sprintf("no value %d", c.index)}
	}
	y := float64(values[c.index])
	eps := float64(epsilon[T]())
	bound := c.k * eps * c.scale
	r.worst = math.Max(r.worst, math.Abs(y-c.oracle)/(eps*c.scale))
	var failures []string
	if math.Abs(y-c.oracle) > bound || math.IsNaN(y) {
		failures = append(failures, fmt.Sprintf("route O: got %g oracle %g bound %g", y, c.oracle, bound))
	}
	if !math.IsNaN(c.x) {
		r.xRows++
		if math.Abs(y-c.x) > bound+math.Abs(c.x-c.oracle) {
			failures = append(failures, fmt.Sprintf("route X: got %g x %g", y, c.x))
		}
	}
	return failures
}

func replayRows[T Float](t *testing.T, function, method string, f func([]T) ([]T, error)) (replayReport, []string) {
	t.Helper()
	var report replayReport
	var failures []string
	for _, c := range readReplay[T](t) {
		if c.function != function || c.method != method {
			continue
		}
		report.rows++
		args := make([]T, len(c.args))
		for i, a := range c.args {
			args[i] = fromF64[T](a)
		}
		values, e := f(args)
		at := fmt.Sprintf("%T %s %s %s index=%d", T(0), function, method, c.label, c.index)
		switch {
		case c.want != "-":
			report.errorRows++
			if !replayErrorMatches(c.want, e) {
				failures = append(failures, fmt.Sprintf("%s: want %s got %v", at, c.want, e))
			}
		case e != nil:
			failures = append(failures, fmt.Sprintf("%s: unexpected error %v", at, e))
		default:
			for _, failure := range checkReplayValue(c, values, &report) {
				failures = append(failures, at+": "+failure)
			}
		}
	}
	if report.rows == 0 {
		failures = append(failures, "no rows of "+function+" "+method)
	}
	return report, failures
}

func failureMessage(failures []string) string { return "failed rows:\n" + strings.Join(failures, "\n") }

// replay checks all matching rows, including errors by kind and argument name,
// reports all failures in one Errorf, and returns counts and the worst route O error.
// f returns every result field in fixture index order, including counts and flags.
func replay[T Float](t *testing.T, function, method string, f func([]T) ([]T, error)) replayReport {
	t.Helper()
	report, failures := replayRows(t, function, method, f)
	if len(failures) != 0 {
		t.Errorf("%s", failureMessage(failures))
	}
	return report
}

func unary[T Float](f func(T) (T, error)) func([]T) ([]T, error) {
	return func(a []T) ([]T, error) { v, e := f(a[0]); return []T{v}, e }
}

func binary[T Float](f func(T, T) (T, error)) func([]T) ([]T, error) {
	return func(a []T) ([]T, error) { v, e := f(a[0], a[1]); return []T{v}, e }
}

func replayAssert(t *testing.T, ok bool, detail string) {
	t.Helper()
	replayAssert(t, !(!ok), fmt.Sprint(detail))
}

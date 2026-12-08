package archgeom

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-arch-geom-rust/go/internal/fixture"
)

func stairValues[T Float](a []T) ([]T, error) {
	s, e := NewStairLayout(a[0], a[1], a[2])
	return []T{T(s.Risers), s.Riser, T(s.Treads), s.TotalRun, s.Angle, s.NosingLine, s.StepSum}, e
}

func stairCheckValues[T Float](a []T) ([]T, error) {
	l := StairLimits[T]{a[2], a[3], a[4], a[5], a[6], a[7]}
	s, e := NewStairCheck(a[0], a[1], &l)
	f := map[bool]T{false: 0, true: 1}
	return []T{f[s.RiserOk], f[s.TreadOk], f[s.StepSumOk], f[s.AllOk()]}, e
}

func spiralStairValues[T Float](a []T) ([]T, error) {
	s, e := NewSpiralStairLayout(a[0], a[1], a[2], a[3])
	return []T{T(s.Risers), s.Riser, T(s.Treads), s.TreadAngle, s.WalklineTread, s.WalklineAngle, s.RisePerTurn}, e
}

func TestStairLayoutStairCheckRows(t *testing.T) {
	stairReplay[float64](t)
	stairReplay[float32](t)
}

func stairReplay[T Float](t *testing.T) {
	for i, fn := range []func([]T) ([]T, error){stairValues[T], stairCheckValues[T]} {
		r := replay(t, []string{"stair_layout", "stair_check"}[i], "-", fn)
		t.Logf("stair %T: %+v", T(0), r)
		counts := map[bool][2][2]int{false: {{82, 5}, {42, 6}}, true: {{76, 6}, {42, 6}}}[is32[T]()]
		replayAssert(t, r.rows == counts[i][0] && r.errorRows == counts[i][1], "stair replay counts")
	}
}

func TestSpiralStairLayoutRowsAndProperties(t *testing.T) {
	spiralStairReplay[float64](t)
	spiralStairReplay[float32](t)
	spiralStairProperties[float64](t)
	spiralStairProperties[float32](t)
}

func spiralStairReplay[T Float](t *testing.T) {
	suffix := map[bool]string{false: ".tsv", true: "_f32.tsv"}[is32[T]()]
	table, e := fixture.Read("../tests/data/spiral_stair" + suffix)
	replayAssert(t, e == nil, fmt.Sprint(e))
	replayAssert(t, strings.Join(table.Columns, " ") == "function method case args index error o scale k x", "columns")
	var r replayReport
	for _, row := range table.Rows {
		replayAssert(t, row[0] == "spiral_stair_layout" && row[1] == "-", "spiral function")
		var args []float64
		args, e = fixture.Floats(row[3], ",")
		replayAssert(t, e == nil && len(args) == 4, fmt.Sprint(row, e))
		a := make([]T, len(args))
		for i, v := range args {
			a[i] = T(v)
		}
		var v []T
		v, e = spiralStairValues(a)
		r.rows++
		if row[5] != "-" {
			r.errorRows++
			replayAssert(t, replayErrorMatches(row[5], e), fmt.Sprint(row, e))
			continue
		}
		replayAssert(t, e == nil, fmt.Sprint(row, e))
		c := replayCase{index: int(fixtureNumber(t, row[4])), oracle: fixtureNumber(t, row[6]), scale: fixtureNumber(t, row[7]), k: fixtureNumber(t, row[8]), x: fixtureNumber(t, row[9])}
		replayAssert(t, isFinite(c.oracle) && isFinite(c.x) && c.scale > 0 && c.k >= 16, "spiral bound")
		replayAssert(t, len(checkReplayValue(&c, v, &r)) == 0, fmt.Sprint(row, v))
	}
	t.Logf("spiral %T: %+v", T(0), r)
	replayAssert(t, r.rows == 132 && r.errorRows == 6 && r.xRows == 126, "spiral replay counts")
}

func TestStairLayoutPreservesTotalRise(t *testing.T) {
	for _, a := range [][3]float64{{2800, 175, 280}, {3.1, .2, .3}, {1e-30, 1, 2}, {1e30, 1e29, 1e29}} {
		s, e := NewStairLayout(a[0], a[1], a[2])
		replayAssert(t, e == nil, fmt.Sprint(e))
		replayAssert(t, math.Abs(float64(s.Risers)*s.Riser-a[0]) <= 4*epsilon[float64]()*a[0] && s.Treads == s.Risers-1, "total rise")
	}
	s, e := NewStairLayout(2800., 175, 280)
	replayAssert(t, e == nil && s.Risers == 16 && s.Riser == 175, "exact risers")
}

func TestStairLimitsInclusiveAndStairCheckFlags(t *testing.T) {
	l := StairLimits[float64]{1, 2, 3, 4, 5, 8}
	for _, a := range [][2]float64{{2, 4}, {1, 3}} {
		s, e := NewStairCheck(a[0], a[1], &l)
		replayAssert(t, e == nil && s.AllOk(), "inclusive limits")
	}
	for bits := uint(0); bits < 8; bits++ {
		s := StairCheck{bits&1 != 0, bits&2 != 0, bits&4 != 0}
		replayAssert(t, s.AllOk() == (bits == 7), "combined flags")
	}
	s, e := NewStairCheck(2., 5, &l)
	replayAssert(t, e == nil && s.RiserOk && !s.TreadOk && !s.StepSumOk && !s.AllOk(), "outside limits")
}

func spiralStairProperties[T Float](t *testing.T) {
	for _, turn := range []T{T(math.Pi / 2), T(math.Pi), T(2 * math.Pi)} {
		s, e := NewSpiralStairLayout(T(3), 1, turn, 1)
		flat, f := NewStairLayout(T(3), 1, 1)
		replayAssert(t, e == nil && f == nil && s.Risers == flat.Risers, "spiral risers")
		replayAssert(t, abs(T(T(s.Treads)*s.TreadAngle)-turn) <= 8*epsilon[T]()*turn, "total turn")
		wide, e := NewSpiralStairLayout(T(3), 1, turn, 2)
		replayAssert(t, e == nil && abs(wide.WalklineTread-2*s.WalklineTread) <= 8*epsilon[T]()*wide.WalklineTread, "radius scaling")
	}
	s, e := NewSpiralStairLayout(T(3), 1, T(2*math.Pi), 1)
	scale := s.Riser * T(s.Treads)
	replayAssert(t, e == nil && abs(s.RisePerTurn-scale) <= 8*epsilon[T]()*scale, "rise per turn")
}

func TestNewStairLayoutNewStairCheckNewSpiralStairLayoutInvalidInputs(t *testing.T) {
	stairInvalid[float64](t)
	stairInvalid[float32](t)
}

func stairInvalid[T Float](t *testing.T) {
	for _, bad := range []T{0, -1, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
		for i, name := range []string{"total_rise", "max_riser", "tread"} {
			a := []T{3, 1, 1}
			for j := i; j < len(a); j++ {
				a[j] = bad
			}
			_, e := NewStairLayout(a[0], a[1], a[2])
			stairInvalidName(t, e, name)
		}
		for i, name := range []string{"total_rise", "max_riser", "turn", "walkline_radius"} {
			a := []T{3, 1, 1, 1}
			for j := i; j < len(a); j++ {
				a[j] = bad
			}
			_, e := NewSpiralStairLayout(a[0], a[1], a[2], a[3])
			stairInvalidName(t, e, name)
		}
		for i, name := range []string{"riser", "tread"} {
			a := []T{1, 1}
			a[i] = bad
			_, e := NewStairCheck(a[0], a[1], &StairLimits[T]{})
			stairInvalidName(t, e, name)
		}
	}
	stairInvalidLimits[T](t)
	_, e := NewSpiralStairLayout(T(1), 2, T(math.Pi), 1)
	stairInvalidName(t, e, "max_riser")
	for _, fn := range []func([]T) ([]T, error){stairValues[T], spiralStairValues[T]} {
		_, fe := fn([]T{T(33554432), 1, 1, 1})
		stairInvalidName(t, fe, "max_riser")
		_, fe = fn([]T{T(16777216), 1, 1, 1})
		replayAssert(t, fe == nil, "maximum count accepted")
	}
	_, e = NewStairLayout(16777217., 1, 1)
	stairInvalidName(t, e, "max_riser")
}

func stairInvalidName(t *testing.T, e error, name string) {
	t.Helper()
	var invalid *InvalidInputError
	replayAssert(t, errors.As(e, &invalid) && invalid.Name == name, fmt.Sprintf("want %s got %v", name, e))
}

func stairInvalidLimits[T Float](t *testing.T) {
	for i, name := range []string{"riser_min", "riser_max", "tread_min", "tread_max", "step_sum_min", "step_sum_max"} {
		for _, bad := range []T{-1, T(math.NaN()), T(math.Inf(1))} {
			a := []T{0, 4, 0, 4, 0, 8}
			a[i] = bad
			l := StairLimits[T]{a[0], a[1], a[2], a[3], a[4], a[5]}
			_, e := NewStairCheck(T(1), 1, &l)
			stairInvalidName(t, e, name)
		}
	}
	for i, name := range []string{"riser_max", "tread_max", "step_sum_max"} {
		a := []T{0, 4, 0, 4, 0, 8}
		a[2*i], a[2*i+1] = 3, 2
		l := StairLimits[T]{a[0], a[1], a[2], a[3], a[4], a[5]}
		_, e := NewStairCheck(T(1), 1, &l)
		stairInvalidName(t, e, name)
	}
}

func TestNewStairCheckValidationOrderAndOverflow(t *testing.T) {
	for i, name := range []string{"riser", "tread", "limits"} {
		a := []float64{1, 1}
		if i < 2 {
			a[i] = 0
		}
		_, e := NewStairCheck(a[0], a[1], nil)
		stairInvalidName(t, e, name)
	}
	// A bad earlier range must win over a later nonfinite field.
	l := StairLimits[float64]{3, 2, math.NaN(), 4, 0, 8}
	_, e := NewStairCheck(1., 1, &l)
	stairInvalidName(t, e, "riser_max")
	maxValue := float32(math.MaxFloat32)
	limits := StairLimits[float32]{0, maxValue, 0, maxValue, 0, maxValue}
	s, e := NewStairCheck(maxValue, maxValue, &limits)
	replayAssert(t, e == nil && s.RiserOk && s.TreadOk && !s.StepSumOk, "step sum overflow only fails comparison")
}

func TestNewStairLayoutNewSpiralStairLayoutResultOverflow(t *testing.T) {
	for _, a := range [][3]float32{{3, 1, math.MaxFloat32}, {math.MaxFloat32, math.MaxFloat32, 1}} {
		_, e := NewStairLayout(a[0], a[1], a[2])
		replayAssert(t, replayErrorMatches("NotFinite", e), "straight overflow")
	}
	for _, a := range [][4]float32{{3, 1, math.MaxFloat32, math.MaxFloat32}, {3, 1, math.SmallestNonzeroFloat32, 1}} {
		_, e := NewSpiralStairLayout(a[0], a[1], a[2], a[3])
		replayAssert(t, replayErrorMatches("NotFinite", e), "spiral overflow")
	}
}

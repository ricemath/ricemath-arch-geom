package archgeom

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"ricemath.com/arch-geom/internal/fixture"
)

func expansionValues[T Float](name string, a []T) ([]T, error) {
	switch name {
	case "stair_design", "roof_areas":
		return wholeTaskValues(name, a)
	case "winder_tread":
		v, e := NewWinderTread(a[0], a[1], a[2], a[3])
		return []T{v.NarrowWidth, v.WalklineWidth, v.WideWidth, v.Area}, e
	case "flight_clear_height":
		v, e := FlightClearHeight(a[0], a[1], a[2], a[3])
		return []T{v.Vertical, v.Normal}, e
	case "winder_clear_height":
		v, e := WinderClearHeight(a[0], a[1], a[2], a[3])
		return []T{v}, e
	case "headroom_opening_start":
		v, e := HeadroomOpeningStart(a[0], a[1], a[2], a[3])
		return []T{v}, e
	case "stair_landings":
		v, e := StairLandings(a[0], a[1], a[2], a[3], a[4])
		return []T{T(v.Risers), T(v.Flights), T(v.Landings), T(v.RisersLongest), T(v.RisersShortest), v.Riser, v.LandingHeight, v.TotalRun}, e
	case "rafter_cuts":
		v, e := NewRafterCuts(a[0], a[1])
		return []T{v.BackingA, v.BackingB, v.SideCutA, v.SideCutB}, e
	case "hip_roof_framing":
		out := make([]RafterGroup[T], 64)
		n, e := HipRoofFraming(a[0], a[1], a[2], a[3], out)
		v := []T{T(n)}
		for _, g := range out[:n] {
			v = append(v, T(g.Kind), T(g.Count), g.Length)
		}
		return v, e
	default:
		p := &FiniteOverhang[T]{a[0], a[1], a[2], a[3]}
		if name == "overhang_fins_shade" {
			v, e := OverhangFinsShade(p, a[4], a[5], a[6], a[11], a[12])
			return []T{v * a[5] * a[6]}, e
		}
		g := &WindowGrid[T]{a[5], a[6], a[7], a[8], uint32(a[9]), uint32(a[10])}
		out := make([]T, int(g.Columns)*int(g.Rows), int(g.Columns)*int(g.Rows)+1)
		total, e := WindowGridShade(p, a[4], g, a[11], a[12], out)
		return append(out, total), e
	}
}

func expansionReplay[T Float](t *testing.T) {
	t.Helper()
	for _, name := range []string{"whole_task", "stair_winder", "stair_headroom", "rust/rafter_cuts", "rust/framing", "rust/shade_window"} {
		// Whole-task reference data is supplied only in double precision.
		if name == "whole_task" && is32[T]() {
			continue
		}
		suffix := ".tsv"
		if is32[T]() {
			suffix = "_f32.tsv"
		}
		table, e := fixture.Read(repoPath(t, "tests/data/"+name+suffix))
		replayAssert(t, e == nil, fmt.Sprint(e))
		successes, invalids := map[string]int{}, map[string]int{}
		for _, r := range table.Rows {
			raw, e := fixture.Floats(r[3], ",")
			replayAssert(t, e == nil, fmt.Sprint(e))
			args := make([]T, len(raw))
			for i, v := range raw {
				args[i] = T(v)
			}
			values, e := expansionValues(r[0], args)
			if r[5] != "-" {
				want := r[5]
				if r[0] == "overhang_fins_shade" {
					want = strings.ReplaceAll(strings.ReplaceAll(want, "window_width", "width"), "window_height", "height")
				}
				replayAssert(t, replayErrorMatches(want, e), fmt.Sprintf("%s: %v", r, e))
				invalids[r[0]]++
				continue
			}
			replayAssert(t, e == nil, fmt.Sprintf("%s: %v", r, e))
			var i int
			_, err := fmt.Sscan(r[4], &i)
			replayAssert(t, err == nil, fmt.Sprint(err))
			c := replayCase{index: i, oracle: fixtureNumber(t, r[6]), scale: fixtureNumber(t, r[7]), k: fixtureNumber(t, r[8]), x: fixtureNumber(t, r[9])}
			report := replayReport{}
			failures := checkReplayValue(&c, values, &report)
			replayAssert(t, len(failures) == 0, fmt.Sprintf("%s: %v", r, failures))
			successes[r[0]]++
		}
		for f, n := range successes {
			replayAssert(t, n > 0 && invalids[f] > 0, "missing success or invalid rows for "+f)
		}
	}
}

func TestStairsFramingShadeReferences(t *testing.T) {
	expansionReplay[float32](t)
	expansionReplay[float64](t)
}

func TestExpansionBuffersAndEdges(t *testing.T) {
	out := []RafterGroup[float64]{{Kind: RafterJack, Count: 7, Length: 1}}
	n, e := HipRoofFraming(10., 6., .75, 2., out)
	var small *BufferTooSmallError
	if n != 0 || !errors.As(e, &small) || small.Needed != 3 || out[0].Count != 7 {
		t.Fatalf("small framing buffer: %v %v", out, e)
	}
	p := &FiniteOverhang[float64]{1, .2, .3, .6}
	g := &WindowGrid[float64]{2, 3, 0, 0, 3, 2}
	cells := []float64{7}
	_, e = WindowGridShade(p, 0, g, 1., .4, cells)
	if !errors.As(e, &small) || small.Needed != 6 || cells[0] != 7 {
		t.Fatalf("small grid buffer: %v %v", cells, e)
	}
	for _, ha := range []float64{-1.2, -.3, 0, .5, 1.3} {
		v, e := OverhangFinsShade(p, 0., 2., 3., 1., ha)
		old, err := FiniteOverhangShade(p, 2., 3., 1., ha)
		if e != nil || err != nil || math.Abs(v-old) > 64*float64(epsilon[float64]()) {
			t.Fatalf("no fins: %g %g %v %v", v, old, e, err)
		}
	}
}

func wholeTaskFlag[T Float](value bool) T {
	if value {
		return 1
	}
	return 0
}

func wholeTaskValues[T Float](name string, a []T) ([]T, error) {
	switch name {
	case "stair_design":
		v, e := NewStairDesign(a[0], a[1], a[2], &StairLimits[T]{a[3], a[4], a[5], a[6], a[7], a[8]}, a[9], a[10])
		return []T{T(v.Layout.Risers), v.Layout.Riser, T(v.Layout.Treads), v.Layout.TotalRun, v.Layout.Angle, v.Layout.NosingLine, v.Layout.StepSum, wholeTaskFlag[T](v.AllOk), v.OpeningStart}, e
	case "roof_areas":
		v, e := NewRoofAreas(RoofKind(a[0]), a[1], a[2], a[3], a[4])
		return []T{v.PlanArea, v.RoofArea, v.EaveLength, v.RidgeLength, v.RakeLength, v.HipLength, v.GableWallArea, v.Rise, v.RafterLength}, e
	default:
		return nil, fmt.Errorf("unknown whole-task function %s", name)
	}
}

// Given a single riser or invalid kind, verify optional output and input errors.
func wholeTaskEdges[T Float](t *testing.T) {
	t.Helper()
	limits := &StairLimits[T]{0, 3, 0, 3, 0, 9}
	v, e := NewStairDesign(T(1), T(2), T(1), limits, T(3), T(2))
	replayAssert(t, e == nil && v.AllOk && !v.HasOpeningStart && v.OpeningStart == 0, "single riser has no opening")
	_, e = NewStairDesign(T(1), T(2), T(1), limits, T(2), T(3))
	replayAssert(t, replayErrorMatches("InvalidInput:min_clear", e), "single riser still checks clearance")
	_, e = NewStairDesign(T(1), T(0), T(1), nil, T(0), T(0))
	replayAssert(t, replayErrorMatches("InvalidInput:max_riser", e), "layout error precedes limits and opening")
	for _, kind := range []RoofKind{RoofGable, RoofHip} {
		roof, err := NewRoofAreas(kind, T(10), T(8), T(.5), T(.5))
		replayAssert(t, err == nil && roof.PlanArea == T(11)*T(9) && roof.RoofArea > roof.PlanArea && roof.RafterLength > 0, "roof includes overhang")
	}
	_, e = NewRoofAreas(RoofKind(2), T(1), T(1), T(1), T(0))
	replayAssert(t, replayErrorMatches("InvalidInput:kind", e), "unknown roof kind")
}

func TestWholeTaskEdges(t *testing.T) {
	wholeTaskEdges[float32](t)
	wholeTaskEdges[float64](t)
}

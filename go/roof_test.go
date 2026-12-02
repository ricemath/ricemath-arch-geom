package archgeom

import (
	"fmt"
	"math"
	"testing"
)

func hipValues[T Float](h HipValley[T]) []T {
	return []T{h.PlanLength, h.Length, h.Pitch, h.PlanAngle, h.Dihedral}
}

func cornerValues[T Float](a []T) ([]T, error) {
	h, e := HipValleyAtCorner(a[0], a[1], a[2], a[3])
	return hipValues(h), e
}

func TestNewHipValleyGableEndAreaReplay(t *testing.T) { roofReplay[float64](t); roofReplay[float32](t) }

func roofReplay[T Float](t *testing.T) {
	for i, f := range []func([]T) ([]T, error){func(a []T) ([]T, error) { h, e := NewHipValley(a[0], a[1], a[2]); return hipValues(h), e }, binary(RoofSurfaceArea[T]), binary(GableEndArea[T])} {
		rows, errs := 44, 4
		if is32[T]() {
			rows, errs = 40, 5
		}
		if i > 0 {
			rows, errs = 8, 3
			if is32[T]() {
				errs = 4
			}
		}
		r := replay(t, []string{"hip_valley", "roof_surface_area", "gable_end_area"}[i], "-", f)
		t.Logf("roof %T: %+v", T(0), r)
		replayAssert(t, r.rows == rows && r.errorRows == errs, "roof counts")
	}
	extraReplay[T](t, "roof_corner", 46)
	cornerProperties[T](t)
}

func TestNewHipValleyAndRoofSurfaceAreaProperties(t *testing.T) {
	for _, c := range [][2]float64{{1, 1}, {1, .5}, {1, 2}, {1, .75}, {3, 1}} {
		h, e := NewHipValley(c[0], c[1], c[1])
		replayAssert(t, e == nil, fmt.Sprint(e))
		near(t, h.PlanAngle, math.Pi/4)
		near(t, h.Length, c[0]*math.Sqrt(2+c[1]*c[1])/c[1])
	}
	for _, c := range [][3]float64{{1, .5, .75}, {2.4, .5, 1}, {1, 1. / 3, 1.5}, {1.75, .5, .8}} {
		a, e := NewHipValley(c[0], c[1], c[2])
		b, f := NewHipValley(c[0], c[2], c[1])
		replayAssert(t, e == nil && f == nil, "hips")
		near(t, a.PlanAngle+b.PlanAngle, math.Pi/2)
		near(t, a.PlanLength, b.PlanLength)
		near(t, a.Length, b.Length)
	}
	for _, c := range [][2]float64{{120, .5}, {55.5, 0}, {1, 1e-8}, {88, 1.25}, {4, 1}} {
		a, e := RoofSurfaceArea(c[0], c[1])
		f, err := SlopeFactor(c[1])
		replayAssert(t, e == nil && err == nil, "roof area")
		near(t, a, c[0]*f)
	}
	a, e := GableEndArea(8., .5)
	replayAssert(t, e == nil && a == 8, "gable example")
}

func cornerProperties[T Float](t *testing.T) {
	for _, c := range []T{.001, .5, 1, 2, 2.8, T(math.Pi - .001)} {
		h, e := HipValleyAtCorner(T(2), 1, 1, c)
		a, f := HipValleyAtCorner(T(2), .5, 1, c)
		b, g := HipValleyAtCorner(T(2), 1, .5, c)
		tol := 64 * epsilon[T]() / abs(sin(c))
		replayAssert(t, e == nil && f == nil && g == nil && abs(h.PlanAngle-c/2) <= tol && abs(T(a.PlanAngle+b.PlanAngle)-c) <= tol, "corner symmetry")
	}
	a, e := NewHipValley(T(2), .5, 1)
	b, f := HipValleyAtCorner(T(2), .5, 1, T(math.Pi/2))
	replayAssert(t, e == nil && f == nil, "right corner")
	for i, x := range hipValues(a) {
		replayAssert(t, abs(x-hipValues(b)[i]) <= 16*epsilon[T]()*abs(x), "right corner fields")
	}
	for _, bad := range []T{T(math.NaN()), T(math.Inf(1)), -1, 0, T(math.Pi)} {
		_, e := HipValleyAtCorner(T(1), 1, 1, bad)
		replayAssert(t, replayErrorMatches("InvalidInput:corner", e), "corner")
	}
	for _, bad := range []T{T(math.NaN()), T(math.Inf(1)), -1, 0} {
		for i, name := range []string{"rise", "pitch_a", "pitch_b"} {
			a := []T{1, 1, 1}
			for j := i; j < 3; j++ {
				a[j] = bad
			}
			_, e := HipValleyAtCorner(a[0], a[1], a[2], T(math.NaN()))
			_, f := NewHipValley(a[0], a[1], a[2])
			replayAssert(t, replayErrorMatches("InvalidInput:"+name, e) && replayErrorMatches("InvalidInput:"+name, f), name)
		}
		_, e := GableEndArea(bad, T(1))
		replayAssert(t, replayErrorMatches("InvalidInput:span", e), "span")
		_, e = RoofSurfaceArea(bad, T(1))
		replayAssert(t, replayErrorMatches("InvalidInput:plan_area", e), "plan area")
		if bad == 0 {
			continue
		}
		_, e = RoofSurfaceArea(T(1), bad)
		_, f := GableEndArea(T(1), bad)
		replayAssert(t, replayErrorMatches("InvalidInput:pitch", e) && replayErrorMatches("InvalidInput:pitch", f), "pitch")
	}
}

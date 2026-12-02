package archgeom

import (
	"errors"
	"math"
	"testing"
)

func arcValues[T Float](p ArcSegment[T]) []T {
	return []T{p.Radius, p.Angle, p.Chord, p.Rise, p.ArcLength, p.Area}
}
func TestArcSegmentReplay(t *testing.T) { arcReplay[float64](t); arcReplay[float32](t) }
func arcReplay[T Float](t *testing.T) {
	for i, name := range []string{"arc_from_chord_rise", "arc_from_radius_angle"} {
		rows, errs := 64, 4
		f := ArcFromChordRise[T]
		if i == 1 {
			rows = 58
			f = ArcFromRadiusAngle[T]
		} else if is32[T]() {
			rows = 59
			errs = 5
		}
		r := replay(t, name, "-", func(a []T) ([]T, error) { p, e := f(a[0], a[1]); return arcValues(p), e })
		t.Logf("%s %T: %+v", name, T(0), r)
		replayAssert(t, r.rows == rows && r.errorRows == errs, "arc replay counts")
	}
}

func TestArcSegmentRoundTripAndSemicircle(t *testing.T) {
	for _, c := range [][2]float64{{4, .5}, {4, 3}, {3.6, .9}, {4, 2}} {
		a, e := ArcFromChordRise(c[0], c[1])
		b, f := ArcFromRadiusAngle(a.Radius, a.Angle)
		replayAssert(t, e == nil && f == nil && abs(b.Chord-c[0]) <= 64*epsilon[float64]()*c[0] && abs(b.Rise-c[1]) <= 64*epsilon[float64]()*c[1], "arc round trip")
		if c[1] == 2 {
			polygonClose(t, a.Angle, math.Pi)
			polygonClose(t, a.Area, math.Pi*a.Radius*a.Radius/2)
		}
	}
	polygonClose(t, segmentSeries(1.0), 1-math.Sin(1))
}

func TestArcFromChordRiseInvalidInputs(t *testing.T) { arcInvalid[float64](t); arcInvalid[float32](t) }

func arcInvalid[T Float](t *testing.T) {
	n := fromF64[T](math.NaN())
	for _, c := range []struct {
		a, b         T
		name, reason string
	}{{0, 1, "chord", "must be finite and greater than 0"}, {1, n, "rise", "must be finite"}, {n, 0, "chord", "must be finite"}, {1, -1, "rise", "must be finite and greater than 0"}} {
		_, e := ArcFromChordRise(c.a, c.b)
		var v *InvalidInputError
		replayAssert(t, errors.As(e, &v) && v.Name == c.name && v.Reason == c.reason, "chord/rise argument")
	}
	for _, a := range []T{0, T(6.3), fromF64[T](2 * math.Pi), n} {
		_, e := ArcFromRadiusAngle(T(1), a)
		replayAssert(t, replayErrorMatches("InvalidInput:angle", e), "angle argument")
	}
	_, e := ArcFromRadiusAngle(T(0), n)
	replayAssert(t, replayErrorMatches("InvalidInput:radius", e), "radius checked first")
}

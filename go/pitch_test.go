package archgeom

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func TestPitchReplay(t *testing.T) { pitchReplay[float64](t); pitchReplay[float32](t) }
func pitchReplay[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name       string
		rows, errs int
		f          func([]T) ([]T, error)
	}{
		{"pitch_angle", 16, 4, binary(PitchAngle[T])},
		{"pitch_from_angle", 14, 4, unary(PitchFromAngle[T])},
		{"slope_factor", 13, 3, unary(SlopeFactor[T])},
		{"rafter_length", 12, 4, binary(RafterLength[T])},
	} {
		if is32[T]() && tc.name == "rafter_length" {
			tc.errs++
		}
		r := replay(t, tc.name, "-", tc.f)
		t.Logf("%s %T: %+v", tc.name, T(0), r)
		if r.rows != tc.rows || r.errorRows != tc.errs {
			t.Errorf("unexpected counts: %+v", r)
		}
	}
}

func TestPitchAngleRoundTrip(t *testing.T) {
	for _, rise := range []float64{1, 6, 12, 30, 5} {
		a, err := PitchAngle(rise, 12)
		if err != nil {
			t.Fatal(err)
		}
		p, err := PitchFromAngle(a)
		if err != nil {
			t.Fatal(err)
		}
		if math.Abs(p-rise/12) > 8*epsilon[float64]()*(rise/12) {
			t.Errorf("round trip %g", rise)
		}
	}
}

func TestRafterLengthIsRunTimesSlopeFactor(t *testing.T) {
	for _, c := range [][2]float32{{4, .75}, {12, .5}, {3.3, 1.25}} {
		l, e := RafterLength(c[0], c[1])
		if e != nil {
			t.Fatal(e)
		}
		f, e := SlopeFactor(c[1])
		if e != nil {
			t.Fatal(e)
		}
		if abs(l-c[0]*f) > 2*epsilon[float32]()*l {
			t.Error("rafter identity")
		}
	}
	l, e := RafterLength(4.0, .75)
	if e != nil || math.Abs(l-5) > 4*epsilon[float64]() {
		t.Fatalf("triangle: %g %v", l, e)
	}
	f, e := SlopeFactor(float32(.75))
	if e != nil || abs(f-1.25) > 2*epsilon[float32]() {
		t.Fatalf("factor: %g %v", f, e)
	}
}

func TestPitchAngleInputsAreChecked(t *testing.T) { pitchInputs[float64](t); pitchInputs[float32](t) }

func pitchInputs[T Float](t *testing.T) {
	t.Helper()
	for _, c := range []struct {
		f            func() (T, error)
		name, reason string
	}{
		{func() (T, error) { return PitchAngle(T(-1), T(0)) }, "rise", "must be finite and not negative"},
		{func() (T, error) { return PitchAngle(T(1), T(0)) }, "run", "must be finite and greater than 0"},
		{func() (T, error) { return PitchFromAngle(fromF64[T](math.Pi / 2)) }, "angle", "must be in [0, pi/2)"},
		{func() (T, error) { return PitchFromAngle(fromF64[T](math.NaN())) }, "angle", "must be finite"},
		{func() (T, error) { return SlopeFactor(T(-.5)) }, "pitch", "must be finite and not negative"},
		{func() (T, error) { return RafterLength(T(1), fromF64[T](math.Inf(1))) }, "pitch", "must be finite"},
		{func() (T, error) { return RafterLength(T(0), T(-1)) }, "run", "must be finite and greater than 0"},
	} {
		_, e := c.f()
		var v *InvalidInputError
		if !errors.As(e, &v) || v.Name != c.name || v.Reason != c.reason {
			t.Errorf("input: %v", e)
		}
	}
	_, e := RafterLength(float32(1e30), float32(1e10))
	if !errors.Is(e, ErrNotFinite) {
		t.Errorf("overflow: %v", e)
	}
}

func TestReplayRejectsPerturbation(t *testing.T) {
	r, failures := replayRows[float64](t, "pitch_angle", "-", func(a []float64) ([]float64, error) {
		v, e := PitchAngle(a[0], a[1])
		return []float64{v * (1 + 1e-6)}, e
	})
	if r.rows != 16 || len(failures) == 0 || !strings.HasPrefix(failureMessage(failures), "failed rows") {
		t.Fatal("replay accepted perturbation")
	}
	_, failures = replayRows(t, "missing", "-", unary(SlopeFactor[float32]))
	if len(failures) == 0 {
		t.Fatal("missing rows accepted")
	}
}

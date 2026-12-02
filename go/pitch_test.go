package archgeom

import (
	"errors"
	"fmt"
	"math"
	"slices"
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
		pitchAssert(t, !(r.rows != tc.rows || r.errorRows != tc.errs), fmt.Sprint("unexpected counts: %+v", r))
	}
}

func TestPitchAngleRoundTrip(t *testing.T) {
	for _, rise := range []float64{1, 6, 12, 30, 5} {
		a, err := PitchAngle(rise, 12)
		p, err := PitchFromAngle(a)
		pitchAssert(t, !(err != nil || math.Abs(p-rise/12) > 8*epsilon[float64]()*(rise/12)), fmt.Sprint("round trip %g", rise))
	}
}

func TestRafterLengthIsRunTimesSlopeFactor(t *testing.T) {
	for _, c := range [][2]float32{{4, .75}, {12, .5}, {3.3, 1.25}} {
		l, e := RafterLength(c[0], c[1])
		f, e := SlopeFactor(c[1])
		pitchAssert(t, !(e != nil || abs(l-c[0]*f) > 2*epsilon[float32]()*l), fmt.Sprint("rafter identity"))
	}
	l, e := RafterLength(4.0, .75)
	pitchAssert(t, !(e != nil || math.Abs(l-5) > 4*epsilon[float64]()), fmt.Sprint("triangle: %g %v", l, e))
	f, e := SlopeFactor(float32(.75))
	pitchAssert(t, !(e != nil || abs(f-1.25) > 2*epsilon[float32]()), fmt.Sprint("factor: %g %v", f, e))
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
		pitchAssert(t, !(!errors.As(e, &v) || v.Name != c.name || v.Reason != c.reason), fmt.Sprint("input: %v", e))
	}
	_, e := RafterLength(float32(1e30), float32(1e10))
	pitchAssert(t, !(!errors.Is(e, ErrNotFinite)), fmt.Sprint("overflow: %v", e))
}

func TestReplayRejectsPerturbation(t *testing.T) {
	r, failures := replayRows[float64](t, "pitch_angle", "-", func(a []float64) ([]float64, error) {
		v, e := PitchAngle(a[0], a[1])
		return []float64{v * (1 + 1e-6)}, e
	})
	pitchAssert(t, !(r.rows != 16 || len(failures) == 0 || !strings.HasPrefix(failureMessage(failures), "failed rows")), fmt.Sprint("replay accepted perturbation"))
	_, failures = replayRows(t, "missing", "-", unary(SlopeFactor[float32]))
	pitchAssert(t, !(len(failures) == 0), fmt.Sprint("missing rows accepted"))
}

func pitchAssert(t *testing.T, ok bool, detail string) {
	t.Helper()
	if !ok {
		t.Fatal(detail)
	}
}
func TestPitchFloatHelpers(t *testing.T) { floatHelpers[float32](t); floatHelpers[float64](t) }
func floatHelpers[T Float](t *testing.T) {
	t.Helper()
	got := []T{fromU32[T](3), sqrt(T(4)), sin(T(0)), cos(T(0)), atan(T(0)), floor(T(2.5)), ceil(T(-.5)), fmin(T(1), T(2)), fmax(T(1), T(2))}
	pitchAssert(t, slices.Equal(got, []T{3, 2, 0, 1, 0, 2, 0, 1, 2}), "float wrappers")
	n := fromF64[T](math.NaN())
	z := fromF64[T](math.Copysign(0, -1))
	pitchAssert(t, fmin(n, T(2)) == 2 && isNaN(fmin(T(2), n)) && fmax(n, T(2)) == 2 && isNaN(fmax(T(2), n)), "NaN selection")
	pitchAssert(t, math.Signbit(toF64(fmin(T(0), z))) && math.Signbit(toF64(fmax(T(0), z))) && !math.Signbit(toF64(abs(z))), "signed zero")
	for _, v := range []T{0, 16, 16777216, -1, 2.5, n, fromF64[T](math.Inf(1))} {
		count, ok := toCount(v)
		want := v >= 0 && v <= 16777216 && floor(v) == v
		pitchAssert(t, ok == want && (!ok || T(count) == v), "count conversion")
	}
}

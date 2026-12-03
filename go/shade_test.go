package archgeom

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-arch-geom-rust/go/internal/fixture"
)

func anglesValues[T Float](a []T) ([]T, error) {
	s, e := NewShadowAngles(a[0], a[1], a[2])
	f := T(0)
	if s.Facing {
		f = 1
	}
	return []T{s.Horizontal, s.Vertical, f}, e
}

func quaternary[T Float](f func(T, T, T, T) (T, error)) func([]T) ([]T, error) {
	return func(a []T) ([]T, error) { v, e := f(a[0], a[1], a[2], a[3]); return []T{v}, e }
}

func finiteShade[T Float](a []T) (T, error) {
	return FiniteOverhangShade(&FiniteOverhang[T]{Projection: a[0], Gap: a[3], Left: a[4], Right: a[5]}, a[1], a[2], a[6], a[7])
}

func TestNewShadowAngles5FunctionsReplay(t *testing.T) {
	shadeReplay[float64](t)
	shadeReplay[float32](t)
}

func shadeReplay[T Float](t *testing.T) {
	for _, c := range []struct {
		name       string
		f          func([]T) ([]T, error)
		rows, errs int
	}{
		{"shadow_angles", anglesValues[T], 124, 4},
		{"overhang_shade", quaternary(OverhangShade[T]), 12, 5},
		{"overhang_projection", quaternary(OverhangProjection[T]), 9, 4},
		{"fin_shade", quaternary(FinShade[T]), 10, 4},
	} {
		r := replay(t, c.name, "-", c.f)
		t.Logf("%s %T: %+v", c.name, T(0), r)
		replayAssert(t, r.rows == c.rows && r.errorRows == c.errs, "shade counts "+c.name)
	}
	finiteReplay[T](t)
	finiteProperties[T](t)
}

func finiteReplay[T Float](t *testing.T) {
	suffix := map[bool]string{false: ".tsv", true: "_f32.tsv"}[is32[T]()]
	table, e := fixture.Read("../tests/data/finite_overhang" + suffix)
	replayAssert(t, e == nil, fmt.Sprint(e))
	replayAssert(t, strings.Join(table.Columns, " ") == "function method case args index error o scale k x", "columns")
	var r replayReport
	for _, f := range table.Rows {
		args, e := fixture.Floats(f[3], ",")
		replayAssert(t, e == nil && len(args) == 8 && f[0] == "finite_overhang_shade", fmt.Sprint(f, e))
		a := make([]T, len(args))
		for i, v := range args {
			a[i] = T(v)
		}
		y, e := finiteShade(a)
		r.rows++
		if f[5] != "-" {
			r.errorRows++
			replayAssert(t, replayErrorMatches(f[5], e), fmt.Sprint(f, e))
			continue
		}
		replayAssert(t, e == nil, fmt.Sprint(f, e))
		c := replayCase{oracle: fixtureNumber(t, f[6]), scale: fixtureNumber(t, f[7]), k: fixtureNumber(t, f[8]), x: fixtureNumber(t, f[9])}
		replayAssert(t, len(checkReplayValue(&c, []T{y}, &r)) == 0, fmt.Sprint(f, y))
	}
	t.Logf("finite_overhang %T: %+v", T(0), r)
	replayAssert(t, r.rows == 40 && r.errorRows == 10, "finite counts")
}

func finiteProperties[T Float](t *testing.T) {
	tol := 64 * float64(epsilon[T]())
	for _, angle := range []float64{-1.4, -0.2, 0, 0.7, 1.4} {
		a := []T{1, 2, 3, .2, .3, .7, 1, T(angle)}
		y, e := finiteShade(a)
		replayAssert(t, e == nil, fmt.Sprint(e))
		a[4], a[5], a[7] = a[5], a[4], -a[7]
		m, e := finiteShade(a)
		replayAssert(t, e == nil, fmt.Sprint(e))
		replayAssert(t, math.Abs(float64(m-y)) <= tol, "mirror")
		a[0] = 2
		larger, e := finiteShade(a)
		replayAssert(t, e == nil, fmt.Sprint(e))
		replayAssert(t, float64(larger)+tol >= float64(y) && larger >= 0 && larger <= 1, "monotone")
		a[4], a[5] = 1e6, 1e6
		long, e := finiteShade(a)
		replayAssert(t, e == nil, fmt.Sprint(e))
		inf, e := OverhangShade(a[0], a[3], a[2], a[6])
		replayAssert(t, e == nil && math.Abs(float64(long-inf)) <= tol, "infinite")
	}
	for i := range 8 {
		for _, bad := range []T{T(math.NaN()), T(math.Inf(1))} {
			a := []T{1, 1, 1, 1, 1, 1, 1, 1}
			a[i] = bad
			_, e := finiteShade(a)
			var in *InvalidInputError
			replayAssert(t, errors.As(e, &in), fmt.Sprint(i, e))
		}
	}
}

func TestOverhangProjectionRoundTrip(t *testing.T) {
	for _, c := range [][3]float64{{0, 2, .3}, {.2, 1.5, .8}, {2, 4, 1.2}} {
		for _, fraction := range []float64{.25, .5, 1} {
			p, e := OverhangProjection(c[0], c[1], c[2], fraction)
			replayAssert(t, e == nil, fmt.Sprint(e))
			f, e := OverhangShade(p, c[0], c[1], c[2])
			replayAssert(t, e == nil && math.Abs(f-fraction) <= 16*epsilon[float64](), fmt.Sprint(f, fraction))
		}
	}
}

func TestFinShadeIsSymmetric(t *testing.T) {
	for _, angle := range []float64{0, .2, .7, 1.4} {
		p, e := FinShade(.8, .1, 1.5, angle)
		n, f := FinShade(.8, .1, 1.5, -angle)
		replayAssert(t, e == nil && f == nil && math.Abs(p-n) <= epsilon[float64](), "fin symmetry")
	}
}

func TestNewShadowAnglesHorizontalAngleWrapsAFullTurn(t *testing.T) {
	for _, d := range []float64{-6, -3, -.1, 0} {
		a, e := NewShadowAngles(.5, d, 0)
		b, f := NewShadowAngles(.5, d+2*math.Pi, 0)
		replayAssert(t, e == nil && f == nil && math.Abs(a.Horizontal-b.Horizontal) <= 8*epsilon[float64](), "wrap")
	}
}

func TestNewShadowAnglesInvalidInputsNameTheArgument(t *testing.T) {
	name := func(e error) string {
		var in *InvalidInputError
		replayAssert(t, errors.As(e, &in), fmt.Sprint(e))
		return in.Name
	}
	_, e := NewShadowAngles(2., 0, 0)
	replayAssert(t, name(e) == "altitude", "altitude")
	_, e = NewShadowAngles(.5, 7, 0)
	replayAssert(t, name(e) == "azimuth", "azimuth")
	_, e = NewShadowAngles(.5, 0, -7)
	replayAssert(t, name(e) == "wall_azimuth", "wall_azimuth")
	_, e = OverhangProjection(.2, 1, .5, 1.5)
	replayAssert(t, name(e) == "fraction", "fraction")
	_, e = OverhangProjection(.2, 1, 0, .5)
	replayAssert(t, name(e) == "vertical_angle", "vertical_angle")
}

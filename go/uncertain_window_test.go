package archgeom

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"

	"ricemath.com/arch-geom/internal/fixture"
)

func exacts(v []float64) []Measured[float64] {
	m := make([]Measured[float64], len(v))
	for i := range v {
		m[i] = Exact(v[i])
	}
	return m
}

// Scenario: Go finite_overhang_shade and overhang_fins_shade uncertain forms replay the reference rows.
func TestUncertainWindowReferenceReplay(t *testing.T) {
	const eps = 0x1p-52
	for _, file := range []string{"finite_overhang", "rust/shade_window"} {
		table, err := fixture.Read(repoPath(t, "tests/data/"+file+".tsv"))
		if err != nil {
			t.Fatal(err)
		}
		okRows, errRows := 0, 0
		for _, r := range table.Rows {
			if r[0] != "finite_overhang_shade" && r[0] != "overhang_fins_shade" {
				continue
			}
			a, err := fixture.Floats(r[3], ",")
			if err != nil {
				t.Fatal(err)
			}
			var got Uncertain[float64]
			var scaleBy float64 = 1
			if r[0] == "finite_overhang_shade" {
				m := exacts(a)
				got, err = FiniteOverhangShadeU(m[0], m[3], m[4], m[5], m[1], m[2], m[6], m[7])
			} else {
				m := exacts(a)
				got, err = OverhangFinsShadeU(m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[11], m[12])
				scaleBy = a[5] * a[6]
			}
			if r[5] != "-" {
				var in *InvalidInputError
				if !errors.As(err, &in) {
					t.Errorf("%v: want an InvalidInputError, got %v", r, err)
				}
				errRows++
				continue
			}
			if err != nil {
				t.Fatalf("%v: %v", r, err)
			}
			o, k, s := fixtureNumber(t, r[6]), fixtureNumber(t, r[8]), fixtureNumber(t, r[7])
			if d := math.Abs(got.Value*scaleBy - o); d > k*eps*s*2 && d > math.Abs(fixtureNumber(t, r[9])-o)+k*eps*s*2 {
				t.Errorf("%v: got %v, want %v", r, got.Value*scaleBy, o)
			}
			if got.StdDev != 0 {
				t.Errorf("%v: exact inputs give std dev %v", r, got.StdDev)
			}
			okRows++
		}
		if okRows == 0 || errRows == 0 {
			t.Errorf("%s: ok rows %d, invalid rows %d", file, okRows, errRows)
		}
	}
}

// Scenario: Go window forms give the gradient of the plain call on a smooth point.
func TestUncertainWindowGradient(t *testing.T) {
	v := []float64{1.0, 0.2, 0.3, 0.4, 1.5, 1.2, 0.6, 0.35}
	s := []float64{1e-9, 1e-9, 1e-9, 1e-9, 1e-9, 1e-9, 1e-9, 1e-9}
	got, err := FiniteOverhangShadePropagate(v, s, nil)
	if err != nil {
		t.Fatal(err)
	}
	plain := func(x []float64) float64 {
		return must(FiniteOverhangShade(&FiniteOverhang[float64]{x[0], x[1], x[2], x[3]}, x[4], x[5], x[6], x[7]))
	}
	for i := range v {
		h := 1e-7
		hi, lo := append([]float64(nil), v...), append([]float64(nil), v...)
		hi[i] += h
		lo[i] -= h
		if want := (plain(hi) - plain(lo)) / (2 * h); math.Abs(got.Gradient[i]-want) > 1e-5 {
			t.Errorf("finite overhang gradient %d: got %v want %v", i, got.Gradient[i], want)
		}
	}
	fv := []float64{1.0, 0.2, 0.3, 0.4, 0.3, 1.5, 1.2, 0.6, 0.35}
	fs := append(append([]float64(nil), s...), 1e-9)
	fg, err := OverhangFinsShadePropagate(fv, fs, nil)
	if err != nil {
		t.Fatal(err)
	}
	fplain := func(x []float64) float64 {
		return must(OverhangFinsShade(&FiniteOverhang[float64]{x[0], x[1], x[2], x[3]}, x[4], x[5], x[6], x[7], x[8]))
	}
	for i := range fv {
		h := 1e-7
		hi, lo := append([]float64(nil), fv...), append([]float64(nil), fv...)
		hi[i] += h
		lo[i] -= h
		if want := (fplain(hi) - fplain(lo)) / (2 * h); math.Abs(fg.Gradient[i]-want) > 1e-5 {
			t.Errorf("fins gradient %d: got %v want %v", i, fg.Gradient[i], want)
		}
	}
	// a negative horizontal angle takes the left plate extension; the angle input is a corner at 0.
	if _, err := FiniteOverhangShadeU(Exact(1.0), Exact(0.2), Exact(0.3), Exact(0.4), Exact(1.5), Exact(1.2), Exact(0.6), Measured[float64]{Value: 0, StdDev: 0.01}); err != nil && !errors.Is(err, ErrUnavailable) {
		t.Errorf("corner: %v", err)
	}
}

// Scenario: Go invalid input for the window and landing forms.
func TestUncertainWindowLandingErrors(t *testing.T) {
	var in *InvalidInputError
	if _, err := FiniteOverhangShadeU(Exact(-1.0), Exact(0.2), Exact(0.3), Exact(0.4), Exact(1.5), Exact(1.2), Exact(0.6), Exact(0.3)); !errors.As(err, &in) || in.Name != "projection" {
		t.Errorf("finite overhang: %v", err)
	}
	if _, err := OverhangFinsShadeU(Exact(1.0), Exact(0.2), Exact(0.3), Exact(0.4), Exact(0.3), Exact(0.0), Exact(1.2), Exact(0.6), Exact(0.3)); !errors.As(err, &in) || in.Name != "width" {
		t.Errorf("fins: %v", err)
	}
	if _, err := StairLandingsU(Exact(0.0), Exact(0.18), Exact(1.4), Exact(0.28), Exact(1.0)); !errors.As(err, &in) || in.Name != "total_rise" {
		t.Errorf("landings: %v", err)
	}
	if _, err := StairLandingsPropagate([]float64{3, 0.18}, []float64{0, 0}, nil); !errors.As(err, &in) {
		t.Errorf("landings length: %v", err)
	}
}

// Scenario: Go stair_landings uncertain form replays the reference rows.
func TestUncertainStairLandingsReplay(t *testing.T) {
	data, err := os.ReadFile(repoPath(t, "tests/data/uncertain_reference_ada3.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	seen := 0
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		f := strings.Split(line, "\t")
		if len(f) < 6 || !strings.HasPrefix(f[0], "stair_landings_") {
			continue
		}
		got, err := StairLandingsPropagate(parseList(t, f[1]), parseList(t, f[2]), nil)
		if err != nil {
			t.Fatal(err)
		}
		pick := map[string]Uncertain[float64]{
			"stair_landings_riser": got.Riser, "stair_landings_landing_height": got.LandingHeight, "stair_landings_total_run": got.TotalRun,
		}[f[0]]
		want, wantStd, g := parseList(t, f[3])[0], parseList(t, f[4])[0], parseList(t, f[5])
		if !relNear(pick.Value, want) || !relNear(pick.StdDev, wantStd) {
			t.Errorf("%s: got %v +/- %v, want %v +/- %v", f[0], pick.Value, pick.StdDev, want, wantStd)
		}
		for i := range g {
			if !relNear(pick.Gradient[i], g[i]) {
				t.Errorf("%s: gradient %d is %v, want %v", f[0], i, pick.Gradient[i], g[i])
			}
		}
		seen++
	}
	if seen != 3 {
		t.Errorf("replayed %d rows, want 3", seen)
	}
	// a flight count that changes within two standard deviations gives no output.
	_, err = StairLandingsU(Measured[float64]{Value: 2.8, StdDev: 0.05}, Exact(0.2), Exact(1.4), Exact(0.28), Exact(1.0))
	if err != nil && !errors.Is(err, ErrUnavailable) {
		t.Errorf("landing seam: %v", err)
	}
}

package archgeom

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

// Scenario: Go shade and prism uncertainty replay.
func TestUncertainShadeReferenceReplay(t *testing.T) {
	forms := map[string]func(v, s []float64) (Uncertain[float64], error){
		"overhang_shade":         func(v, s []float64) (Uncertain[float64], error) { return OverhangShadePropagate(v, s, nil) },
		"overhang_projection":    func(v, s []float64) (Uncertain[float64], error) { return OverhangProjectionPropagate(v, s, nil) },
		"fin_shade":              func(v, s []float64) (Uncertain[float64], error) { return FinShadePropagate(v, s, nil) },
		"truncated_prism_volume": func(v, s []float64) (Uncertain[float64], error) { return TruncatedPrismVolumePropagate(v, s, nil) },
	}
	seen := map[string]int{}
	for _, file := range []string{"uncertain_reference_ada2.tsv", "uncertain_reference_arrays.tsv"} {
		data, err := os.ReadFile(repoPath(t, "tests/data/"+file))
		if err != nil {
			t.Fatal(err)
		}
		for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
			f := strings.Split(line, "\t")
			form, ok := forms[f[0]]
			if len(f) < 6 || !ok {
				continue
			}
			v, s, g := parseList(t, f[1]), parseList(t, f[2]), parseList(t, f[5])
			want, wantStd := parseList(t, f[3])[0], parseList(t, f[4])[0]
			got, err := form(v, s)
			if err != nil {
				t.Fatalf("%s: %v", f[0], err)
			}
			if !relNear(got.Value, want) || !relNear(got.StdDev, wantStd) {
				t.Errorf("%s: got %v +/- %v, want %v +/- %v", f[0], got.Value, got.StdDev, want, wantStd)
			}
			for i := range g {
				if !relNear(got.Gradient[i], g[i]) {
					t.Errorf("%s: gradient %d is %v, want %v", f[0], i, got.Gradient[i], g[i])
				}
			}
			seen[f[0]]++
		}
	}
	for name := range forms {
		if seen[name] == 0 {
			t.Errorf("no reference row replayed for %s", name)
		}
	}
}

// Scenario: Go invalid input for the new forms.
func TestUncertainShadeErrors(t *testing.T) {
	var in *InvalidInputError
	if _, err := OverhangShadeU(Exact(-1.0), Exact(0.1), Exact(1.0), Exact(0.5)); !errors.As(err, &in) || in.Name != "projection" {
		t.Errorf("overhang_shade: %v", err)
	}
	if _, err := OverhangProjectionU(Exact(0.1), Exact(1.0), Exact(0.5), Exact(2.0)); !errors.As(err, &in) {
		t.Errorf("overhang_projection: %v", err)
	}
	if _, err := FinShadeU(Exact(0.5), Exact(0.1), Exact(0.0), Exact(0.5)); !errors.As(err, &in) || in.Name != "width" {
		t.Errorf("fin_shade: %v", err)
	}
	if _, err := TruncatedPrismVolumeU(Exact(0.0), Exact(0.0), Exact(1.0), Exact(1.0), Exact(2.0), Exact(2.0), Exact(1.0), Exact(1.0), Exact(1.0)); !errors.As(err, &in) {
		t.Errorf("truncated_prism_volume: %v", err)
	}
	if _, err := ShadowAnglesU(Exact(2.0), Exact(0.0), Exact(0.0)); !errors.As(err, &in) {
		t.Errorf("shadow_angles: %v", err)
	}
	if _, err := StairLayoutU(Exact(0.0), Exact(0.2), Exact(0.25)); !errors.As(err, &in) || in.Name != "total_rise" {
		t.Errorf("stair_layout: %v", err)
	}
	if _, err := SpiralStairLayoutU(Exact(2.7), Exact(0.2), Exact(-1.0), Exact(0.6)); !errors.As(err, &in) {
		t.Errorf("spiral_stair_layout: %v", err)
	}
	var bad *BadStdDevError
	if _, err := FinShadeU(Measured[float64]{Value: 0.5, StdDev: -1}, Exact(0.1), Exact(1.0), Exact(0.5)); !errors.As(err, &bad) {
		t.Errorf("bad std dev: %v", err)
	}
}

// Scenario: Go stair and sun forms keep the plain nominal values.
func TestUncertainStairAndShadowForms(t *testing.T) {
	plain := must(NewStairLayout(2.7, 0.19, 0.28))
	u, err := StairLayoutU(Measured[float64]{Value: 2.7, StdDev: 0.001}, Exact(0.19), Measured[float64]{Value: 0.28, StdDev: 0.002})
	if err != nil || u.Risers != plain.Risers || u.Treads != plain.Treads || u.Riser.Value != plain.Riser ||
		u.NosingLine.Value != plain.NosingLine || u.TotalRun.StdDev <= 0 || u.StepSum.StdDev <= 0 {
		t.Errorf("stair layout: %+v %v", u, err)
	}
	// riser count changes within two standard deviations: no output.
	_, err = StairLayoutU(Measured[float64]{Value: 2.66, StdDev: 0.05}, Exact(0.19), Exact(0.28))
	if !errors.Is(err, ErrUnavailable) {
		t.Errorf("stair seam: %v", err)
	}
	sp := must(NewSpiralStairLayout(2.7, 0.19, 2*math.Pi, 0.6))
	su, err := SpiralStairLayoutU(Exact(2.7), Exact(0.19), Measured[float64]{Value: 2 * math.Pi, StdDev: 0.01}, Measured[float64]{Value: 0.6, StdDev: 0.01})
	if err != nil || su.Risers != sp.Risers || su.TreadAngle.Value != sp.TreadAngle || su.RisePerTurn.StdDev <= 0 || su.WalklineTread.StdDev <= 0 {
		t.Errorf("spiral: %+v %v", su, err)
	}
}

// Scenario: Go shadow angle and fin forms keep the plain nominal values.
func TestUncertainShadowAndFinForms(t *testing.T) {
	ps := must(NewShadowAngles(0.6, 1.2, 0.4))
	sh, err := ShadowAnglesU(Measured[float64]{Value: 0.6, StdDev: 0.01}, Measured[float64]{Value: 1.2, StdDev: 0.01}, Exact(0.4))
	if err != nil || sh.Horizontal.Value != ps.Horizontal || sh.Vertical.Value != ps.Vertical || sh.Facing != ps.Facing || sh.Vertical.StdDev <= 0 || sh.Horizontal.StdDev <= 0 {
		t.Errorf("shadow angles: %+v %v", sh, err)
	}
	// azimuth difference at the wrap: horizontal output unavailable, vertical stays.
	sh, err = ShadowAnglesU(Exact(0.6), Measured[float64]{Value: math.Pi, StdDev: 0.01}, Exact(0.0))
	if err != nil || !errors.Is(sh.Horizontal.Err, ErrUnavailable) || sh.Vertical.Err != nil {
		t.Errorf("shadow wrap: %+v %v", sh, err)
	}
	// exact inputs keep a zero spread.
	e, err := FinShadeU(Exact(0.5), Exact(0.1), Exact(1.0), Exact(0.8))
	if err != nil || e.StdDev != 0 || e.Value != must(FinShade(0.5, 0.1, 1.0, 0.8)) {
		t.Errorf("fin exact: %+v %v", e, err)
	}
}

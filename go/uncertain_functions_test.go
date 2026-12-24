package archgeom

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

type ufn struct {
	plain func(v []float64) (float64, error)
	u     func(m []Measured[float64]) (Uncertain[float64], error)
	prop  func(v, s []float64, c [][]float64) (Uncertain[float64], error)
}

func ufns() map[string]ufn {
	return map[string]ufn{
		"pitch_angle": {
			func(v []float64) (float64, error) { return PitchAngle(v[0], v[1]) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return PitchAngleU(m[0], m[1]) },
			PitchAnglePropagate[float64],
		},
		"pitch_from_angle": {
			func(v []float64) (float64, error) { return PitchFromAngle(v[0]) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return PitchFromAngleU(m[0]) },
			PitchFromAnglePropagate[float64],
		},
		"slope_factor": {
			func(v []float64) (float64, error) { return SlopeFactor(v[0]) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return SlopeFactorU(m[0]) },
			SlopeFactorPropagate[float64],
		},
		"rafter_length": {
			func(v []float64) (float64, error) { return RafterLength(v[0], v[1]) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return RafterLengthU(m[0], m[1]) },
			RafterLengthPropagate[float64],
		},
		"prismoidal_volume": {
			func(v []float64) (float64, error) { return PrismoidalVolume(v[0], v[1], v[2], v[3]) },
			func(m []Measured[float64]) (Uncertain[float64], error) {
				return PrismoidalVolumeU(m[0], m[1], m[2], m[3])
			},
			PrismoidalVolumePropagate[float64],
		},
		"average_end_area_volume": {
			func(v []float64) (float64, error) { return AverageEndAreaVolume(v[0], v[1], v[2]) },
			func(m []Measured[float64]) (Uncertain[float64], error) {
				return AverageEndAreaVolumeU(m[0], m[1], m[2])
			},
			AverageEndAreaVolumePropagate[float64],
		},
		"frustum_volume": {
			func(v []float64) (float64, error) { return FrustumVolume(v[0], v[1], v[2]) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return FrustumVolumeU(m[0], m[1], m[2]) },
			FrustumVolumePropagate[float64],
		},
		"cone_frustum_volume": {
			func(v []float64) (float64, error) { return ConeFrustumVolume(v[0], v[1], v[2]) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return ConeFrustumVolumeU(m[0], m[1], m[2]) },
			ConeFrustumVolumePropagate[float64],
		},
		"spherical_cap_volume": {
			func(v []float64) (float64, error) { return SphericalCapVolume(v[0], v[1]) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return SphericalCapVolumeU(m[0], m[1]) },
			SphericalCapVolumePropagate[float64],
		},
		"roof_surface_area": {
			func(v []float64) (float64, error) { return RoofSurfaceArea(v[0], v[1]) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return RoofSurfaceAreaU(m[0], m[1]) },
			RoofSurfaceAreaPropagate[float64],
		},
		"gable_end_area": {
			func(v []float64) (float64, error) { return GableEndArea(v[0], v[1]) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return GableEndAreaU(m[0], m[1]) },
			GableEndAreaPropagate[float64],
		},
	}
}

func parseList(t *testing.T, s string) []float64 {
	t.Helper()
	parts := strings.Split(s, ",")
	out := make([]float64, 0, len(parts))
	for _, f := range parts {
		v, err := strconv.ParseFloat(f, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, v)
	}
	return out
}

func relNear(a, b float64) bool { return math.Abs(a-b) <= 1e-12*math.Max(1, math.Abs(b)) }

// Scenario: Reference table replay.
func TestUncertainReferenceReplay(t *testing.T) {
	data, err := os.ReadFile(repoPath(t, "tests/data/uncertain_reference.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	fns := ufns()
	seen := 0
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		f := strings.Split(line, "\t")
		if len(f) < 6 || strings.HasPrefix(line, "#") {
			continue
		}
		fn, ok := fns[f[0]]
		if !ok {
			continue
		}
		v, s, g := parseList(t, f[1]), parseList(t, f[2]), parseList(t, f[5])
		want, wantStd := parseList(t, f[3])[0], parseList(t, f[4])[0]
		got, err := fn.prop(v, s, nil)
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
		seen++
	}
	if seen < 8 {
		t.Fatalf("only %d reference rows replayed", seen)
	}
}

// Scenario: Nominal bit identity and exact inputs.
func TestUncertainNominalBitsAndExact(t *testing.T) {
	inputs := map[string][]float64{
		"pitch_angle": {1.5, 2}, "pitch_from_angle": {0.5}, "slope_factor": {0.75}, "rafter_length": {4, 0.5},
		"prismoidal_volume": {4, 5, 6, 3}, "average_end_area_volume": {4, 6, 3}, "frustum_volume": {4, 9, 3},
		"cone_frustum_volume": {1, 2, 3}, "spherical_cap_volume": {2, 1.5}, "roof_surface_area": {40, 0.5},
		"gable_end_area": {6, 0.5},
	}
	for name, fn := range ufns() {
		v := inputs[name]
		plain, err := fn.plain(v)
		if err != nil {
			t.Fatal(name, err)
		}
		exact := make([]Measured[float64], len(v))
		std := make([]float64, len(v))
		for i := range v {
			exact[i] = Exact(v[i])
		}
		u, err := fn.u(exact)
		if err != nil || u.StdDev != 0 || math.Float64bits(u.Value) != math.Float64bits(plain) {
			t.Errorf("%s: exact inputs gave %v, %v", name, u, err)
		}
		for i := range std {
			std[i] = 0.01
		}
		meas := make([]Measured[float64], len(v))
		for i := range v {
			meas[i] = Measured[float64]{Value: v[i], StdDev: 0.01}
		}
		a, err1 := fn.u(meas)
		b, err2 := fn.prop(v, std, nil)
		if err1 != nil || err2 != nil || a.StdDev != b.StdDev || math.Float64bits(a.Value) != math.Float64bits(plain) {
			t.Errorf("%s: omitted correlation differs: %v %v", name, a, b)
		}
		id := make([][]float64, len(v))
		for i := range id {
			id[i] = make([]float64, len(v))
			id[i][i] = 1
		}
		c, err := fn.prop(v, std, id)
		if err != nil || !relNear(c.StdDev, a.StdDev) {
			t.Errorf("%s: identity correlation differs: %v %v", name, c, err)
		}
	}
}

// Scenario: Rust error parity.
func TestUncertainErrors(t *testing.T) {
	var in *InvalidInputError
	if _, err := PitchAngleU(Exact(-1.0), Exact(1.0)); !errors.As(err, &in) || in.Name != "rise" {
		t.Errorf("plain error expected, got %v", err)
	}
	var bad *BadStdDevError
	_, err := PitchAngleU(Measured[float64]{Value: 1, StdDev: -1}, Exact(1.0))
	if !errors.As(err, &bad) || bad.Input != "rise" || !errors.Is(err, ErrBadStdDev) {
		t.Errorf("bad std dev expected, got %v", err)
	}
	var bc *BadCorrelationError
	_, err = PitchAnglePropagate([]float64{1, 1}, []float64{0.1, 0.1}, [][]float64{{1, 2}, {2, 1}})
	if !errors.As(err, &bc) || !errors.Is(err, ErrBadCorrelation) {
		t.Errorf("bad correlation expected, got %v", err)
	}
	_, err = PitchAnglePropagate([]float64{1, 1}, []float64{0.1, 0.1}, [][]float64{{1, 1}, {1, 1}}[:1])
	if !errors.As(err, &bc) {
		t.Errorf("shape error expected, got %v", err)
	}
	// frustum slope is unbounded at a1 = 0: unavailable with a positive std_dev, fine when exact.
	var un *UnavailableError
	u, err := FrustumVolumeU(Measured[float64]{Value: 0, StdDev: 0.1}, Exact(4.0), Exact(3.0))
	if !errors.As(err, &un) || !errors.Is(err, ErrUnavailable) {
		t.Errorf("unavailable expected, got %v %v", u, err)
	}
	if u, err = FrustumVolumeU(Exact(0.0), Exact(4.0), Exact(3.0)); err != nil || u.StdDev != 0 {
		t.Errorf("exact zero area: %v %v", u, err)
	}
}

// Scenario: Rust warning parity.
func TestUncertainWarnings(t *testing.T) {
	u, err := PitchAngleU(Measured[float64]{Value: 0.01, StdDev: 0.01}, Exact(1.0))
	if err != nil || u.Warning == nil || u.Warning.Input != "rise" || u.Warning.String() != "near_limit: rise" {
		t.Errorf("near limit warning expected: %v %v", u, err)
	}
	u, err = SphericalCapVolumeU(Measured[float64]{Value: 2, StdDev: 0.01}, Measured[float64]{Value: 3.9, StdDev: 0.1})
	if err != nil || u.Warning == nil || u.Warning.Input != "height" {
		t.Errorf("height warning expected: %v %v", u, err)
	}
	u, err = PitchFromAngleU(Measured[float64]{Value: 1.55, StdDev: 0.02})
	if err != nil || u.Warning == nil || u.Warning.Input != "angle" {
		t.Errorf("angle warning expected: %v %v", u, err)
	}
}

func TestHipValleyUncertainty(t *testing.T) {
	plain, err := NewHipValley(3.0, 0.5, 0.75)
	if err != nil {
		t.Fatal(err)
	}
	u, err := HipValleyU(Measured[float64]{Value: 3, StdDev: 0.01}, Exact(0.5), Exact(0.75))
	if err != nil || u.Length.Value != plain.Length || u.Dihedral.Value != plain.Dihedral || u.Length.StdDev <= 0 {
		t.Errorf("hip valley: %+v %v", u, err)
	}
	c, err := HipValleyAtCornerU(Exact(3.0), Exact(0.5), Exact(0.75), Measured[float64]{Value: 1.5, StdDev: 0.01})
	pc := must(HipValleyAtCorner(3.0, 0.5, 0.75, 1.5))
	if err != nil || c.PlanLength.Value != pc.PlanLength || c.PlanAngle.StdDev <= 0 {
		t.Errorf("hip valley at corner: %+v %v", c, err)
	}
}

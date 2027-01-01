package archgeom

import (
	"errors"
	"fmt"
	"math"
	"os"
	"regexp"
	"slices"
	"strings"
	"testing"

	"ricemath.com/arch-geom/internal/fixture"
)

func ternaryVolume[T Float](f func(T, T, T) (T, error)) func([]T) ([]T, error) {
	return func(a []T) ([]T, error) { v, e := f(a[0], a[1], a[2]); return []T{v}, e }
}

func volumeFunctions[T Float]() map[string]func([]T) ([]T, error) {
	return map[string]func([]T) ([]T, error){
		"prismoidal_volume": func(a []T) ([]T, error) {
			v, e := PrismoidalVolume(a[0], a[1], a[2], a[3])
			return []T{v}, e
		},
		"average_end_area_volume": ternaryVolume(AverageEndAreaVolume[T]),
		"frustum_volume":          ternaryVolume(FrustumVolume[T]),
		"cone_frustum_volume":     ternaryVolume(ConeFrustumVolume[T]),
		"spherical_cap_volume":    binary(SphericalCapVolume[T]),
		"grid_volume": func(a []T) ([]T, error) {
			v, e := GridVolume(a[4:], int(a[0]), a[1], a[2], a[3])
			return []T{v}, e
		},
		"truncated_prism_volume": func(a []T) ([]T, error) {
			v, e := TruncatedPrismVolume([3][2]T{{a[0], a[1]}, {a[2], a[3]}, {a[4], a[5]}}, [3]T{a[6], a[7], a[8]})
			return []T{v}, e
		},
	}
}

func TestPrismoidalVolumeAverageEndAreaVolumeFrustumVolumeConeFrustumVolumeSphericalCapVolumeGridVolumeTruncatedPrismVolumeRows(t *testing.T) {
	volumeReplay[float64](t)
	volumeReplay[float32](t)
	gridVolumeReplay[float64](t)
	gridVolumeReplay[float32](t)
}

func volumeReplay[T Float](t *testing.T) {
	functions := volumeFunctions[T]()
	for name, counts := range map[string][2]int{
		"prismoidal_volume": {10, 4}, "average_end_area_volume": {8, 3},
		"frustum_volume": {9, 3}, "cone_frustum_volume": {9, 3}, "spherical_cap_volume": {11, 4},
	} {
		r := replay(t, name, "-", functions[name])
		t.Logf("%s %T: %+v", name, T(0), r)
		wantErrors := counts[1]
		if is32[T]() {
			wantErrors++
		}
		replayAssert(t, r.rows == counts[0] && r.errorRows == wantErrors, "volume replay counts")
	}
}

func gridVolumeReplay[T Float](t *testing.T) {
	name, wantErrors := "grid_volume.tsv", 8
	if is32[T]() {
		name, wantErrors = "grid_volume_f32.tsv", 10
	}
	table, e := fixture.Read(repoPath(t, "tests/data/"+name))
	replayAssert(t, e == nil, fmt.Sprint(e))
	replayAssert(t, slices.Equal(table.Columns, strings.Fields("function method case args index error o scale k x")), "grid columns")
	functions, reports := volumeFunctions[T](), make(map[string]*replayReport)
	for _, f := range table.Rows {
		args, e := fixture.Floats(f[3], ",")
		replayAssert(t, e == nil, fmt.Sprint(e))
		a := make([]T, len(args))
		for i, v := range args {
			a[i] = T(v)
		}
		r := reports[f[0]]
		if r == nil {
			r = &replayReport{}
			reports[f[0]] = r
		}
		r.rows++
		run, ok := functions[f[0]]
		replayAssert(t, ok, "unknown grid function: "+f[0])
		values, e := run(a)
		if f[5] != "-" {
			r.errorRows++
			replayAssert(t, replayErrorMatches(f[5], e), fmt.Sprint(f, e))
			continue
		}
		replayAssert(t, e == nil, fmt.Sprint(f, e))
		c := replayCase{index: int(fixtureNumber(t, f[4])), oracle: fixtureNumber(t, f[6]), scale: fixtureNumber(t, f[7]), k: fixtureNumber(t, f[8]), x: fixtureNumber(t, f[9])}
		replayAssert(t, len(checkReplayValue(&c, values, r)) == 0, fmt.Sprint(f, values))
	}
	rows, errorRows := 0, 0
	for function, r := range reports {
		t.Logf("%s %T: %+v", function, T(0), *r)
		rows += r.rows
		errorRows += r.errorRows
	}
	replayAssert(t, len(reports) == 2 && rows == 22 && errorRows == wantErrors, "grid replay counts")
}

func TestPrismoidalVolumeFrustumVolumeAverageEndAreaVolumeEqualAreasAreAPrism(t *testing.T) {
	tol := 8 * epsilon[float64]()
	for _, c := range [][2]float64{{4, 3}, {1.7, 2.3}, {0, 5}, {.1, .2}, {25.5, 100}} {
		a, length := c[0], c[1]
		for _, f := range []func() (float64, error){
			func() (float64, error) { return PrismoidalVolume(a, a, a, length) },
			func() (float64, error) { return AverageEndAreaVolume(a, a, length) },
			func() (float64, error) { return FrustumVolume(a, a, length) },
		} {
			v, e := f()
			replayAssert(t, e == nil && abs(v-a*length) <= tol, fmt.Sprint(c, v, e))
		}
	}
	for _, c := range [][2]float64{{2, 3}, {.3, 3}, {1, 1}, {0, 4}} {
		v, e := ConeFrustumVolume(c[0], c[0], c[1])
		want := math.Pi * c[0] * c[0] * c[1]
		replayAssert(t, e == nil && abs(v-want) <= tol, fmt.Sprint(c, v, e))
	}
}

func TestFrustumVolumeZeroEndAreaIsAPyramid(t *testing.T) {
	for _, c := range [][2]float64{{9, 6}, {1.7, 2.3}, {0, 4}, {2, 3}} {
		v, e := FrustumVolume(c[0], 0, c[1])
		replayAssert(t, e == nil && abs(v-c[0]*c[1]/3) <= 8*epsilon[float64](), fmt.Sprint(c, v, e))
	}
}

func TestSphericalCapVolumeHemisphereIsHalfTheSphere(t *testing.T) {
	for _, r := range []float64{1, 5, .5, 12.5, 7} {
		hemi, e := SphericalCapVolume(r, r)
		sphere, f := SphericalCapVolume(r, 2*r)
		replayAssert(t, e == nil && f == nil && abs(hemi-sphere*.5) <= 8*epsilon[float64](), fmt.Sprint(r, hemi, sphere, e, f))
	}
	v, e := SphericalCapVolume(12.5, 0.)
	replayAssert(t, e == nil && v == 0, "zero cap")
}

func TestGridVolumeConstantHeightIsASlab(t *testing.T) {
	h := make([]float64, 12)
	for i := range h {
		h[i] = 5
	}
	v, e := GridVolume(h, 4, 2., .5, 2.)
	replayAssert(t, e == nil, fmt.Sprint(e))
	near(t, v, 3*(3*2*2*.5))
}

func TestGridVolumePlaneIsExact(t *testing.T) {
	h := make([]float64, 0, 20)
	for i := range 4 {
		for j := range 5 {
			h = append(h, 1+.5*float64(j)*.5+.25*float64(i))
		}
	}
	v, e := GridVolume(h, 5, .5, .25, 0.)
	replayAssert(t, e == nil, fmt.Sprint(e))
	near(t, v, (1+.5*.5*2+.25*1.5)*(4*.5)*(3*.25))
}

func TestGridVolumePlanarCellIsTwoPrisms(t *testing.T) {
	v, e := GridVolume([]float64{1, 2, 4, 5}, 2, 2, 3, 0)
	a, f := TruncatedPrismVolume([3][2]float64{{0, 0}, {2, 0}, {0, 3}}, [3]float64{1, 2, 4})
	b, g := TruncatedPrismVolume([3][2]float64{{2, 0}, {2, 3}, {0, 3}}, [3]float64{2, 5, 4})
	replayAssert(t, e == nil && f == nil && g == nil, fmt.Sprint(e, f, g))
	near(t, v, a+b)
}

func TestGridVolumeDatumShift(t *testing.T) {
	h := []float64{1, 2, 3.5, 4, 2.5, 6}
	v0, e := GridVolume(h, 3, 1.5, 2, 0)
	v1, f := GridVolume(h, 3, 1.5, 2, .75)
	replayAssert(t, e == nil && f == nil, fmt.Sprint(e, f))
	near(t, v0-v1, .75*2*1.5*2)
}

func TestPrismoidalVolumeInputErrors(t *testing.T) {
	volumeInputErrors[float64](t)
	volumeInputErrors[float32](t)
	_, e := PrismoidalVolume(float32(1e30), 1e30, 1e30, 1e10)
	var nonfinite *NotFiniteError
	replayAssert(t, errors.As(e, &nonfinite), "overflow error type")
}

func volumeInputErrors[T Float](t *testing.T) {
	functions := volumeFunctions[T]()
	n := T(math.NaN())
	for _, c := range []struct {
		name, field string
		args        []T
	}{
		{"prismoidal_volume", "a1", []T{-1, n, n, n}},
		{"prismoidal_volume", "am", []T{1, -1, n, n}},
		{"prismoidal_volume", "a2", []T{1, 1, -1, n}},
		{"prismoidal_volume", "length", []T{1, 1, 1, 0}},
		{"prismoidal_volume", "a1", []T{n, 1, 1, 1}},
		{"prismoidal_volume", "am", []T{1, T(math.Inf(1)), 1, 1}},
		{"average_end_area_volume", "a1", []T{-1, 1, 1}},
		{"average_end_area_volume", "length", []T{1, 1, 0}},
		{"frustum_volume", "a1", []T{-1, 1, 1}},
		{"cone_frustum_volume", "r2", []T{1, -1, 1}},
		{"spherical_cap_volume", "radius", []T{0, n}},
		{"spherical_cap_volume", "height", []T{1, n}},
		{"spherical_cap_volume", "height", []T{1, 2.5}},
	} {
		_, e := functions[c.name](c.args)
		var invalid *InvalidInputError
		replayAssert(t, errors.As(e, &invalid) && invalid.Name == c.field, fmt.Sprint(c, e))
	}
	_, e := SphericalCapVolume(T(1), T(2.5))
	var invalid *InvalidInputError
	replayAssert(t, errors.As(e, &invalid) && invalid.Reason == "must be in [0, 2 radius]", "cap reason")
}

// pendingGo lists pending plain ports. Measured omissions are documented separately on the Go page.
var pendingGo = []string{}

// documentedUncertainGoOmissions accepts only absent measured forms of existing plain Go calls.
func documentedUncertainGoOmissions(t *testing.T, ports map[string]any) map[string]bool {
	t.Helper()
	declarations := regexp.MustCompile(`(?m)^func ([A-Z][A-Za-z0-9_]*)`)
	exported := make(map[string]bool)
	entries, err := os.ReadDir(".")
	replayAssert(t, err == nil, "read Go package sources")
	for _, entry := range entries {
		if entry.IsDir() || !strings.HasSuffix(entry.Name(), ".go") || strings.HasSuffix(entry.Name(), "_test.go") {
			continue
		}
		for _, match := range declarations.FindAllStringSubmatch(string(repoFile(t, "go/"+entry.Name())), -1) {
			exported[strings.ToLower(match[1])] = true
		}
	}
	omitted := make(map[string]bool)
	page := string(repoFile(t, "docs/go.md"))
	_, table, _ := strings.Cut(page, "## Forms with uncertainty that are not in this language yet\n")
	for _, line := range strings.Split(table, "\n") {
		if strings.HasPrefix(line, "## ") {
			break
		}
		cells := strings.Split(line, "|")
		if len(cells) != 4 {
			continue
		}
		name := strings.Trim(strings.TrimSpace(cells[1]), "`")
		if name == "Name" || strings.HasPrefix(name, "---") || name == "" {
			continue
		}
		base := strings.TrimSuffix(name, "_u")
		if base == name {
			base = strings.TrimSuffix(name, "_propagate")
		}
		replayAssert(t, base != name && ports[base] != nil, "omission needs an existing plain Go function: "+name)
		replayAssert(t, ports[name] == nil && !exported[strings.ReplaceAll(name, "_", "")] && !omitted[name], "omission has a Go function or is duplicate: "+name)
		replayAssert(t, strings.TrimSpace(cells[2]) == "not in this language yet", "omission needs its reason: "+name)
		omitted[name] = true
	}
	return omitted
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"arc_from_chord_rise": ArcFromChordRise[float64], "arc_from_radius_angle": ArcFromRadiusAngle[float64],
		"pitch_angle": PitchAngle[float64], "pitch_from_angle": PitchFromAngle[float64],
		"slope_factor": SlopeFactor[float64], "rafter_length": RafterLength[float64],
		"polygon_props": NewPolygonProps[float64], "polygon_volume_under_plane": PolygonVolumeUnderPlane[float64],
		"polygon_with_holes_props": PolygonWithHolesProps[float64],
		"ramp_layout":              NewRampLayout[float64], "ramp_check": NewRampCheck[float64],
		"curved_ramp_slopes": NewCurvedRampSlopes[float64], "resultant_slope": ResultantSlope[float64],
		"hip_valley": NewHipValley[float64], "hip_valley_at_corner": HipValleyAtCorner[float64],
		"roof_surface_area": RoofSurfaceArea[float64], "gable_end_area": GableEndArea[float64],
		"shadow_angles": NewShadowAngles[float64], "overhang_shade": OverhangShade[float64],
		"overhang_projection": OverhangProjection[float64], "fin_shade": FinShade[float64],
		"finite_overhang_shade": FiniteOverhangShade[float64],
		"stair_layout":          NewStairLayout[float64], "stair_check": NewStairCheck[float64],
		"spiral_stair_layout": NewSpiralStairLayout[float64],
		"prismoidal_volume":   PrismoidalVolume[float64], "average_end_area_volume": AverageEndAreaVolume[float64],
		"frustum_volume": FrustumVolume[float64], "cone_frustum_volume": ConeFrustumVolume[float64],
		"spherical_cap_volume": SphericalCapVolume[float64], "grid_volume": GridVolume[float64],
		"truncated_prism_volume": TruncatedPrismVolume[float64],
	}
	omitted := documentedUncertainGoOmissions(t, ports)
	names := make(map[string]bool)
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range []string{"arc", "pitch", "polygon", "ramp", "roof", "shade", "stair", "volume"} {
		data := repoFile(t, "src/"+module+".rs")
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			name := match[1]
			replayAssert(t, !names[name], "duplicate Rust function: "+name)
			names[name] = true
			replayAssert(t, ports[name] != nil || slices.Contains(pendingGo, name) || omitted[name], "missing Go port: "+name)
		}
	}
	for name := range omitted {
		replayAssert(t, names[name], "omission name is not in Rust: "+name)
	}
	for _, name := range pendingGo {
		replayAssert(t, ports[name] == nil, "pendingGo name has a Go function: "+name)
		replayAssert(t, names[name], "pendingGo name is not in Rust: "+name)
	}
	for name := range ports {
		replayAssert(t, names[name], "unknown Rust function: "+name)
	}
	replayAssert(t, len(names) == 32+len(omitted) && len(ports) == 32, "public function count")
}

package archgeom

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-arch-geom-rust/go/internal/fixture"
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

func TestPrismoidalVolumeAverageEndAreaVolumeFrustumVolumeConeFrustumVolumeSphericalCapVolumeRows(t *testing.T) {
	volumeReplay[float64](t)
	volumeReplay[float32](t)
}

func volumeReplay[T Float](t *testing.T) {
	functions := volumeFunctions[T]()
	for _, c := range []struct {
		name         string
		rows, errors int
	}{
		{"prismoidal_volume", 10, 4},
		{"average_end_area_volume", 8, 3},
		{"frustum_volume", 9, 3},
		{"cone_frustum_volume", 9, 3},
		{"spherical_cap_volume", 11, 4},
	} {
		r := replay(t, c.name, "-", functions[c.name])
		t.Logf("%s %T: %+v", c.name, T(0), r)
		wantErrors := c.errors
		if is32[T]() {
			wantErrors++
		}
		replayAssert(t, r.rows == c.rows && r.errorRows == wantErrors, "volume replay counts")
	}
}

func TestGridVolumeTruncatedPrismVolumeRows(t *testing.T) {
	gridVolumeReplay[float64](t)
	gridVolumeReplay[float32](t)
}

func gridVolumeReplay[T Float](t *testing.T) {
	name, wantErrors := "grid_volume.tsv", 8
	if is32[T]() {
		name, wantErrors = "grid_volume_f32.tsv", 10
	}
	table, e := fixture.Read("../tests/data/" + name)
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
		replayAssert(t, len(checkReplayValue(c, values, r)) == 0, fmt.Sprint(f, values))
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
	for _, c := range []struct {
		name     string
		args     []T
		fields   []string
		positive int
	}{
		{"prismoidal_volume", []T{1, 1, 1, 1}, []string{"a1", "am", "a2", "length"}, 3},
		{"average_end_area_volume", []T{1, 1, 1}, []string{"a1", "a2", "length"}, 2},
		{"frustum_volume", []T{1, 1, 1}, []string{"a1", "a2", "height"}, 2},
		{"cone_frustum_volume", []T{1, 1, 1}, []string{"r1", "r2", "height"}, 2},
	} {
		for i, field := range c.fields {
			for _, bad := range []T{T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1)), -1, 0} {
				if bad == 0 && i < c.positive {
					continue
				}
				a := slices.Clone(c.args)
				a[i] = bad
				for j := i + 1; j < len(a); j++ {
					a[j] = T(math.NaN())
				}
				_, e := functions[c.name](a)
				var invalid *InvalidInputError
				replayAssert(t, errors.As(e, &invalid) && invalid.Name == field, fmt.Sprint(c.name, a, e))
			}
		}
	}
	for _, c := range [][2]T{{0, 0}, {-1, 0}, {T(math.NaN()), 0}, {T(math.Inf(1)), 0}, {1, -1}, {1, 2.5}, {1, T(math.NaN())}, {1, T(math.Inf(1))}} {
		_, e := SphericalCapVolume(c[0], c[1])
		field := "height"
		if !isFinite(c[0]) || c[0] <= 0 {
			field = "radius"
		}
		replayAssert(t, replayErrorMatches("InvalidInput:"+field, e), fmt.Sprint(c, e))
	}
	_, e := SphericalCapVolume(T(1), T(2.5))
	var invalid *InvalidInputError
	replayAssert(t, errors.As(e, &invalid) && invalid.Reason == "must be in [0, 2 radius]", "cap reason")
}

func TestGridVolumeValidationOrder(t *testing.T) {
	gridVolumeErrors[float64](t)
	gridVolumeErrors[float32](t)
}

func gridVolumeErrors[T Float](t *testing.T) {
	n := T(math.NaN())
	for _, c := range []struct {
		h             []T
		columns       int
		dx, dy, datum T
		field, reason string
	}{
		{[]T{n}, 0, n, n, n, "heights", "must be finite"},
		{nil, -1, n, n, n, "columns", "must be at least 2"},
		{nil, 0, n, n, n, "columns", "must be at least 2"},
		{nil, 2, n, n, n, "heights", "must be at least 2 rows of `columns` values"},
		{[]T{1, 2, 3, 4, 5}, 2, n, n, n, "heights", "must be at least 2 rows of `columns` values"},
		{[]T{1, 2, 3, 4}, 2, 0, n, n, "dx", "must be finite and greater than 0"},
		{[]T{1, 2, 3, 4}, 2, 1, -1, n, "dy", "must be finite and greater than 0"},
		{[]T{1, 2, 3, 4}, 2, 1, 1, n, "datum", "must be finite"},
	} {
		_, e := GridVolume(c.h, c.columns, c.dx, c.dy, c.datum)
		var invalid *InvalidInputError
		replayAssert(t, errors.As(e, &invalid) && invalid.Name == c.field && invalid.Reason == c.reason, fmt.Sprint(c, e))
	}
}

func TestTruncatedPrismVolumeOrientationSignedHeightsAndValidation(t *testing.T) {
	prismVolumeEdges[float64](t)
	prismVolumeEdges[float32](t)
}

func prismVolumeEdges[T Float](t *testing.T) {
	vertices, heights := [3][2]T{{0, 0}, {2, 0}, {0, 3}}, [3]T{-1, -2, -3}
	a, e := TruncatedPrismVolume(vertices, heights)
	vertices[1], vertices[2] = vertices[2], vertices[1]
	heights[1], heights[2] = heights[2], heights[1]
	b, f := TruncatedPrismVolume(vertices, heights)
	replayAssert(t, e == nil && f == nil && a == -6 && b == a, "signed volume and reversed winding")
	n := T(math.NaN())
	for _, c := range []struct {
		v             [3][2]T
		h             [3]T
		field, reason string
	}{
		{[3][2]T{{n, 0}, {1, 0}, {0, 1}}, [3]T{n, 0, 0}, "vertices", "must be finite"},
		{[3][2]T{}, [3]T{n, 0, 0}, "heights", "must be finite"},
		{[3][2]T{{0, 0}, {1, 1}, {2, 2}}, [3]T{}, "vertices", "must not have zero area"},
	} {
		_, e := TruncatedPrismVolume(c.v, c.h)
		var invalid *InvalidInputError
		replayAssert(t, errors.As(e, &invalid) && invalid.Name == c.field && invalid.Reason == c.reason, fmt.Sprint(c, e))
	}
	huge := T(math.MaxFloat32)
	if !is32[T]() {
		huge = fromF64[T](math.MaxFloat64 / 2)
	}
	_, e = TruncatedPrismVolume([3][2]T{{0, 0}, {huge, huge}, {huge, huge}}, [3]T{})
	replayAssert(t, replayErrorMatches("InvalidInput:vertices", e), "NaN area is invalid")
	_, e = TruncatedPrismVolume([3][2]T{{0, 0}, {huge, 0}, {0, huge}}, [3]T{1, 1, 1})
	replayAssert(t, replayErrorMatches("NotFinite", e), "infinite area is a result error")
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
	names := make(map[string]bool)
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range []string{"arc", "pitch", "polygon", "ramp", "roof", "shade", "stair", "volume"} {
		data, e := os.ReadFile(filepath.Clean("../src/" + module + ".rs"))
		replayAssert(t, e == nil, fmt.Sprint(e))
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			name := match[1]
			replayAssert(t, !names[name], "duplicate Rust function: "+name)
			names[name] = true
			replayAssert(t, ports[name] != nil, "missing Go port: "+name)
		}
	}
	for name := range ports {
		replayAssert(t, names[name], "unknown Rust function: "+name)
	}
	replayAssert(t, len(names) == 32 && len(ports) == 32, "public function count")
}

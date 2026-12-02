//go:build cgo

package archgeomcgo_test

import (
	"errors"
	ag "github.com/ricemath/ricemath-arch-geom-rust/go"
	native "github.com/ricemath/ricemath-arch-geom-rust/go/cgo"
	"github.com/ricemath/ricemath-arch-geom-rust/go/internal/fixture"
	"math"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"
)

type functionPair struct {
	name           string
	pure, c64, c32 any
}

func functions[T ag.Float]() []functionPair {
	return []functionPair{
		{"pitch_angle", ag.PitchAngle[T], native.PitchAngle, native.PitchAngleF32},
		{"pitch_from_angle", ag.PitchFromAngle[T], native.PitchFromAngle, native.PitchFromAngleF32},
		{"slope_factor", ag.SlopeFactor[T], native.SlopeFactor, native.SlopeFactorF32},
		{"rafter_length", ag.RafterLength[T], native.RafterLength, native.RafterLengthF32},
		{"hip_valley", ag.NewHipValley[T], native.NewHipValley, native.NewHipValleyF32},
		{"roof_surface_area", ag.RoofSurfaceArea[T], native.RoofSurfaceArea, native.RoofSurfaceAreaF32},
		{"gable_end_area", ag.GableEndArea[T], native.GableEndArea, native.GableEndAreaF32},
		{"prismoidal_volume", ag.PrismoidalVolume[T], native.PrismoidalVolume, native.PrismoidalVolumeF32},
		{"average_end_area_volume", ag.AverageEndAreaVolume[T], native.AverageEndAreaVolume, native.AverageEndAreaVolumeF32},
		{"frustum_volume", ag.FrustumVolume[T], native.FrustumVolume, native.FrustumVolumeF32},
		{"cone_frustum_volume", ag.ConeFrustumVolume[T], native.ConeFrustumVolume, native.ConeFrustumVolumeF32},
		{"spherical_cap_volume", ag.SphericalCapVolume[T], native.SphericalCapVolume, native.SphericalCapVolumeF32},
		{"arc_from_chord_rise", ag.ArcFromChordRise[T], native.ArcFromChordRise, native.ArcFromChordRiseF32},
		{"arc_from_radius_angle", ag.ArcFromRadiusAngle[T], native.ArcFromRadiusAngle, native.ArcFromRadiusAngleF32},
		{"stair_layout", ag.NewStairLayout[T], native.NewStairLayout, native.NewStairLayoutF32},
		{"stair_check", ag.NewStairCheck[T], native.NewStairCheck, native.NewStairCheckF32},
		{"ramp_layout", ag.NewRampLayout[T], native.NewRampLayout, native.NewRampLayoutF32},
		{"ramp_check", ag.NewRampCheck[T], native.NewRampCheck, native.NewRampCheckF32},
		{"polygon_props", ag.NewPolygonProps[T], native.NewPolygonProps, native.NewPolygonPropsF32},
		{"polygon_volume_under_plane", ag.PolygonVolumeUnderPlane[T], native.PolygonVolumeUnderPlane, native.PolygonVolumeUnderPlaneF32},
		{"shadow_angles", ag.NewShadowAngles[T], native.NewShadowAngles, native.NewShadowAnglesF32},
		{"overhang_shade", ag.OverhangShade[T], native.OverhangShade, native.OverhangShadeF32},
		{"overhang_projection", ag.OverhangProjection[T], native.OverhangProjection, native.OverhangProjectionF32},
		{"fin_shade", ag.FinShade[T], native.FinShade, native.FinShadeF32},
	}
}

// fill adapts fixture coordinates and limits to their public Go argument types.
func fill(v reflect.Value, args *[]float64) {
	switch v.Kind() {
	case reflect.Pointer:
		v.Set(reflect.New(v.Type().Elem()))
		fill(v.Elem(), args)
	case reflect.Array, reflect.Struct, reflect.Slice:
		n := v.Len
		if v.Kind() == reflect.Struct {
			n = v.NumField
		}
		for i := 0; i < n(); i++ {
			if v.Kind() == reflect.Struct {
				fill(v.Field(i), args)
			} else {
				fill(v.Index(i), args)
			}
		}
	default:
		v.SetFloat((*args)[0])
		*args = (*args)[1:]
	}
}
func invoke(fn any, args []float64) ([]float64, error) {
	f := reflect.ValueOf(fn)
	in := make([]reflect.Value, f.Type().NumIn())
	if f.Type().In(0).Kind() == reflect.Slice && len(in) > 1 {
		args = append(append([]float64{}, args[3:]...), args[:3]...)
	}
	for i := range in {
		typ := f.Type().In(i)
		v := reflect.New(typ).Elem()
		if typ.Kind() == reflect.Slice {
			n := (len(args) - (len(in) - 1)) / 2
			v = reflect.MakeSlice(typ, n, n)
		}
		fill(v, &args)
		in[i] = v
	}
	out := f.Call(in)
	if !out[1].IsNil() {
		return nil, out[1].Interface().(error)
	}
	return values(out[0]), nil
}
func values(v reflect.Value) []float64 {
	switch v.Kind() {
	case reflect.Struct:
		var a []float64
		for i := 0; i < v.NumField(); i++ {
			a = append(a, values(v.Field(i))...)
		}
		if m := v.MethodByName("AllOk"); m.IsValid() {
			a = append(a, values(m.Call(nil)[0])...)
		}
		return a
	case reflect.Bool:
		if v.Bool() {
			return []float64{1}
		}
		return []float64{0}
	case reflect.Uint32:
		return []float64{float64(v.Uint())}
	default:
		return []float64{v.Float()}
	}
}
func matches(want string, e error) bool {
	var invalid *ag.InvalidInputError
	var nonfinite *ag.NotFiniteError
	name, ok := strings.CutPrefix(want, "InvalidInput:")
	return (ok && errors.As(e, &invalid) && invalid.Name == name) || (want == "NotFinite" && errors.As(e, &nonfinite))
}
func fixtureRows(t testing.TB, file string) [][]string {
	t.Helper()
	table, e := fixture.Read("../../tests/fixtures/" + file)
	if e != nil {
		t.Fatal(e)
	}
	return table.Rows
}
func number(t testing.TB, s string) float64 {
	t.Helper()
	v, ok, e := fixture.Float(s)
	if e != nil || !ok {
		t.Fatalf("number %q: %v", s, e)
	}
	return v
}
func agreement[T ag.Float](t *testing.T, file string, small bool) {
	t.Helper()
	rows := fixtureRows(t, file)
	equal, good := 0, 0
	for _, pair := range functions[T]() {
		count := 0
		for _, r := range rows {
			if r[0] != pair.name {
				continue
			}
			count++
			args, e := fixture.Floats(r[3], ",")
			if e != nil {
				t.Fatal(e)
			}
			fn, eps := pair.c64, math.Ldexp(1, -52)
			if small {
				fn, eps = pair.c32, math.Ldexp(1, -23)
			}
			pure, pe := invoke(pair.pure, args)
			cgo, ce := invoke(fn, args)
			if r[5] != "-" {
				if !matches(r[5], pe) || !matches(r[5], ce) {
					t.Errorf("%s %s: want %s, Go %v cgo %v", file, r[2], r[5], pe, ce)
				}
				continue
			}
			if pe != nil || ce != nil {
				t.Fatalf("%s: Go %v cgo %v", r[2], pe, ce)
			}
			index, e := strconv.Atoi(r[4])
			if e != nil || index < 0 || index >= len(pure) || index >= len(cgo) {
				t.Fatalf("bad index %s", r[4])
			}
			y, z := pure[index], cgo[index]
			oracle := number(t, r[6])
			bound := number(t, r[8]) * eps * number(t, r[7])
			if math.IsNaN(y) || math.IsNaN(z) || math.Abs(y-oracle) > bound || math.Abs(z-oracle) > bound || math.Abs(y-z) > 2*bound {
				t.Errorf("%s %s[%d]: Go %g cgo %g oracle %g bound %g", file, r[2], index, y, z, oracle, bound)
			}
			good++
			if math.Float64bits(y) == math.Float64bits(z) {
				equal++
			}
		}
		if count == 0 {
			t.Fatalf("no rows: %s", pair.name)
		}
	}
	t.Logf("%s equal bits: %d/%d value rows", file, equal, good)
}
func TestFixtureAgreement(t *testing.T) {
	agreement[float64](t, "cases.tsv", false)
	agreement[float32](t, "cases_f32.tsv", true)
}

// Each worker replays different valid and invalid arguments with independent C replies.
func TestConcurrentCallDetails(t *testing.T) {
	var wg sync.WaitGroup
	for id := 0; id < 8; id++ {
		wg.Add(1)
		go func() { defer wg.Done(); agreement[float64](t, "cases.tsv", false) }()
	}
	wg.Wait()
}

// TestBoundaryInputs checks empty polygons and nil limits without crossing invalid C pointers.
func TestBoundaryInputs(t *testing.T) {
	for _, vertices := range [][][2]float64{nil, {}, {{0, 0}}} {
		_, err := native.NewPolygonProps(vertices)
		if !matches("InvalidInput:vertices", err) {
			t.Errorf("vertices: %v", err)
		}
	}
	for _, a := range [][2]float64{{0, 1}, {1, 0}, {1, 1}} {
		_, pe := ag.NewStairCheck(a[0], a[1], (*ag.StairLimits[float64])(nil))
		_, ce := native.NewStairCheck(a[0], a[1], nil)
		var p, c *ag.InvalidInputError
		if !errors.As(pe, &p) || !errors.As(ce, &c) || *p != *c {
			t.Errorf("nil limits: Go %v cgo %v", pe, ce)
		}
	}
}

var benchmarkValue float64

func benchmark(b *testing.B, name string, fn func([]float64) (float64, error)) {
	var a []float64
	for _, r := range fixtureRows(b, "cases.tsv") {
		if r[0] == name && r[5] == "-" {
			var e error
			a, e = fixture.Floats(r[3], ",")
			if e != nil {
				b.Fatal(e)
			}
			break
		}
	}
	if a == nil {
		b.Fatalf("no good row: %s", name)
	}
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		v, e := fn(a)
		if e != nil {
			b.Fatal(e)
		}
		benchmarkValue = v
	}
}
func BenchmarkPitchAngleGo(b *testing.B) {
	benchmark(b, "pitch_angle", func(a []float64) (float64, error) { return ag.PitchAngle(a[0], a[1]) })
}
func BenchmarkPitchAngleCgo(b *testing.B) {
	benchmark(b, "pitch_angle", func(a []float64) (float64, error) { return native.PitchAngle(a[0], a[1]) })
}
func BenchmarkPrismoidalVolumeGo(b *testing.B) {
	benchmark(b, "prismoidal_volume", func(a []float64) (float64, error) { return ag.PrismoidalVolume(a[0], a[1], a[2], a[3]) })
}
func BenchmarkPrismoidalVolumeCgo(b *testing.B) {
	benchmark(b, "prismoidal_volume", func(a []float64) (float64, error) { return native.PrismoidalVolume(a[0], a[1], a[2], a[3]) })
}

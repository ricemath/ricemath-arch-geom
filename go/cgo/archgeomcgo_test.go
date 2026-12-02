//go:build cgo

package archgeomcgo_test

import (
	"errors"
	"math"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"

	archgeom "github.com/ricemath/ricemath-arch-geom-rust/go"
	f64 "github.com/ricemath/ricemath-arch-geom-rust/go/cgo"
	"github.com/ricemath/ricemath-arch-geom-rust/go/internal/fixture"
)

type functionPair struct {
	name           string
	pure, c64, c32 any
}

func functions[T archgeom.Float]() []functionPair {
	return []functionPair{
		{"pitch_angle", archgeom.PitchAngle[T], f64.PitchAngle, f64.PitchAngleF32},
		{"pitch_from_angle", archgeom.PitchFromAngle[T], f64.PitchFromAngle, f64.PitchFromAngleF32},
		{"slope_factor", archgeom.SlopeFactor[T], f64.SlopeFactor, f64.SlopeFactorF32},
		{"rafter_length", archgeom.RafterLength[T], f64.RafterLength, f64.RafterLengthF32},
		{"hip_valley", archgeom.NewHipValley[T], f64.NewHipValley, f64.NewHipValleyF32},
		{"roof_surface_area", archgeom.RoofSurfaceArea[T], f64.RoofSurfaceArea, f64.RoofSurfaceAreaF32},
		{"gable_end_area", archgeom.GableEndArea[T], f64.GableEndArea, f64.GableEndAreaF32},
		{"prismoidal_volume", archgeom.PrismoidalVolume[T], f64.PrismoidalVolume, f64.PrismoidalVolumeF32},
		{"average_end_area_volume", archgeom.AverageEndAreaVolume[T], f64.AverageEndAreaVolume, f64.AverageEndAreaVolumeF32},
		{"frustum_volume", archgeom.FrustumVolume[T], f64.FrustumVolume, f64.FrustumVolumeF32},
		{"cone_frustum_volume", archgeom.ConeFrustumVolume[T], f64.ConeFrustumVolume, f64.ConeFrustumVolumeF32},
		{"spherical_cap_volume", archgeom.SphericalCapVolume[T], f64.SphericalCapVolume, f64.SphericalCapVolumeF32},
		{"arc_from_chord_rise", archgeom.ArcFromChordRise[T], f64.ArcFromChordRise, f64.ArcFromChordRiseF32},
		{"arc_from_radius_angle", archgeom.ArcFromRadiusAngle[T], f64.ArcFromRadiusAngle, f64.ArcFromRadiusAngleF32},
		{"stair_layout", archgeom.NewStairLayout[T], f64.NewStairLayout, f64.NewStairLayoutF32},
		{"stair_check", archgeom.NewStairCheck[T], f64.NewStairCheck, f64.NewStairCheckF32},
		{"ramp_layout", archgeom.NewRampLayout[T], f64.NewRampLayout, f64.NewRampLayoutF32},
		{"ramp_check", archgeom.NewRampCheck[T], f64.NewRampCheck, f64.NewRampCheckF32},
		{"polygon_props", archgeom.NewPolygonProps[T], f64.NewPolygonProps, f64.NewPolygonPropsF32},
		{"polygon_volume_under_plane", archgeom.PolygonVolumeUnderPlane[T], f64.PolygonVolumeUnderPlane, f64.PolygonVolumeUnderPlaneF32},
		{"shadow_angles", archgeom.NewShadowAngles[T], f64.NewShadowAngles, f64.NewShadowAnglesF32},
		{"overhang_shade", archgeom.OverhangShade[T], f64.OverhangShade, f64.OverhangShadeF32},
		{"overhang_projection", archgeom.OverhangProjection[T], f64.OverhangProjection, f64.OverhangProjectionF32},
		{"fin_shade", archgeom.FinShade[T], f64.FinShade, f64.FinShadeF32},
	}
}

// invoke adapts the fixture's flat arguments to the public Go signatures.
func invoke(fn any, args []float64) ([]float64, error) {
	f := reflect.ValueOf(fn)
	if f.Type().In(0).Kind() == reflect.Slice && f.Type().NumIn() > 1 {
		args = append(append([]float64{}, args[3:]...), args[:3]...)
	}
	in := make([]reflect.Value, f.Type().NumIn())
	offset := 0
	for i := range in {
		typ := f.Type().In(i)
		v := reflect.New(typ).Elem()
		switch {
		case typ.Kind() == reflect.Slice:
			count := (len(args) - (f.Type().NumIn() - 1)) / 2
			v = reflect.MakeSlice(typ, count, count)
			for j := 0; j < count; j++ {
				for k := 0; k < 2; k++ {
					v.Index(j).Index(k).SetFloat(args[offset])
					offset++
				}
			}
		case typ.Kind() == reflect.Pointer:
			v = reflect.New(typ.Elem())
			for j := 0; j < v.Elem().NumField(); j++ {
				v.Elem().Field(j).SetFloat(args[offset])
				offset++
			}
		default:
			v.SetFloat(args[offset])
			offset++
		}
		in[i] = v
	}
	out := f.Call(in)
	if !out[1].IsNil() {
		err, _ := out[1].Interface().(error)
		return nil, err
	}
	return values(out[0]), nil
}

func values(v reflect.Value) []float64 {
	if v.Kind() == reflect.Struct {
		result := make([]float64, 0, v.NumField()+1)
		for i := 0; i < v.NumField(); i++ {
			result = append(result, values(v.Field(i))...)
		}
		if m := v.MethodByName("AllOk"); m.IsValid() {
			result = append(result, values(m.Call(nil)[0])...)
		}
		return result
	}
	if v.Kind() == reflect.Bool {
		if v.Bool() {
			return []float64{1}
		}
		return []float64{0}
	}
	if v.Kind() == reflect.Uint32 {
		return []float64{float64(v.Uint())}
	}
	return []float64{v.Float()}
}

func number(t testing.TB, s string) float64 {
	t.Helper()
	v, ok, err := fixture.Float(s)
	if err != nil || !ok {
		t.Fatalf("bad number %q: %v", s, err)
	}
	return v
}

func errorMatches(want string, err error) bool {
	var invalid *archgeom.InvalidInputError
	var nonfinite *archgeom.NotFiniteError
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		return errors.As(err, &invalid) && invalid.Name == name
	}
	return want == "NotFinite" && errors.As(err, &nonfinite)
}

func TestFixtureAgreement(t *testing.T) {
	agreement[float64](t, "cases.tsv", false)
	agreement[float32](t, "cases_f32.tsv", true)
}

func agreement[T archgeom.Float](t *testing.T, file string, small bool) {
	t.Helper()
	table, err := fixture.Read("../../tests/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	for _, pair := range functions[T]() {
		t.Run(file+"/"+pair.name, func(t *testing.T) {
			equal, good, rows := 0, 0, 0
			for _, row := range table.Rows {
				if row[0] != pair.name {
					continue
				}
				rows++
				args, err := fixture.Floats(row[3], ",")
				if err != nil {
					t.Fatal(err)
				}
				fn, eps := pair.c64, math.Ldexp(1, -52)
				if small {
					fn, eps = pair.c32, math.Ldexp(1, -23)
				}
				pure, pe := invoke(pair.pure, args)
				cgo, ce := invoke(fn, args)
				if row[5] != "-" {
					if !errorMatches(row[5], pe) || !errorMatches(row[5], ce) {
						t.Errorf("%s: want %s: Go %v cgo %v", row[2], row[5], pe, ce)
					}
					continue
				}
				if pe != nil || ce != nil {
					t.Errorf("%s: Go %v cgo %v", row[2], pe, ce)
					continue
				}
				index, err := strconv.Atoi(row[4])
				if err != nil || index < 0 || index >= len(pure) || index >= len(cgo) {
					t.Fatalf("bad index %s", row[4])
				}
				y, z := pure[index], cgo[index]
				checkBound(t, row, y, z, eps)
				good++
				if math.Float64bits(y) == math.Float64bits(z) {
					equal++
				}
			}
			if rows == 0 {
				t.Fatal("no fixture rows")
			}
			t.Logf("equal bits: %d/%d value rows (%d total)", equal, good, rows)
		})
	}
}

func checkBound(t *testing.T, row []string, y, z, eps float64) {
	t.Helper()
	oracle := number(t, row[6])
	bound := number(t, row[8]) * eps * number(t, row[7])
	if math.IsNaN(y) || math.IsNaN(z) || math.Abs(y-oracle) > bound || math.Abs(z-oracle) > bound || math.Abs(y-z) > 2*bound {
		t.Errorf("%s[%s]: Go %g cgo %g oracle %g bound %g", row[2], row[4], y, z, oracle, bound)
	}
}

func TestConcurrentCallDetails(t *testing.T) {
	var wg sync.WaitGroup
	for id := 0; id < 8; id++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for n := 0; n < 64; n++ {
				rise, run := float64(id), float64(id+1)
				if id%3 == 0 {
					rise = -1
				}
				if id%3 == 1 {
					run = 0
				}
				want, pe := archgeom.PitchAngle(rise, run)
				got, ce := f64.PitchAngle(rise, run)
				var p, c *archgeom.InvalidInputError
				if pe != nil {
					if !errors.As(pe, &p) || !errors.As(ce, &c) || p.Name != c.Name || p.Reason != c.Reason {
						t.Errorf("call %d: Go %v cgo %v", id, pe, ce)
					}
				} else if ce != nil || math.Abs(got-want) > 1e-15 {
					t.Errorf("call %d: got %g %v want %g", id, got, ce, want)
				}
			}
		}()
	}
	wg.Wait()
}

// TestBoundaryInputs checks empty polygons and nil limits without crossing invalid C pointers.
func TestBoundaryInputs(t *testing.T) {
	for _, vertices := range [][][2]float64{nil, {}, {{0, 0}}} {
		_, err := f64.NewPolygonProps(vertices)
		if !errorMatches("InvalidInput:vertices", err) {
			t.Errorf("vertices: %v", err)
		}
	}
	for _, a := range [][2]float64{{0, 1}, {1, 0}, {1, 1}} {
		_, pe := archgeom.NewStairCheck(a[0], a[1], (*archgeom.StairLimits[float64])(nil))
		_, ce := f64.NewStairCheck(a[0], a[1], nil)
		var p, c *archgeom.InvalidInputError
		if !errors.As(pe, &p) || !errors.As(ce, &c) || *p != *c {
			t.Errorf("nil limits: Go %v cgo %v", pe, ce)
		}
	}
}

func benchArgs(b *testing.B, name string) []float64 {
	b.Helper()
	table, err := fixture.Read("../../tests/fixtures/cases.tsv")
	if err != nil {
		b.Fatal(err)
	}
	for _, row := range table.Rows {
		if row[0] == name && row[5] == "-" {
			a, err := fixture.Floats(row[3], ",")
			if err != nil {
				b.Fatal(err)
			}
			return a
		}
	}
	b.Fatalf("no good row for %s", name)
	return nil
}

var benchmarkValue float64

func benchPitch(b *testing.B, f func(float64, float64) (float64, error)) {
	a := benchArgs(b, "pitch_angle")
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		v, e := f(a[0], a[1])
		if e != nil {
			b.Fatal(e)
		}
		benchmarkValue = v
	}
}

func benchVolume(b *testing.B, f func(float64, float64, float64, float64) (float64, error)) {
	a := benchArgs(b, "prismoidal_volume")
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		v, e := f(a[0], a[1], a[2], a[3])
		if e != nil {
			b.Fatal(e)
		}
		benchmarkValue = v
	}
}
func BenchmarkPitchAngleGo(b *testing.B)        { benchPitch(b, archgeom.PitchAngle[float64]) }
func BenchmarkPitchAngleCgo(b *testing.B)       { benchPitch(b, f64.PitchAngle) }
func BenchmarkPrismoidalVolumeGo(b *testing.B)  { benchVolume(b, archgeom.PrismoidalVolume[float64]) }
func BenchmarkPrismoidalVolumeCgo(b *testing.B) { benchVolume(b, f64.PrismoidalVolume) }

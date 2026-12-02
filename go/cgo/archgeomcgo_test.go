//go:build cgo

package archgeomcgo_test

import (
	"bytes"
	"encoding/binary"
	"errors"
	"math"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"

	ag "github.com/ricemath/ricemath-arch-geom-rust/go"
	native "github.com/ricemath/ricemath-arch-geom-rust/go/cgo"
	"github.com/ricemath/ricemath-arch-geom-rust/go/internal/fixture"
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

// invoke decodes the fixture's packed floats into scalar, limits and vertex arguments.
func invoke[T ag.Float](fn any, args []float64, index int) (float64, error) {
	f := reflect.ValueOf(fn)
	in := make([]reflect.Value, f.Type().NumIn())
	if f.Type().In(0).Kind() == reflect.Slice && len(in) > 1 {
		args = append(append([]float64{}, args[3:]...), args[:3]...)
	}
	packed := make([]T, len(args))
	for i, v := range args {
		packed[i] = T(v)
	}
	buf := new(bytes.Buffer)
	mustWrite(buf, packed)
	for i := range in {
		typ := f.Type().In(i)
		if typ.Kind() == reflect.Pointer {
			typ = typ.Elem()
		}
		v := reflect.New(typ)
		if typ.Kind() == reflect.Slice {
			n := (len(args) - (len(in) - 1)) / 2
			v.Elem().Set(reflect.MakeSlice(typ, n, n))
		}
		if e := binary.Read(buf, binary.LittleEndian, v.Interface()); e != nil {
			panic(e)
		}
		in[i] = v.Elem()
		if f.Type().In(i).Kind() == reflect.Pointer {
			in[i] = v
		}
	}
	out := f.Call(in)
	if !out[1].IsNil() {
		return 0, out[1].Interface().(error)
	}
	return value(out[0], index), nil
}

func mustWrite[T ag.Float](buf *bytes.Buffer, values []T) {
	if e := binary.Write(buf, binary.LittleEndian, values); e != nil {
		panic(e)
	}
}

func value(v reflect.Value, index int) float64 {
	if v.Kind() == reflect.Struct {
		if index == v.NumField() {
			v = v.MethodByName("AllOk").Call(nil)[0]
		} else {
			v = v.Field(index)
		}
	}
	if v.Kind() == reflect.Bool {
		return float64(map[bool]int{false: 0, true: 1}[v.Bool()])
	}
	return v.Convert(reflect.TypeOf(float64(0))).Float()
}

func require(t testing.TB, ok bool, format string, args ...any) {
	if !ok {
		t.Fatalf(format, args...)
	}
}

func matches(want string, e error) bool {
	var invalid *ag.InvalidInputError
	var nonfinite *ag.NotFiniteError
	name, ok := strings.CutPrefix(want, "InvalidInput:")
	return (ok && errors.As(e, &invalid) && invalid.Name == name) || (want == "NotFinite" && errors.As(e, &nonfinite))
}

func fixtureRows(t testing.TB, file string) [][]string {
	table, e := fixture.Read("../../tests/fixtures/" + file)
	require(t, e == nil, "%v", e)
	return table.Rows
}

func number(t testing.TB, s string) float64 {
	v, ok, e := fixture.Float(s)
	require(t, e == nil && ok, "number %q: %v", s, e)
	return v
}

func agreement[T ag.Float](t *testing.T, file string, small bool) {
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
			require(t, e == nil, "%v", e)
			fn, eps := pair.c64, math.Ldexp(1, -52)
			if small {
				fn, eps = pair.c32, math.Ldexp(1, -23)
			}
			index, e := strconv.Atoi(r[4])
			require(t, e == nil && index >= 0, "bad index %s", r[4])
			y, pe := invoke[T](pair.pure, args, index)
			z, ce := invoke[T](fn, args, index)
			if r[5] != "-" {
				require(t, matches(r[5], pe) && matches(r[5], ce), "%s %s: want %s, Go %v cgo %v", file, r[2], r[5], pe, ce)
				continue
			}
			require(t, pe == nil && ce == nil, "%s: Go %v cgo %v", r[2], pe, ce)
			oracle := number(t, r[6])
			bound := number(t, r[8]) * eps * number(t, r[7])
			require(t, !math.IsNaN(y) && !math.IsNaN(z) && math.Abs(y-oracle) <= bound && math.Abs(z-oracle) <= bound && math.Abs(y-z) <= 2*bound, "%s %s[%d]: Go %g cgo %g oracle %g bound %g", file, r[2], index, y, z, oracle, bound)
			good++
			equal += map[bool]int{true: 1}[math.Float64bits(y) == math.Float64bits(z)]
		}
		require(t, count > 0, "no rows: %s", pair.name)
	}
	t.Logf("%s equal bits: %d/%d value rows", file, equal, good)
}

// Each worker replays different valid and invalid arguments with independent C replies.
func TestConcurrentCallDetails(t *testing.T) {
	var wg sync.WaitGroup
	for id := 0; id < 8; id++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			agreement[float64](t, "cases.tsv", false)
			agreement[float32](t, "cases_f32.tsv", true)
		}()
	}
	wg.Wait()
}

var benchmarkValue float64

func benchmark(b *testing.B, name string, fn func([]float64) (float64, error)) {
	var a []float64
	for _, r := range fixtureRows(b, "cases.tsv") {
		if r[0] == name && r[5] == "-" {
			var e error
			a, e = fixture.Floats(r[3], ",")
			require(b, e == nil, "%v", e)
			break
		}
	}
	require(b, a != nil, "no good row: %s", name)
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		v, e := fn(a)
		require(b, e == nil, "%v", e)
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

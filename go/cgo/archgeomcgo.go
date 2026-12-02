//go:build cgo

package archgeomcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm
#include "ricemath_ag.h"
// A reply owns all output and error data for one call; floating values promote exactly.
typedef struct { double v[7]; int32_t code; rm_archgeom_error_detail detail; } reply;
#define CAT_(a,b) a##b
#define CAT(a,b) CAT_(a,b)
#define CASE(id, name, out, args, values) case id: { out r = {0}; b.code = FN(name) args; double v[] = {EXPAND values}; for (size_t j=0;j<sizeof(v)/sizeof(*v);j++) b.v[j]=v[j]; break; }
#define EXPAND(...) __VA_ARGS__
#define CASES \
CASE(0, pitch_angle, T, (a[0], a[1], &r, &b.detail), (r)) \
CASE(1, pitch_from_angle, T, (a[0], &r, &b.detail), (r)) \
CASE(2, slope_factor, T, (a[0], &r, &b.detail), (r)) \
CASE(3, rafter_length, T, (a[0], a[1], &r, &b.detail), (r)) \
CASE(4, hip_valley, TYPE(rm_archgeom_hip_valley_result), (a[0], a[1], a[2], &r, &b.detail), (r.plan_length, r.length, r.pitch, r.plan_angle, r.dihedral)) \
CASE(5, roof_surface_area, T, (a[0], a[1], &r, &b.detail), (r)) \
CASE(6, gable_end_area, T, (a[0], a[1], &r, &b.detail), (r)) \
CASE(7, prismoidal_volume, T, (a[0], a[1], a[2], a[3], &r, &b.detail), (r)) \
CASE(8, average_end_area_volume, T, (a[0], a[1], a[2], &r, &b.detail), (r)) \
CASE(9, frustum_volume, T, (a[0], a[1], a[2], &r, &b.detail), (r)) \
CASE(10, cone_frustum_volume, T, (a[0], a[1], a[2], &r, &b.detail), (r)) \
CASE(11, spherical_cap_volume, T, (a[0], a[1], &r, &b.detail), (r)) \
CASE(12, arc_from_chord_rise, TYPE(rm_archgeom_arc_segment), (a[0], a[1], &r, &b.detail), (r.radius, r.angle, r.chord, r.rise, r.arc_length, r.area)) \
CASE(13, arc_from_radius_angle, TYPE(rm_archgeom_arc_segment), (a[0], a[1], &r, &b.detail), (r.radius, r.angle, r.chord, r.rise, r.arc_length, r.area)) \
CASE(14, stair_layout, TYPE(rm_archgeom_stair_layout_result), (a[0], a[1], a[2], &r, &b.detail), (r.risers, r.riser, r.treads, r.total_run, r.angle, r.nosing_line, r.step_sum)) \
CASE(15, stair_check, rm_archgeom_stair_check_result, (a[0], a[1], &limits, &r, &b.detail), (r.riser_ok, r.tread_ok, r.step_sum_ok)) \
CASE(16, ramp_layout, TYPE(rm_archgeom_ramp_layout_result), (a[0], a[1], a[2], a[3], &r, &b.detail), (r.runs, r.run_rise, r.run_length, r.slope_length, r.total_length, r.angle)) \
CASE(17, ramp_check, rm_archgeom_ramp_check_result, (a[0], a[1], a[2], a[3], &r, &b.detail), (r.slope_ok, r.rise_ok)) \
CASE(18, polygon_props, TYPE(rm_archgeom_polygon_props_result), (a, n/2, &r, &b.detail), (r.area, r.signed_area, r.perimeter, r.cx, r.cy)) \
CASE(19, polygon_volume_under_plane, T, (a+3, (n-3)/2, a[0], a[1], a[2], &r, &b.detail), (r)) \
CASE(20, shadow_angles, TYPE(rm_archgeom_shadow_angles_result), (a[0], a[1], a[2], &r, &b.detail), (r.horizontal, r.vertical, r.facing)) \
CASE(21, overhang_shade, T, (a[0], a[1], a[2], a[3], &r, &b.detail), (r)) \
CASE(22, overhang_projection, T, (a[0], a[1], a[2], a[3], &r, &b.detail), (r)) \
CASE(23, fin_shade, T, (a[0], a[1], a[2], a[3], &r, &b.detail), (r))
#define FN(name) CAT(rm_archgeom_,name)
#define TYPE(name) name
#define T double
static reply call64(int id, const T *a, size_t n) { reply b={0}; rm_archgeom_stair_limits limits={0}; if(id==15) { limits=(rm_archgeom_stair_limits){a[2],a[3],a[4],a[5],a[6],a[7]}; } switch(id) { CASES } return b; }
#undef FN
#undef TYPE
#undef T
#define FN(name) CAT(CAT(rm_archgeom_,name),_f32)
#define TYPE(name) CAT(name,_f32)
#define T float
static reply call32(int id, const T *a, size_t n) { reply b={0}; rm_archgeom_stair_limits_f32 limits={0}; if(id==15) { limits=(rm_archgeom_stair_limits_f32){a[2],a[3],a[4],a[5],a[6],a[7]}; } switch(id) { CASES } return b; }
*/
import "C"

import (
	"fmt"
	ag "github.com/ricemath/ricemath-arch-geom-rust/go"
)

func callError(code C.int32_t, d *C.rm_archgeom_error_detail) error {
	switch code & 255 {
	case C.RM_ARCHGEOM_OK:
		return nil
	case C.RM_ARCHGEOM_INVALID_INPUT:
		name := C.GoString(&d.field[0])
		return &ag.InvalidInputError{Name: name, Reason: C.GoString(&d.reason[0])}
	case C.RM_ARCHGEOM_NOT_FINITE:
		return &ag.NotFiniteError{}
	default:
		return fmt.Errorf("archgeom cgo: %s (status %d)", C.GoString(C.rm_archgeom_error_kind_name(code)), int32(code))
	}
}

// call selects the native precision, including input rounding, and never shares error storage.
func call[T ag.Float](id int, args ...T) (C.reply, error) {
	var r C.reply
	switch any(T(0)).(type) {
	case float32:
		a := make([]C.float, max(1, len(args)))
		for i, v := range args {
			a[i] = C.float(v)
		}
		r = C.call32(C.int(id), &a[0], C.size_t(len(args)))
	default:
		a := make([]C.double, max(1, len(args)))
		for i, v := range args {
			a[i] = C.double(v)
		}
		r = C.call64(C.int(id), &a[0], C.size_t(len(args)))
	}
	return r, callError(r.code, &r.detail)
}
func scalar[T ag.Float](id int, args ...T) (T, error) {
	r, e := call(id, args...)
	return T(r.v[0]), e
}
func hip[T ag.Float](id int, args ...T) (ag.HipValley[T], error) {
	r, e := call(id, args...)
	return ag.HipValley[T]{PlanLength: T(r.v[0]), Length: T(r.v[1]), Pitch: T(r.v[2]), PlanAngle: T(r.v[3]), Dihedral: T(r.v[4])}, e
}
func arc[T ag.Float](id int, args ...T) (ag.ArcSegment[T], error) {
	r, e := call(id, args...)
	return ag.ArcSegment[T]{Radius: T(r.v[0]), Angle: T(r.v[1]), Chord: T(r.v[2]), Rise: T(r.v[3]), ArcLength: T(r.v[4]), Area: T(r.v[5])}, e
}
func stair[T ag.Float](id int, args ...T) (ag.StairLayout[T], error) {
	r, e := call(id, args...)
	return ag.StairLayout[T]{Risers: uint32(r.v[0]), Riser: T(r.v[1]), Treads: uint32(r.v[2]), TotalRun: T(r.v[3]), Angle: T(r.v[4]), NosingLine: T(r.v[5]), StepSum: T(r.v[6])}, e
}
func ramp[T ag.Float](id int, args ...T) (ag.RampLayout[T], error) {
	r, e := call(id, args...)
	return ag.RampLayout[T]{Runs: uint32(r.v[0]), RunRise: T(r.v[1]), RunLength: T(r.v[2]), SlopeLength: T(r.v[3]), TotalLength: T(r.v[4]), Angle: T(r.v[5])}, e
}
func rampCheck[T ag.Float](id int, args ...T) (ag.RampCheck, error) {
	r, e := call(id, args...)
	return ag.RampCheck{SlopeOk: r.v[0] != 0, RiseOk: r.v[1] != 0}, e
}
func shadow[T ag.Float](id int, args ...T) (ag.ShadowAngles[T], error) {
	r, e := call(id, args...)
	return ag.ShadowAngles[T]{Horizontal: T(r.v[0]), Vertical: T(r.v[1]), Facing: r.v[2] != 0}, e
}
func checkStair[T ag.Float](riser, tread T, limits *ag.StairLimits[T]) (ag.StairCheck, error) {
	if limits == nil {
		return ag.NewStairCheck(riser, tread, limits)
	}
	r, e := call(15, riser, tread, limits.RiserMin, limits.RiserMax, limits.TreadMin, limits.TreadMax, limits.StepSumMin, limits.StepSumMax)
	return ag.StairCheck{RiserOk: r.v[0] != 0, TreadOk: r.v[1] != 0, StepSumOk: r.v[2] != 0}, e
}
func vertices[T ag.Float](v [][2]T) []T {
	a := make([]T, 0, 2*len(v))
	for _, p := range v {
		a = append(a, p[0], p[1])
	}
	return a
}
func polygon[T ag.Float](v [][2]T) (ag.PolygonProps[T], error) {
	r, e := call(18, vertices(v)...)
	return ag.PolygonProps[T]{Area: T(r.v[0]), SignedArea: T(r.v[1]), Perimeter: T(r.v[2]), Cx: T(r.v[3]), Cy: T(r.v[4])}, e
}
func plane[T ag.Float](v [][2]T, z0, gx, gy T) (T, error) {
	return scalar(19, append([]T{z0, gx, gy}, vertices(v)...)...)
}
func PitchAngle(rise, run float64) (float64, error)                    { return scalar[float64](0, rise, run) }
func PitchAngleF32(rise, run float32) (float32, error)                 { return scalar[float32](0, rise, run) }
func PitchFromAngle(angle float64) (float64, error)                    { return scalar[float64](1, angle) }
func PitchFromAngleF32(angle float32) (float32, error)                 { return scalar[float32](1, angle) }
func SlopeFactor(pitch float64) (float64, error)                       { return scalar[float64](2, pitch) }
func SlopeFactorF32(pitch float32) (float32, error)                    { return scalar[float32](2, pitch) }
func RafterLength(run, pitch float64) (float64, error)                 { return scalar[float64](3, run, pitch) }
func RafterLengthF32(a, b float32) (float32, error)                    { return scalar[float32](3, a, b) }
func NewHipValley(a, b, c float64) (ag.HipValley[float64], error)      { return hip[float64](4, a, b, c) }
func NewHipValleyF32(a, b, c float32) (ag.HipValley[float32], error)   { return hip[float32](4, a, b, c) }
func RoofSurfaceArea(a, b float64) (float64, error)                    { return scalar[float64](5, a, b) }
func RoofSurfaceAreaF32(a, b float32) (float32, error)                 { return scalar[float32](5, a, b) }
func GableEndArea(span, pitch float64) (float64, error)                { return scalar[float64](6, span, pitch) }
func GableEndAreaF32(a, b float32) (float32, error)                    { return scalar[float32](6, a, b) }
func PrismoidalVolume(a, b, c, d float64) (float64, error)             { return scalar[float64](7, a, b, c, d) }
func PrismoidalVolumeF32(a, b, c, d float32) (float32, error)          { return scalar[float32](7, a, b, c, d) }
func AverageEndAreaVolume(a, b, c float64) (float64, error)            { return scalar[float64](8, a, b, c) }
func AverageEndAreaVolumeF32(a, b, c float32) (float32, error)         { return scalar[float32](8, a, b, c) }
func FrustumVolume(a, b, c float64) (float64, error)                   { return scalar[float64](9, a, b, c) }
func FrustumVolumeF32(a, b, c float32) (float32, error)                { return scalar[float32](9, a, b, c) }
func ConeFrustumVolume(a, b, c float64) (float64, error)               { return scalar[float64](10, a, b, c) }
func ConeFrustumVolumeF32(a, b, c float32) (float32, error)            { return scalar[float32](10, a, b, c) }
func SphericalCapVolume(a, b float64) (float64, error)                 { return scalar[float64](11, a, b) }
func SphericalCapVolumeF32(a, b float32) (float32, error)              { return scalar[float32](11, a, b) }
func ArcFromChordRise(a, b float64) (ag.ArcSegment[float64], error)    { return arc[float64](12, a, b) }
func ArcFromChordRiseF32(a, b float32) (ag.ArcSegment[float32], error) { return arc[float32](12, a, b) }
func ArcFromRadiusAngle(a, b float64) (ag.ArcSegment[float64], error)  { return arc[float64](13, a, b) }
func ArcFromRadiusAngleF32(a, b float32) (ag.ArcSegment[float32], error) {
	return arc[float32](13, a, b)
}
func NewStairLayout(a, b, c float64) (ag.StairLayout[float64], error) {
	return stair[float64](14, a, b, c)
}
func NewStairLayoutF32(a, b, c float32) (ag.StairLayout[float32], error) {
	return stair[float32](14, a, b, c)
}
func NewStairCheck(riser float64, tread float64, limits *ag.StairLimits[float64]) (ag.StairCheck, error) {
	return checkStair(riser, tread, limits)
}
func NewStairCheckF32(riser float32, tread float32, limits *ag.StairLimits[float32]) (ag.StairCheck, error) {
	return checkStair(riser, tread, limits)
}
func NewRampLayout(a, b, c, d float64) (ag.RampLayout[float64], error) {
	return ramp[float64](16, a, b, c, d)
}
func NewRampLayoutF32(a, b, c, d float32) (ag.RampLayout[float32], error) {
	return ramp[float32](16, a, b, c, d)
}
func NewRampCheck(a, b, c, d float64) (ag.RampCheck, error) {
	return rampCheck[float64](17, a, b, c, d)
}
func NewRampCheckF32(a, b, c, d float32) (ag.RampCheck, error) {
	return rampCheck[float32](17, a, b, c, d)
}
func NewPolygonProps(vertices [][2]float64) (ag.PolygonProps[float64], error) {
	return polygon[float64](vertices)
}
func NewPolygonPropsF32(vertices [][2]float32) (ag.PolygonProps[float32], error) {
	return polygon[float32](vertices)
}
func PolygonVolumeUnderPlane(vertices [][2]float64, z0 float64, gx float64, gy float64) (float64, error) {
	return plane(vertices, z0, gx, gy)
}
func PolygonVolumeUnderPlaneF32(vertices [][2]float32, z0 float32, gx float32, gy float32) (float32, error) {
	return plane(vertices, z0, gx, gy)
}
func NewShadowAngles(a, b, c float64) (ag.ShadowAngles[float64], error) {
	return shadow[float64](20, a, b, c)
}
func NewShadowAnglesF32(a, b, c float32) (ag.ShadowAngles[float32], error) {
	return shadow[float32](20, a, b, c)
}
func OverhangShade(a, b, c, d float64) (float64, error)      { return scalar[float64](21, a, b, c, d) }
func OverhangShadeF32(a, b, c, d float32) (float32, error)   { return scalar[float32](21, a, b, c, d) }
func OverhangProjection(a, b, c, d float64) (float64, error) { return scalar[float64](22, a, b, c, d) }
func OverhangProjectionF32(a, b, c, d float32) (float32, error) {
	return scalar[float32](22, a, b, c, d)
}
func FinShade(a, b, c, d float64) (float64, error)    { return scalar[float64](23, a, b, c, d) }
func FinShadeF32(a, b, c, d float32) (float32, error) { return scalar[float32](23, a, b, c, d) }

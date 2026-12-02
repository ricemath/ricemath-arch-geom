//go:build cgo

package archgeomcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm
#include "ricemath_archgeom.h"
typedef struct { double v[7]; int32_t code; rm_archgeom_error_detail detail; } reply;
#define CAT_(a,b) a##b
#define CAT(a,b) CAT_(a,b)
#define CASE(S, id, name, out, args, values) case id: { out r = {0}; b.code = CAT(CAT(rm_archgeom_,name),S) args; double v[] = {EXPAND values}; for (size_t j=0;j<sizeof(v)/sizeof(*v);j++) b.v[j]=v[j]; break; }
#define EXPAND(...) __VA_ARGS__
#define CASES(T,S) \
CASE(S, 0, pitch_angle, T, (a[0], a[1], &r, &b.detail), (r)) CASE(S, 1, pitch_from_angle, T, (a[0], &r, &b.detail), (r)) CASE(S, 2, slope_factor, T, (a[0], &r, &b.detail), (r)) CASE(S, 3, rafter_length, T, (a[0], a[1], &r, &b.detail), (r)) \
CASE(S, 4, hip_valley, CAT(rm_archgeom_hip_valley_result,S), (a[0], a[1], a[2], &r, &b.detail), (r.plan_length, r.length, r.pitch, r.plan_angle, r.dihedral)) CASE(S, 5, roof_surface_area, T, (a[0], a[1], &r, &b.detail), (r)) CASE(S, 6, gable_end_area, T, (a[0], a[1], &r, &b.detail), (r)) CASE(S, 7, prismoidal_volume, T, (a[0], a[1], a[2], a[3], &r, &b.detail), (r)) \
CASE(S, 8, average_end_area_volume, T, (a[0], a[1], a[2], &r, &b.detail), (r)) CASE(S, 9, frustum_volume, T, (a[0], a[1], a[2], &r, &b.detail), (r)) CASE(S, 10, cone_frustum_volume, T, (a[0], a[1], a[2], &r, &b.detail), (r)) CASE(S, 11, spherical_cap_volume, T, (a[0], a[1], &r, &b.detail), (r)) \
CASE(S, 12, arc_from_chord_rise, CAT(rm_archgeom_arc_segment,S), (a[0], a[1], &r, &b.detail), (r.radius, r.angle, r.chord, r.rise, r.arc_length, r.area)) CASE(S, 13, arc_from_radius_angle, CAT(rm_archgeom_arc_segment,S), (a[0], a[1], &r, &b.detail), (r.radius, r.angle, r.chord, r.rise, r.arc_length, r.area)) CASE(S, 14, stair_layout, CAT(rm_archgeom_stair_layout_result,S), (a[0], a[1], a[2], &r, &b.detail), (r.risers, r.riser, r.treads, r.total_run, r.angle, r.nosing_line, r.step_sum)) CASE(S, 15, stair_check, rm_archgeom_stair_check_result, (a[0], a[1], &limits, &r, &b.detail), (r.riser_ok, r.tread_ok, r.step_sum_ok)) \
CASE(S, 16, ramp_layout, CAT(rm_archgeom_ramp_layout_result,S), (a[0], a[1], a[2], a[3], &r, &b.detail), (r.runs, r.run_rise, r.run_length, r.slope_length, r.total_length, r.angle)) CASE(S, 17, ramp_check, rm_archgeom_ramp_check_result, (a[0], a[1], a[2], a[3], &r, &b.detail), (r.slope_ok, r.rise_ok)) CASE(S, 18, polygon_props, CAT(rm_archgeom_polygon_props_result,S), (a, n/2, &r, &b.detail), (r.area, r.signed_area, r.perimeter, r.cx, r.cy)) CASE(S, 19, polygon_volume_under_plane, T, (a+3, (n-3)/2, a[0], a[1], a[2], &r, &b.detail), (r)) \
CASE(S, 20, shadow_angles, CAT(rm_archgeom_shadow_angles_result,S), (a[0], a[1], a[2], &r, &b.detail), (r.horizontal, r.vertical, r.facing)) CASE(S, 21, overhang_shade, T, (a[0], a[1], a[2], a[3], &r, &b.detail), (r)) CASE(S, 22, overhang_projection, T, (a[0], a[1], a[2], a[3], &r, &b.detail), (r)) CASE(S, 23, fin_shade, T, (a[0], a[1], a[2], a[3], &r, &b.detail), (r))
#define CALL(bits,T,S) static reply call##bits(int id, const T *a, size_t n) { reply b={0}; CAT(rm_archgeom_stair_limits,S) limits={0}; if(id==15) { limits=(CAT(rm_archgeom_stair_limits,S)){a[2],a[3],a[4],a[5],a[6],a[7]}; } switch(id) { CASES(T,S) } return b; }
CALL(64,double,)
CALL(32,float,_f32)
*/
import "C"

import (
	"fmt"

	ag "github.com/ricemath/ricemath-arch-geom-rust/go"
)

type (
	f64      = float64
	f32      = float32
	limits64 = *ag.StairLimits[f64]
	limits32 = *ag.StairLimits[f32]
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
	case f32:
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

func check[T ag.Float](riser, tread T, limits *ag.StairLimits[T]) (ag.StairCheck, error) {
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

/* PitchAngle calls its Rust C ABI counterpart. */
func PitchAngle(rise, run f64) (f64, error) { return scalar(0, rise, run) }

/* PitchAngleF32 calls its Rust C ABI counterpart. */
func PitchAngleF32(rise, run f32) (f32, error) { return scalar(0, rise, run) }

/* PitchFromAngle calls its Rust C ABI counterpart. */
func PitchFromAngle(angle f64) (f64, error) { return scalar(1, angle) }

/* PitchFromAngleF32 calls its Rust C ABI counterpart. */
func PitchFromAngleF32(angle f32) (f32, error) { return scalar(1, angle) }

/* SlopeFactor calls its Rust C ABI counterpart. */
func SlopeFactor(pitch f64) (f64, error) { return scalar(2, pitch) }

/* SlopeFactorF32 calls its Rust C ABI counterpart. */
func SlopeFactorF32(pitch f32) (f32, error) { return scalar(2, pitch) }

/* RafterLength calls its Rust C ABI counterpart. */
func RafterLength(run, pitch f64) (f64, error) { return scalar(3, run, pitch) }

/* RafterLengthF32 calls its Rust C ABI counterpart. */
func RafterLengthF32(a, b f32) (f32, error) { return scalar(3, a, b) }

/* NewHipValley calls its Rust C ABI counterpart. */
func NewHipValley(a, b, c f64) (ag.HipValley[f64], error) { return hip(4, a, b, c) }

/* NewHipValleyF32 calls its Rust C ABI counterpart. */
func NewHipValleyF32(a, b, c f32) (ag.HipValley[f32], error) { return hip(4, a, b, c) }

/* RoofSurfaceArea calls its Rust C ABI counterpart. */
func RoofSurfaceArea(a, b f64) (f64, error) { return scalar(5, a, b) }

/* RoofSurfaceAreaF32 calls its Rust C ABI counterpart. */
func RoofSurfaceAreaF32(a, b f32) (f32, error) { return scalar(5, a, b) }

/* GableEndArea calls its Rust C ABI counterpart. */
func GableEndArea(span, pitch f64) (f64, error) { return scalar(6, span, pitch) }

/* GableEndAreaF32 calls its Rust C ABI counterpart. */
func GableEndAreaF32(a, b f32) (f32, error) { return scalar(6, a, b) }

/* PrismoidalVolume calls its Rust C ABI counterpart. */
func PrismoidalVolume(a, b, c, d f64) (f64, error) { return scalar(7, a, b, c, d) }

/* PrismoidalVolumeF32 calls its Rust C ABI counterpart. */
func PrismoidalVolumeF32(a, b, c, d f32) (f32, error) { return scalar(7, a, b, c, d) }

/* AverageEndAreaVolume calls its Rust C ABI counterpart. */
func AverageEndAreaVolume(a, b, c f64) (f64, error) { return scalar(8, a, b, c) }

/* AverageEndAreaVolumeF32 calls its Rust C ABI counterpart. */
func AverageEndAreaVolumeF32(a, b, c f32) (f32, error) { return scalar(8, a, b, c) }

/* FrustumVolume calls its Rust C ABI counterpart. */
func FrustumVolume(a, b, c f64) (f64, error) { return scalar(9, a, b, c) }

/* FrustumVolumeF32 calls its Rust C ABI counterpart. */
func FrustumVolumeF32(a, b, c f32) (f32, error) { return scalar(9, a, b, c) }

/* ConeFrustumVolume calls its Rust C ABI counterpart. */
func ConeFrustumVolume(a, b, c f64) (f64, error) { return scalar(10, a, b, c) }

/* ConeFrustumVolumeF32 calls its Rust C ABI counterpart. */
func ConeFrustumVolumeF32(a, b, c f32) (f32, error) { return scalar(10, a, b, c) }

/* SphericalCapVolume calls its Rust C ABI counterpart. */
func SphericalCapVolume(a, b f64) (f64, error) { return scalar(11, a, b) }

/* SphericalCapVolumeF32 calls its Rust C ABI counterpart. */
func SphericalCapVolumeF32(a, b f32) (f32, error) { return scalar(11, a, b) }

/* ArcFromChordRise calls its Rust C ABI counterpart. */
func ArcFromChordRise(a, b f64) (ag.ArcSegment[f64], error) { return arc(12, a, b) }

/* ArcFromChordRiseF32 calls its Rust C ABI counterpart. */
func ArcFromChordRiseF32(a, b f32) (ag.ArcSegment[f32], error) { return arc(12, a, b) }

/* ArcFromRadiusAngle calls its Rust C ABI counterpart. */
func ArcFromRadiusAngle(a, b f64) (ag.ArcSegment[f64], error) { return arc(13, a, b) }

/* ArcFromRadiusAngleF32 calls its Rust C ABI counterpart. */
func ArcFromRadiusAngleF32(a, b f32) (ag.ArcSegment[f32], error) { return arc(13, a, b) }

/* NewStairLayout calls its Rust C ABI counterpart. */
func NewStairLayout(a, b, c f64) (ag.StairLayout[f64], error) { return stair(14, a, b, c) }

/* NewStairLayoutF32 calls its Rust C ABI counterpart. */
func NewStairLayoutF32(a, b, c f32) (ag.StairLayout[f32], error) { return stair(14, a, b, c) }

/* NewStairCheck calls its Rust C ABI counterpart. */
func NewStairCheck(a, b f64, l limits64) (ag.StairCheck, error) { return check(a, b, l) }

/* NewStairCheckF32 calls its Rust C ABI counterpart. */
func NewStairCheckF32(a, b f32, l limits32) (ag.StairCheck, error) { return check(a, b, l) }

/* NewRampLayout calls its Rust C ABI counterpart. */
func NewRampLayout(a, b, c, d f64) (ag.RampLayout[f64], error) { return ramp(16, a, b, c, d) }

/* NewRampLayoutF32 calls its Rust C ABI counterpart. */
func NewRampLayoutF32(a, b, c, d f32) (ag.RampLayout[f32], error) { return ramp(16, a, b, c, d) }

/* NewRampCheck calls its Rust C ABI counterpart. */
func NewRampCheck(a, b, c, d f64) (ag.RampCheck, error) { return rampCheck(17, a, b, c, d) }

/* NewRampCheckF32 calls its Rust C ABI counterpart. */
func NewRampCheckF32(a, b, c, d f32) (ag.RampCheck, error) { return rampCheck(17, a, b, c, d) }

/* NewPolygonProps calls its Rust C ABI counterpart. */
func NewPolygonProps(v [][2]f64) (ag.PolygonProps[f64], error) { return polygon[f64](v) }

/* NewPolygonPropsF32 calls its Rust C ABI counterpart. */
func NewPolygonPropsF32(v [][2]f32) (ag.PolygonProps[f32], error) { return polygon[f32](v) }

/* PolygonVolumeUnderPlane calls its Rust C ABI counterpart. */
func PolygonVolumeUnderPlane(v [][2]f64, z, x, y f64) (f64, error) { return plane(v, z, x, y) }

/* PolygonVolumeUnderPlaneF32 calls its Rust C ABI counterpart. */
func PolygonVolumeUnderPlaneF32(v [][2]f32, z, x, y f32) (f32, error) { return plane(v, z, x, y) }

/* NewShadowAngles calls its Rust C ABI counterpart. */
func NewShadowAngles(a, b, c f64) (ag.ShadowAngles[f64], error) { return shadow(20, a, b, c) }

/* NewShadowAnglesF32 calls its Rust C ABI counterpart. */
func NewShadowAnglesF32(a, b, c f32) (ag.ShadowAngles[f32], error) { return shadow(20, a, b, c) }

/* OverhangShade calls its Rust C ABI counterpart. */
func OverhangShade(a, b, c, d f64) (f64, error) { return scalar(21, a, b, c, d) }

/* OverhangShadeF32 calls its Rust C ABI counterpart. */
func OverhangShadeF32(a, b, c, d f32) (f32, error) { return scalar(21, a, b, c, d) }

/* OverhangProjection calls its Rust C ABI counterpart. */
func OverhangProjection(a, b, c, d f64) (f64, error) { return scalar(22, a, b, c, d) }

/* OverhangProjectionF32 calls its Rust C ABI counterpart. */
func OverhangProjectionF32(a, b, c, d f32) (f32, error) { return scalar(22, a, b, c, d) }

/* FinShade calls its Rust C ABI counterpart. */
func FinShade(a, b, c, d f64) (f64, error) { return scalar(23, a, b, c, d) }

/* FinShadeF32 calls its Rust C ABI counterpart. */
func FinShadeF32(a, b, c, d f32) (f32, error) { return scalar(23, a, b, c, d) }

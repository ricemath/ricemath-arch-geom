//go:build cgo

package archgeomcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm
#include "ricemath_archgeom.h"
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
	archgeom "github.com/ricemath/ricemath-arch-geom-rust/go"
)

func callError(code C.int32_t, d *C.rm_archgeom_error_detail) error {
	switch code & 255 {
	case C.RM_ARCHGEOM_OK:
		return nil
	case C.RM_ARCHGEOM_INVALID_INPUT:
		name := C.GoString(&d.field[0])
		return &archgeom.InvalidInputError{Name: name, Reason: C.GoString(&d.reason[0])}
	case C.RM_ARCHGEOM_NOT_FINITE:
		return &archgeom.NotFiniteError{}
	default:
		return fmt.Errorf("archgeom cgo: %s (status %d)", C.GoString(C.rm_archgeom_error_kind_name(code)), int32(code))
	}
}

// call selects the native precision, including input rounding, and never shares error storage.
func call[T archgeom.Float](id int, args ...T) (C.reply, error) {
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
func scalar[T archgeom.Float](id int, args ...T) (T, error) {
	r, e := call(id, args...)
	return T(r.v[0]), e
}
func hip_valley[T archgeom.Float](id int, args ...T) (archgeom.HipValley[T], error) {
	r, e := call(id, args...)
	return archgeom.HipValley[T]{PlanLength: T(r.v[0]), Length: T(r.v[1]), Pitch: T(r.v[2]), PlanAngle: T(r.v[3]), Dihedral: T(r.v[4])}, e
}
func arc_from_chord_rise[T archgeom.Float](id int, args ...T) (archgeom.ArcSegment[T], error) {
	r, e := call(id, args...)
	return archgeom.ArcSegment[T]{Radius: T(r.v[0]), Angle: T(r.v[1]), Chord: T(r.v[2]), Rise: T(r.v[3]), ArcLength: T(r.v[4]), Area: T(r.v[5])}, e
}
func stair_layout[T archgeom.Float](id int, args ...T) (archgeom.StairLayout[T], error) {
	r, e := call(id, args...)
	return archgeom.StairLayout[T]{Risers: uint32(r.v[0]), Riser: T(r.v[1]), Treads: uint32(r.v[2]), TotalRun: T(r.v[3]), Angle: T(r.v[4]), NosingLine: T(r.v[5]), StepSum: T(r.v[6])}, e
}
func ramp_layout[T archgeom.Float](id int, args ...T) (archgeom.RampLayout[T], error) {
	r, e := call(id, args...)
	return archgeom.RampLayout[T]{Runs: uint32(r.v[0]), RunRise: T(r.v[1]), RunLength: T(r.v[2]), SlopeLength: T(r.v[3]), TotalLength: T(r.v[4]), Angle: T(r.v[5])}, e
}
func ramp_check[T archgeom.Float](id int, args ...T) (archgeom.RampCheck, error) {
	r, e := call(id, args...)
	return archgeom.RampCheck{SlopeOk: r.v[0] != 0, RiseOk: r.v[1] != 0}, e
}
func shadow_angles[T archgeom.Float](id int, args ...T) (archgeom.ShadowAngles[T], error) {
	r, e := call(id, args...)
	return archgeom.ShadowAngles[T]{Horizontal: T(r.v[0]), Vertical: T(r.v[1]), Facing: r.v[2] != 0}, e
}
func checkStair[T archgeom.Float](riser, tread T, limits *archgeom.StairLimits[T]) (archgeom.StairCheck, error) {
	if limits == nil {
		return archgeom.NewStairCheck(riser, tread, limits)
	}
	r, e := call(15, riser, tread, limits.RiserMin, limits.RiserMax, limits.TreadMin, limits.TreadMax, limits.StepSumMin, limits.StepSumMax)
	return archgeom.StairCheck{RiserOk: r.v[0] != 0, TreadOk: r.v[1] != 0, StepSumOk: r.v[2] != 0}, e
}
func vertices[T archgeom.Float](v [][2]T) []T {
	a := make([]T, 0, 2*len(v))
	for _, p := range v {
		a = append(a, p[0], p[1])
	}
	return a
}
func polygon[T archgeom.Float](v [][2]T) (archgeom.PolygonProps[T], error) {
	r, e := call(18, vertices(v)...)
	return archgeom.PolygonProps[T]{Area: T(r.v[0]), SignedArea: T(r.v[1]), Perimeter: T(r.v[2]), Cx: T(r.v[3]), Cy: T(r.v[4])}, e
}
func plane[T archgeom.Float](v [][2]T, z0, gx, gy T) (T, error) {
	return scalar(19, append([]T{z0, gx, gy}, vertices(v)...)...)
}
func PitchAngle(rise, run float64) (float64, error)       { return scalar[float64](0, rise, run) }
func PitchAngleF32(rise, run float32) (float32, error)    { return scalar[float32](0, rise, run) }
func PitchFromAngle(angle float64) (float64, error)       { return scalar[float64](1, angle) }
func PitchFromAngleF32(angle float32) (float32, error)    { return scalar[float32](1, angle) }
func SlopeFactor(pitch float64) (float64, error)          { return scalar[float64](2, pitch) }
func SlopeFactorF32(pitch float32) (float32, error)       { return scalar[float32](2, pitch) }
func RafterLength(run, pitch float64) (float64, error)    { return scalar[float64](3, run, pitch) }
func RafterLengthF32(run, pitch float32) (float32, error) { return scalar[float32](3, run, pitch) }
func NewHipValley(rise, pitchA, pitchB float64) (archgeom.HipValley[float64], error) {
	return hip_valley[float64](4, rise, pitchA, pitchB)
}
func NewHipValleyF32(rise, pitchA, pitchB float32) (archgeom.HipValley[float32], error) {
	return hip_valley[float32](4, rise, pitchA, pitchB)
}
func RoofSurfaceArea(planArea, pitch float64) (float64, error) {
	return scalar[float64](5, planArea, pitch)
}
func RoofSurfaceAreaF32(planArea, pitch float32) (float32, error) {
	return scalar[float32](5, planArea, pitch)
}
func GableEndArea(span, pitch float64) (float64, error)    { return scalar[float64](6, span, pitch) }
func GableEndAreaF32(span, pitch float32) (float32, error) { return scalar[float32](6, span, pitch) }
func PrismoidalVolume(a1, am, a2, length float64) (float64, error) {
	return scalar[float64](7, a1, am, a2, length)
}
func PrismoidalVolumeF32(a1, am, a2, length float32) (float32, error) {
	return scalar[float32](7, a1, am, a2, length)
}
func AverageEndAreaVolume(a1, a2, length float64) (float64, error) {
	return scalar[float64](8, a1, a2, length)
}
func AverageEndAreaVolumeF32(a1, a2, length float32) (float32, error) {
	return scalar[float32](8, a1, a2, length)
}
func FrustumVolume(a1, a2, height float64) (float64, error) {
	return scalar[float64](9, a1, a2, height)
}
func FrustumVolumeF32(a1, a2, height float32) (float32, error) {
	return scalar[float32](9, a1, a2, height)
}
func ConeFrustumVolume(r1, r2, height float64) (float64, error) {
	return scalar[float64](10, r1, r2, height)
}
func ConeFrustumVolumeF32(r1, r2, height float32) (float32, error) {
	return scalar[float32](10, r1, r2, height)
}
func SphericalCapVolume(radius, height float64) (float64, error) {
	return scalar[float64](11, radius, height)
}
func SphericalCapVolumeF32(radius, height float32) (float32, error) {
	return scalar[float32](11, radius, height)
}
func ArcFromChordRise(chord, rise float64) (archgeom.ArcSegment[float64], error) {
	return arc_from_chord_rise[float64](12, chord, rise)
}
func ArcFromChordRiseF32(chord, rise float32) (archgeom.ArcSegment[float32], error) {
	return arc_from_chord_rise[float32](12, chord, rise)
}
func ArcFromRadiusAngle(radius, angle float64) (archgeom.ArcSegment[float64], error) {
	return arc_from_chord_rise[float64](13, radius, angle)
}
func ArcFromRadiusAngleF32(radius, angle float32) (archgeom.ArcSegment[float32], error) {
	return arc_from_chord_rise[float32](13, radius, angle)
}
func NewStairLayout(totalRise, maxRiser, tread float64) (archgeom.StairLayout[float64], error) {
	return stair_layout[float64](14, totalRise, maxRiser, tread)
}
func NewStairLayoutF32(totalRise, maxRiser, tread float32) (archgeom.StairLayout[float32], error) {
	return stair_layout[float32](14, totalRise, maxRiser, tread)
}
func NewStairCheck(riser float64, tread float64, limits *archgeom.StairLimits[float64]) (archgeom.StairCheck, error) {
	return checkStair(riser, tread, limits)
}
func NewStairCheckF32(riser float32, tread float32, limits *archgeom.StairLimits[float32]) (archgeom.StairCheck, error) {
	return checkStair(riser, tread, limits)
}
func NewRampLayout(totalRise, maxSlope, maxRunRise, landing float64) (archgeom.RampLayout[float64], error) {
	return ramp_layout[float64](16, totalRise, maxSlope, maxRunRise, landing)
}
func NewRampLayoutF32(totalRise, maxSlope, maxRunRise, landing float32) (archgeom.RampLayout[float32], error) {
	return ramp_layout[float32](16, totalRise, maxSlope, maxRunRise, landing)
}
func NewRampCheck(rise, run, maxSlope, maxRunRise float64) (archgeom.RampCheck, error) {
	return ramp_check[float64](17, rise, run, maxSlope, maxRunRise)
}
func NewRampCheckF32(rise, run, maxSlope, maxRunRise float32) (archgeom.RampCheck, error) {
	return ramp_check[float32](17, rise, run, maxSlope, maxRunRise)
}
func NewPolygonProps(vertices [][2]float64) (archgeom.PolygonProps[float64], error) {
	return polygon[float64](vertices)
}
func NewPolygonPropsF32(vertices [][2]float32) (archgeom.PolygonProps[float32], error) {
	return polygon[float32](vertices)
}
func PolygonVolumeUnderPlane(vertices [][2]float64, z0 float64, gx float64, gy float64) (float64, error) {
	return plane(vertices, z0, gx, gy)
}
func PolygonVolumeUnderPlaneF32(vertices [][2]float32, z0 float32, gx float32, gy float32) (float32, error) {
	return plane(vertices, z0, gx, gy)
}
func NewShadowAngles(altitude, azimuth, wallAzimuth float64) (archgeom.ShadowAngles[float64], error) {
	return shadow_angles[float64](20, altitude, azimuth, wallAzimuth)
}
func NewShadowAnglesF32(altitude, azimuth, wallAzimuth float32) (archgeom.ShadowAngles[float32], error) {
	return shadow_angles[float32](20, altitude, azimuth, wallAzimuth)
}
func OverhangShade(projection, gap, height, verticalAngle float64) (float64, error) {
	return scalar[float64](21, projection, gap, height, verticalAngle)
}
func OverhangShadeF32(projection, gap, height, verticalAngle float32) (float32, error) {
	return scalar[float32](21, projection, gap, height, verticalAngle)
}
func OverhangProjection(gap, height, verticalAngle, fraction float64) (float64, error) {
	return scalar[float64](22, gap, height, verticalAngle, fraction)
}
func OverhangProjectionF32(gap, height, verticalAngle, fraction float32) (float32, error) {
	return scalar[float32](22, gap, height, verticalAngle, fraction)
}
func FinShade(projection, gap, width, horizontalAngle float64) (float64, error) {
	return scalar[float64](23, projection, gap, width, horizontalAngle)
}
func FinShadeF32(projection, gap, width, horizontalAngle float32) (float32, error) {
	return scalar[float32](23, projection, gap, width, horizontalAngle)
}

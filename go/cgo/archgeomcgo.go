//go:build cgo

package archgeomcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm
#include "ricemath_result0"
// Replies keep each call's output and error detail together, with C alignment.
typedef struct { double out; int32_t code; rm_archgeom_error_detail detail; } reply0;
typedef struct { float out; int32_t code; rm_archgeom_error_detail detail; } reply1;
typedef struct { rm_archgeom_hip_valley_result out; int32_t code; rm_archgeom_error_detail detail; } reply2;
typedef struct { rm_archgeom_hip_valley_result_f32 out; int32_t code; rm_archgeom_error_detail detail; } reply2_f32;
typedef struct { rm_archgeom_arc_segment out; int32_t code; rm_archgeom_error_detail detail; } reply4;
typedef struct { rm_archgeom_arc_segment_f32 out; int32_t code; rm_archgeom_error_detail detail; } reply4_f32;
typedef struct { rm_archgeom_stair_layout_result out; int32_t code; rm_archgeom_error_detail detail; } reply6;
typedef struct { rm_archgeom_stair_layout_result_f32 out; int32_t code; rm_archgeom_error_detail detail; } reply6_f32;
typedef struct { rm_archgeom_stair_check_result out; int32_t code; rm_archgeom_error_detail detail; } reply8;
typedef struct { rm_archgeom_ramp_layout_result out; int32_t code; rm_archgeom_error_detail detail; } reply9;
typedef struct { rm_archgeom_ramp_layout_result_f32 out; int32_t code; rm_archgeom_error_detail detail; } reply9_f32;
typedef struct { rm_archgeom_ramp_check_result out; int32_t code; rm_archgeom_error_detail detail; } reply11;
typedef struct { rm_archgeom_polygon_props_result out; int32_t code; rm_archgeom_error_detail detail; } reply12;
typedef struct { rm_archgeom_polygon_props_result_f32 out; int32_t code; rm_archgeom_error_detail detail; } reply12_f32;
typedef struct { rm_archgeom_shadow_angles_result out; int32_t code; rm_archgeom_error_detail detail; } reply14;
typedef struct { rm_archgeom_shadow_angles_result_f32 out; int32_t code; rm_archgeom_error_detail detail; } reply14_f32;
#define WRAP(alias, name, reply, params, args) \
 static reply alias params { reply r = {0}; r.code = name args; return r; }
WRAP(x0, rm_archgeom_pitch_angle, reply0, (double rise, double run), (rise, run, &r.out, &r.detail))
WRAP(x1, rm_archgeom_pitch_angle_f32, reply1, (float rise, float run), (rise, run, &r.out, &r.detail))
WRAP(x2, rm_archgeom_pitch_from_angle, reply0, (double angle), (angle, &r.out, &r.detail))
WRAP(x3, rm_archgeom_pitch_from_angle_f32, reply1, (float angle), (angle, &r.out, &r.detail))
WRAP(x4, rm_archgeom_slope_factor, reply0, (double pitch), (pitch, &r.out, &r.detail))
WRAP(x5, rm_archgeom_slope_factor_f32, reply1, (float pitch), (pitch, &r.out, &r.detail))
WRAP(x6, rm_archgeom_rafter_length, reply0, (double run, double pitch), (run, pitch, &r.out, &r.detail))
WRAP(x7, rm_archgeom_rafter_length_f32, reply1, (float run, float pitch), (run, pitch, &r.out, &r.detail))
WRAP(x8, rm_archgeom_hip_valley, reply2, (double rise, double pitch_a, double pitch_b), (rise, pitch_a, pitch_b, &r.out, &r.detail))
WRAP(x9, rm_archgeom_hip_valley_f32, reply2_f32, (float rise, float pitch_a, float pitch_b), (rise, pitch_a, pitch_b, &r.out, &r.detail))
WRAP(x10, rm_archgeom_roof_surface_area, reply0, (double plan_area, double pitch), (plan_area, pitch, &r.out, &r.detail))
WRAP(x11, rm_archgeom_roof_surface_area_f32, reply1, (float plan_area, float pitch), (plan_area, pitch, &r.out, &r.detail))
WRAP(x12, rm_archgeom_gable_end_area, reply0, (double span, double pitch), (span, pitch, &r.out, &r.detail))
WRAP(x13, rm_archgeom_gable_end_area_f32, reply1, (float span, float pitch), (span, pitch, &r.out, &r.detail))
WRAP(x14, rm_archgeom_prismoidal_volume, reply0, (double a1, double am, double a2, double length), (a1, am, a2, length, &r.out, &r.detail))
WRAP(x15, rm_archgeom_prismoidal_volume_f32, reply1, (float a1, float am, float a2, float length), (a1, am, a2, length, &r.out, &r.detail))
WRAP(x16, rm_archgeom_average_end_area_volume, reply0, (double a1, double a2, double length), (a1, a2, length, &r.out, &r.detail))
WRAP(x17, rm_archgeom_average_end_area_volume_f32, reply1, (float a1, float a2, float length), (a1, a2, length, &r.out, &r.detail))
WRAP(x18, rm_archgeom_frustum_volume, reply0, (double a1, double a2, double height), (a1, a2, height, &r.out, &r.detail))
WRAP(x19, rm_archgeom_frustum_volume_f32, reply1, (float a1, float a2, float height), (a1, a2, height, &r.out, &r.detail))
WRAP(x20, rm_archgeom_cone_frustum_volume, reply0, (double r1, double r2, double height), (r1, r2, height, &r.out, &r.detail))
WRAP(x21, rm_archgeom_cone_frustum_volume_f32, reply1, (float r1, float r2, float height), (r1, r2, height, &r.out, &r.detail))
WRAP(x22, rm_archgeom_spherical_cap_volume, reply0, (double radius, double height), (radius, height, &r.out, &r.detail))
WRAP(x23, rm_archgeom_spherical_cap_volume_f32, reply1, (float radius, float height), (radius, height, &r.out, &r.detail))
WRAP(x24, rm_archgeom_arc_from_chord_rise, reply4, (double chord, double rise), (chord, rise, &r.out, &r.detail))
WRAP(x25, rm_archgeom_arc_from_chord_rise_f32, reply4_f32, (float chord, float rise), (chord, rise, &r.out, &r.detail))
WRAP(x26, rm_archgeom_arc_from_radius_angle, reply4, (double radius, double angle), (radius, angle, &r.out, &r.detail))
WRAP(x27, rm_archgeom_arc_from_radius_angle_f32, reply4_f32, (float radius, float angle), (radius, angle, &r.out, &r.detail))
WRAP(x28, rm_archgeom_stair_layout, reply6, (double total_rise, double max_riser, double tread), (total_rise, max_riser, tread, &r.out, &r.detail))
WRAP(x29, rm_archgeom_stair_layout_f32, reply6_f32, (float total_rise, float max_riser, float tread), (total_rise, max_riser, tread, &r.out, &r.detail))
WRAP(x30, rm_archgeom_stair_check, reply8, (double riser, double tread, const rm_archgeom_stair_limits *limits), (riser, tread, limits, &r.out, &r.detail))
WRAP(x31, rm_archgeom_stair_check_f32, reply8, (float riser, float tread, const rm_archgeom_stair_limits_f32 *limits), (riser, tread, limits, &r.out, &r.detail))
WRAP(x32, rm_archgeom_ramp_layout, reply9, (double total_rise, double max_slope, double max_run_rise, double landing), (total_rise, max_slope, max_run_rise, landing, &r.out, &r.detail))
WRAP(x33, rm_archgeom_ramp_layout_f32, reply9_f32, (float total_rise, float max_slope, float max_run_rise, float landing), (total_rise, max_slope, max_run_rise, landing, &r.out, &r.detail))
WRAP(x34, rm_archgeom_ramp_check, reply11, (double rise, double run, double max_slope, double max_run_rise), (rise, run, max_slope, max_run_rise, &r.out, &r.detail))
WRAP(x35, rm_archgeom_ramp_check_f32, reply11, (float rise, float run, float max_slope, float max_run_rise), (rise, run, max_slope, max_run_rise, &r.out, &r.detail))
WRAP(x36, rm_archgeom_polygon_props, reply12, (const double *vertices, size_t vertices_len), (vertices, vertices_len, &r.out, &r.detail))
WRAP(x37, rm_archgeom_polygon_props_f32, reply12_f32, (const float *vertices, size_t vertices_len), (vertices, vertices_len, &r.out, &r.detail))
WRAP(x38, rm_archgeom_polygon_volume_under_plane, reply0, (const double *vertices, size_t vertices_len, double z0, double gx, double gy), (vertices, vertices_len, z0, gx, gy, &r.out, &r.detail))
WRAP(x39, rm_archgeom_polygon_volume_under_plane_f32, reply1, (const float *vertices, size_t vertices_len, float z0, float gx, float gy), (vertices, vertices_len, z0, gx, gy, &r.out, &r.detail))
WRAP(x40, rm_archgeom_shadow_angles, reply14, (double altitude, double azimuth, double wall_azimuth), (altitude, azimuth, wall_azimuth, &r.out, &r.detail))
WRAP(x41, rm_archgeom_shadow_angles_f32, reply14_f32, (float altitude, float azimuth, float wall_azimuth), (altitude, azimuth, wall_azimuth, &r.out, &r.detail))
WRAP(x42, rm_archgeom_overhang_shade, reply0, (double projection, double gap, double height, double vertical_angle), (projection, gap, height, vertical_angle, &r.out, &r.detail))
WRAP(x43, rm_archgeom_overhang_shade_f32, reply1, (float projection, float gap, float height, float vertical_angle), (projection, gap, height, vertical_angle, &r.out, &r.detail))
WRAP(x44, rm_archgeom_overhang_projection, reply0, (double gap, double height, double vertical_angle, double fraction), (gap, height, vertical_angle, fraction, &r.out, &r.detail))
WRAP(x45, rm_archgeom_overhang_projection_f32, reply1, (float gap, float height, float vertical_angle, float fraction), (gap, height, vertical_angle, fraction, &r.out, &r.detail))
WRAP(x46, rm_archgeom_fin_shade, reply0, (double projection, double gap, double width, double horizontal_angle), (projection, gap, width, horizontal_angle, &r.out, &r.detail))
WRAP(x47, rm_archgeom_fin_shade_f32, reply1, (float projection, float gap, float width, float horizontal_angle), (projection, gap, width, horizontal_angle, &r.out, &r.detail))
*/
import "C"

import (
	"fmt"

	archgeom "github.com/ricemath/ricemath-arch-geom-rust/go"
)

type cd = C.double
type cf = C.float
type result0 = archgeom.h
type result3 = archgeom.HipValley[float64]
type result4 = archgeom.HipValley[float32]
type result5 = archgeom.ArcSegment[float64]
type result6 = archgeom.ArcSegment[float32]
type result7 = archgeom.StairLayout[float64]
type result8 = archgeom.StairLayout[float32]
type result9 = archgeom.StairCheck
type result10 = archgeom.RampLayout[float64]
type result11 = archgeom.RampLayout[float32]
type result12 = archgeom.RampCheck
type result13 = archgeom.PolygonProps[float64]
type result14 = archgeom.PolygonProps[float32]
type result15 = archgeom.ShadowAngles[float64]
type result16 = archgeom.ShadowAngles[float32]
type result17 = archgeom.StairLimits[float64]
type result18 = archgeom.NewStairCheck
type result19 = archgeom.StairLimits[float32]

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

// vertices64 copies coordinate pairs into C-compatible scalar storage; even an empty input has a nonnull pointer.
func vertices64(v [][2]float64) []C.double {
	data := make([]C.double, max(1, 2*len(v)))
	for i, p := range v {
		data[2*i], data[2*i+1] = cd(p[0]), cd(p[1])
	}
	return data
}

func vertices32(v [][2]float32) []C.float {
	data := make([]C.float, max(1, 2*len(v)))
	for i, p := range v {
		data[2*i], data[2*i+1] = cf(p[0]), cf(p[1])
	}
	return data
}

// Each wrapper calls the identically named Rust function; F32 selects float32.
func decode0(r C.reply0) (float64, error) { return float64(r.out), callError(r.code, &r.detail) }
func decode1(r C.reply1) (float32, error) { return float32(r.out), callError(r.code, &r.detail) }
func decode2(r C.reply2) (result3, error) {
	return result3{PlanLength: float64(r.out.plan_length), Length: float64(r.out.length), Pitch: float64(r.out.pitch), PlanAngle: float64(r.out.plan_angle), Dihedral: float64(r.out.dihedral)}, callError(r.code, &r.detail)
}
func decode2_f32(r C.reply2_f32) (result4, error) {
	return result4{PlanLength: float32(r.out.plan_length), Length: float32(r.out.length), Pitch: float32(r.out.pitch), PlanAngle: float32(r.out.plan_angle), Dihedral: float32(r.out.dihedral)}, callError(r.code, &r.detail)
}
func decode4(r C.reply4) (result5, error) {
	return result5{Radius: float64(r.out.radius), Angle: float64(r.out.angle), Chord: float64(r.out.chord), Rise: float64(r.out.rise), ArcLength: float64(r.out.arc_length), Area: float64(r.out.area)}, callError(r.code, &r.detail)
}
func decode4_f32(r C.reply4_f32) (result6, error) {
	return result6{Radius: float32(r.out.radius), Angle: float32(r.out.angle), Chord: float32(r.out.chord), Rise: float32(r.out.rise), ArcLength: float32(r.out.arc_length), Area: float32(r.out.area)}, callError(r.code, &r.detail)
}
func decode6(r C.reply6) (result7, error) {
	return result7{Risers: uint32(r.out.risers), Riser: float64(r.out.riser), Treads: uint32(r.out.treads), TotalRun: float64(r.out.total_run), Angle: float64(r.out.angle), NosingLine: float64(r.out.nosing_line), StepSum: float64(r.out.step_sum)}, callError(r.code, &r.detail)
}
func decode6_f32(r C.reply6_f32) (result8, error) {
	return result8{Risers: uint32(r.out.risers), Riser: float32(r.out.riser), Treads: uint32(r.out.treads), TotalRun: float32(r.out.total_run), Angle: float32(r.out.angle), NosingLine: float32(r.out.nosing_line), StepSum: float32(r.out.step_sum)}, callError(r.code, &r.detail)
}
func decode8(r C.reply8) (result9, error) {
	return result9{RiserOk: r.out.riser_ok != 0, TreadOk: r.out.tread_ok != 0, StepSumOk: r.out.step_sum_ok != 0}, callError(r.code, &r.detail)
}
func decode9(r C.reply9) (result10, error) {
	return result10{Runs: uint32(r.out.runs), RunRise: float64(r.out.run_rise), RunLength: float64(r.out.run_length), SlopeLength: float64(r.out.slope_length), TotalLength: float64(r.out.total_length), Angle: float64(r.out.angle)}, callError(r.code, &r.detail)
}
func decode9_f32(r C.reply9_f32) (result11, error) {
	return result11{Runs: uint32(r.out.runs), RunRise: float32(r.out.run_rise), RunLength: float32(r.out.run_length), SlopeLength: float32(r.out.slope_length), TotalLength: float32(r.out.total_length), Angle: float32(r.out.angle)}, callError(r.code, &r.detail)
}
func decode11(r C.reply11) (result12, error) {
	return result12{SlopeOk: r.out.slope_ok != 0, RiseOk: r.out.rise_ok != 0}, callError(r.code, &r.detail)
}
func decode12(r C.reply12) (result13, error) {
	return result13{Area: float64(r.out.area), SignedArea: float64(r.out.signed_area), Perimeter: float64(r.out.perimeter), Cx: float64(r.out.cx), Cy: float64(r.out.cy)}, callError(r.code, &r.detail)
}
func decode12_f32(r C.reply12_f32) (result14, error) {
	return result14{Area: float32(r.out.area), SignedArea: float32(r.out.signed_area), Perimeter: float32(r.out.perimeter), Cx: float32(r.out.cx), Cy: float32(r.out.cy)}, callError(r.code, &r.detail)
}
func decode14(r C.reply14) (result15, error) {
	return result15{Horizontal: float64(r.out.horizontal), Vertical: float64(r.out.vertical), Facing: r.out.facing != 0}, callError(r.code, &r.detail)
}
func decode14_f32(r C.reply14_f32) (result16, error) {
	return result16{Horizontal: float32(r.out.horizontal), Vertical: float32(r.out.vertical), Facing: r.out.facing != 0}, callError(r.code, &r.detail)
}
func PitchAngle(a, b float64) (float64, error)         { return decode0(C.x0(cd(a), cd(b))) }
func PitchAngleF32(a, b float32) (float32, error)      { return decode1(C.x1(cf(a), cf(b))) }
func PitchFromAngle(angle float64) (float64, error)    { return decode0(C.x2(cd(angle))) }
func PitchFromAngleF32(angle float32) (float32, error) { return decode1(C.x3(cf(angle))) }
func SlopeFactor(pitch float64) (float64, error)       { return decode0(C.x4(cd(pitch))) }
func SlopeFactorF32(pitch float32) (float32, error)    { return decode1(C.x5(cf(pitch))) }
func RafterLength(a, b float64) (float64, error)       { return decode0(C.x6(cd(a), cd(b))) }
func RafterLengthF32(a, b float32) (float32, error)    { return decode1(C.x7(cf(a), cf(b))) }
func NewHipValley(a, b, c float64) (result3, error)    { return decode2(C.x8(cd(a), cd(b), cd(c))) }
func NewHipValleyF32(a, b, c float32) (result4, error) { return decode2_f32(C.x9(cf(a), cf(b), cf(c))) }
func RoofSurfaceArea(a, b float64) (float64, error)    { return decode0(C.x10(cd(a), cd(b))) }
func RoofSurfaceAreaF32(a, b float32) (float32, error) { return decode1(C.x11(cf(a), cf(b))) }
func GableEndArea(a, b float64) (float64, error)       { return decode0(C.x12(cd(a), cd(b))) }
func GableEndAreaF32(a, b float32) (float32, error)    { return decode1(C.x13(cf(a), cf(b))) }
func PrismoidalVolume(a, b, c, d float64) (float64, error) {
	return decode0(C.x14(cd(a), cd(b), cd(c), cd(d)))
}
func PrismoidalVolumeF32(a, b, c, d float32) (float32, error) {
	return decode1(C.x15(cf(a), cf(b), cf(c), cf(d)))
}
func AverageEndAreaVolume(a, b, c float64) (float64, error) {
	return decode0(C.x16(cd(a), cd(b), cd(c)))
}
func AverageEndAreaVolumeF32(a, b, c float32) (float32, error) {
	return decode1(C.x17(cf(a), cf(b), cf(c)))
}
func FrustumVolume(a, b, c float64) (float64, error)     { return decode0(C.x18(cd(a), cd(b), cd(c))) }
func FrustumVolumeF32(a, b, c float32) (float32, error)  { return decode1(C.x19(cf(a), cf(b), cf(c))) }
func ConeFrustumVolume(a, b, c float64) (float64, error) { return decode0(C.x20(cd(a), cd(b), cd(c))) }
func ConeFrustumVolumeF32(a, b, c float32) (float32, error) {
	return decode1(C.x21(cf(a), cf(b), cf(c)))
}
func SphericalCapVolume(a, b float64) (float64, error)    { return decode0(C.x22(cd(a), cd(b))) }
func SphericalCapVolumeF32(a, b float32) (float32, error) { return decode1(C.x23(cf(a), cf(b))) }
func ArcFromChordRise(a, b float64) (result5, error)      { return decode4(C.x24(cd(a), cd(b))) }
func ArcFromChordRiseF32(a, b float32) (result6, error)   { return decode4_f32(C.x25(cf(a), cf(b))) }
func ArcFromRadiusAngle(a, b float64) (result5, error)    { return decode4(C.x26(cd(a), cd(b))) }
func ArcFromRadiusAngleF32(a, b float32) (result6, error) { return decode4_f32(C.x27(cf(a), cf(b))) }
func NewStairLayout(a, b, c float64) (result7, error)     { return decode6(C.x28(cd(a), cd(b), cd(c))) }
func NewStairLayoutF32(a, b, c float32) (result8, error) {
	return decode6_f32(C.x29(cf(a), cf(b), cf(c)))
}
func NewStairCheck(riser float64, tread float64, limits *result17) (result9, error) {
	if limits == nil {
		if _, err := result18(riser, tread, limits); err != nil {
			return result9{}, err
		}
	}
	limitsC := C.rm_archgeom_stair_limits{riser_min: cd(limits.RiserMin), riser_max: cd(limits.RiserMax), tread_min: cd(limits.TreadMin), tread_max: cd(limits.TreadMax), step_sum_min: cd(limits.StepSumMin), step_sum_max: cd(limits.StepSumMax)}
	return decode8(C.x30(cd(riser), cd(tread), &limitsC))
}
func NewStairCheckF32(riser float32, tread float32, limits *result19) (result9, error) {
	if limits == nil {
		if _, err := result18(riser, tread, limits); err != nil {
			return result9{}, err
		}
	}
	limitsC := C.rm_archgeom_stair_limits_f32{riser_min: cf(limits.RiserMin), riser_max: cf(limits.RiserMax), tread_min: cf(limits.TreadMin), tread_max: cf(limits.TreadMax), step_sum_min: cf(limits.StepSumMin), step_sum_max: cf(limits.StepSumMax)}
	return decode8(C.x31(cf(riser), cf(tread), &limitsC))
}
func NewRampLayout(a, b, c, d float64) (result10, error) {
	return decode9(C.x32(cd(a), cd(b), cd(c), cd(d)))
}
func NewRampLayoutF32(a, b, c, d float32) (result11, error) {
	return decode9_f32(C.x33(cf(a), cf(b), cf(c), cf(d)))
}
func NewRampCheck(a, b, c, d float64) (result12, error) {
	return decode11(C.x34(cd(a), cd(b), cd(c), cd(d)))
}
func NewRampCheckF32(a, b, c, d float32) (result12, error) {
	return decode11(C.x35(cf(a), cf(b), cf(c), cf(d)))
}
func NewPolygonProps(vertices [][2]float64) (result13, error) {
	data := vertices64(vertices)
	return decode12(C.x36(&data[0], C.size_t(len(vertices))))
}
func NewPolygonPropsF32(vertices [][2]float32) (result14, error) {
	data := vertices32(vertices)
	return decode12_f32(C.x37(&data[0], C.size_t(len(vertices))))
}
func PolygonVolumeUnderPlane(vertices [][2]float64, z0 float64, gx float64, gy float64) (float64, error) {
	data := vertices64(vertices)
	return decode0(C.x38(&data[0], C.size_t(len(vertices)), cd(z0), cd(gx), cd(gy)))
}
func PolygonVolumeUnderPlaneF32(vertices [][2]float32, z0 float32, gx float32, gy float32) (float32, error) {
	data := vertices32(vertices)
	return decode1(C.x39(&data[0], C.size_t(len(vertices)), cf(z0), cf(gx), cf(gy)))
}
func NewShadowAngles(a, b, c float64) (result15, error) { return decode14(C.x40(cd(a), cd(b), cd(c))) }
func NewShadowAnglesF32(a, b, c float32) (result16, error) {
	return decode14_f32(C.x41(cf(a), cf(b), cf(c)))
}
func OverhangShade(a, b, c, d float64) (float64, error) {
	return decode0(C.x42(cd(a), cd(b), cd(c), cd(d)))
}
func OverhangShadeF32(a, b, c, d float32) (float32, error) {
	return decode1(C.x43(cf(a), cf(b), cf(c), cf(d)))
}
func OverhangProjection(a, b, c, d float64) (float64, error) {
	return decode0(C.x44(cd(a), cd(b), cd(c), cd(d)))
}
func OverhangProjectionF32(a, b, c, d float32) (float32, error) {
	return decode1(C.x45(cf(a), cf(b), cf(c), cf(d)))
}
func FinShade(a, b, c, d float64) (float64, error) { return decode0(C.x46(cd(a), cd(b), cd(c), cd(d))) }
func FinShadeF32(a, b, c, d float32) (float32, error) {
	return decode1(C.x47(cf(a), cf(b), cf(c), cf(d)))
}

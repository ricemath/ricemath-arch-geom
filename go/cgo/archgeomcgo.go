//go:build cgo

package archgeomcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm
#include "ricemath_archgeom.h"
// Replies keep each call's output and error detail together, with C alignment.
typedef struct { double out; int32_t code; rm_archgeom_error_detail detail; } reply_double;
typedef struct { float out; int32_t code; rm_archgeom_error_detail detail; } reply_float;
typedef struct { rm_archgeom_hip_valley_result out; int32_t code; rm_archgeom_error_detail detail; } reply_rm_archgeom_hip_valley_result;
typedef struct { rm_archgeom_hip_valley_result_f32 out; int32_t code; rm_archgeom_error_detail detail; } reply_rm_archgeom_hip_valley_result_f32;
typedef struct { rm_archgeom_arc_segment out; int32_t code; rm_archgeom_error_detail detail; } reply_rm_archgeom_arc_segment;
typedef struct { rm_archgeom_arc_segment_f32 out; int32_t code; rm_archgeom_error_detail detail; } reply_rm_archgeom_arc_segment_f32;
typedef struct { rm_archgeom_stair_layout_result out; int32_t code; rm_archgeom_error_detail detail; } reply_rm_archgeom_stair_layout_result;
typedef struct { rm_archgeom_stair_layout_result_f32 out; int32_t code; rm_archgeom_error_detail detail; } reply_rm_archgeom_stair_layout_result_f32;
typedef struct { rm_archgeom_stair_check_result out; int32_t code; rm_archgeom_error_detail detail; } reply_rm_archgeom_stair_check_result;
typedef struct { rm_archgeom_ramp_layout_result out; int32_t code; rm_archgeom_error_detail detail; } reply_rm_archgeom_ramp_layout_result;
typedef struct { rm_archgeom_ramp_layout_result_f32 out; int32_t code; rm_archgeom_error_detail detail; } reply_rm_archgeom_ramp_layout_result_f32;
typedef struct { rm_archgeom_ramp_check_result out; int32_t code; rm_archgeom_error_detail detail; } reply_rm_archgeom_ramp_check_result;
typedef struct { rm_archgeom_polygon_props_result out; int32_t code; rm_archgeom_error_detail detail; } reply_rm_archgeom_polygon_props_result;
typedef struct { rm_archgeom_polygon_props_result_f32 out; int32_t code; rm_archgeom_error_detail detail; } reply_rm_archgeom_polygon_props_result_f32;
typedef struct { rm_archgeom_shadow_angles_result out; int32_t code; rm_archgeom_error_detail detail; } reply_rm_archgeom_shadow_angles_result;
typedef struct { rm_archgeom_shadow_angles_result_f32 out; int32_t code; rm_archgeom_error_detail detail; } reply_rm_archgeom_shadow_angles_result_f32;
#define WRAP(name, reply, params, args) \
 static reply call_##name params { reply r = {0}; r.code = name args; return r; }
WRAP(rm_archgeom_pitch_angle, reply_double, (double rise, double run), (rise, run, &r.out, &r.detail))
WRAP(rm_archgeom_pitch_angle_f32, reply_float, (float rise, float run), (rise, run, &r.out, &r.detail))
WRAP(rm_archgeom_pitch_from_angle, reply_double, (double angle), (angle, &r.out, &r.detail))
WRAP(rm_archgeom_pitch_from_angle_f32, reply_float, (float angle), (angle, &r.out, &r.detail))
WRAP(rm_archgeom_slope_factor, reply_double, (double pitch), (pitch, &r.out, &r.detail))
WRAP(rm_archgeom_slope_factor_f32, reply_float, (float pitch), (pitch, &r.out, &r.detail))
WRAP(rm_archgeom_rafter_length, reply_double, (double run, double pitch), (run, pitch, &r.out, &r.detail))
WRAP(rm_archgeom_rafter_length_f32, reply_float, (float run, float pitch), (run, pitch, &r.out, &r.detail))
WRAP(rm_archgeom_hip_valley, reply_rm_archgeom_hip_valley_result, (double rise, double pitch_a, double pitch_b), (rise, pitch_a, pitch_b, &r.out, &r.detail))
WRAP(rm_archgeom_hip_valley_f32, reply_rm_archgeom_hip_valley_result_f32, (float rise, float pitch_a, float pitch_b), (rise, pitch_a, pitch_b, &r.out, &r.detail))
WRAP(rm_archgeom_roof_surface_area, reply_double, (double plan_area, double pitch), (plan_area, pitch, &r.out, &r.detail))
WRAP(rm_archgeom_roof_surface_area_f32, reply_float, (float plan_area, float pitch), (plan_area, pitch, &r.out, &r.detail))
WRAP(rm_archgeom_gable_end_area, reply_double, (double span, double pitch), (span, pitch, &r.out, &r.detail))
WRAP(rm_archgeom_gable_end_area_f32, reply_float, (float span, float pitch), (span, pitch, &r.out, &r.detail))
WRAP(rm_archgeom_prismoidal_volume, reply_double, (double a1, double am, double a2, double length), (a1, am, a2, length, &r.out, &r.detail))
WRAP(rm_archgeom_prismoidal_volume_f32, reply_float, (float a1, float am, float a2, float length), (a1, am, a2, length, &r.out, &r.detail))
WRAP(rm_archgeom_average_end_area_volume, reply_double, (double a1, double a2, double length), (a1, a2, length, &r.out, &r.detail))
WRAP(rm_archgeom_average_end_area_volume_f32, reply_float, (float a1, float a2, float length), (a1, a2, length, &r.out, &r.detail))
WRAP(rm_archgeom_frustum_volume, reply_double, (double a1, double a2, double height), (a1, a2, height, &r.out, &r.detail))
WRAP(rm_archgeom_frustum_volume_f32, reply_float, (float a1, float a2, float height), (a1, a2, height, &r.out, &r.detail))
WRAP(rm_archgeom_cone_frustum_volume, reply_double, (double r1, double r2, double height), (r1, r2, height, &r.out, &r.detail))
WRAP(rm_archgeom_cone_frustum_volume_f32, reply_float, (float r1, float r2, float height), (r1, r2, height, &r.out, &r.detail))
WRAP(rm_archgeom_spherical_cap_volume, reply_double, (double radius, double height), (radius, height, &r.out, &r.detail))
WRAP(rm_archgeom_spherical_cap_volume_f32, reply_float, (float radius, float height), (radius, height, &r.out, &r.detail))
WRAP(rm_archgeom_arc_from_chord_rise, reply_rm_archgeom_arc_segment, (double chord, double rise), (chord, rise, &r.out, &r.detail))
WRAP(rm_archgeom_arc_from_chord_rise_f32, reply_rm_archgeom_arc_segment_f32, (float chord, float rise), (chord, rise, &r.out, &r.detail))
WRAP(rm_archgeom_arc_from_radius_angle, reply_rm_archgeom_arc_segment, (double radius, double angle), (radius, angle, &r.out, &r.detail))
WRAP(rm_archgeom_arc_from_radius_angle_f32, reply_rm_archgeom_arc_segment_f32, (float radius, float angle), (radius, angle, &r.out, &r.detail))
WRAP(rm_archgeom_stair_layout, reply_rm_archgeom_stair_layout_result, (double total_rise, double max_riser, double tread), (total_rise, max_riser, tread, &r.out, &r.detail))
WRAP(rm_archgeom_stair_layout_f32, reply_rm_archgeom_stair_layout_result_f32, (float total_rise, float max_riser, float tread), (total_rise, max_riser, tread, &r.out, &r.detail))
WRAP(rm_archgeom_stair_check, reply_rm_archgeom_stair_check_result, (double riser, double tread, const rm_archgeom_stair_limits *limits), (riser, tread, limits, &r.out, &r.detail))
WRAP(rm_archgeom_stair_check_f32, reply_rm_archgeom_stair_check_result, (float riser, float tread, const rm_archgeom_stair_limits_f32 *limits), (riser, tread, limits, &r.out, &r.detail))
WRAP(rm_archgeom_ramp_layout, reply_rm_archgeom_ramp_layout_result, (double total_rise, double max_slope, double max_run_rise, double landing), (total_rise, max_slope, max_run_rise, landing, &r.out, &r.detail))
WRAP(rm_archgeom_ramp_layout_f32, reply_rm_archgeom_ramp_layout_result_f32, (float total_rise, float max_slope, float max_run_rise, float landing), (total_rise, max_slope, max_run_rise, landing, &r.out, &r.detail))
WRAP(rm_archgeom_ramp_check, reply_rm_archgeom_ramp_check_result, (double rise, double run, double max_slope, double max_run_rise), (rise, run, max_slope, max_run_rise, &r.out, &r.detail))
WRAP(rm_archgeom_ramp_check_f32, reply_rm_archgeom_ramp_check_result, (float rise, float run, float max_slope, float max_run_rise), (rise, run, max_slope, max_run_rise, &r.out, &r.detail))
WRAP(rm_archgeom_polygon_props, reply_rm_archgeom_polygon_props_result, (const double *vertices, size_t vertices_len), (vertices, vertices_len, &r.out, &r.detail))
WRAP(rm_archgeom_polygon_props_f32, reply_rm_archgeom_polygon_props_result_f32, (const float *vertices, size_t vertices_len), (vertices, vertices_len, &r.out, &r.detail))
WRAP(rm_archgeom_polygon_volume_under_plane, reply_double, (const double *vertices, size_t vertices_len, double z0, double gx, double gy), (vertices, vertices_len, z0, gx, gy, &r.out, &r.detail))
WRAP(rm_archgeom_polygon_volume_under_plane_f32, reply_float, (const float *vertices, size_t vertices_len, float z0, float gx, float gy), (vertices, vertices_len, z0, gx, gy, &r.out, &r.detail))
WRAP(rm_archgeom_shadow_angles, reply_rm_archgeom_shadow_angles_result, (double altitude, double azimuth, double wall_azimuth), (altitude, azimuth, wall_azimuth, &r.out, &r.detail))
WRAP(rm_archgeom_shadow_angles_f32, reply_rm_archgeom_shadow_angles_result_f32, (float altitude, float azimuth, float wall_azimuth), (altitude, azimuth, wall_azimuth, &r.out, &r.detail))
WRAP(rm_archgeom_overhang_shade, reply_double, (double projection, double gap, double height, double vertical_angle), (projection, gap, height, vertical_angle, &r.out, &r.detail))
WRAP(rm_archgeom_overhang_shade_f32, reply_float, (float projection, float gap, float height, float vertical_angle), (projection, gap, height, vertical_angle, &r.out, &r.detail))
WRAP(rm_archgeom_overhang_projection, reply_double, (double gap, double height, double vertical_angle, double fraction), (gap, height, vertical_angle, fraction, &r.out, &r.detail))
WRAP(rm_archgeom_overhang_projection_f32, reply_float, (float gap, float height, float vertical_angle, float fraction), (gap, height, vertical_angle, fraction, &r.out, &r.detail))
WRAP(rm_archgeom_fin_shade, reply_double, (double projection, double gap, double width, double horizontal_angle), (projection, gap, width, horizontal_angle, &r.out, &r.detail))
WRAP(rm_archgeom_fin_shade_f32, reply_float, (float projection, float gap, float width, float horizontal_angle), (projection, gap, width, horizontal_angle, &r.out, &r.detail))
*/
import "C"

import (
	"fmt"

	archgeom "github.com/ricemath/ricemath-arch-geom-rust/go"
)

func callError(code C.int32_t, d *C.rm_archgeom_error_detail, names ...string) error {
	switch code & 255 {
	case C.RM_ARCHGEOM_OK:
		return nil
	case C.RM_ARCHGEOM_INVALID_INPUT:
		name := C.GoString(&d.field[0])
		position := int(code/256) - 1
		if name == "" && position >= 0 && position < len(names) {
			name = names[position]
		}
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
		data[2*i], data[2*i+1] = C.double(p[0]), C.double(p[1])
	}
	return data
}

func vertices32(v [][2]float32) []C.float {
	data := make([]C.float, max(1, 2*len(v)))
	for i, p := range v {
		data[2*i], data[2*i+1] = C.float(p[0]), C.float(p[1])
	}
	return data
}

// Each wrapper calls the identically named Rust function; F32 selects float32.
func convert_double(r C.reply_double, names ...string) (float64, error) {
	return float64(r.out), callError(r.code, &r.detail, names...)
}
func convert_float(r C.reply_float, names ...string) (float32, error) {
	return float32(r.out), callError(r.code, &r.detail, names...)
}
func convert_rm_archgeom_hip_valley_result(r C.reply_rm_archgeom_hip_valley_result, names ...string) (archgeom.HipValley[float64], error) {
	return archgeom.HipValley[float64]{PlanLength: float64(r.out.plan_length), Length: float64(r.out.length), Pitch: float64(r.out.pitch), PlanAngle: float64(r.out.plan_angle), Dihedral: float64(r.out.dihedral)}, callError(r.code, &r.detail, names...)
}
func convert_rm_archgeom_hip_valley_result_f32(r C.reply_rm_archgeom_hip_valley_result_f32, names ...string) (archgeom.HipValley[float32], error) {
	return archgeom.HipValley[float32]{PlanLength: float32(r.out.plan_length), Length: float32(r.out.length), Pitch: float32(r.out.pitch), PlanAngle: float32(r.out.plan_angle), Dihedral: float32(r.out.dihedral)}, callError(r.code, &r.detail, names...)
}
func convert_rm_archgeom_arc_segment(r C.reply_rm_archgeom_arc_segment, names ...string) (archgeom.ArcSegment[float64], error) {
	return archgeom.ArcSegment[float64]{Radius: float64(r.out.radius), Angle: float64(r.out.angle), Chord: float64(r.out.chord), Rise: float64(r.out.rise), ArcLength: float64(r.out.arc_length), Area: float64(r.out.area)}, callError(r.code, &r.detail, names...)
}
func convert_rm_archgeom_arc_segment_f32(r C.reply_rm_archgeom_arc_segment_f32, names ...string) (archgeom.ArcSegment[float32], error) {
	return archgeom.ArcSegment[float32]{Radius: float32(r.out.radius), Angle: float32(r.out.angle), Chord: float32(r.out.chord), Rise: float32(r.out.rise), ArcLength: float32(r.out.arc_length), Area: float32(r.out.area)}, callError(r.code, &r.detail, names...)
}
func convert_rm_archgeom_stair_layout_result(r C.reply_rm_archgeom_stair_layout_result, names ...string) (archgeom.StairLayout[float64], error) {
	return archgeom.StairLayout[float64]{Risers: uint32(r.out.risers), Riser: float64(r.out.riser), Treads: uint32(r.out.treads), TotalRun: float64(r.out.total_run), Angle: float64(r.out.angle), NosingLine: float64(r.out.nosing_line), StepSum: float64(r.out.step_sum)}, callError(r.code, &r.detail, names...)
}
func convert_rm_archgeom_stair_layout_result_f32(r C.reply_rm_archgeom_stair_layout_result_f32, names ...string) (archgeom.StairLayout[float32], error) {
	return archgeom.StairLayout[float32]{Risers: uint32(r.out.risers), Riser: float32(r.out.riser), Treads: uint32(r.out.treads), TotalRun: float32(r.out.total_run), Angle: float32(r.out.angle), NosingLine: float32(r.out.nosing_line), StepSum: float32(r.out.step_sum)}, callError(r.code, &r.detail, names...)
}
func convert_rm_archgeom_stair_check_result(r C.reply_rm_archgeom_stair_check_result, names ...string) (archgeom.StairCheck, error) {
	return archgeom.StairCheck{RiserOk: r.out.riser_ok != 0, TreadOk: r.out.tread_ok != 0, StepSumOk: r.out.step_sum_ok != 0}, callError(r.code, &r.detail, names...)
}
func convert_rm_archgeom_ramp_layout_result(r C.reply_rm_archgeom_ramp_layout_result, names ...string) (archgeom.RampLayout[float64], error) {
	return archgeom.RampLayout[float64]{Runs: uint32(r.out.runs), RunRise: float64(r.out.run_rise), RunLength: float64(r.out.run_length), SlopeLength: float64(r.out.slope_length), TotalLength: float64(r.out.total_length), Angle: float64(r.out.angle)}, callError(r.code, &r.detail, names...)
}
func convert_rm_archgeom_ramp_layout_result_f32(r C.reply_rm_archgeom_ramp_layout_result_f32, names ...string) (archgeom.RampLayout[float32], error) {
	return archgeom.RampLayout[float32]{Runs: uint32(r.out.runs), RunRise: float32(r.out.run_rise), RunLength: float32(r.out.run_length), SlopeLength: float32(r.out.slope_length), TotalLength: float32(r.out.total_length), Angle: float32(r.out.angle)}, callError(r.code, &r.detail, names...)
}
func convert_rm_archgeom_ramp_check_result(r C.reply_rm_archgeom_ramp_check_result, names ...string) (archgeom.RampCheck, error) {
	return archgeom.RampCheck{SlopeOk: r.out.slope_ok != 0, RiseOk: r.out.rise_ok != 0}, callError(r.code, &r.detail, names...)
}
func convert_rm_archgeom_polygon_props_result(r C.reply_rm_archgeom_polygon_props_result, names ...string) (archgeom.PolygonProps[float64], error) {
	return archgeom.PolygonProps[float64]{Area: float64(r.out.area), SignedArea: float64(r.out.signed_area), Perimeter: float64(r.out.perimeter), Cx: float64(r.out.cx), Cy: float64(r.out.cy)}, callError(r.code, &r.detail, names...)
}
func convert_rm_archgeom_polygon_props_result_f32(r C.reply_rm_archgeom_polygon_props_result_f32, names ...string) (archgeom.PolygonProps[float32], error) {
	return archgeom.PolygonProps[float32]{Area: float32(r.out.area), SignedArea: float32(r.out.signed_area), Perimeter: float32(r.out.perimeter), Cx: float32(r.out.cx), Cy: float32(r.out.cy)}, callError(r.code, &r.detail, names...)
}
func convert_rm_archgeom_shadow_angles_result(r C.reply_rm_archgeom_shadow_angles_result, names ...string) (archgeom.ShadowAngles[float64], error) {
	return archgeom.ShadowAngles[float64]{Horizontal: float64(r.out.horizontal), Vertical: float64(r.out.vertical), Facing: r.out.facing != 0}, callError(r.code, &r.detail, names...)
}
func convert_rm_archgeom_shadow_angles_result_f32(r C.reply_rm_archgeom_shadow_angles_result_f32, names ...string) (archgeom.ShadowAngles[float32], error) {
	return archgeom.ShadowAngles[float32]{Horizontal: float32(r.out.horizontal), Vertical: float32(r.out.vertical), Facing: r.out.facing != 0}, callError(r.code, &r.detail, names...)
}
func PitchAngle(rise float64, run float64) (float64, error) {
	return convert_double(C.call_rm_archgeom_pitch_angle(C.double(rise), C.double(run)), "rise", "run")
}
func PitchAngleF32(rise float32, run float32) (float32, error) {
	return convert_float(C.call_rm_archgeom_pitch_angle_f32(C.float(rise), C.float(run)), "rise", "run")
}
func PitchFromAngle(angle float64) (float64, error) {
	return convert_double(C.call_rm_archgeom_pitch_from_angle(C.double(angle)), "angle")
}
func PitchFromAngleF32(angle float32) (float32, error) {
	return convert_float(C.call_rm_archgeom_pitch_from_angle_f32(C.float(angle)), "angle")
}
func SlopeFactor(pitch float64) (float64, error) {
	return convert_double(C.call_rm_archgeom_slope_factor(C.double(pitch)), "pitch")
}
func SlopeFactorF32(pitch float32) (float32, error) {
	return convert_float(C.call_rm_archgeom_slope_factor_f32(C.float(pitch)), "pitch")
}
func RafterLength(run float64, pitch float64) (float64, error) {
	return convert_double(C.call_rm_archgeom_rafter_length(C.double(run), C.double(pitch)), "run", "pitch")
}
func RafterLengthF32(run float32, pitch float32) (float32, error) {
	return convert_float(C.call_rm_archgeom_rafter_length_f32(C.float(run), C.float(pitch)), "run", "pitch")
}
func NewHipValley(rise float64, pitchA float64, pitchB float64) (archgeom.HipValley[float64], error) {
	return convert_rm_archgeom_hip_valley_result(C.call_rm_archgeom_hip_valley(C.double(rise), C.double(pitchA), C.double(pitchB)), "rise", "pitch_a", "pitch_b")
}
func NewHipValleyF32(rise float32, pitchA float32, pitchB float32) (archgeom.HipValley[float32], error) {
	return convert_rm_archgeom_hip_valley_result_f32(C.call_rm_archgeom_hip_valley_f32(C.float(rise), C.float(pitchA), C.float(pitchB)), "rise", "pitch_a", "pitch_b")
}
func RoofSurfaceArea(planArea float64, pitch float64) (float64, error) {
	return convert_double(C.call_rm_archgeom_roof_surface_area(C.double(planArea), C.double(pitch)), "plan_area", "pitch")
}
func RoofSurfaceAreaF32(planArea float32, pitch float32) (float32, error) {
	return convert_float(C.call_rm_archgeom_roof_surface_area_f32(C.float(planArea), C.float(pitch)), "plan_area", "pitch")
}
func GableEndArea(span float64, pitch float64) (float64, error) {
	return convert_double(C.call_rm_archgeom_gable_end_area(C.double(span), C.double(pitch)), "span", "pitch")
}
func GableEndAreaF32(span float32, pitch float32) (float32, error) {
	return convert_float(C.call_rm_archgeom_gable_end_area_f32(C.float(span), C.float(pitch)), "span", "pitch")
}
func PrismoidalVolume(a1 float64, am float64, a2 float64, length float64) (float64, error) {
	return convert_double(C.call_rm_archgeom_prismoidal_volume(C.double(a1), C.double(am), C.double(a2), C.double(length)), "a1", "am", "a2", "length")
}
func PrismoidalVolumeF32(a1 float32, am float32, a2 float32, length float32) (float32, error) {
	return convert_float(C.call_rm_archgeom_prismoidal_volume_f32(C.float(a1), C.float(am), C.float(a2), C.float(length)), "a1", "am", "a2", "length")
}
func AverageEndAreaVolume(a1 float64, a2 float64, length float64) (float64, error) {
	return convert_double(C.call_rm_archgeom_average_end_area_volume(C.double(a1), C.double(a2), C.double(length)), "a1", "a2", "length")
}
func AverageEndAreaVolumeF32(a1 float32, a2 float32, length float32) (float32, error) {
	return convert_float(C.call_rm_archgeom_average_end_area_volume_f32(C.float(a1), C.float(a2), C.float(length)), "a1", "a2", "length")
}
func FrustumVolume(a1 float64, a2 float64, height float64) (float64, error) {
	return convert_double(C.call_rm_archgeom_frustum_volume(C.double(a1), C.double(a2), C.double(height)), "a1", "a2", "height")
}
func FrustumVolumeF32(a1 float32, a2 float32, height float32) (float32, error) {
	return convert_float(C.call_rm_archgeom_frustum_volume_f32(C.float(a1), C.float(a2), C.float(height)), "a1", "a2", "height")
}
func ConeFrustumVolume(r1 float64, r2 float64, height float64) (float64, error) {
	return convert_double(C.call_rm_archgeom_cone_frustum_volume(C.double(r1), C.double(r2), C.double(height)), "r1", "r2", "height")
}
func ConeFrustumVolumeF32(r1 float32, r2 float32, height float32) (float32, error) {
	return convert_float(C.call_rm_archgeom_cone_frustum_volume_f32(C.float(r1), C.float(r2), C.float(height)), "r1", "r2", "height")
}
func SphericalCapVolume(radius float64, height float64) (float64, error) {
	return convert_double(C.call_rm_archgeom_spherical_cap_volume(C.double(radius), C.double(height)), "radius", "height")
}
func SphericalCapVolumeF32(radius float32, height float32) (float32, error) {
	return convert_float(C.call_rm_archgeom_spherical_cap_volume_f32(C.float(radius), C.float(height)), "radius", "height")
}
func ArcFromChordRise(chord float64, rise float64) (archgeom.ArcSegment[float64], error) {
	return convert_rm_archgeom_arc_segment(C.call_rm_archgeom_arc_from_chord_rise(C.double(chord), C.double(rise)), "chord", "rise")
}
func ArcFromChordRiseF32(chord float32, rise float32) (archgeom.ArcSegment[float32], error) {
	return convert_rm_archgeom_arc_segment_f32(C.call_rm_archgeom_arc_from_chord_rise_f32(C.float(chord), C.float(rise)), "chord", "rise")
}
func ArcFromRadiusAngle(radius float64, angle float64) (archgeom.ArcSegment[float64], error) {
	return convert_rm_archgeom_arc_segment(C.call_rm_archgeom_arc_from_radius_angle(C.double(radius), C.double(angle)), "radius", "angle")
}
func ArcFromRadiusAngleF32(radius float32, angle float32) (archgeom.ArcSegment[float32], error) {
	return convert_rm_archgeom_arc_segment_f32(C.call_rm_archgeom_arc_from_radius_angle_f32(C.float(radius), C.float(angle)), "radius", "angle")
}
func NewStairLayout(totalRise float64, maxRiser float64, tread float64) (archgeom.StairLayout[float64], error) {
	return convert_rm_archgeom_stair_layout_result(C.call_rm_archgeom_stair_layout(C.double(totalRise), C.double(maxRiser), C.double(tread)), "total_rise", "max_riser", "tread")
}
func NewStairLayoutF32(totalRise float32, maxRiser float32, tread float32) (archgeom.StairLayout[float32], error) {
	return convert_rm_archgeom_stair_layout_result_f32(C.call_rm_archgeom_stair_layout_f32(C.float(totalRise), C.float(maxRiser), C.float(tread)), "total_rise", "max_riser", "tread")
}
func NewStairCheck(riser float64, tread float64, limits *archgeom.StairLimits[float64]) (archgeom.StairCheck, error) {
	if limits == nil {
		if _, err := archgeom.NewStairCheck(riser, tread, limits); err != nil {
			return archgeom.StairCheck{}, err
		}
	}
	limitsC := C.rm_archgeom_stair_limits{riser_min: C.double(limits.RiserMin), riser_max: C.double(limits.RiserMax), tread_min: C.double(limits.TreadMin), tread_max: C.double(limits.TreadMax), step_sum_min: C.double(limits.StepSumMin), step_sum_max: C.double(limits.StepSumMax)}
	return convert_rm_archgeom_stair_check_result(C.call_rm_archgeom_stair_check(C.double(riser), C.double(tread), &limitsC), "riser", "tread", "limits")
}
func NewStairCheckF32(riser float32, tread float32, limits *archgeom.StairLimits[float32]) (archgeom.StairCheck, error) {
	if limits == nil {
		if _, err := archgeom.NewStairCheck(riser, tread, limits); err != nil {
			return archgeom.StairCheck{}, err
		}
	}
	limitsC := C.rm_archgeom_stair_limits_f32{riser_min: C.float(limits.RiserMin), riser_max: C.float(limits.RiserMax), tread_min: C.float(limits.TreadMin), tread_max: C.float(limits.TreadMax), step_sum_min: C.float(limits.StepSumMin), step_sum_max: C.float(limits.StepSumMax)}
	return convert_rm_archgeom_stair_check_result(C.call_rm_archgeom_stair_check_f32(C.float(riser), C.float(tread), &limitsC), "riser", "tread", "limits")
}
func NewRampLayout(totalRise float64, maxSlope float64, maxRunRise float64, landing float64) (archgeom.RampLayout[float64], error) {
	return convert_rm_archgeom_ramp_layout_result(C.call_rm_archgeom_ramp_layout(C.double(totalRise), C.double(maxSlope), C.double(maxRunRise), C.double(landing)), "total_rise", "max_slope", "max_run_rise", "landing")
}
func NewRampLayoutF32(totalRise float32, maxSlope float32, maxRunRise float32, landing float32) (archgeom.RampLayout[float32], error) {
	return convert_rm_archgeom_ramp_layout_result_f32(C.call_rm_archgeom_ramp_layout_f32(C.float(totalRise), C.float(maxSlope), C.float(maxRunRise), C.float(landing)), "total_rise", "max_slope", "max_run_rise", "landing")
}
func NewRampCheck(rise float64, run float64, maxSlope float64, maxRunRise float64) (archgeom.RampCheck, error) {
	return convert_rm_archgeom_ramp_check_result(C.call_rm_archgeom_ramp_check(C.double(rise), C.double(run), C.double(maxSlope), C.double(maxRunRise)), "rise", "run", "max_slope", "max_run_rise")
}
func NewRampCheckF32(rise float32, run float32, maxSlope float32, maxRunRise float32) (archgeom.RampCheck, error) {
	return convert_rm_archgeom_ramp_check_result(C.call_rm_archgeom_ramp_check_f32(C.float(rise), C.float(run), C.float(maxSlope), C.float(maxRunRise)), "rise", "run", "max_slope", "max_run_rise")
}
func NewPolygonProps(vertices [][2]float64) (archgeom.PolygonProps[float64], error) {
	data := vertices64(vertices)
	return convert_rm_archgeom_polygon_props_result(C.call_rm_archgeom_polygon_props(&data[0], C.size_t(len(vertices))), "vertices", "vertices_len")
}
func NewPolygonPropsF32(vertices [][2]float32) (archgeom.PolygonProps[float32], error) {
	data := vertices32(vertices)
	return convert_rm_archgeom_polygon_props_result_f32(C.call_rm_archgeom_polygon_props_f32(&data[0], C.size_t(len(vertices))), "vertices", "vertices_len")
}
func PolygonVolumeUnderPlane(vertices [][2]float64, z0 float64, gx float64, gy float64) (float64, error) {
	data := vertices64(vertices)
	return convert_double(C.call_rm_archgeom_polygon_volume_under_plane(&data[0], C.size_t(len(vertices)), C.double(z0), C.double(gx), C.double(gy)), "vertices", "vertices_len", "z0", "gx", "gy")
}
func PolygonVolumeUnderPlaneF32(vertices [][2]float32, z0 float32, gx float32, gy float32) (float32, error) {
	data := vertices32(vertices)
	return convert_float(C.call_rm_archgeom_polygon_volume_under_plane_f32(&data[0], C.size_t(len(vertices)), C.float(z0), C.float(gx), C.float(gy)), "vertices", "vertices_len", "z0", "gx", "gy")
}
func NewShadowAngles(altitude float64, azimuth float64, wallAzimuth float64) (archgeom.ShadowAngles[float64], error) {
	return convert_rm_archgeom_shadow_angles_result(C.call_rm_archgeom_shadow_angles(C.double(altitude), C.double(azimuth), C.double(wallAzimuth)), "altitude", "azimuth", "wall_azimuth")
}
func NewShadowAnglesF32(altitude float32, azimuth float32, wallAzimuth float32) (archgeom.ShadowAngles[float32], error) {
	return convert_rm_archgeom_shadow_angles_result_f32(C.call_rm_archgeom_shadow_angles_f32(C.float(altitude), C.float(azimuth), C.float(wallAzimuth)), "altitude", "azimuth", "wall_azimuth")
}
func OverhangShade(projection float64, gap float64, height float64, verticalAngle float64) (float64, error) {
	return convert_double(C.call_rm_archgeom_overhang_shade(C.double(projection), C.double(gap), C.double(height), C.double(verticalAngle)), "projection", "gap", "height", "vertical_angle")
}
func OverhangShadeF32(projection float32, gap float32, height float32, verticalAngle float32) (float32, error) {
	return convert_float(C.call_rm_archgeom_overhang_shade_f32(C.float(projection), C.float(gap), C.float(height), C.float(verticalAngle)), "projection", "gap", "height", "vertical_angle")
}
func OverhangProjection(gap float64, height float64, verticalAngle float64, fraction float64) (float64, error) {
	return convert_double(C.call_rm_archgeom_overhang_projection(C.double(gap), C.double(height), C.double(verticalAngle), C.double(fraction)), "gap", "height", "vertical_angle", "fraction")
}
func OverhangProjectionF32(gap float32, height float32, verticalAngle float32, fraction float32) (float32, error) {
	return convert_float(C.call_rm_archgeom_overhang_projection_f32(C.float(gap), C.float(height), C.float(verticalAngle), C.float(fraction)), "gap", "height", "vertical_angle", "fraction")
}
func FinShade(projection float64, gap float64, width float64, horizontalAngle float64) (float64, error) {
	return convert_double(C.call_rm_archgeom_fin_shade(C.double(projection), C.double(gap), C.double(width), C.double(horizontalAngle)), "projection", "gap", "width", "horizontal_angle")
}
func FinShadeF32(projection float32, gap float32, width float32, horizontalAngle float32) (float32, error) {
	return convert_float(C.call_rm_archgeom_fin_shade_f32(C.float(projection), C.float(gap), C.float(width), C.float(horizontalAngle)), "projection", "gap", "width", "horizontal_angle")
}

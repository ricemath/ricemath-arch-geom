//go:build cgo

package archgeomcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm
#include "ricemath_archgeom.h"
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

// PitchAngle calls the Rust pitch_angle function through the C library.
func PitchAngle(rise float64, run float64) (float64, error) {
	var out C.double
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_pitch_angle(C.double(rise), C.double(run), &out, &detail)
	return float64(out), callError(code, &detail, "rise", "run")
}

// PitchAngleF32 calls the Rust pitch_angle function through the C library.
func PitchAngleF32(rise float32, run float32) (float32, error) {
	var out C.float
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_pitch_angle_f32(C.float(rise), C.float(run), &out, &detail)
	return float32(out), callError(code, &detail, "rise", "run")
}

// PitchFromAngle calls the Rust pitch_from_angle function through the C library.
func PitchFromAngle(angle float64) (float64, error) {
	var out C.double
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_pitch_from_angle(C.double(angle), &out, &detail)
	return float64(out), callError(code, &detail, "angle")
}

// PitchFromAngleF32 calls the Rust pitch_from_angle function through the C library.
func PitchFromAngleF32(angle float32) (float32, error) {
	var out C.float
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_pitch_from_angle_f32(C.float(angle), &out, &detail)
	return float32(out), callError(code, &detail, "angle")
}

// SlopeFactor calls the Rust slope_factor function through the C library.
func SlopeFactor(pitch float64) (float64, error) {
	var out C.double
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_slope_factor(C.double(pitch), &out, &detail)
	return float64(out), callError(code, &detail, "pitch")
}

// SlopeFactorF32 calls the Rust slope_factor function through the C library.
func SlopeFactorF32(pitch float32) (float32, error) {
	var out C.float
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_slope_factor_f32(C.float(pitch), &out, &detail)
	return float32(out), callError(code, &detail, "pitch")
}

// RafterLength calls the Rust rafter_length function through the C library.
func RafterLength(run float64, pitch float64) (float64, error) {
	var out C.double
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_rafter_length(C.double(run), C.double(pitch), &out, &detail)
	return float64(out), callError(code, &detail, "run", "pitch")
}

// RafterLengthF32 calls the Rust rafter_length function through the C library.
func RafterLengthF32(run float32, pitch float32) (float32, error) {
	var out C.float
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_rafter_length_f32(C.float(run), C.float(pitch), &out, &detail)
	return float32(out), callError(code, &detail, "run", "pitch")
}

// NewHipValley calls the Rust hip_valley function through the C library.
func NewHipValley(rise float64, pitch_a float64, pitch_b float64) (archgeom.HipValley[float64], error) {
	var out C.rm_archgeom_hip_valley_result
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_hip_valley(C.double(rise), C.double(pitch_a), C.double(pitch_b), &out, &detail)
	return archgeom.HipValley[float64]{PlanLength: float64(out.plan_length), Length: float64(out.length), Pitch: float64(out.pitch), PlanAngle: float64(out.plan_angle), Dihedral: float64(out.dihedral)}, callError(code, &detail, "rise", "pitch_a", "pitch_b")
}

// NewHipValleyF32 calls the Rust hip_valley function through the C library.
func NewHipValleyF32(rise float32, pitch_a float32, pitch_b float32) (archgeom.HipValley[float32], error) {
	var out C.rm_archgeom_hip_valley_result_f32
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_hip_valley_f32(C.float(rise), C.float(pitch_a), C.float(pitch_b), &out, &detail)
	return archgeom.HipValley[float32]{PlanLength: float32(out.plan_length), Length: float32(out.length), Pitch: float32(out.pitch), PlanAngle: float32(out.plan_angle), Dihedral: float32(out.dihedral)}, callError(code, &detail, "rise", "pitch_a", "pitch_b")
}

// RoofSurfaceArea calls the Rust roof_surface_area function through the C library.
func RoofSurfaceArea(plan_area float64, pitch float64) (float64, error) {
	var out C.double
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_roof_surface_area(C.double(plan_area), C.double(pitch), &out, &detail)
	return float64(out), callError(code, &detail, "plan_area", "pitch")
}

// RoofSurfaceAreaF32 calls the Rust roof_surface_area function through the C library.
func RoofSurfaceAreaF32(plan_area float32, pitch float32) (float32, error) {
	var out C.float
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_roof_surface_area_f32(C.float(plan_area), C.float(pitch), &out, &detail)
	return float32(out), callError(code, &detail, "plan_area", "pitch")
}

// GableEndArea calls the Rust gable_end_area function through the C library.
func GableEndArea(span float64, pitch float64) (float64, error) {
	var out C.double
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_gable_end_area(C.double(span), C.double(pitch), &out, &detail)
	return float64(out), callError(code, &detail, "span", "pitch")
}

// GableEndAreaF32 calls the Rust gable_end_area function through the C library.
func GableEndAreaF32(span float32, pitch float32) (float32, error) {
	var out C.float
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_gable_end_area_f32(C.float(span), C.float(pitch), &out, &detail)
	return float32(out), callError(code, &detail, "span", "pitch")
}

// PrismoidalVolume calls the Rust prismoidal_volume function through the C library.
func PrismoidalVolume(a1 float64, am float64, a2 float64, length float64) (float64, error) {
	var out C.double
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_prismoidal_volume(C.double(a1), C.double(am), C.double(a2), C.double(length), &out, &detail)
	return float64(out), callError(code, &detail, "a1", "am", "a2", "length")
}

// PrismoidalVolumeF32 calls the Rust prismoidal_volume function through the C library.
func PrismoidalVolumeF32(a1 float32, am float32, a2 float32, length float32) (float32, error) {
	var out C.float
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_prismoidal_volume_f32(C.float(a1), C.float(am), C.float(a2), C.float(length), &out, &detail)
	return float32(out), callError(code, &detail, "a1", "am", "a2", "length")
}

// AverageEndAreaVolume calls the Rust average_end_area_volume function through the C library.
func AverageEndAreaVolume(a1 float64, a2 float64, length float64) (float64, error) {
	var out C.double
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_average_end_area_volume(C.double(a1), C.double(a2), C.double(length), &out, &detail)
	return float64(out), callError(code, &detail, "a1", "a2", "length")
}

// AverageEndAreaVolumeF32 calls the Rust average_end_area_volume function through the C library.
func AverageEndAreaVolumeF32(a1 float32, a2 float32, length float32) (float32, error) {
	var out C.float
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_average_end_area_volume_f32(C.float(a1), C.float(a2), C.float(length), &out, &detail)
	return float32(out), callError(code, &detail, "a1", "a2", "length")
}

// FrustumVolume calls the Rust frustum_volume function through the C library.
func FrustumVolume(a1 float64, a2 float64, height float64) (float64, error) {
	var out C.double
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_frustum_volume(C.double(a1), C.double(a2), C.double(height), &out, &detail)
	return float64(out), callError(code, &detail, "a1", "a2", "height")
}

// FrustumVolumeF32 calls the Rust frustum_volume function through the C library.
func FrustumVolumeF32(a1 float32, a2 float32, height float32) (float32, error) {
	var out C.float
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_frustum_volume_f32(C.float(a1), C.float(a2), C.float(height), &out, &detail)
	return float32(out), callError(code, &detail, "a1", "a2", "height")
}

// ConeFrustumVolume calls the Rust cone_frustum_volume function through the C library.
func ConeFrustumVolume(r1 float64, r2 float64, height float64) (float64, error) {
	var out C.double
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_cone_frustum_volume(C.double(r1), C.double(r2), C.double(height), &out, &detail)
	return float64(out), callError(code, &detail, "r1", "r2", "height")
}

// ConeFrustumVolumeF32 calls the Rust cone_frustum_volume function through the C library.
func ConeFrustumVolumeF32(r1 float32, r2 float32, height float32) (float32, error) {
	var out C.float
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_cone_frustum_volume_f32(C.float(r1), C.float(r2), C.float(height), &out, &detail)
	return float32(out), callError(code, &detail, "r1", "r2", "height")
}

// SphericalCapVolume calls the Rust spherical_cap_volume function through the C library.
func SphericalCapVolume(radius float64, height float64) (float64, error) {
	var out C.double
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_spherical_cap_volume(C.double(radius), C.double(height), &out, &detail)
	return float64(out), callError(code, &detail, "radius", "height")
}

// SphericalCapVolumeF32 calls the Rust spherical_cap_volume function through the C library.
func SphericalCapVolumeF32(radius float32, height float32) (float32, error) {
	var out C.float
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_spherical_cap_volume_f32(C.float(radius), C.float(height), &out, &detail)
	return float32(out), callError(code, &detail, "radius", "height")
}

// ArcFromChordRise calls the Rust arc_from_chord_rise function through the C library.
func ArcFromChordRise(chord float64, rise float64) (archgeom.ArcSegment[float64], error) {
	var out C.rm_archgeom_arc_segment
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_arc_from_chord_rise(C.double(chord), C.double(rise), &out, &detail)
	return archgeom.ArcSegment[float64]{Radius: float64(out.radius), Angle: float64(out.angle), Chord: float64(out.chord), Rise: float64(out.rise), ArcLength: float64(out.arc_length), Area: float64(out.area)}, callError(code, &detail, "chord", "rise")
}

// ArcFromChordRiseF32 calls the Rust arc_from_chord_rise function through the C library.
func ArcFromChordRiseF32(chord float32, rise float32) (archgeom.ArcSegment[float32], error) {
	var out C.rm_archgeom_arc_segment_f32
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_arc_from_chord_rise_f32(C.float(chord), C.float(rise), &out, &detail)
	return archgeom.ArcSegment[float32]{Radius: float32(out.radius), Angle: float32(out.angle), Chord: float32(out.chord), Rise: float32(out.rise), ArcLength: float32(out.arc_length), Area: float32(out.area)}, callError(code, &detail, "chord", "rise")
}

// ArcFromRadiusAngle calls the Rust arc_from_radius_angle function through the C library.
func ArcFromRadiusAngle(radius float64, angle float64) (archgeom.ArcSegment[float64], error) {
	var out C.rm_archgeom_arc_segment
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_arc_from_radius_angle(C.double(radius), C.double(angle), &out, &detail)
	return archgeom.ArcSegment[float64]{Radius: float64(out.radius), Angle: float64(out.angle), Chord: float64(out.chord), Rise: float64(out.rise), ArcLength: float64(out.arc_length), Area: float64(out.area)}, callError(code, &detail, "radius", "angle")
}

// ArcFromRadiusAngleF32 calls the Rust arc_from_radius_angle function through the C library.
func ArcFromRadiusAngleF32(radius float32, angle float32) (archgeom.ArcSegment[float32], error) {
	var out C.rm_archgeom_arc_segment_f32
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_arc_from_radius_angle_f32(C.float(radius), C.float(angle), &out, &detail)
	return archgeom.ArcSegment[float32]{Radius: float32(out.radius), Angle: float32(out.angle), Chord: float32(out.chord), Rise: float32(out.rise), ArcLength: float32(out.arc_length), Area: float32(out.area)}, callError(code, &detail, "radius", "angle")
}

// NewStairLayout calls the Rust stair_layout function through the C library.
func NewStairLayout(total_rise float64, max_riser float64, tread float64) (archgeom.StairLayout[float64], error) {
	var out C.rm_archgeom_stair_layout_result
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_stair_layout(C.double(total_rise), C.double(max_riser), C.double(tread), &out, &detail)
	return archgeom.StairLayout[float64]{Risers: uint32(out.risers), Riser: float64(out.riser), Treads: uint32(out.treads), TotalRun: float64(out.total_run), Angle: float64(out.angle), NosingLine: float64(out.nosing_line), StepSum: float64(out.step_sum)}, callError(code, &detail, "total_rise", "max_riser", "tread")
}

// NewStairLayoutF32 calls the Rust stair_layout function through the C library.
func NewStairLayoutF32(total_rise float32, max_riser float32, tread float32) (archgeom.StairLayout[float32], error) {
	var out C.rm_archgeom_stair_layout_result_f32
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_stair_layout_f32(C.float(total_rise), C.float(max_riser), C.float(tread), &out, &detail)
	return archgeom.StairLayout[float32]{Risers: uint32(out.risers), Riser: float32(out.riser), Treads: uint32(out.treads), TotalRun: float32(out.total_run), Angle: float32(out.angle), NosingLine: float32(out.nosing_line), StepSum: float32(out.step_sum)}, callError(code, &detail, "total_rise", "max_riser", "tread")
}

// NewStairCheck calls the Rust stair_check function through the C library.
func NewStairCheck(riser float64, tread float64, limits *archgeom.StairLimits[float64]) (archgeom.StairCheck, error) {
	if limits == nil {
		if _, err := archgeom.NewStairCheck(riser, tread, limits); err != nil {
			return archgeom.StairCheck{}, err
		}
	}
	limitsC := C.rm_archgeom_stair_limits{riser_min: C.double(limits.RiserMin), riser_max: C.double(limits.RiserMax), tread_min: C.double(limits.TreadMin), tread_max: C.double(limits.TreadMax), step_sum_min: C.double(limits.StepSumMin), step_sum_max: C.double(limits.StepSumMax)}
	var out C.rm_archgeom_stair_check_result
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_stair_check(C.double(riser), C.double(tread), &limitsC, &out, &detail)
	return archgeom.StairCheck{RiserOk: out.riser_ok != 0, TreadOk: out.tread_ok != 0, StepSumOk: out.step_sum_ok != 0}, callError(code, &detail, "riser", "tread", "limits")
}

// NewStairCheckF32 calls the Rust stair_check function through the C library.
func NewStairCheckF32(riser float32, tread float32, limits *archgeom.StairLimits[float32]) (archgeom.StairCheck, error) {
	if limits == nil {
		if _, err := archgeom.NewStairCheck(riser, tread, limits); err != nil {
			return archgeom.StairCheck{}, err
		}
	}
	limitsC := C.rm_archgeom_stair_limits_f32{riser_min: C.float(limits.RiserMin), riser_max: C.float(limits.RiserMax), tread_min: C.float(limits.TreadMin), tread_max: C.float(limits.TreadMax), step_sum_min: C.float(limits.StepSumMin), step_sum_max: C.float(limits.StepSumMax)}
	var out C.rm_archgeom_stair_check_result
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_stair_check_f32(C.float(riser), C.float(tread), &limitsC, &out, &detail)
	return archgeom.StairCheck{RiserOk: out.riser_ok != 0, TreadOk: out.tread_ok != 0, StepSumOk: out.step_sum_ok != 0}, callError(code, &detail, "riser", "tread", "limits")
}

// NewRampLayout calls the Rust ramp_layout function through the C library.
func NewRampLayout(total_rise float64, max_slope float64, max_run_rise float64, landing float64) (archgeom.RampLayout[float64], error) {
	var out C.rm_archgeom_ramp_layout_result
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_ramp_layout(C.double(total_rise), C.double(max_slope), C.double(max_run_rise), C.double(landing), &out, &detail)
	return archgeom.RampLayout[float64]{Runs: uint32(out.runs), RunRise: float64(out.run_rise), RunLength: float64(out.run_length), SlopeLength: float64(out.slope_length), TotalLength: float64(out.total_length), Angle: float64(out.angle)}, callError(code, &detail, "total_rise", "max_slope", "max_run_rise", "landing")
}

// NewRampLayoutF32 calls the Rust ramp_layout function through the C library.
func NewRampLayoutF32(total_rise float32, max_slope float32, max_run_rise float32, landing float32) (archgeom.RampLayout[float32], error) {
	var out C.rm_archgeom_ramp_layout_result_f32
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_ramp_layout_f32(C.float(total_rise), C.float(max_slope), C.float(max_run_rise), C.float(landing), &out, &detail)
	return archgeom.RampLayout[float32]{Runs: uint32(out.runs), RunRise: float32(out.run_rise), RunLength: float32(out.run_length), SlopeLength: float32(out.slope_length), TotalLength: float32(out.total_length), Angle: float32(out.angle)}, callError(code, &detail, "total_rise", "max_slope", "max_run_rise", "landing")
}

// NewRampCheck calls the Rust ramp_check function through the C library.
func NewRampCheck(rise float64, run float64, max_slope float64, max_run_rise float64) (archgeom.RampCheck, error) {
	var out C.rm_archgeom_ramp_check_result
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_ramp_check(C.double(rise), C.double(run), C.double(max_slope), C.double(max_run_rise), &out, &detail)
	return archgeom.RampCheck{SlopeOk: out.slope_ok != 0, RiseOk: out.rise_ok != 0}, callError(code, &detail, "rise", "run", "max_slope", "max_run_rise")
}

// NewRampCheckF32 calls the Rust ramp_check function through the C library.
func NewRampCheckF32(rise float32, run float32, max_slope float32, max_run_rise float32) (archgeom.RampCheck, error) {
	var out C.rm_archgeom_ramp_check_result
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_ramp_check_f32(C.float(rise), C.float(run), C.float(max_slope), C.float(max_run_rise), &out, &detail)
	return archgeom.RampCheck{SlopeOk: out.slope_ok != 0, RiseOk: out.rise_ok != 0}, callError(code, &detail, "rise", "run", "max_slope", "max_run_rise")
}

// NewPolygonProps calls the Rust polygon_props function through the C library.
func NewPolygonProps(vertices [][2]float64) (archgeom.PolygonProps[float64], error) {
	data := vertices64(vertices)
	var out C.rm_archgeom_polygon_props_result
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_polygon_props(&data[0], C.size_t(len(vertices)), &out, &detail)
	return archgeom.PolygonProps[float64]{Area: float64(out.area), SignedArea: float64(out.signed_area), Perimeter: float64(out.perimeter), Cx: float64(out.cx), Cy: float64(out.cy)}, callError(code, &detail, "vertices", "vertices_len")
}

// NewPolygonPropsF32 calls the Rust polygon_props function through the C library.
func NewPolygonPropsF32(vertices [][2]float32) (archgeom.PolygonProps[float32], error) {
	data := vertices32(vertices)
	var out C.rm_archgeom_polygon_props_result_f32
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_polygon_props_f32(&data[0], C.size_t(len(vertices)), &out, &detail)
	return archgeom.PolygonProps[float32]{Area: float32(out.area), SignedArea: float32(out.signed_area), Perimeter: float32(out.perimeter), Cx: float32(out.cx), Cy: float32(out.cy)}, callError(code, &detail, "vertices", "vertices_len")
}

// PolygonVolumeUnderPlane calls the Rust polygon_volume_under_plane function through the C library.
func PolygonVolumeUnderPlane(vertices [][2]float64, z0 float64, gx float64, gy float64) (float64, error) {
	data := vertices64(vertices)
	var out C.double
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_polygon_volume_under_plane(&data[0], C.size_t(len(vertices)), C.double(z0), C.double(gx), C.double(gy), &out, &detail)
	return float64(out), callError(code, &detail, "vertices", "vertices_len", "z0", "gx", "gy")
}

// PolygonVolumeUnderPlaneF32 calls the Rust polygon_volume_under_plane function through the C library.
func PolygonVolumeUnderPlaneF32(vertices [][2]float32, z0 float32, gx float32, gy float32) (float32, error) {
	data := vertices32(vertices)
	var out C.float
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_polygon_volume_under_plane_f32(&data[0], C.size_t(len(vertices)), C.float(z0), C.float(gx), C.float(gy), &out, &detail)
	return float32(out), callError(code, &detail, "vertices", "vertices_len", "z0", "gx", "gy")
}

// NewShadowAngles calls the Rust shadow_angles function through the C library.
func NewShadowAngles(altitude float64, azimuth float64, wall_azimuth float64) (archgeom.ShadowAngles[float64], error) {
	var out C.rm_archgeom_shadow_angles_result
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_shadow_angles(C.double(altitude), C.double(azimuth), C.double(wall_azimuth), &out, &detail)
	return archgeom.ShadowAngles[float64]{Horizontal: float64(out.horizontal), Vertical: float64(out.vertical), Facing: out.facing != 0}, callError(code, &detail, "altitude", "azimuth", "wall_azimuth")
}

// NewShadowAnglesF32 calls the Rust shadow_angles function through the C library.
func NewShadowAnglesF32(altitude float32, azimuth float32, wall_azimuth float32) (archgeom.ShadowAngles[float32], error) {
	var out C.rm_archgeom_shadow_angles_result_f32
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_shadow_angles_f32(C.float(altitude), C.float(azimuth), C.float(wall_azimuth), &out, &detail)
	return archgeom.ShadowAngles[float32]{Horizontal: float32(out.horizontal), Vertical: float32(out.vertical), Facing: out.facing != 0}, callError(code, &detail, "altitude", "azimuth", "wall_azimuth")
}

// OverhangShade calls the Rust overhang_shade function through the C library.
func OverhangShade(projection float64, gap float64, height float64, vertical_angle float64) (float64, error) {
	var out C.double
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_overhang_shade(C.double(projection), C.double(gap), C.double(height), C.double(vertical_angle), &out, &detail)
	return float64(out), callError(code, &detail, "projection", "gap", "height", "vertical_angle")
}

// OverhangShadeF32 calls the Rust overhang_shade function through the C library.
func OverhangShadeF32(projection float32, gap float32, height float32, vertical_angle float32) (float32, error) {
	var out C.float
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_overhang_shade_f32(C.float(projection), C.float(gap), C.float(height), C.float(vertical_angle), &out, &detail)
	return float32(out), callError(code, &detail, "projection", "gap", "height", "vertical_angle")
}

// OverhangProjection calls the Rust overhang_projection function through the C library.
func OverhangProjection(gap float64, height float64, vertical_angle float64, fraction float64) (float64, error) {
	var out C.double
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_overhang_projection(C.double(gap), C.double(height), C.double(vertical_angle), C.double(fraction), &out, &detail)
	return float64(out), callError(code, &detail, "gap", "height", "vertical_angle", "fraction")
}

// OverhangProjectionF32 calls the Rust overhang_projection function through the C library.
func OverhangProjectionF32(gap float32, height float32, vertical_angle float32, fraction float32) (float32, error) {
	var out C.float
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_overhang_projection_f32(C.float(gap), C.float(height), C.float(vertical_angle), C.float(fraction), &out, &detail)
	return float32(out), callError(code, &detail, "gap", "height", "vertical_angle", "fraction")
}

// FinShade calls the Rust fin_shade function through the C library.
func FinShade(projection float64, gap float64, width float64, horizontal_angle float64) (float64, error) {
	var out C.double
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_fin_shade(C.double(projection), C.double(gap), C.double(width), C.double(horizontal_angle), &out, &detail)
	return float64(out), callError(code, &detail, "projection", "gap", "width", "horizontal_angle")
}

// FinShadeF32 calls the Rust fin_shade function through the C library.
func FinShadeF32(projection float32, gap float32, width float32, horizontal_angle float32) (float32, error) {
	var out C.float
	var detail C.rm_archgeom_error_detail
	code := C.rm_archgeom_fin_shade_f32(C.float(projection), C.float(gap), C.float(width), C.float(horizontal_angle), &out, &detail)
	return float32(out), callError(code, &detail, "projection", "gap", "width", "horizontal_angle")
}

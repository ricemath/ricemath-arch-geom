<?php
// DO NOT EDIT. Written by tools/gen_php.py from the C headers.

declare(strict_types=1);

namespace RiceMath\ArchGeom;

use FFI;

/** The ArchGeom calls. */
final class ArchGeom
{
    /** The version of the C library. */
    public static function version(): string
    {
        return Native::version();
    }

    /**
     * The angle of a slope, in radians.
     */
    public static function pitchAngle(float $rise, float $run): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_pitch_angle($rise, $run, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The angle of a slope, in radians.
     */
    public static function pitchAngleF32(float $rise, float $run): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_pitch_angle_f32($rise, $run, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The pitch from an angle in radians, as rise per unit run.
     */
    public static function pitchFromAngle(float $angle): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_pitch_from_angle($angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The pitch from an angle in radians, as rise per unit run.
     */
    public static function pitchFromAngleF32(float $angle): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_pitch_from_angle_f32($angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The dimensionless slope factor.
     */
    public static function slopeFactor(float $pitch): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_slope_factor($pitch, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The dimensionless slope factor.
     */
    public static function slopeFactorF32(float $pitch): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_slope_factor_f32($pitch, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The rafter length, in length units.
     */
    public static function rafterLength(float $run, float $pitch): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_rafter_length($run, $pitch, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The rafter length, in length units.
     */
    public static function rafterLengthF32(float $run, float $pitch): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_rafter_length_f32($run, $pitch, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The hip or valley geometry, in length units and radians.
     */
    public static function hipValley(float $rise, float $pitchA, float $pitchB): HipValleyResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_hip_valley_result');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_hip_valley($rise, $pitchA, $pitchB, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new HipValleyResult($out->plan_length, $out->length, $out->pitch, $out->plan_angle, $out->dihedral);
    }

    /**
     * The hip or valley geometry, in length units and radians.
     */
    public static function hipValleyF32(float $rise, float $pitchA, float $pitchB): HipValleyResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_hip_valley_result_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_hip_valley_f32($rise, $pitchA, $pitchB, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new HipValleyResult($out->plan_length, $out->length, $out->pitch, $out->plan_angle, $out->dihedral);
    }

    /**
     * The roof area, in squared length units.
     */
    public static function roofSurfaceArea(float $planArea, float $pitch): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_roof_surface_area($planArea, $pitch, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The roof area, in squared length units.
     */
    public static function roofSurfaceAreaF32(float $planArea, float $pitch): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_roof_surface_area_f32($planArea, $pitch, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The gable area, in squared length units.
     */
    public static function gableEndArea(float $span, float $pitch): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_gable_end_area($span, $pitch, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The gable area, in squared length units.
     */
    public static function gableEndAreaF32(float $span, float $pitch): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_gable_end_area_f32($span, $pitch, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The prismoidal volume, in cubed length units.
     */
    public static function prismoidalVolume(float $a1, float $am, float $a2, float $length): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_prismoidal_volume($a1, $am, $a2, $length, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The prismoidal volume, in cubed length units.
     */
    public static function prismoidalVolumeF32(float $a1, float $am, float $a2, float $length): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_prismoidal_volume_f32($a1, $am, $a2, $length, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The average end area volume, in cubed length units.
     */
    public static function averageEndAreaVolume(float $a1, float $a2, float $length): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_average_end_area_volume($a1, $a2, $length, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The average end area volume, in cubed length units.
     */
    public static function averageEndAreaVolumeF32(float $a1, float $a2, float $length): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_average_end_area_volume_f32($a1, $a2, $length, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The frustum volume, in cubed length units.
     */
    public static function frustumVolume(float $a1, float $a2, float $height): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_frustum_volume($a1, $a2, $height, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The frustum volume, in cubed length units.
     */
    public static function frustumVolumeF32(float $a1, float $a2, float $height): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_frustum_volume_f32($a1, $a2, $height, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The cone frustum volume, in cubed length units.
     */
    public static function coneFrustumVolume(float $r1, float $r2, float $height): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_cone_frustum_volume($r1, $r2, $height, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The cone frustum volume, in cubed length units.
     */
    public static function coneFrustumVolumeF32(float $r1, float $r2, float $height): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_cone_frustum_volume_f32($r1, $r2, $height, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The spherical cap volume, in cubed length units.
     */
    public static function sphericalCapVolume(float $radius, float $height): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_spherical_cap_volume($radius, $height, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The spherical cap volume, in cubed length units.
     */
    public static function sphericalCapVolumeF32(float $radius, float $height): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_spherical_cap_volume_f32($radius, $height, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The arc geometry, in length units, radians and squared length units.
     */
    public static function arcFromChordRise(float $chord, float $rise): ArcSegment
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_arc_segment');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_arc_from_chord_rise($chord, $rise, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ArcSegment($out->radius, $out->angle, $out->chord, $out->rise, $out->arc_length, $out->area);
    }

    /**
     * The arc geometry, in length units, radians and squared length units.
     */
    public static function arcFromChordRiseF32(float $chord, float $rise): ArcSegment
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_arc_segment_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_arc_from_chord_rise_f32($chord, $rise, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ArcSegment($out->radius, $out->angle, $out->chord, $out->rise, $out->arc_length, $out->area);
    }

    /**
     * The arc geometry, in length units, radians and squared length units.
     */
    public static function arcFromRadiusAngle(float $radius, float $angle): ArcSegment
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_arc_segment');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_arc_from_radius_angle($radius, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ArcSegment($out->radius, $out->angle, $out->chord, $out->rise, $out->arc_length, $out->area);
    }

    /**
     * The arc geometry, in length units, radians and squared length units.
     */
    public static function arcFromRadiusAngleF32(float $radius, float $angle): ArcSegment
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_arc_segment_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_arc_from_radius_angle_f32($radius, $angle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ArcSegment($out->radius, $out->angle, $out->chord, $out->rise, $out->arc_length, $out->area);
    }

    /**
     * A straight stair layout, in length units and radians.
     */
    public static function stairLayout(float $totalRise, float $maxRiser, float $tread): StairLayoutResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_stair_layout_result');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_stair_layout($totalRise, $maxRiser, $tread, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new StairLayoutResult($out->risers, $out->riser, $out->treads, $out->total_run, $out->angle, $out->nosing_line, $out->step_sum);
    }

    /**
     * A straight stair layout, in length units and radians.
     */
    public static function stairLayoutF32(float $totalRise, float $maxRiser, float $tread): StairLayoutResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_stair_layout_result_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_stair_layout_f32($totalRise, $maxRiser, $tread, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new StairLayoutResult($out->risers, $out->riser, $out->treads, $out->total_run, $out->angle, $out->nosing_line, $out->step_sum);
    }

    /**
     * Checks a stair against caller-supplied limits.
     */
    public static function stairCheck(float $riser, float $tread, StairLimits $limits): StairCheckResult
    {
        $ffi = Native::ffi();
        $limitsC = $ffi->new('rm_archgeom_stair_limits');
        $limitsC->riser_min = $limits->riserMin;
        $limitsC->riser_max = $limits->riserMax;
        $limitsC->tread_min = $limits->treadMin;
        $limitsC->tread_max = $limits->treadMax;
        $limitsC->step_sum_min = $limits->stepSumMin;
        $limitsC->step_sum_max = $limits->stepSumMax;
        $out = $ffi->new('rm_archgeom_stair_check_result');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_stair_check($riser, $tread, FFI::addr($limitsC), FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new StairCheckResult($out->riser_ok !== 0, $out->tread_ok !== 0, $out->step_sum_ok !== 0, $out->all_ok !== 0);
    }

    /**
     * Checks a stair against caller-supplied limits.
     */
    public static function stairCheckF32(float $riser, float $tread, StairLimits $limits): StairCheckResult
    {
        $ffi = Native::ffi();
        $limitsC = $ffi->new('rm_archgeom_stair_limits_f32');
        $limitsC->riser_min = $limits->riserMin;
        $limitsC->riser_max = $limits->riserMax;
        $limitsC->tread_min = $limits->treadMin;
        $limitsC->tread_max = $limits->treadMax;
        $limitsC->step_sum_min = $limits->stepSumMin;
        $limitsC->step_sum_max = $limits->stepSumMax;
        $out = $ffi->new('rm_archgeom_stair_check_result');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_stair_check_f32($riser, $tread, FFI::addr($limitsC), FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new StairCheckResult($out->riser_ok !== 0, $out->tread_ok !== 0, $out->step_sum_ok !== 0, $out->all_ok !== 0);
    }

    /**
     * A complete straight stair: layout, three checks and the opening start; `has_opening_start` is 0 when absent.
     */
    public static function stairDesign(float $totalRise, float $maxRiser, float $tread, StairLimits $limits, float $openingHeight, float $minClear): StairDesignResult
    {
        $ffi = Native::ffi();
        $limitsC = $ffi->new('rm_archgeom_stair_limits');
        $limitsC->riser_min = $limits->riserMin;
        $limitsC->riser_max = $limits->riserMax;
        $limitsC->tread_min = $limits->treadMin;
        $limitsC->tread_max = $limits->treadMax;
        $limitsC->step_sum_min = $limits->stepSumMin;
        $limitsC->step_sum_max = $limits->stepSumMax;
        $out = $ffi->new('rm_archgeom_stair_design_result');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_stair_design($totalRise, $maxRiser, $tread, FFI::addr($limitsC), $openingHeight, $minClear, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new StairDesignResult($out->risers, $out->riser, $out->treads, $out->total_run, $out->angle, $out->nosing_line, $out->step_sum, $out->riser_ok !== 0, $out->tread_ok !== 0, $out->step_sum_ok !== 0, $out->all_ok !== 0, $out->opening_start, $out->has_opening_start !== 0);
    }

    /**
     * A complete straight stair: layout, three checks and the opening start; `has_opening_start` is 0 when absent.
     */
    public static function stairDesignF32(float $totalRise, float $maxRiser, float $tread, StairLimits $limits, float $openingHeight, float $minClear): StairDesignResult
    {
        $ffi = Native::ffi();
        $limitsC = $ffi->new('rm_archgeom_stair_limits_f32');
        $limitsC->riser_min = $limits->riserMin;
        $limitsC->riser_max = $limits->riserMax;
        $limitsC->tread_min = $limits->treadMin;
        $limitsC->tread_max = $limits->treadMax;
        $limitsC->step_sum_min = $limits->stepSumMin;
        $limitsC->step_sum_max = $limits->stepSumMax;
        $out = $ffi->new('rm_archgeom_stair_design_result_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_stair_design_f32($totalRise, $maxRiser, $tread, FFI::addr($limitsC), $openingHeight, $minClear, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new StairDesignResult($out->risers, $out->riser, $out->treads, $out->total_run, $out->angle, $out->nosing_line, $out->step_sum, $out->riser_ok !== 0, $out->tread_ok !== 0, $out->step_sum_ok !== 0, $out->all_ok !== 0, $out->opening_start, $out->has_opening_start !== 0);
    }

    /**
     * Areas and lengths of a rectangle roof; `kind` is `RM_ARCHGEOM_ROOF_GABLE` or `RM_ARCHGEOM_ROOF_HIP`.
     */
    public static function roofAreas(int $kind, float $length, float $width, float $pitch, float $overhang): RoofAreasResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_roof_areas_result');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_roof_areas($kind, $length, $width, $pitch, $overhang, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new RoofAreasResult($out->plan_area, $out->roof_area, $out->eave_length, $out->ridge_length, $out->rake_length, $out->hip_length, $out->gable_wall_area, $out->rise, $out->rafter_length);
    }

    /**
     * Areas and lengths of a rectangle roof; `kind` is `RM_ARCHGEOM_ROOF_GABLE` or `RM_ARCHGEOM_ROOF_HIP`.
     */
    public static function roofAreasF32(int $kind, float $length, float $width, float $pitch, float $overhang): RoofAreasResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_roof_areas_result_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_roof_areas_f32($kind, $length, $width, $pitch, $overhang, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new RoofAreasResult($out->plan_area, $out->roof_area, $out->eave_length, $out->ridge_length, $out->rake_length, $out->hip_length, $out->gable_wall_area, $out->rise, $out->rafter_length);
    }

    /**
     * A ramp layout, in length units and radians.
     */
    public static function rampLayout(float $totalRise, float $maxSlope, float $maxRunRise, float $landing): RampLayoutResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_ramp_layout_result');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_ramp_layout($totalRise, $maxSlope, $maxRunRise, $landing, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new RampLayoutResult($out->runs, $out->run_rise, $out->run_length, $out->slope_length, $out->total_length, $out->angle);
    }

    /**
     * A ramp layout, in length units and radians.
     */
    public static function rampLayoutF32(float $totalRise, float $maxSlope, float $maxRunRise, float $landing): RampLayoutResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_ramp_layout_result_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_ramp_layout_f32($totalRise, $maxSlope, $maxRunRise, $landing, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new RampLayoutResult($out->runs, $out->run_rise, $out->run_length, $out->slope_length, $out->total_length, $out->angle);
    }

    /**
     * Checks a ramp against caller-supplied limits.
     */
    public static function rampCheck(float $rise, float $run, float $maxSlope, float $maxRunRise): RampCheckResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_ramp_check_result');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_ramp_check($rise, $run, $maxSlope, $maxRunRise, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new RampCheckResult($out->slope_ok !== 0, $out->rise_ok !== 0, $out->all_ok !== 0);
    }

    /**
     * Checks a ramp against caller-supplied limits.
     */
    public static function rampCheckF32(float $rise, float $run, float $maxSlope, float $maxRunRise): RampCheckResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_ramp_check_result');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_ramp_check_f32($rise, $run, $maxSlope, $maxRunRise, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new RampCheckResult($out->slope_ok !== 0, $out->rise_ok !== 0, $out->all_ok !== 0);
    }

    /**
     * Polygon properties; `vertices` holds `2 * vertices_len` numbers as x,y pairs.
     * @param list<int|float> $vertices
     */
    public static function polygonProps(array $vertices): PolygonPropsResult
    {
        $ffi = Native::ffi();
        $verticesC = Native::numbers($ffi, 'double', $vertices);
        $out = $ffi->new('rm_archgeom_polygon_props_result');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_polygon_props($verticesC, intdiv(count($vertices), 2), FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new PolygonPropsResult($out->area, $out->signed_area, $out->perimeter, $out->cx, $out->cy);
    }

    /**
     * Polygon properties; `vertices` holds `2 * vertices_len` numbers as x,y pairs.
     * @param list<int|float> $vertices
     */
    public static function polygonPropsF32(array $vertices): PolygonPropsResult
    {
        $ffi = Native::ffi();
        $verticesC = Native::numbers($ffi, 'float', $vertices);
        $out = $ffi->new('rm_archgeom_polygon_props_result_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_polygon_props_f32($verticesC, intdiv(count($vertices), 2), FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new PolygonPropsResult($out->area, $out->signed_area, $out->perimeter, $out->cx, $out->cy);
    }

    /**
     * Volume in cubed units; `vertices` holds `2 * vertices_len` numbers as x,y pairs.
     * @param list<int|float> $vertices
     */
    public static function polygonVolumeUnderPlane(array $vertices, float $z0, float $gx, float $gy): float
    {
        $ffi = Native::ffi();
        $verticesC = Native::numbers($ffi, 'double', $vertices);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_polygon_volume_under_plane($verticesC, intdiv(count($vertices), 2), $z0, $gx, $gy, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * Volume in cubed units; `vertices` holds `2 * vertices_len` numbers as x,y pairs.
     * @param list<int|float> $vertices
     */
    public static function polygonVolumeUnderPlaneF32(array $vertices, float $z0, float $gx, float $gy): float
    {
        $ffi = Native::ffi();
        $verticesC = Native::numbers($ffi, 'float', $vertices);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_polygon_volume_under_plane_f32($verticesC, intdiv(count($vertices), 2), $z0, $gx, $gy, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * Shadow angles in radians relative to the wall normal.
     */
    public static function shadowAngles(float $altitude, float $azimuth, float $wallAzimuth): ShadowAnglesResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_shadow_angles_result');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_shadow_angles($altitude, $azimuth, $wallAzimuth, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ShadowAnglesResult($out->horizontal, $out->vertical, $out->facing !== 0);
    }

    /**
     * Shadow angles in radians relative to the wall normal.
     */
    public static function shadowAnglesF32(float $altitude, float $azimuth, float $wallAzimuth): ShadowAnglesResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_shadow_angles_result_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_shadow_angles_f32($altitude, $azimuth, $wallAzimuth, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ShadowAnglesResult($out->horizontal, $out->vertical, $out->facing !== 0);
    }

    /**
     * Fraction of window height shaded by an overhang.
     */
    public static function overhangShade(float $projection, float $gap, float $height, float $verticalAngle): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_overhang_shade($projection, $gap, $height, $verticalAngle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * Fraction of window height shaded by an overhang.
     */
    public static function overhangShadeF32(float $projection, float $gap, float $height, float $verticalAngle): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_overhang_shade_f32($projection, $gap, $height, $verticalAngle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * Overhang projection in length units for a shading fraction.
     */
    public static function overhangProjection(float $gap, float $height, float $verticalAngle, float $fraction): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_overhang_projection($gap, $height, $verticalAngle, $fraction, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * Overhang projection in length units for a shading fraction.
     */
    public static function overhangProjectionF32(float $gap, float $height, float $verticalAngle, float $fraction): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_overhang_projection_f32($gap, $height, $verticalAngle, $fraction, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * Fraction of window width shaded by a fin.
     */
    public static function finShade(float $projection, float $gap, float $width, float $horizontalAngle): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_fin_shade($projection, $gap, $width, $horizontalAngle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * Fraction of window width shaded by a fin.
     */
    public static function finShadeF32(float $projection, float $gap, float $width, float $horizontalAngle): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_fin_shade_f32($projection, $gap, $width, $horizontalAngle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The running slopes and centreline length of a curved ramp.
     */
    public static function curvedRampSlopes(float $rise, float $turn, float $centreRadius, float $width): CurvedRampSlopesResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_curved_ramp_slopes_result');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_curved_ramp_slopes($rise, $turn, $centreRadius, $width, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new CurvedRampSlopesResult($out->inner, $out->centre, $out->outer, $out->centre_length);
    }

    /**
     * The running slopes and centreline length of a curved ramp.
     */
    public static function curvedRampSlopesF32(float $rise, float $turn, float $centreRadius, float $width): CurvedRampSlopesResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_curved_ramp_slopes_result_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_curved_ramp_slopes_f32($rise, $turn, $centreRadius, $width, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new CurvedRampSlopesResult($out->inner, $out->centre, $out->outer, $out->centre_length);
    }

    /**
     * The resultant of perpendicular running and cross slopes.
     */
    public static function resultantSlope(float $running, float $cross): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_resultant_slope($running, $cross, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The resultant of perpendicular running and cross slopes.
     */
    public static function resultantSlopeF32(float $running, float $cross): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_resultant_slope_f32($running, $cross, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * The hip or valley geometry at a corner angle in radians.
     */
    public static function hipValleyAtCorner(float $rise, float $pitchA, float $pitchB, float $corner): HipValleyResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_hip_valley_result');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_hip_valley_at_corner($rise, $pitchA, $pitchB, $corner, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new HipValleyResult($out->plan_length, $out->length, $out->pitch, $out->plan_angle, $out->dihedral);
    }

    /**
     * The hip or valley geometry at a corner angle in radians.
     */
    public static function hipValleyAtCornerF32(float $rise, float $pitchA, float $pitchB, float $corner): HipValleyResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_hip_valley_result_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_hip_valley_at_corner_f32($rise, $pitchA, $pitchB, $corner, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new HipValleyResult($out->plan_length, $out->length, $out->pitch, $out->plan_angle, $out->dihedral);
    }

    /**
     * Shaded window fraction for a finite overhang.
     */
    public static function finiteOverhangShade(FiniteOverhang $overhang, float $width, float $height, float $verticalAngle, float $horizontalAngle): float
    {
        $ffi = Native::ffi();
        $overhangC = $ffi->new('rm_archgeom_finite_overhang');
        $overhangC->projection = $overhang->projection;
        $overhangC->gap = $overhang->gap;
        $overhangC->left = $overhang->left;
        $overhangC->right = $overhang->right;
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_finite_overhang_shade(FFI::addr($overhangC), $width, $height, $verticalAngle, $horizontalAngle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * Shaded window fraction for a finite overhang.
     */
    public static function finiteOverhangShadeF32(FiniteOverhang $overhang, float $width, float $height, float $verticalAngle, float $horizontalAngle): float
    {
        $ffi = Native::ffi();
        $overhangC = $ffi->new('rm_archgeom_finite_overhang_f32');
        $overhangC->projection = $overhang->projection;
        $overhangC->gap = $overhang->gap;
        $overhangC->left = $overhang->left;
        $overhangC->right = $overhang->right;
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_finite_overhang_shade_f32(FFI::addr($overhangC), $width, $height, $verticalAngle, $horizontalAngle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * A spiral stair layout in length units and radians.
     */
    public static function spiralStairLayout(float $totalRise, float $maxRiser, float $turn, float $walklineRadius): SpiralStairLayoutResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_spiral_stair_layout_result');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_spiral_stair_layout($totalRise, $maxRiser, $turn, $walklineRadius, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new SpiralStairLayoutResult($out->risers, $out->riser, $out->treads, $out->tread_angle, $out->walkline_tread, $out->walkline_angle, $out->rise_per_turn);
    }

    /**
     * A spiral stair layout in length units and radians.
     */
    public static function spiralStairLayoutF32(float $totalRise, float $maxRiser, float $turn, float $walklineRadius): SpiralStairLayoutResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_spiral_stair_layout_result_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_spiral_stair_layout_f32($totalRise, $maxRiser, $turn, $walklineRadius, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new SpiralStairLayoutResult($out->risers, $out->riser, $out->treads, $out->tread_angle, $out->walkline_tread, $out->walkline_angle, $out->rise_per_turn);
    }

    /**
     * Signed grid volume; heights holds `heights_len` row-major numbers, with columns per row.
     * @param list<int|float> $heights
     */
    public static function gridVolume(array $heights, int $columns, float $dx, float $dy, float $datum): float
    {
        $ffi = Native::ffi();
        $heightsC = Native::numbers($ffi, 'double', $heights);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_grid_volume($heightsC, count($heights), $columns, $dx, $dy, $datum, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * Signed grid volume; heights holds `heights_len` row-major numbers, with columns per row.
     * @param list<int|float> $heights
     */
    public static function gridVolumeF32(array $heights, int $columns, float $dx, float $dy, float $datum): float
    {
        $ffi = Native::ffi();
        $heightsC = Native::numbers($ffi, 'float', $heights);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_grid_volume_f32($heightsC, count($heights), $columns, $dx, $dy, $datum, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * Signed triangular prism volume; vertices holds three x,y pairs and heights holds three numbers.
     * @param list<int|float> $vertices
     * @param list<int|float> $heights
     */
    public static function truncatedPrismVolume(array $vertices, array $heights): float
    {
        $ffi = Native::ffi();
        $verticesC = Native::numbers($ffi, 'double', $vertices, 6);
        $heightsC = Native::numbers($ffi, 'double', $heights, 3);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_truncated_prism_volume($verticesC, $heightsC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * Signed triangular prism volume; vertices holds three x,y pairs and heights holds three numbers.
     * @param list<int|float> $vertices
     * @param list<int|float> $heights
     */
    public static function truncatedPrismVolumeF32(array $vertices, array $heights): float
    {
        $ffi = Native::ffi();
        $verticesC = Native::numbers($ffi, 'float', $vertices, 6);
        $heightsC = Native::numbers($ffi, 'float', $heights, 3);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_truncated_prism_volume_f32($verticesC, $heightsC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * A winder tread: widths at three lines and the plan area, in length units.
     */
    public static function winderTread(float $angle, float $innerDistance, float $stairWidth, float $walklineDistance): WinderTreadResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_winder_tread_result');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_winder_tread($angle, $innerDistance, $stairWidth, $walklineDistance, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new WinderTreadResult($out->narrow_width, $out->walkline_width, $out->wide_width, $out->area);
    }

    /**
     * A winder tread: widths at three lines and the plan area, in length units.
     */
    public static function winderTreadF32(float $angle, float $innerDistance, float $stairWidth, float $walklineDistance): WinderTreadResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_winder_tread_result_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_winder_tread_f32($angle, $innerDistance, $stairWidth, $walklineDistance, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new WinderTreadResult($out->narrow_width, $out->walkline_width, $out->wide_width, $out->area);
    }

    /**
     * Clear heights over a straight flight, in length units.
     */
    public static function flightClearHeight(float $totalRise, float $totalRun, float $openingStart, float $openingHeight): FlightClearanceResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_flight_clearance_result');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_flight_clear_height($totalRise, $totalRun, $openingStart, $openingHeight, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new FlightClearanceResult($out->vertical, $out->normal);
    }

    /**
     * Clear heights over a straight flight, in length units.
     */
    public static function flightClearHeightF32(float $totalRise, float $totalRun, float $openingStart, float $openingHeight): FlightClearanceResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_flight_clearance_result_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_flight_clear_height_f32($totalRise, $totalRun, $openingStart, $openingHeight, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new FlightClearanceResult($out->vertical, $out->normal);
    }

    /**
     * Clear height over a winder, in length units.
     */
    public static function winderClearHeight(float $turn, float $winderRise, float $openingAngle, float $openingHeight): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_winder_clear_height($turn, $winderRise, $openingAngle, $openingHeight, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * Clear height over a winder, in length units.
     */
    public static function winderClearHeightF32(float $turn, float $winderRise, float $openingAngle, float $openingHeight): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_winder_clear_height_f32($turn, $winderRise, $openingAngle, $openingHeight, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * Start of a floor opening that keeps a minimum clear height, in length units.
     */
    public static function headroomOpeningStart(float $totalRise, float $totalRun, float $openingHeight, float $minClear): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_headroom_opening_start($totalRise, $totalRun, $openingHeight, $minClear, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * Start of a floor opening that keeps a minimum clear height, in length units.
     */
    public static function headroomOpeningStartF32(float $totalRise, float $totalRun, float $openingHeight, float $minClear): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_headroom_opening_start_f32($totalRise, $totalRun, $openingHeight, $minClear, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * A stair layout with landings, in length units.
     */
    public static function stairLandings(float $totalRise, float $maxRiser, float $maxFlightRise, float $treadDepth, float $landingDepth): LandingLayoutResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_landing_layout_result');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_stair_landings($totalRise, $maxRiser, $maxFlightRise, $treadDepth, $landingDepth, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new LandingLayoutResult($out->risers, $out->flights, $out->landings, $out->risers_longest, $out->risers_shortest, $out->riser, $out->landing_height, $out->total_run);
    }

    /**
     * A stair layout with landings, in length units.
     */
    public static function stairLandingsF32(float $totalRise, float $maxRiser, float $maxFlightRise, float $treadDepth, float $landingDepth): LandingLayoutResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_landing_layout_result_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_stair_landings_f32($totalRise, $maxRiser, $maxFlightRise, $treadDepth, $landingDepth, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new LandingLayoutResult($out->risers, $out->flights, $out->landings, $out->risers_longest, $out->risers_shortest, $out->riser, $out->landing_height, $out->total_run);
    }

    /**
     * Backing and side cut angles of a hip or valley rafter, in radians.
     */
    public static function rafterCuts(float $pitchA, float $pitchB): RafterCutsResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_rafter_cuts_result');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_rafter_cuts($pitchA, $pitchB, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new RafterCutsResult($out->backing_a, $out->backing_b, $out->side_cut_a, $out->side_cut_b);
    }

    /**
     * Backing and side cut angles of a hip or valley rafter, in radians.
     */
    public static function rafterCutsF32(float $pitchA, float $pitchB): RafterCutsResult
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_archgeom_rafter_cuts_result_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_rafter_cuts_f32($pitchA, $pitchB, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new RafterCutsResult($out->backing_a, $out->backing_b, $out->side_cut_a, $out->side_cut_b);
    }

    /**
     * Fraction of a window shaded by an overhang and a fin on each side.
     */
    public static function overhangFinsShade(FiniteOverhang $overhang, float $finProjection, float $width, float $height, float $verticalAngle, float $horizontalAngle): float
    {
        $ffi = Native::ffi();
        $overhangC = $ffi->new('rm_archgeom_finite_overhang');
        $overhangC->projection = $overhang->projection;
        $overhangC->gap = $overhang->gap;
        $overhangC->left = $overhang->left;
        $overhangC->right = $overhang->right;
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_overhang_fins_shade(FFI::addr($overhangC), $finProjection, $width, $height, $verticalAngle, $horizontalAngle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }

    /**
     * Fraction of a window shaded by an overhang and a fin on each side.
     */
    public static function overhangFinsShadeF32(FiniteOverhang $overhang, float $finProjection, float $width, float $height, float $verticalAngle, float $horizontalAngle): float
    {
        $ffi = Native::ffi();
        $overhangC = $ffi->new('rm_archgeom_finite_overhang_f32');
        $overhangC->projection = $overhang->projection;
        $overhangC->gap = $overhang->gap;
        $overhangC->left = $overhang->left;
        $overhangC->right = $overhang->right;
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_archgeom_overhang_fins_shade_f32(FFI::addr($overhangC), $finProjection, $width, $height, $verticalAngle, $horizontalAngle, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return $out->cdata;
    }
}

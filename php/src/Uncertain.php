<?php
// DO NOT EDIT. Written by tools/gen_php.py from the C headers.

declare(strict_types=1);

namespace RiceMath\ArchGeom;

use FFI;

/** The Uncertain calls. */
final class Uncertain
{
    /**
     * Pitch angle with uncertainty. inputs: rise, run; outputs: angle
     * @param list<Measured> $inputs exactly 2 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function pitchAnglePropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 2);
        $corr = Native::correlation($ffi, 'double', $correlation, 2);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_pitch_angle_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Pitch angle with uncertainty. inputs: rise, run; outputs: angle
     * @param list<Measured> $inputs exactly 2 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function pitchAnglePropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 2);
        $corr = Native::correlation($ffi, 'float', $correlation, 2);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_pitch_angle_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Pitch from angle with uncertainty. inputs: angle; outputs: pitch
     * @param list<Measured> $inputs exactly 1 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function pitchFromAnglePropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 1);
        $corr = Native::correlation($ffi, 'double', $correlation, 1);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_pitch_from_angle_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Pitch from angle with uncertainty. inputs: angle; outputs: pitch
     * @param list<Measured> $inputs exactly 1 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function pitchFromAnglePropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 1);
        $corr = Native::correlation($ffi, 'float', $correlation, 1);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_pitch_from_angle_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Slope factor with uncertainty. inputs: pitch; outputs: slope_factor
     * @param list<Measured> $inputs exactly 1 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function slopeFactorPropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 1);
        $corr = Native::correlation($ffi, 'double', $correlation, 1);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_slope_factor_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Slope factor with uncertainty. inputs: pitch; outputs: slope_factor
     * @param list<Measured> $inputs exactly 1 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function slopeFactorPropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 1);
        $corr = Native::correlation($ffi, 'float', $correlation, 1);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_slope_factor_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Rafter length with uncertainty. inputs: run, pitch; outputs: length
     * @param list<Measured> $inputs exactly 2 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function rafterLengthPropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 2);
        $corr = Native::correlation($ffi, 'double', $correlation, 2);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_rafter_length_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Rafter length with uncertainty. inputs: run, pitch; outputs: length
     * @param list<Measured> $inputs exactly 2 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function rafterLengthPropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 2);
        $corr = Native::correlation($ffi, 'float', $correlation, 2);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_rafter_length_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Hip or valley with uncertainty. inputs: rise, pitch_a, pitch_b; outputs: plan_length, length, pitch, plan_angle, dihedral
     * @param list<Measured> $inputs exactly 3 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 5 values
     */
    public static function hipValleyPropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 3);
        $corr = Native::correlation($ffi, 'double', $correlation, 3);
        $out = $ffi->new('rm_measured_out[5]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_hip_valley_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 5);
    }

    /**
     * Hip or valley with uncertainty. inputs: rise, pitch_a, pitch_b; outputs: plan_length, length, pitch, plan_angle, dihedral
     * @param list<Measured> $inputs exactly 3 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 5 values
     */
    public static function hipValleyPropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 3);
        $corr = Native::correlation($ffi, 'float', $correlation, 3);
        $out = $ffi->new('rm_measured_out_f32[5]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_hip_valley_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 5);
    }

    /**
     * Hip or valley at a corner with uncertainty. inputs: rise, pitch_a, pitch_b, corner; outputs: plan_length, length, pitch, plan_angle, dihedral
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 5 values
     */
    public static function hipValleyAtCornerPropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 4);
        $corr = Native::correlation($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[5]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_hip_valley_at_corner_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 5);
    }

    /**
     * Hip or valley at a corner with uncertainty. inputs: rise, pitch_a, pitch_b, corner; outputs: plan_length, length, pitch, plan_angle, dihedral
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 5 values
     */
    public static function hipValleyAtCornerPropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 4);
        $corr = Native::correlation($ffi, 'float', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[5]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_hip_valley_at_corner_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 5);
    }

    /**
     * Roof area with uncertainty. inputs: plan_area, pitch; outputs: area
     * @param list<Measured> $inputs exactly 2 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function roofSurfaceAreaPropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 2);
        $corr = Native::correlation($ffi, 'double', $correlation, 2);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_roof_surface_area_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Roof area with uncertainty. inputs: plan_area, pitch; outputs: area
     * @param list<Measured> $inputs exactly 2 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function roofSurfaceAreaPropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 2);
        $corr = Native::correlation($ffi, 'float', $correlation, 2);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_roof_surface_area_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Gable area with uncertainty. inputs: span, pitch; outputs: area
     * @param list<Measured> $inputs exactly 2 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function gableEndAreaPropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 2);
        $corr = Native::correlation($ffi, 'double', $correlation, 2);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_gable_end_area_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Gable area with uncertainty. inputs: span, pitch; outputs: area
     * @param list<Measured> $inputs exactly 2 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function gableEndAreaPropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 2);
        $corr = Native::correlation($ffi, 'float', $correlation, 2);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_gable_end_area_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Prismoidal volume with uncertainty. inputs: a1, am, a2, length; outputs: volume
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function prismoidalVolumePropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 4);
        $corr = Native::correlation($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_prismoidal_volume_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Prismoidal volume with uncertainty. inputs: a1, am, a2, length; outputs: volume
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function prismoidalVolumePropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 4);
        $corr = Native::correlation($ffi, 'float', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_prismoidal_volume_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Average end area volume with uncertainty. inputs: a1, a2, length; outputs: volume
     * @param list<Measured> $inputs exactly 3 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function averageEndAreaVolumePropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 3);
        $corr = Native::correlation($ffi, 'double', $correlation, 3);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_average_end_area_volume_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Average end area volume with uncertainty. inputs: a1, a2, length; outputs: volume
     * @param list<Measured> $inputs exactly 3 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function averageEndAreaVolumePropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 3);
        $corr = Native::correlation($ffi, 'float', $correlation, 3);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_average_end_area_volume_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Frustum volume with uncertainty. inputs: a1, a2, height; outputs: volume
     * @param list<Measured> $inputs exactly 3 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function frustumVolumePropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 3);
        $corr = Native::correlation($ffi, 'double', $correlation, 3);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_frustum_volume_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Frustum volume with uncertainty. inputs: a1, a2, height; outputs: volume
     * @param list<Measured> $inputs exactly 3 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function frustumVolumePropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 3);
        $corr = Native::correlation($ffi, 'float', $correlation, 3);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_frustum_volume_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Cone frustum volume with uncertainty. inputs: r1, r2, height; outputs: volume
     * @param list<Measured> $inputs exactly 3 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function coneFrustumVolumePropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 3);
        $corr = Native::correlation($ffi, 'double', $correlation, 3);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_cone_frustum_volume_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Cone frustum volume with uncertainty. inputs: r1, r2, height; outputs: volume
     * @param list<Measured> $inputs exactly 3 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function coneFrustumVolumePropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 3);
        $corr = Native::correlation($ffi, 'float', $correlation, 3);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_cone_frustum_volume_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Truncated prism volume with uncertainty. inputs: x1, y1, x2, y2, x3, y3, h1, h2, h3; outputs: volume
     * @param list<Measured> $inputs exactly 9 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function truncatedPrismVolumePropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 9);
        $corr = Native::correlation($ffi, 'double', $correlation, 9);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_truncated_prism_volume_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Truncated prism volume with uncertainty. inputs: x1, y1, x2, y2, x3, y3, h1, h2, h3; outputs: volume
     * @param list<Measured> $inputs exactly 9 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function truncatedPrismVolumePropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 9);
        $corr = Native::correlation($ffi, 'float', $correlation, 9);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_truncated_prism_volume_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Spherical cap volume with uncertainty. inputs: radius, height; outputs: volume
     * @param list<Measured> $inputs exactly 2 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function sphericalCapVolumePropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 2);
        $corr = Native::correlation($ffi, 'double', $correlation, 2);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_spherical_cap_volume_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Spherical cap volume with uncertainty. inputs: radius, height; outputs: volume
     * @param list<Measured> $inputs exactly 2 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function sphericalCapVolumePropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 2);
        $corr = Native::correlation($ffi, 'float', $correlation, 2);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_spherical_cap_volume_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Arc from chord and rise with uncertainty. inputs: chord, rise; outputs: radius, angle, chord, rise, arc_length, area
     * @param list<Measured> $inputs exactly 2 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 6 values
     */
    public static function arcFromChordRisePropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 2);
        $corr = Native::correlation($ffi, 'double', $correlation, 2);
        $out = $ffi->new('rm_measured_out[6]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_arc_from_chord_rise_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 6);
    }

    /**
     * Arc from chord and rise with uncertainty. inputs: chord, rise; outputs: radius, angle, chord, rise, arc_length, area
     * @param list<Measured> $inputs exactly 2 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 6 values
     */
    public static function arcFromChordRisePropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 2);
        $corr = Native::correlation($ffi, 'float', $correlation, 2);
        $out = $ffi->new('rm_measured_out_f32[6]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_arc_from_chord_rise_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 6);
    }

    /**
     * Arc from radius and angle with uncertainty. inputs: radius, angle; outputs: radius, angle, chord, rise, arc_length, area
     * @param list<Measured> $inputs exactly 2 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 6 values
     */
    public static function arcFromRadiusAnglePropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 2);
        $corr = Native::correlation($ffi, 'double', $correlation, 2);
        $out = $ffi->new('rm_measured_out[6]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_arc_from_radius_angle_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 6);
    }

    /**
     * Arc from radius and angle with uncertainty. inputs: radius, angle; outputs: radius, angle, chord, rise, arc_length, area
     * @param list<Measured> $inputs exactly 2 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 6 values
     */
    public static function arcFromRadiusAnglePropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 2);
        $corr = Native::correlation($ffi, 'float', $correlation, 2);
        $out = $ffi->new('rm_measured_out_f32[6]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_arc_from_radius_angle_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 6);
    }

    /**
     * Stair layout with uncertainty; risers and treads are exact counts. inputs: total_rise, max_riser, tread; outputs: risers, riser, treads, total_run, angle, nosing_line, step_sum
     * @param list<Measured> $inputs exactly 3 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 7 values
     */
    public static function stairLayoutPropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 3);
        $corr = Native::correlation($ffi, 'double', $correlation, 3);
        $out = $ffi->new('rm_measured_out[7]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_stair_layout_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 7);
    }

    /**
     * Stair layout with uncertainty; risers and treads are exact counts. inputs: total_rise, max_riser, tread; outputs: risers, riser, treads, total_run, angle, nosing_line, step_sum
     * @param list<Measured> $inputs exactly 3 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 7 values
     */
    public static function stairLayoutPropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 3);
        $corr = Native::correlation($ffi, 'float', $correlation, 3);
        $out = $ffi->new('rm_measured_out_f32[7]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_stair_layout_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 7);
    }

    /**
     * Spiral stair layout with uncertainty; risers and treads are exact counts. inputs: total_rise, max_riser, turn, walkline_radius; outputs: risers, riser, treads, tread_angle, walkline_tread, walkline_angle, rise_per_turn
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 7 values
     */
    public static function spiralStairLayoutPropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 4);
        $corr = Native::correlation($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[7]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_spiral_stair_layout_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 7);
    }

    /**
     * Spiral stair layout with uncertainty; risers and treads are exact counts. inputs: total_rise, max_riser, turn, walkline_radius; outputs: risers, riser, treads, tread_angle, walkline_tread, walkline_angle, rise_per_turn
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 7 values
     */
    public static function spiralStairLayoutPropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 4);
        $corr = Native::correlation($ffi, 'float', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[7]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_spiral_stair_layout_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 7);
    }

    /**
     * Ramp layout with uncertainty; runs is an exact count. inputs: total_rise, max_slope, max_run_rise, landing; outputs: runs, run_rise, run_length, slope_length, total_length, angle
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 6 values
     */
    public static function rampLayoutPropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 4);
        $corr = Native::correlation($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[6]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_ramp_layout_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 6);
    }

    /**
     * Ramp layout with uncertainty; runs is an exact count. inputs: total_rise, max_slope, max_run_rise, landing; outputs: runs, run_rise, run_length, slope_length, total_length, angle
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 6 values
     */
    public static function rampLayoutPropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 4);
        $corr = Native::correlation($ffi, 'float', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[6]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_ramp_layout_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 6);
    }

    /**
     * Curved ramp slopes with uncertainty. inputs: rise, turn, centre_radius, width; outputs: inner, centre, outer, centre_length
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 4 values
     */
    public static function curvedRampSlopesPropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 4);
        $corr = Native::correlation($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[4]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_curved_ramp_slopes_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 4);
    }

    /**
     * Curved ramp slopes with uncertainty. inputs: rise, turn, centre_radius, width; outputs: inner, centre, outer, centre_length
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 4 values
     */
    public static function curvedRampSlopesPropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 4);
        $corr = Native::correlation($ffi, 'float', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[4]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_curved_ramp_slopes_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 4);
    }

    /**
     * Resultant slope with uncertainty. inputs: running, cross; outputs: slope
     * @param list<Measured> $inputs exactly 2 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function resultantSlopePropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 2);
        $corr = Native::correlation($ffi, 'double', $correlation, 2);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_resultant_slope_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Resultant slope with uncertainty. inputs: running, cross; outputs: slope
     * @param list<Measured> $inputs exactly 2 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function resultantSlopePropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 2);
        $corr = Native::correlation($ffi, 'float', $correlation, 2);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_resultant_slope_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Shadow angles with uncertainty; facing is an exact 0 or 1. inputs: altitude, azimuth, wall_azimuth; outputs: horizontal, vertical, facing
     * @param list<Measured> $inputs exactly 3 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 3 values
     */
    public static function shadowAnglesPropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 3);
        $corr = Native::correlation($ffi, 'double', $correlation, 3);
        $out = $ffi->new('rm_measured_out[3]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_shadow_angles_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 3);
    }

    /**
     * Shadow angles with uncertainty; facing is an exact 0 or 1. inputs: altitude, azimuth, wall_azimuth; outputs: horizontal, vertical, facing
     * @param list<Measured> $inputs exactly 3 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 3 values
     */
    public static function shadowAnglesPropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 3);
        $corr = Native::correlation($ffi, 'float', $correlation, 3);
        $out = $ffi->new('rm_measured_out_f32[3]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_shadow_angles_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 3);
    }

    /**
     * Overhang shade fraction with uncertainty. inputs: projection, gap, height, vertical_angle; outputs: fraction
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function overhangShadePropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 4);
        $corr = Native::correlation($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_overhang_shade_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Overhang shade fraction with uncertainty. inputs: projection, gap, height, vertical_angle; outputs: fraction
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function overhangShadePropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 4);
        $corr = Native::correlation($ffi, 'float', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_overhang_shade_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Overhang projection with uncertainty. inputs: gap, height, vertical_angle, fraction; outputs: projection
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function overhangProjectionPropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 4);
        $corr = Native::correlation($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_overhang_projection_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Overhang projection with uncertainty. inputs: gap, height, vertical_angle, fraction; outputs: projection
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function overhangProjectionPropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 4);
        $corr = Native::correlation($ffi, 'float', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_overhang_projection_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Fin shade fraction with uncertainty. inputs: projection, gap, width, horizontal_angle; outputs: fraction
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function finShadePropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 4);
        $corr = Native::correlation($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_fin_shade_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Fin shade fraction with uncertainty. inputs: projection, gap, width, horizontal_angle; outputs: fraction
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function finShadePropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 4);
        $corr = Native::correlation($ffi, 'float', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_fin_shade_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Finite overhang shade with uncertainty; the plate fields come first. inputs: projection, gap, left, right, width, height, vertical_angle, horizontal_angle; outputs: fraction
     * @param list<Measured> $inputs exactly 8 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function finiteOverhangShadePropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 8);
        $corr = Native::correlation($ffi, 'double', $correlation, 8);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_finite_overhang_shade_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Finite overhang shade with uncertainty; the plate fields come first. inputs: projection, gap, left, right, width, height, vertical_angle, horizontal_angle; outputs: fraction
     * @param list<Measured> $inputs exactly 8 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function finiteOverhangShadePropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 8);
        $corr = Native::correlation($ffi, 'float', $correlation, 8);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_finite_overhang_shade_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Overhang and fins shade with uncertainty; the plate fields come first. inputs: projection, gap, left, right, fin_projection, width, height, vertical_angle, horizontal_angle; outputs: fraction
     * @param list<Measured> $inputs exactly 9 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function overhangFinsShadePropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 9);
        $corr = Native::correlation($ffi, 'double', $correlation, 9);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_overhang_fins_shade_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Overhang and fins shade with uncertainty; the plate fields come first. inputs: projection, gap, left, right, fin_projection, width, height, vertical_angle, horizontal_angle; outputs: fraction
     * @param list<Measured> $inputs exactly 9 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function overhangFinsShadePropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 9);
        $corr = Native::correlation($ffi, 'float', $correlation, 9);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_overhang_fins_shade_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Rafter cuts with uncertainty. inputs: pitch_a, pitch_b; outputs: backing_a, backing_b, side_cut_a, side_cut_b
     * @param list<Measured> $inputs exactly 2 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 4 values
     */
    public static function rafterCutsPropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 2);
        $corr = Native::correlation($ffi, 'double', $correlation, 2);
        $out = $ffi->new('rm_measured_out[4]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_rafter_cuts_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 4);
    }

    /**
     * Rafter cuts with uncertainty. inputs: pitch_a, pitch_b; outputs: backing_a, backing_b, side_cut_a, side_cut_b
     * @param list<Measured> $inputs exactly 2 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 4 values
     */
    public static function rafterCutsPropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 2);
        $corr = Native::correlation($ffi, 'float', $correlation, 2);
        $out = $ffi->new('rm_measured_out_f32[4]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_rafter_cuts_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 4);
    }

    /**
     * Winder tread with uncertainty. inputs: angle, inner_distance, stair_width, walkline_distance; outputs: narrow_width, walkline_width, wide_width, area
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 4 values
     */
    public static function winderTreadPropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 4);
        $corr = Native::correlation($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[4]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_winder_tread_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 4);
    }

    /**
     * Winder tread with uncertainty. inputs: angle, inner_distance, stair_width, walkline_distance; outputs: narrow_width, walkline_width, wide_width, area
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 4 values
     */
    public static function winderTreadPropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 4);
        $corr = Native::correlation($ffi, 'float', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[4]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_winder_tread_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 4);
    }

    /**
     * Flight clear height with uncertainty. inputs: total_rise, total_run, opening_start, opening_height; outputs: vertical, normal
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 2 values
     */
    public static function flightClearHeightPropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 4);
        $corr = Native::correlation($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[2]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_flight_clear_height_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 2);
    }

    /**
     * Flight clear height with uncertainty. inputs: total_rise, total_run, opening_start, opening_height; outputs: vertical, normal
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 2 values
     */
    public static function flightClearHeightPropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 4);
        $corr = Native::correlation($ffi, 'float', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[2]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_flight_clear_height_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 2);
    }

    /**
     * Winder clear height with uncertainty. inputs: turn, winder_rise, opening_angle, opening_height; outputs: clear_height
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function winderClearHeightPropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 4);
        $corr = Native::correlation($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_winder_clear_height_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Winder clear height with uncertainty. inputs: turn, winder_rise, opening_angle, opening_height; outputs: clear_height
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function winderClearHeightPropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 4);
        $corr = Native::correlation($ffi, 'float', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_winder_clear_height_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Headroom opening start with uncertainty. inputs: total_rise, total_run, opening_height, min_clear; outputs: opening_start
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function headroomOpeningStartPropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 4);
        $corr = Native::correlation($ffi, 'double', $correlation, 4);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_headroom_opening_start_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Headroom opening start with uncertainty. inputs: total_rise, total_run, opening_height, min_clear; outputs: opening_start
     * @param list<Measured> $inputs exactly 4 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 1 values
     */
    public static function headroomOpeningStartPropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 4);
        $corr = Native::correlation($ffi, 'float', $correlation, 4);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_headroom_opening_start_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 1);
    }

    /**
     * Stair landings with uncertainty; risers and flights are exact counts. inputs: total_rise, max_riser, max_flight_rise, tread_depth, landing_depth; outputs: risers, flights, riser, landing_height, total_run
     * @param list<Measured> $inputs exactly 5 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 5 values
     */
    public static function stairLandingsPropagate(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured', $inputs, 5);
        $corr = Native::correlation($ffi, 'double', $correlation, 5);
        $out = $ffi->new('rm_measured_out[5]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_stair_landings_propagate($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 5);
    }

    /**
     * Stair landings with uncertainty; risers and flights are exact counts. inputs: total_rise, max_riser, max_flight_rise, tread_depth, landing_depth; outputs: risers, flights, riser, landing_height, total_run
     * @param list<Measured> $inputs exactly 5 values
     * @param list<float>|null $correlation row-major, or null for independent inputs
     * @return list<MeasuredOut> 5 values
     */
    public static function stairLandingsPropagateF32(array $inputs, ?array $correlation = null): array
    {
        $ffi = Native::ffi();
        $in = Native::measuredList($ffi, 'rm_measured_f32', $inputs, 5);
        $corr = Native::correlation($ffi, 'float', $correlation, 5);
        $out = $ffi->new('rm_measured_out_f32[5]');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_stair_landings_propagate_f32($in, $corr, $out, null, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::measuredOutList($out, 5);
    }

    /**
     * Pitch angle with uncertainty. Plain order. outputs: angle
     */
    public static function pitchAngleU(Measured $rise, Measured $run): MeasuredOut
    {
        $ffi = Native::ffi();
        $riseC = Native::measured($ffi, 'rm_measured', $rise);
        $runC = Native::measured($ffi, 'rm_measured', $run);
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_pitch_angle_u($riseC, $runC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Pitch angle with uncertainty. Plain order. outputs: angle
     */
    public static function pitchAngleF32U(Measured $rise, Measured $run): MeasuredOut
    {
        $ffi = Native::ffi();
        $riseC = Native::measured($ffi, 'rm_measured_f32', $rise);
        $runC = Native::measured($ffi, 'rm_measured_f32', $run);
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_pitch_angle_f32_u($riseC, $runC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Pitch from angle with uncertainty. Plain order. outputs: pitch
     */
    public static function pitchFromAngleU(Measured $angle): MeasuredOut
    {
        $ffi = Native::ffi();
        $angleC = Native::measured($ffi, 'rm_measured', $angle);
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_pitch_from_angle_u($angleC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Pitch from angle with uncertainty. Plain order. outputs: pitch
     */
    public static function pitchFromAngleF32U(Measured $angle): MeasuredOut
    {
        $ffi = Native::ffi();
        $angleC = Native::measured($ffi, 'rm_measured_f32', $angle);
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_pitch_from_angle_f32_u($angleC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Slope factor with uncertainty. Plain order. outputs: slope_factor
     */
    public static function slopeFactorU(Measured $pitch): MeasuredOut
    {
        $ffi = Native::ffi();
        $pitchC = Native::measured($ffi, 'rm_measured', $pitch);
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_slope_factor_u($pitchC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Slope factor with uncertainty. Plain order. outputs: slope_factor
     */
    public static function slopeFactorF32U(Measured $pitch): MeasuredOut
    {
        $ffi = Native::ffi();
        $pitchC = Native::measured($ffi, 'rm_measured_f32', $pitch);
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_slope_factor_f32_u($pitchC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Rafter length with uncertainty. Plain order. outputs: length
     */
    public static function rafterLengthU(Measured $run, Measured $pitch): MeasuredOut
    {
        $ffi = Native::ffi();
        $runC = Native::measured($ffi, 'rm_measured', $run);
        $pitchC = Native::measured($ffi, 'rm_measured', $pitch);
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_rafter_length_u($runC, $pitchC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Rafter length with uncertainty. Plain order. outputs: length
     */
    public static function rafterLengthF32U(Measured $run, Measured $pitch): MeasuredOut
    {
        $ffi = Native::ffi();
        $runC = Native::measured($ffi, 'rm_measured_f32', $run);
        $pitchC = Native::measured($ffi, 'rm_measured_f32', $pitch);
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_rafter_length_f32_u($runC, $pitchC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Hip or valley with uncertainty. Plain order. outputs: plan_length, length, pitch, plan_angle, dihedral
     */
    public static function hipValleyU(Measured $rise, Measured $pitchA, Measured $pitchB): HipValleyMeasured
    {
        $ffi = Native::ffi();
        $riseC = Native::measured($ffi, 'rm_measured', $rise);
        $pitchAC = Native::measured($ffi, 'rm_measured', $pitchA);
        $pitchBC = Native::measured($ffi, 'rm_measured', $pitchB);
        $out = $ffi->new('rm_arch_geom_hip_valley_measured');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_hip_valley_u($riseC, $pitchAC, $pitchBC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new HipValleyMeasured(MeasuredOut::fromC($out->plan_length), MeasuredOut::fromC($out->length), MeasuredOut::fromC($out->pitch), MeasuredOut::fromC($out->plan_angle), MeasuredOut::fromC($out->dihedral));
    }

    /**
     * Hip or valley with uncertainty. Plain order. outputs: plan_length, length, pitch, plan_angle, dihedral
     */
    public static function hipValleyF32U(Measured $rise, Measured $pitchA, Measured $pitchB): HipValleyMeasured
    {
        $ffi = Native::ffi();
        $riseC = Native::measured($ffi, 'rm_measured_f32', $rise);
        $pitchAC = Native::measured($ffi, 'rm_measured_f32', $pitchA);
        $pitchBC = Native::measured($ffi, 'rm_measured_f32', $pitchB);
        $out = $ffi->new('rm_arch_geom_hip_valley_measured_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_hip_valley_f32_u($riseC, $pitchAC, $pitchBC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new HipValleyMeasured(MeasuredOut::fromC($out->plan_length), MeasuredOut::fromC($out->length), MeasuredOut::fromC($out->pitch), MeasuredOut::fromC($out->plan_angle), MeasuredOut::fromC($out->dihedral));
    }

    /**
     * Hip or valley at a corner with uncertainty. Plain order. outputs: plan_length, length, pitch, plan_angle, dihedral
     */
    public static function hipValleyAtCornerU(Measured $rise, Measured $pitchA, Measured $pitchB, Measured $corner): HipValleyAtCornerMeasured
    {
        $ffi = Native::ffi();
        $riseC = Native::measured($ffi, 'rm_measured', $rise);
        $pitchAC = Native::measured($ffi, 'rm_measured', $pitchA);
        $pitchBC = Native::measured($ffi, 'rm_measured', $pitchB);
        $cornerC = Native::measured($ffi, 'rm_measured', $corner);
        $out = $ffi->new('rm_arch_geom_hip_valley_at_corner_measured');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_hip_valley_at_corner_u($riseC, $pitchAC, $pitchBC, $cornerC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new HipValleyAtCornerMeasured(MeasuredOut::fromC($out->plan_length), MeasuredOut::fromC($out->length), MeasuredOut::fromC($out->pitch), MeasuredOut::fromC($out->plan_angle), MeasuredOut::fromC($out->dihedral));
    }

    /**
     * Hip or valley at a corner with uncertainty. Plain order. outputs: plan_length, length, pitch, plan_angle, dihedral
     */
    public static function hipValleyAtCornerF32U(Measured $rise, Measured $pitchA, Measured $pitchB, Measured $corner): HipValleyAtCornerMeasured
    {
        $ffi = Native::ffi();
        $riseC = Native::measured($ffi, 'rm_measured_f32', $rise);
        $pitchAC = Native::measured($ffi, 'rm_measured_f32', $pitchA);
        $pitchBC = Native::measured($ffi, 'rm_measured_f32', $pitchB);
        $cornerC = Native::measured($ffi, 'rm_measured_f32', $corner);
        $out = $ffi->new('rm_arch_geom_hip_valley_at_corner_measured_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_hip_valley_at_corner_f32_u($riseC, $pitchAC, $pitchBC, $cornerC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new HipValleyAtCornerMeasured(MeasuredOut::fromC($out->plan_length), MeasuredOut::fromC($out->length), MeasuredOut::fromC($out->pitch), MeasuredOut::fromC($out->plan_angle), MeasuredOut::fromC($out->dihedral));
    }

    /**
     * Roof area with uncertainty. Plain order. outputs: area
     */
    public static function roofSurfaceAreaU(Measured $planArea, Measured $pitch): MeasuredOut
    {
        $ffi = Native::ffi();
        $planAreaC = Native::measured($ffi, 'rm_measured', $planArea);
        $pitchC = Native::measured($ffi, 'rm_measured', $pitch);
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_roof_surface_area_u($planAreaC, $pitchC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Roof area with uncertainty. Plain order. outputs: area
     */
    public static function roofSurfaceAreaF32U(Measured $planArea, Measured $pitch): MeasuredOut
    {
        $ffi = Native::ffi();
        $planAreaC = Native::measured($ffi, 'rm_measured_f32', $planArea);
        $pitchC = Native::measured($ffi, 'rm_measured_f32', $pitch);
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_roof_surface_area_f32_u($planAreaC, $pitchC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Gable area with uncertainty. Plain order. outputs: area
     */
    public static function gableEndAreaU(Measured $span, Measured $pitch): MeasuredOut
    {
        $ffi = Native::ffi();
        $spanC = Native::measured($ffi, 'rm_measured', $span);
        $pitchC = Native::measured($ffi, 'rm_measured', $pitch);
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_gable_end_area_u($spanC, $pitchC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Gable area with uncertainty. Plain order. outputs: area
     */
    public static function gableEndAreaF32U(Measured $span, Measured $pitch): MeasuredOut
    {
        $ffi = Native::ffi();
        $spanC = Native::measured($ffi, 'rm_measured_f32', $span);
        $pitchC = Native::measured($ffi, 'rm_measured_f32', $pitch);
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_gable_end_area_f32_u($spanC, $pitchC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Prismoidal volume with uncertainty. Plain order. outputs: volume
     */
    public static function prismoidalVolumeU(Measured $a1, Measured $am, Measured $a2, Measured $length): MeasuredOut
    {
        $ffi = Native::ffi();
        $a1C = Native::measured($ffi, 'rm_measured', $a1);
        $amC = Native::measured($ffi, 'rm_measured', $am);
        $a2C = Native::measured($ffi, 'rm_measured', $a2);
        $lengthC = Native::measured($ffi, 'rm_measured', $length);
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_prismoidal_volume_u($a1C, $amC, $a2C, $lengthC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Prismoidal volume with uncertainty. Plain order. outputs: volume
     */
    public static function prismoidalVolumeF32U(Measured $a1, Measured $am, Measured $a2, Measured $length): MeasuredOut
    {
        $ffi = Native::ffi();
        $a1C = Native::measured($ffi, 'rm_measured_f32', $a1);
        $amC = Native::measured($ffi, 'rm_measured_f32', $am);
        $a2C = Native::measured($ffi, 'rm_measured_f32', $a2);
        $lengthC = Native::measured($ffi, 'rm_measured_f32', $length);
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_prismoidal_volume_f32_u($a1C, $amC, $a2C, $lengthC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Average end area volume with uncertainty. Plain order. outputs: volume
     */
    public static function averageEndAreaVolumeU(Measured $a1, Measured $a2, Measured $length): MeasuredOut
    {
        $ffi = Native::ffi();
        $a1C = Native::measured($ffi, 'rm_measured', $a1);
        $a2C = Native::measured($ffi, 'rm_measured', $a2);
        $lengthC = Native::measured($ffi, 'rm_measured', $length);
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_average_end_area_volume_u($a1C, $a2C, $lengthC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Average end area volume with uncertainty. Plain order. outputs: volume
     */
    public static function averageEndAreaVolumeF32U(Measured $a1, Measured $a2, Measured $length): MeasuredOut
    {
        $ffi = Native::ffi();
        $a1C = Native::measured($ffi, 'rm_measured_f32', $a1);
        $a2C = Native::measured($ffi, 'rm_measured_f32', $a2);
        $lengthC = Native::measured($ffi, 'rm_measured_f32', $length);
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_average_end_area_volume_f32_u($a1C, $a2C, $lengthC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Frustum volume with uncertainty. Plain order. outputs: volume
     */
    public static function frustumVolumeU(Measured $a1, Measured $a2, Measured $height): MeasuredOut
    {
        $ffi = Native::ffi();
        $a1C = Native::measured($ffi, 'rm_measured', $a1);
        $a2C = Native::measured($ffi, 'rm_measured', $a2);
        $heightC = Native::measured($ffi, 'rm_measured', $height);
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_frustum_volume_u($a1C, $a2C, $heightC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Frustum volume with uncertainty. Plain order. outputs: volume
     */
    public static function frustumVolumeF32U(Measured $a1, Measured $a2, Measured $height): MeasuredOut
    {
        $ffi = Native::ffi();
        $a1C = Native::measured($ffi, 'rm_measured_f32', $a1);
        $a2C = Native::measured($ffi, 'rm_measured_f32', $a2);
        $heightC = Native::measured($ffi, 'rm_measured_f32', $height);
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_frustum_volume_f32_u($a1C, $a2C, $heightC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Cone frustum volume with uncertainty. Plain order. outputs: volume
     */
    public static function coneFrustumVolumeU(Measured $r1, Measured $r2, Measured $height): MeasuredOut
    {
        $ffi = Native::ffi();
        $r1C = Native::measured($ffi, 'rm_measured', $r1);
        $r2C = Native::measured($ffi, 'rm_measured', $r2);
        $heightC = Native::measured($ffi, 'rm_measured', $height);
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_cone_frustum_volume_u($r1C, $r2C, $heightC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Cone frustum volume with uncertainty. Plain order. outputs: volume
     */
    public static function coneFrustumVolumeF32U(Measured $r1, Measured $r2, Measured $height): MeasuredOut
    {
        $ffi = Native::ffi();
        $r1C = Native::measured($ffi, 'rm_measured_f32', $r1);
        $r2C = Native::measured($ffi, 'rm_measured_f32', $r2);
        $heightC = Native::measured($ffi, 'rm_measured_f32', $height);
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_cone_frustum_volume_f32_u($r1C, $r2C, $heightC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Truncated prism volume with uncertainty. Plain order. outputs: volume
     */
    public static function truncatedPrismVolumeU(Measured $x1, Measured $y1, Measured $x2, Measured $y2, Measured $x3, Measured $y3, Measured $h1, Measured $h2, Measured $h3): MeasuredOut
    {
        $ffi = Native::ffi();
        $x1C = Native::measured($ffi, 'rm_measured', $x1);
        $y1C = Native::measured($ffi, 'rm_measured', $y1);
        $x2C = Native::measured($ffi, 'rm_measured', $x2);
        $y2C = Native::measured($ffi, 'rm_measured', $y2);
        $x3C = Native::measured($ffi, 'rm_measured', $x3);
        $y3C = Native::measured($ffi, 'rm_measured', $y3);
        $h1C = Native::measured($ffi, 'rm_measured', $h1);
        $h2C = Native::measured($ffi, 'rm_measured', $h2);
        $h3C = Native::measured($ffi, 'rm_measured', $h3);
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_truncated_prism_volume_u($x1C, $y1C, $x2C, $y2C, $x3C, $y3C, $h1C, $h2C, $h3C, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Truncated prism volume with uncertainty. Plain order. outputs: volume
     */
    public static function truncatedPrismVolumeF32U(Measured $x1, Measured $y1, Measured $x2, Measured $y2, Measured $x3, Measured $y3, Measured $h1, Measured $h2, Measured $h3): MeasuredOut
    {
        $ffi = Native::ffi();
        $x1C = Native::measured($ffi, 'rm_measured_f32', $x1);
        $y1C = Native::measured($ffi, 'rm_measured_f32', $y1);
        $x2C = Native::measured($ffi, 'rm_measured_f32', $x2);
        $y2C = Native::measured($ffi, 'rm_measured_f32', $y2);
        $x3C = Native::measured($ffi, 'rm_measured_f32', $x3);
        $y3C = Native::measured($ffi, 'rm_measured_f32', $y3);
        $h1C = Native::measured($ffi, 'rm_measured_f32', $h1);
        $h2C = Native::measured($ffi, 'rm_measured_f32', $h2);
        $h3C = Native::measured($ffi, 'rm_measured_f32', $h3);
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_truncated_prism_volume_f32_u($x1C, $y1C, $x2C, $y2C, $x3C, $y3C, $h1C, $h2C, $h3C, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Spherical cap volume with uncertainty. Plain order. outputs: volume
     */
    public static function sphericalCapVolumeU(Measured $radius, Measured $height): MeasuredOut
    {
        $ffi = Native::ffi();
        $radiusC = Native::measured($ffi, 'rm_measured', $radius);
        $heightC = Native::measured($ffi, 'rm_measured', $height);
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_spherical_cap_volume_u($radiusC, $heightC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Spherical cap volume with uncertainty. Plain order. outputs: volume
     */
    public static function sphericalCapVolumeF32U(Measured $radius, Measured $height): MeasuredOut
    {
        $ffi = Native::ffi();
        $radiusC = Native::measured($ffi, 'rm_measured_f32', $radius);
        $heightC = Native::measured($ffi, 'rm_measured_f32', $height);
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_spherical_cap_volume_f32_u($radiusC, $heightC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Arc from chord and rise with uncertainty. Plain order. outputs: radius, angle, chord, rise, arc_length, area
     */
    public static function arcFromChordRiseU(Measured $chord, Measured $rise): ArcFromChordRiseMeasured
    {
        $ffi = Native::ffi();
        $chordC = Native::measured($ffi, 'rm_measured', $chord);
        $riseC = Native::measured($ffi, 'rm_measured', $rise);
        $out = $ffi->new('rm_arch_geom_arc_from_chord_rise_measured');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_arc_from_chord_rise_u($chordC, $riseC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ArcFromChordRiseMeasured(MeasuredOut::fromC($out->radius), MeasuredOut::fromC($out->angle), MeasuredOut::fromC($out->chord), MeasuredOut::fromC($out->rise), MeasuredOut::fromC($out->arc_length), MeasuredOut::fromC($out->area));
    }

    /**
     * Arc from chord and rise with uncertainty. Plain order. outputs: radius, angle, chord, rise, arc_length, area
     */
    public static function arcFromChordRiseF32U(Measured $chord, Measured $rise): ArcFromChordRiseMeasured
    {
        $ffi = Native::ffi();
        $chordC = Native::measured($ffi, 'rm_measured_f32', $chord);
        $riseC = Native::measured($ffi, 'rm_measured_f32', $rise);
        $out = $ffi->new('rm_arch_geom_arc_from_chord_rise_measured_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_arc_from_chord_rise_f32_u($chordC, $riseC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ArcFromChordRiseMeasured(MeasuredOut::fromC($out->radius), MeasuredOut::fromC($out->angle), MeasuredOut::fromC($out->chord), MeasuredOut::fromC($out->rise), MeasuredOut::fromC($out->arc_length), MeasuredOut::fromC($out->area));
    }

    /**
     * Arc from radius and angle with uncertainty. Plain order. outputs: radius, angle, chord, rise, arc_length, area
     */
    public static function arcFromRadiusAngleU(Measured $radius, Measured $angle): ArcFromRadiusAngleMeasured
    {
        $ffi = Native::ffi();
        $radiusC = Native::measured($ffi, 'rm_measured', $radius);
        $angleC = Native::measured($ffi, 'rm_measured', $angle);
        $out = $ffi->new('rm_arch_geom_arc_from_radius_angle_measured');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_arc_from_radius_angle_u($radiusC, $angleC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ArcFromRadiusAngleMeasured(MeasuredOut::fromC($out->radius), MeasuredOut::fromC($out->angle), MeasuredOut::fromC($out->chord), MeasuredOut::fromC($out->rise), MeasuredOut::fromC($out->arc_length), MeasuredOut::fromC($out->area));
    }

    /**
     * Arc from radius and angle with uncertainty. Plain order. outputs: radius, angle, chord, rise, arc_length, area
     */
    public static function arcFromRadiusAngleF32U(Measured $radius, Measured $angle): ArcFromRadiusAngleMeasured
    {
        $ffi = Native::ffi();
        $radiusC = Native::measured($ffi, 'rm_measured_f32', $radius);
        $angleC = Native::measured($ffi, 'rm_measured_f32', $angle);
        $out = $ffi->new('rm_arch_geom_arc_from_radius_angle_measured_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_arc_from_radius_angle_f32_u($radiusC, $angleC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ArcFromRadiusAngleMeasured(MeasuredOut::fromC($out->radius), MeasuredOut::fromC($out->angle), MeasuredOut::fromC($out->chord), MeasuredOut::fromC($out->rise), MeasuredOut::fromC($out->arc_length), MeasuredOut::fromC($out->area));
    }

    /**
     * Stair layout with uncertainty; risers and treads are exact counts. Plain order. outputs: risers, riser, treads, total_run, angle, nosing_line, step_sum
     */
    public static function stairLayoutU(Measured $totalRise, Measured $maxRiser, Measured $tread): StairLayoutMeasured
    {
        $ffi = Native::ffi();
        $totalRiseC = Native::measured($ffi, 'rm_measured', $totalRise);
        $maxRiserC = Native::measured($ffi, 'rm_measured', $maxRiser);
        $treadC = Native::measured($ffi, 'rm_measured', $tread);
        $out = $ffi->new('rm_arch_geom_stair_layout_measured');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_stair_layout_u($totalRiseC, $maxRiserC, $treadC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new StairLayoutMeasured(MeasuredOut::fromC($out->risers), MeasuredOut::fromC($out->riser), MeasuredOut::fromC($out->treads), MeasuredOut::fromC($out->total_run), MeasuredOut::fromC($out->angle), MeasuredOut::fromC($out->nosing_line), MeasuredOut::fromC($out->step_sum));
    }

    /**
     * Stair layout with uncertainty; risers and treads are exact counts. Plain order. outputs: risers, riser, treads, total_run, angle, nosing_line, step_sum
     */
    public static function stairLayoutF32U(Measured $totalRise, Measured $maxRiser, Measured $tread): StairLayoutMeasured
    {
        $ffi = Native::ffi();
        $totalRiseC = Native::measured($ffi, 'rm_measured_f32', $totalRise);
        $maxRiserC = Native::measured($ffi, 'rm_measured_f32', $maxRiser);
        $treadC = Native::measured($ffi, 'rm_measured_f32', $tread);
        $out = $ffi->new('rm_arch_geom_stair_layout_measured_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_stair_layout_f32_u($totalRiseC, $maxRiserC, $treadC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new StairLayoutMeasured(MeasuredOut::fromC($out->risers), MeasuredOut::fromC($out->riser), MeasuredOut::fromC($out->treads), MeasuredOut::fromC($out->total_run), MeasuredOut::fromC($out->angle), MeasuredOut::fromC($out->nosing_line), MeasuredOut::fromC($out->step_sum));
    }

    /**
     * Spiral stair layout with uncertainty; risers and treads are exact counts. Plain order. outputs: risers, riser, treads, tread_angle, walkline_tread, walkline_angle, rise_per_turn
     */
    public static function spiralStairLayoutU(Measured $totalRise, Measured $maxRiser, Measured $turn, Measured $walklineRadius): SpiralStairLayoutMeasured
    {
        $ffi = Native::ffi();
        $totalRiseC = Native::measured($ffi, 'rm_measured', $totalRise);
        $maxRiserC = Native::measured($ffi, 'rm_measured', $maxRiser);
        $turnC = Native::measured($ffi, 'rm_measured', $turn);
        $walklineRadiusC = Native::measured($ffi, 'rm_measured', $walklineRadius);
        $out = $ffi->new('rm_arch_geom_spiral_stair_layout_measured');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_spiral_stair_layout_u($totalRiseC, $maxRiserC, $turnC, $walklineRadiusC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new SpiralStairLayoutMeasured(MeasuredOut::fromC($out->risers), MeasuredOut::fromC($out->riser), MeasuredOut::fromC($out->treads), MeasuredOut::fromC($out->tread_angle), MeasuredOut::fromC($out->walkline_tread), MeasuredOut::fromC($out->walkline_angle), MeasuredOut::fromC($out->rise_per_turn));
    }

    /**
     * Spiral stair layout with uncertainty; risers and treads are exact counts. Plain order. outputs: risers, riser, treads, tread_angle, walkline_tread, walkline_angle, rise_per_turn
     */
    public static function spiralStairLayoutF32U(Measured $totalRise, Measured $maxRiser, Measured $turn, Measured $walklineRadius): SpiralStairLayoutMeasured
    {
        $ffi = Native::ffi();
        $totalRiseC = Native::measured($ffi, 'rm_measured_f32', $totalRise);
        $maxRiserC = Native::measured($ffi, 'rm_measured_f32', $maxRiser);
        $turnC = Native::measured($ffi, 'rm_measured_f32', $turn);
        $walklineRadiusC = Native::measured($ffi, 'rm_measured_f32', $walklineRadius);
        $out = $ffi->new('rm_arch_geom_spiral_stair_layout_measured_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_spiral_stair_layout_f32_u($totalRiseC, $maxRiserC, $turnC, $walklineRadiusC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new SpiralStairLayoutMeasured(MeasuredOut::fromC($out->risers), MeasuredOut::fromC($out->riser), MeasuredOut::fromC($out->treads), MeasuredOut::fromC($out->tread_angle), MeasuredOut::fromC($out->walkline_tread), MeasuredOut::fromC($out->walkline_angle), MeasuredOut::fromC($out->rise_per_turn));
    }

    /**
     * Ramp layout with uncertainty; runs is an exact count. Plain order. outputs: runs, run_rise, run_length, slope_length, total_length, angle
     */
    public static function rampLayoutU(Measured $totalRise, Measured $maxSlope, Measured $maxRunRise, Measured $landing): RampLayoutMeasured
    {
        $ffi = Native::ffi();
        $totalRiseC = Native::measured($ffi, 'rm_measured', $totalRise);
        $maxSlopeC = Native::measured($ffi, 'rm_measured', $maxSlope);
        $maxRunRiseC = Native::measured($ffi, 'rm_measured', $maxRunRise);
        $landingC = Native::measured($ffi, 'rm_measured', $landing);
        $out = $ffi->new('rm_arch_geom_ramp_layout_measured');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_ramp_layout_u($totalRiseC, $maxSlopeC, $maxRunRiseC, $landingC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new RampLayoutMeasured(MeasuredOut::fromC($out->runs), MeasuredOut::fromC($out->run_rise), MeasuredOut::fromC($out->run_length), MeasuredOut::fromC($out->slope_length), MeasuredOut::fromC($out->total_length), MeasuredOut::fromC($out->angle));
    }

    /**
     * Ramp layout with uncertainty; runs is an exact count. Plain order. outputs: runs, run_rise, run_length, slope_length, total_length, angle
     */
    public static function rampLayoutF32U(Measured $totalRise, Measured $maxSlope, Measured $maxRunRise, Measured $landing): RampLayoutMeasured
    {
        $ffi = Native::ffi();
        $totalRiseC = Native::measured($ffi, 'rm_measured_f32', $totalRise);
        $maxSlopeC = Native::measured($ffi, 'rm_measured_f32', $maxSlope);
        $maxRunRiseC = Native::measured($ffi, 'rm_measured_f32', $maxRunRise);
        $landingC = Native::measured($ffi, 'rm_measured_f32', $landing);
        $out = $ffi->new('rm_arch_geom_ramp_layout_measured_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_ramp_layout_f32_u($totalRiseC, $maxSlopeC, $maxRunRiseC, $landingC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new RampLayoutMeasured(MeasuredOut::fromC($out->runs), MeasuredOut::fromC($out->run_rise), MeasuredOut::fromC($out->run_length), MeasuredOut::fromC($out->slope_length), MeasuredOut::fromC($out->total_length), MeasuredOut::fromC($out->angle));
    }

    /**
     * Curved ramp slopes with uncertainty. Plain order. outputs: inner, centre, outer, centre_length
     */
    public static function curvedRampSlopesU(Measured $rise, Measured $turn, Measured $centreRadius, Measured $width): CurvedRampSlopesMeasured
    {
        $ffi = Native::ffi();
        $riseC = Native::measured($ffi, 'rm_measured', $rise);
        $turnC = Native::measured($ffi, 'rm_measured', $turn);
        $centreRadiusC = Native::measured($ffi, 'rm_measured', $centreRadius);
        $widthC = Native::measured($ffi, 'rm_measured', $width);
        $out = $ffi->new('rm_arch_geom_curved_ramp_slopes_measured');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_curved_ramp_slopes_u($riseC, $turnC, $centreRadiusC, $widthC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new CurvedRampSlopesMeasured(MeasuredOut::fromC($out->inner), MeasuredOut::fromC($out->centre), MeasuredOut::fromC($out->outer), MeasuredOut::fromC($out->centre_length));
    }

    /**
     * Curved ramp slopes with uncertainty. Plain order. outputs: inner, centre, outer, centre_length
     */
    public static function curvedRampSlopesF32U(Measured $rise, Measured $turn, Measured $centreRadius, Measured $width): CurvedRampSlopesMeasured
    {
        $ffi = Native::ffi();
        $riseC = Native::measured($ffi, 'rm_measured_f32', $rise);
        $turnC = Native::measured($ffi, 'rm_measured_f32', $turn);
        $centreRadiusC = Native::measured($ffi, 'rm_measured_f32', $centreRadius);
        $widthC = Native::measured($ffi, 'rm_measured_f32', $width);
        $out = $ffi->new('rm_arch_geom_curved_ramp_slopes_measured_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_curved_ramp_slopes_f32_u($riseC, $turnC, $centreRadiusC, $widthC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new CurvedRampSlopesMeasured(MeasuredOut::fromC($out->inner), MeasuredOut::fromC($out->centre), MeasuredOut::fromC($out->outer), MeasuredOut::fromC($out->centre_length));
    }

    /**
     * Resultant slope with uncertainty. Plain order. outputs: slope
     */
    public static function resultantSlopeU(Measured $running, Measured $cross): MeasuredOut
    {
        $ffi = Native::ffi();
        $runningC = Native::measured($ffi, 'rm_measured', $running);
        $crossC = Native::measured($ffi, 'rm_measured', $cross);
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_resultant_slope_u($runningC, $crossC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Resultant slope with uncertainty. Plain order. outputs: slope
     */
    public static function resultantSlopeF32U(Measured $running, Measured $cross): MeasuredOut
    {
        $ffi = Native::ffi();
        $runningC = Native::measured($ffi, 'rm_measured_f32', $running);
        $crossC = Native::measured($ffi, 'rm_measured_f32', $cross);
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_resultant_slope_f32_u($runningC, $crossC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Shadow angles with uncertainty; facing is an exact 0 or 1. Plain order. outputs: horizontal, vertical, facing
     */
    public static function shadowAnglesU(Measured $altitude, Measured $azimuth, Measured $wallAzimuth): ShadowAnglesMeasured
    {
        $ffi = Native::ffi();
        $altitudeC = Native::measured($ffi, 'rm_measured', $altitude);
        $azimuthC = Native::measured($ffi, 'rm_measured', $azimuth);
        $wallAzimuthC = Native::measured($ffi, 'rm_measured', $wallAzimuth);
        $out = $ffi->new('rm_arch_geom_shadow_angles_measured');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_shadow_angles_u($altitudeC, $azimuthC, $wallAzimuthC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ShadowAnglesMeasured(MeasuredOut::fromC($out->horizontal), MeasuredOut::fromC($out->vertical), MeasuredOut::fromC($out->facing));
    }

    /**
     * Shadow angles with uncertainty; facing is an exact 0 or 1. Plain order. outputs: horizontal, vertical, facing
     */
    public static function shadowAnglesF32U(Measured $altitude, Measured $azimuth, Measured $wallAzimuth): ShadowAnglesMeasured
    {
        $ffi = Native::ffi();
        $altitudeC = Native::measured($ffi, 'rm_measured_f32', $altitude);
        $azimuthC = Native::measured($ffi, 'rm_measured_f32', $azimuth);
        $wallAzimuthC = Native::measured($ffi, 'rm_measured_f32', $wallAzimuth);
        $out = $ffi->new('rm_arch_geom_shadow_angles_measured_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_shadow_angles_f32_u($altitudeC, $azimuthC, $wallAzimuthC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ShadowAnglesMeasured(MeasuredOut::fromC($out->horizontal), MeasuredOut::fromC($out->vertical), MeasuredOut::fromC($out->facing));
    }

    /**
     * Overhang shade fraction with uncertainty. Plain order. outputs: fraction
     */
    public static function overhangShadeU(Measured $projection, Measured $gap, Measured $height, Measured $verticalAngle): MeasuredOut
    {
        $ffi = Native::ffi();
        $projectionC = Native::measured($ffi, 'rm_measured', $projection);
        $gapC = Native::measured($ffi, 'rm_measured', $gap);
        $heightC = Native::measured($ffi, 'rm_measured', $height);
        $verticalAngleC = Native::measured($ffi, 'rm_measured', $verticalAngle);
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_overhang_shade_u($projectionC, $gapC, $heightC, $verticalAngleC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Overhang shade fraction with uncertainty. Plain order. outputs: fraction
     */
    public static function overhangShadeF32U(Measured $projection, Measured $gap, Measured $height, Measured $verticalAngle): MeasuredOut
    {
        $ffi = Native::ffi();
        $projectionC = Native::measured($ffi, 'rm_measured_f32', $projection);
        $gapC = Native::measured($ffi, 'rm_measured_f32', $gap);
        $heightC = Native::measured($ffi, 'rm_measured_f32', $height);
        $verticalAngleC = Native::measured($ffi, 'rm_measured_f32', $verticalAngle);
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_overhang_shade_f32_u($projectionC, $gapC, $heightC, $verticalAngleC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Overhang projection with uncertainty. Plain order. outputs: projection
     */
    public static function overhangProjectionU(Measured $gap, Measured $height, Measured $verticalAngle, Measured $fraction): MeasuredOut
    {
        $ffi = Native::ffi();
        $gapC = Native::measured($ffi, 'rm_measured', $gap);
        $heightC = Native::measured($ffi, 'rm_measured', $height);
        $verticalAngleC = Native::measured($ffi, 'rm_measured', $verticalAngle);
        $fractionC = Native::measured($ffi, 'rm_measured', $fraction);
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_overhang_projection_u($gapC, $heightC, $verticalAngleC, $fractionC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Overhang projection with uncertainty. Plain order. outputs: projection
     */
    public static function overhangProjectionF32U(Measured $gap, Measured $height, Measured $verticalAngle, Measured $fraction): MeasuredOut
    {
        $ffi = Native::ffi();
        $gapC = Native::measured($ffi, 'rm_measured_f32', $gap);
        $heightC = Native::measured($ffi, 'rm_measured_f32', $height);
        $verticalAngleC = Native::measured($ffi, 'rm_measured_f32', $verticalAngle);
        $fractionC = Native::measured($ffi, 'rm_measured_f32', $fraction);
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_overhang_projection_f32_u($gapC, $heightC, $verticalAngleC, $fractionC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Fin shade fraction with uncertainty. Plain order. outputs: fraction
     */
    public static function finShadeU(Measured $projection, Measured $gap, Measured $width, Measured $horizontalAngle): MeasuredOut
    {
        $ffi = Native::ffi();
        $projectionC = Native::measured($ffi, 'rm_measured', $projection);
        $gapC = Native::measured($ffi, 'rm_measured', $gap);
        $widthC = Native::measured($ffi, 'rm_measured', $width);
        $horizontalAngleC = Native::measured($ffi, 'rm_measured', $horizontalAngle);
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_fin_shade_u($projectionC, $gapC, $widthC, $horizontalAngleC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Fin shade fraction with uncertainty. Plain order. outputs: fraction
     */
    public static function finShadeF32U(Measured $projection, Measured $gap, Measured $width, Measured $horizontalAngle): MeasuredOut
    {
        $ffi = Native::ffi();
        $projectionC = Native::measured($ffi, 'rm_measured_f32', $projection);
        $gapC = Native::measured($ffi, 'rm_measured_f32', $gap);
        $widthC = Native::measured($ffi, 'rm_measured_f32', $width);
        $horizontalAngleC = Native::measured($ffi, 'rm_measured_f32', $horizontalAngle);
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_fin_shade_f32_u($projectionC, $gapC, $widthC, $horizontalAngleC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Finite overhang shade with uncertainty; the plate fields come first. Plain order. outputs: fraction
     */
    public static function finiteOverhangShadeU(MeasuredOverhang $overhang, Measured $width, Measured $height, Measured $verticalAngle, Measured $horizontalAngle): MeasuredOut
    {
        $ffi = Native::ffi();
        $overhangC = $ffi->new('rm_arch_geom_measured_overhang');
        $overhangC->projection->value = $overhang->projection->value;
        $overhangC->projection->std_dev = $overhang->projection->stdDev;
        $overhangC->gap->value = $overhang->gap->value;
        $overhangC->gap->std_dev = $overhang->gap->stdDev;
        $overhangC->left->value = $overhang->left->value;
        $overhangC->left->std_dev = $overhang->left->stdDev;
        $overhangC->right->value = $overhang->right->value;
        $overhangC->right->std_dev = $overhang->right->stdDev;
        $widthC = Native::measured($ffi, 'rm_measured', $width);
        $heightC = Native::measured($ffi, 'rm_measured', $height);
        $verticalAngleC = Native::measured($ffi, 'rm_measured', $verticalAngle);
        $horizontalAngleC = Native::measured($ffi, 'rm_measured', $horizontalAngle);
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_finite_overhang_shade_u(FFI::addr($overhangC), $widthC, $heightC, $verticalAngleC, $horizontalAngleC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Finite overhang shade with uncertainty; the plate fields come first. Plain order. outputs: fraction
     */
    public static function finiteOverhangShadeF32U(MeasuredOverhang $overhang, Measured $width, Measured $height, Measured $verticalAngle, Measured $horizontalAngle): MeasuredOut
    {
        $ffi = Native::ffi();
        $overhangC = $ffi->new('rm_arch_geom_measured_overhang_f32');
        $overhangC->projection->value = $overhang->projection->value;
        $overhangC->projection->std_dev = $overhang->projection->stdDev;
        $overhangC->gap->value = $overhang->gap->value;
        $overhangC->gap->std_dev = $overhang->gap->stdDev;
        $overhangC->left->value = $overhang->left->value;
        $overhangC->left->std_dev = $overhang->left->stdDev;
        $overhangC->right->value = $overhang->right->value;
        $overhangC->right->std_dev = $overhang->right->stdDev;
        $widthC = Native::measured($ffi, 'rm_measured_f32', $width);
        $heightC = Native::measured($ffi, 'rm_measured_f32', $height);
        $verticalAngleC = Native::measured($ffi, 'rm_measured_f32', $verticalAngle);
        $horizontalAngleC = Native::measured($ffi, 'rm_measured_f32', $horizontalAngle);
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_finite_overhang_shade_f32_u(FFI::addr($overhangC), $widthC, $heightC, $verticalAngleC, $horizontalAngleC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Overhang and fins shade with uncertainty; the plate fields come first. Plain order. outputs: fraction
     */
    public static function overhangFinsShadeU(MeasuredOverhang $overhang, Measured $finProjection, Measured $width, Measured $height, Measured $verticalAngle, Measured $horizontalAngle): MeasuredOut
    {
        $ffi = Native::ffi();
        $overhangC = $ffi->new('rm_arch_geom_measured_overhang');
        $overhangC->projection->value = $overhang->projection->value;
        $overhangC->projection->std_dev = $overhang->projection->stdDev;
        $overhangC->gap->value = $overhang->gap->value;
        $overhangC->gap->std_dev = $overhang->gap->stdDev;
        $overhangC->left->value = $overhang->left->value;
        $overhangC->left->std_dev = $overhang->left->stdDev;
        $overhangC->right->value = $overhang->right->value;
        $overhangC->right->std_dev = $overhang->right->stdDev;
        $finProjectionC = Native::measured($ffi, 'rm_measured', $finProjection);
        $widthC = Native::measured($ffi, 'rm_measured', $width);
        $heightC = Native::measured($ffi, 'rm_measured', $height);
        $verticalAngleC = Native::measured($ffi, 'rm_measured', $verticalAngle);
        $horizontalAngleC = Native::measured($ffi, 'rm_measured', $horizontalAngle);
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_overhang_fins_shade_u(FFI::addr($overhangC), $finProjectionC, $widthC, $heightC, $verticalAngleC, $horizontalAngleC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Overhang and fins shade with uncertainty; the plate fields come first. Plain order. outputs: fraction
     */
    public static function overhangFinsShadeF32U(MeasuredOverhang $overhang, Measured $finProjection, Measured $width, Measured $height, Measured $verticalAngle, Measured $horizontalAngle): MeasuredOut
    {
        $ffi = Native::ffi();
        $overhangC = $ffi->new('rm_arch_geom_measured_overhang_f32');
        $overhangC->projection->value = $overhang->projection->value;
        $overhangC->projection->std_dev = $overhang->projection->stdDev;
        $overhangC->gap->value = $overhang->gap->value;
        $overhangC->gap->std_dev = $overhang->gap->stdDev;
        $overhangC->left->value = $overhang->left->value;
        $overhangC->left->std_dev = $overhang->left->stdDev;
        $overhangC->right->value = $overhang->right->value;
        $overhangC->right->std_dev = $overhang->right->stdDev;
        $finProjectionC = Native::measured($ffi, 'rm_measured_f32', $finProjection);
        $widthC = Native::measured($ffi, 'rm_measured_f32', $width);
        $heightC = Native::measured($ffi, 'rm_measured_f32', $height);
        $verticalAngleC = Native::measured($ffi, 'rm_measured_f32', $verticalAngle);
        $horizontalAngleC = Native::measured($ffi, 'rm_measured_f32', $horizontalAngle);
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_overhang_fins_shade_f32_u(FFI::addr($overhangC), $finProjectionC, $widthC, $heightC, $verticalAngleC, $horizontalAngleC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Rafter cuts with uncertainty. Plain order. outputs: backing_a, backing_b, side_cut_a, side_cut_b
     */
    public static function rafterCutsU(Measured $pitchA, Measured $pitchB): RafterCutsMeasured
    {
        $ffi = Native::ffi();
        $pitchAC = Native::measured($ffi, 'rm_measured', $pitchA);
        $pitchBC = Native::measured($ffi, 'rm_measured', $pitchB);
        $out = $ffi->new('rm_arch_geom_rafter_cuts_measured');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_rafter_cuts_u($pitchAC, $pitchBC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new RafterCutsMeasured(MeasuredOut::fromC($out->backing_a), MeasuredOut::fromC($out->backing_b), MeasuredOut::fromC($out->side_cut_a), MeasuredOut::fromC($out->side_cut_b));
    }

    /**
     * Rafter cuts with uncertainty. Plain order. outputs: backing_a, backing_b, side_cut_a, side_cut_b
     */
    public static function rafterCutsF32U(Measured $pitchA, Measured $pitchB): RafterCutsMeasured
    {
        $ffi = Native::ffi();
        $pitchAC = Native::measured($ffi, 'rm_measured_f32', $pitchA);
        $pitchBC = Native::measured($ffi, 'rm_measured_f32', $pitchB);
        $out = $ffi->new('rm_arch_geom_rafter_cuts_measured_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_rafter_cuts_f32_u($pitchAC, $pitchBC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new RafterCutsMeasured(MeasuredOut::fromC($out->backing_a), MeasuredOut::fromC($out->backing_b), MeasuredOut::fromC($out->side_cut_a), MeasuredOut::fromC($out->side_cut_b));
    }

    /**
     * Winder tread with uncertainty. Plain order. outputs: narrow_width, walkline_width, wide_width, area
     */
    public static function winderTreadU(Measured $angle, Measured $innerDistance, Measured $stairWidth, Measured $walklineDistance): WinderTreadMeasured
    {
        $ffi = Native::ffi();
        $angleC = Native::measured($ffi, 'rm_measured', $angle);
        $innerDistanceC = Native::measured($ffi, 'rm_measured', $innerDistance);
        $stairWidthC = Native::measured($ffi, 'rm_measured', $stairWidth);
        $walklineDistanceC = Native::measured($ffi, 'rm_measured', $walklineDistance);
        $out = $ffi->new('rm_arch_geom_winder_tread_measured');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_winder_tread_u($angleC, $innerDistanceC, $stairWidthC, $walklineDistanceC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new WinderTreadMeasured(MeasuredOut::fromC($out->narrow_width), MeasuredOut::fromC($out->walkline_width), MeasuredOut::fromC($out->wide_width), MeasuredOut::fromC($out->area));
    }

    /**
     * Winder tread with uncertainty. Plain order. outputs: narrow_width, walkline_width, wide_width, area
     */
    public static function winderTreadF32U(Measured $angle, Measured $innerDistance, Measured $stairWidth, Measured $walklineDistance): WinderTreadMeasured
    {
        $ffi = Native::ffi();
        $angleC = Native::measured($ffi, 'rm_measured_f32', $angle);
        $innerDistanceC = Native::measured($ffi, 'rm_measured_f32', $innerDistance);
        $stairWidthC = Native::measured($ffi, 'rm_measured_f32', $stairWidth);
        $walklineDistanceC = Native::measured($ffi, 'rm_measured_f32', $walklineDistance);
        $out = $ffi->new('rm_arch_geom_winder_tread_measured_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_winder_tread_f32_u($angleC, $innerDistanceC, $stairWidthC, $walklineDistanceC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new WinderTreadMeasured(MeasuredOut::fromC($out->narrow_width), MeasuredOut::fromC($out->walkline_width), MeasuredOut::fromC($out->wide_width), MeasuredOut::fromC($out->area));
    }

    /**
     * Flight clear height with uncertainty. Plain order. outputs: vertical, normal
     */
    public static function flightClearHeightU(Measured $totalRise, Measured $totalRun, Measured $openingStart, Measured $openingHeight): FlightClearHeightMeasured
    {
        $ffi = Native::ffi();
        $totalRiseC = Native::measured($ffi, 'rm_measured', $totalRise);
        $totalRunC = Native::measured($ffi, 'rm_measured', $totalRun);
        $openingStartC = Native::measured($ffi, 'rm_measured', $openingStart);
        $openingHeightC = Native::measured($ffi, 'rm_measured', $openingHeight);
        $out = $ffi->new('rm_arch_geom_flight_clear_height_measured');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_flight_clear_height_u($totalRiseC, $totalRunC, $openingStartC, $openingHeightC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new FlightClearHeightMeasured(MeasuredOut::fromC($out->vertical), MeasuredOut::fromC($out->normal));
    }

    /**
     * Flight clear height with uncertainty. Plain order. outputs: vertical, normal
     */
    public static function flightClearHeightF32U(Measured $totalRise, Measured $totalRun, Measured $openingStart, Measured $openingHeight): FlightClearHeightMeasured
    {
        $ffi = Native::ffi();
        $totalRiseC = Native::measured($ffi, 'rm_measured_f32', $totalRise);
        $totalRunC = Native::measured($ffi, 'rm_measured_f32', $totalRun);
        $openingStartC = Native::measured($ffi, 'rm_measured_f32', $openingStart);
        $openingHeightC = Native::measured($ffi, 'rm_measured_f32', $openingHeight);
        $out = $ffi->new('rm_arch_geom_flight_clear_height_measured_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_flight_clear_height_f32_u($totalRiseC, $totalRunC, $openingStartC, $openingHeightC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new FlightClearHeightMeasured(MeasuredOut::fromC($out->vertical), MeasuredOut::fromC($out->normal));
    }

    /**
     * Winder clear height with uncertainty. Plain order. outputs: clear_height
     */
    public static function winderClearHeightU(Measured $turn, Measured $winderRise, Measured $openingAngle, Measured $openingHeight): MeasuredOut
    {
        $ffi = Native::ffi();
        $turnC = Native::measured($ffi, 'rm_measured', $turn);
        $winderRiseC = Native::measured($ffi, 'rm_measured', $winderRise);
        $openingAngleC = Native::measured($ffi, 'rm_measured', $openingAngle);
        $openingHeightC = Native::measured($ffi, 'rm_measured', $openingHeight);
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_winder_clear_height_u($turnC, $winderRiseC, $openingAngleC, $openingHeightC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Winder clear height with uncertainty. Plain order. outputs: clear_height
     */
    public static function winderClearHeightF32U(Measured $turn, Measured $winderRise, Measured $openingAngle, Measured $openingHeight): MeasuredOut
    {
        $ffi = Native::ffi();
        $turnC = Native::measured($ffi, 'rm_measured_f32', $turn);
        $winderRiseC = Native::measured($ffi, 'rm_measured_f32', $winderRise);
        $openingAngleC = Native::measured($ffi, 'rm_measured_f32', $openingAngle);
        $openingHeightC = Native::measured($ffi, 'rm_measured_f32', $openingHeight);
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_winder_clear_height_f32_u($turnC, $winderRiseC, $openingAngleC, $openingHeightC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Headroom opening start with uncertainty. Plain order. outputs: opening_start
     */
    public static function headroomOpeningStartU(Measured $totalRise, Measured $totalRun, Measured $openingHeight, Measured $minClear): MeasuredOut
    {
        $ffi = Native::ffi();
        $totalRiseC = Native::measured($ffi, 'rm_measured', $totalRise);
        $totalRunC = Native::measured($ffi, 'rm_measured', $totalRun);
        $openingHeightC = Native::measured($ffi, 'rm_measured', $openingHeight);
        $minClearC = Native::measured($ffi, 'rm_measured', $minClear);
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_headroom_opening_start_u($totalRiseC, $totalRunC, $openingHeightC, $minClearC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Headroom opening start with uncertainty. Plain order. outputs: opening_start
     */
    public static function headroomOpeningStartF32U(Measured $totalRise, Measured $totalRun, Measured $openingHeight, Measured $minClear): MeasuredOut
    {
        $ffi = Native::ffi();
        $totalRiseC = Native::measured($ffi, 'rm_measured_f32', $totalRise);
        $totalRunC = Native::measured($ffi, 'rm_measured_f32', $totalRun);
        $openingHeightC = Native::measured($ffi, 'rm_measured_f32', $openingHeight);
        $minClearC = Native::measured($ffi, 'rm_measured_f32', $minClear);
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_headroom_opening_start_f32_u($totalRiseC, $totalRunC, $openingHeightC, $minClearC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Stair landings with uncertainty; risers and flights are exact counts. Plain order. outputs: risers, flights, riser, landing_height, total_run
     */
    public static function stairLandingsU(Measured $totalRise, Measured $maxRiser, Measured $maxFlightRise, Measured $treadDepth, Measured $landingDepth): StairLandingsMeasured
    {
        $ffi = Native::ffi();
        $totalRiseC = Native::measured($ffi, 'rm_measured', $totalRise);
        $maxRiserC = Native::measured($ffi, 'rm_measured', $maxRiser);
        $maxFlightRiseC = Native::measured($ffi, 'rm_measured', $maxFlightRise);
        $treadDepthC = Native::measured($ffi, 'rm_measured', $treadDepth);
        $landingDepthC = Native::measured($ffi, 'rm_measured', $landingDepth);
        $out = $ffi->new('rm_arch_geom_stair_landings_measured');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_stair_landings_u($totalRiseC, $maxRiserC, $maxFlightRiseC, $treadDepthC, $landingDepthC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new StairLandingsMeasured(MeasuredOut::fromC($out->risers), MeasuredOut::fromC($out->flights), MeasuredOut::fromC($out->riser), MeasuredOut::fromC($out->landing_height), MeasuredOut::fromC($out->total_run));
    }

    /**
     * Stair landings with uncertainty; risers and flights are exact counts. Plain order. outputs: risers, flights, riser, landing_height, total_run
     */
    public static function stairLandingsF32U(Measured $totalRise, Measured $maxRiser, Measured $maxFlightRise, Measured $treadDepth, Measured $landingDepth): StairLandingsMeasured
    {
        $ffi = Native::ffi();
        $totalRiseC = Native::measured($ffi, 'rm_measured_f32', $totalRise);
        $maxRiserC = Native::measured($ffi, 'rm_measured_f32', $maxRiser);
        $maxFlightRiseC = Native::measured($ffi, 'rm_measured_f32', $maxFlightRise);
        $treadDepthC = Native::measured($ffi, 'rm_measured_f32', $treadDepth);
        $landingDepthC = Native::measured($ffi, 'rm_measured_f32', $landingDepth);
        $out = $ffi->new('rm_arch_geom_stair_landings_measured_f32');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $ffi->rm_arch_geom_stair_landings_f32_u($totalRiseC, $maxRiserC, $maxFlightRiseC, $treadDepthC, $landingDepthC, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new StairLandingsMeasured(MeasuredOut::fromC($out->risers), MeasuredOut::fromC($out->flights), MeasuredOut::fromC($out->riser), MeasuredOut::fromC($out->landing_height), MeasuredOut::fromC($out->total_run));
    }
}

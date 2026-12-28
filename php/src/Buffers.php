<?php

declare(strict_types=1);

namespace RiceMath\ArchGeom;

use FFI;

/** Calls whose C function needs a buffer that the caller sizes. */
final class Buffers
{
    private const MAX_GROUPS = 1024;

    /**
     * The rafter groups of a hip roof over a rectangle (length, width and spacing in length units).
     *
     * @return list<RafterGroup>
     */
    public static function hipRoofFraming(float $length, float $width, float $pitch, float $spacing): array
    {
        return self::framing('', $length, $width, $pitch, $spacing);
    }

    /**
     * The same call in single precision.
     *
     * @return list<RafterGroup>
     */
    public static function hipRoofFramingF32(float $length, float $width, float $pitch, float $spacing): array
    {
        return self::framing('_f32', $length, $width, $pitch, $spacing);
    }

    /** @return list<RafterGroup> */
    private static function framing(string $sfx, float $length, float $width, float $pitch, float $spacing): array
    {
        $ffi = Native::ffi();
        $groups = $ffi->new("rm_archgeom_rafter_group{$sfx}[" . self::MAX_GROUPS . ']');
        $written = $ffi->new('size_t');
        $detail = $ffi->new('rm_archgeom_error_detail');
        $name = "rm_archgeom_hip_roof_framing{$sfx}";
        $code = $sfx === ''
            ? $ffi->rm_archgeom_hip_roof_framing($length, $width, $pitch, $spacing, $groups, self::MAX_GROUPS, FFI::addr($written), FFI::addr($detail))
            : $ffi->rm_archgeom_hip_roof_framing_f32($length, $width, $pitch, $spacing, $groups, self::MAX_GROUPS, FFI::addr($written), FFI::addr($detail));
        Native::check($code, $detail);
        $list = [];
        for ($i = 0; $i < $written->cdata; $i++) {
            $list[] = new RafterGroup($groups[$i]->kind, $groups[$i]->count, $groups[$i]->length);
        }
        return $list;
    }

    /** The shaded area of each window of a grid, and the sum, in squared length units. */
    public static function windowGridShade(
        FiniteOverhang $overhang,
        float $finProjection,
        WindowGrid $grid,
        float $verticalAngle,
        float $horizontalAngle,
    ): WindowGridShade {
        return self::gridShade('', $overhang, $finProjection, $grid, [$verticalAngle, $horizontalAngle]);
    }

    /** The same call in single precision. */
    public static function windowGridShadeF32(
        FiniteOverhang $overhang,
        float $finProjection,
        WindowGrid $grid,
        float $verticalAngle,
        float $horizontalAngle,
    ): WindowGridShade {
        return self::gridShade('_f32', $overhang, $finProjection, $grid, [$verticalAngle, $horizontalAngle]);
    }

    /** @param array{0: float, 1: float} $angles */
    private static function gridShade(string $sfx, FiniteOverhang $o, float $fin, WindowGrid $g, array $angles): WindowGridShade
    {
        $ffi = Native::ffi();
        $count = max(1, $g->rows * $g->columns);
        $real = $sfx === '' ? 'double' : 'float';
        $po = $ffi->new("rm_archgeom_finite_overhang{$sfx}");
        $po->projection = $o->projection;
        $po->gap = $o->gap;
        $po->left = $o->left;
        $po->right = $o->right;
        $pg = $ffi->new("rm_archgeom_window_grid{$sfx}");
        $pg->window_width = $g->windowWidth;
        $pg->window_height = $g->windowHeight;
        $pg->spacing_x = $g->spacingX;
        $pg->spacing_y = $g->spacingY;
        $pg->columns = $g->columns;
        $pg->rows = $g->rows;
        $cells = $ffi->new("{$real}[{$count}]");
        $out = $ffi->new($real);
        $detail = $ffi->new('rm_archgeom_error_detail');
        $code = $sfx === ''
            ? $ffi->rm_archgeom_window_grid_shade(FFI::addr($po), $fin, FFI::addr($pg), $angles[0], $angles[1], $cells, $count, FFI::addr($out), FFI::addr($detail))
            : $ffi->rm_archgeom_window_grid_shade_f32(FFI::addr($po), $fin, FFI::addr($pg), $angles[0], $angles[1], $cells, $count, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        $list = [];
        for ($i = 0; $i < $g->rows * $g->columns; $i++) {
            $list[] = $cells[$i];
        }
        return new WindowGridShade($list, $out->cdata);
    }
}

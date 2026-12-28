<?php

declare(strict_types=1);

namespace RiceMath\ArchGeom;

use FFI;
use FFI\CData;
use Throwable;

/** Loads the C library and turns its error codes into exceptions. */
final class Native
{
    private static ?FFI $ffi = null;

    /** The file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_arch_geom_capi.dylib',
            'Windows' => 'ricemath_arch_geom_capi.dll',
            default => 'libricemath_arch_geom_capi.so',
        };
    }

    /** The places that the loader tries, in order. */
    public static function candidates(): array
    {
        $list = [];
        $env = getenv('RICEMATH_ARCH_GEOM_LIB');
        if (is_string($env) && $env !== '') {
            $list[] = $env;
        }
        $list[] = dirname(__DIR__) . '/lib/' . self::fileName();
        $list[] = self::fileName();
        return $list;
    }

    /** The FFI object of the C library. */
    public static function ffi(): FFI
    {
        return self::$ffi ??= self::load();
    }

    private static function load(): FFI
    {
        if (!extension_loaded('ffi')) {
            throw new ArchGeomException(ErrorKind::LoadFailed, '', 'the PHP extension ffi is not loaded');
        }
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach (self::candidates() as $path) {
            $isFile = str_contains($path, '/') || str_contains($path, '\\');
            if ($isFile && !is_file($path)) {
                $tried[] = $path . ' (no such file)';
                continue;
            }
            try {
                return FFI::cdef($declarations, $path);
            } catch (Throwable $e) {
                $tried[] = $path . ' (' . $e->getMessage() . ')';
            }
        }
        $hint = 'Set RICEMATH_ARCH_GEOM_LIB to the C library file and set ffi.enable to 1 (or preload).';
        throw new ArchGeomException(
            ErrorKind::LoadFailed,
            'RICEMATH_ARCH_GEOM_LIB',
            'the C library was not loaded. Tried: ' . implode('; ', $tried) . '. ' . $hint,
        );
    }

    /** The version text of the C library. */
    public static function version(): string
    {
        return (string) self::ffi()->rm_archgeom_version();
    }

    /** The static text of a note of an uncertain result. */
    public static function noteText(int $note): string
    {
        return (string) self::ffi()->rm_arch_geom_note_text($note);
    }

    /** Throw an exception when a call did not succeed. */
    public static function check(int $code, CData $detail): void
    {
        if ($code === 0) {
            return;
        }
        $ffi = self::ffi();
        $kind = ErrorKind::tryFrom($ffi->rm_archgeom_error_kind($code)) ?? ErrorKind::UnknownError;
        $set = $detail->set;
        $reason = FFI::string($detail->reason);
        if ($reason === '') {
            $reason = (string) $ffi->rm_archgeom_error_kind_name($code);
        }
        throw new ArchGeomException(
            $kind,
            FFI::string($detail->field),
            $reason,
            intdiv($code, 256) - 1,
            ($set & 1) !== 0 ? (int) $detail->expected : null,
            ($set & 2) !== 0 ? (int) $detail->found : null,
            ($set & 4) !== 0 ? (int) $detail->index : null,
            ($set & 8) !== 0 ? (float) $detail->expected_value : null,
            ($set & 16) !== 0 ? (float) $detail->found_value : null,
        );
    }

    /** Make a measured number of the C library. */
    public static function measured(FFI $ffi, string $type, Measured $m): CData
    {
        $c = $ffi->new($type);
        $c->value = $m->value;
        $c->std_dev = $m->stdDev;
        return $c;
    }

    /** Make an array of measured numbers of the C library. */
    public static function measuredList(FFI $ffi, string $type, array $inputs, int $count): CData
    {
        if (count($inputs) !== $count) {
            throw new ArchGeomException(
                ErrorKind::InvalidInput,
                'inputs',
                "expected {$count} measured inputs, found " . count($inputs),
                0,
                $count,
                count($inputs),
            );
        }
        $c = $ffi->new("{$type}[{$count}]");
        $i = 0;
        foreach ($inputs as $m) {
            if (!$m instanceof Measured) {
                throw new ArchGeomException(ErrorKind::InvalidInput, 'inputs', 'each input must be a Measured', 0, null, null, $i);
            }
            $c[$i]->value = $m->value;
            $c[$i]->std_dev = $m->stdDev;
            $i++;
        }
        return $c;
    }

    /** Make the correlation matrix of the C library, or null for independent inputs. */
    public static function correlation(FFI $ffi, string $type, ?array $matrix, int $inputs): ?CData
    {
        return $matrix === null ? null : self::numbers($ffi, $type, $matrix, $inputs * $inputs);
    }

    /** Read the measured results of the C library. */
    public static function measuredOutList(CData $out, int $count): array
    {
        $list = [];
        for ($i = 0; $i < $count; $i++) {
            $list[] = MeasuredOut::fromC($out[$i]);
        }
        return $list;
    }

    /** Copy PHP numbers to an array of the C library. */
    public static function numbers(FFI $ffi, string $type, array $values, ?int $exact = null): CData
    {
        $count = count($values);
        if ($exact !== null && $count !== $exact) {
            throw new ArchGeomException(
                ErrorKind::InvalidInput,
                '',
                "expected {$exact} numbers, found {$count}",
                -1,
                $exact,
                $count,
            );
        }
        $c = $ffi->new("{$type}[" . max(1, $count) . ']');
        $i = 0;
        foreach ($values as $v) {
            $c[$i++] = (float) $v;
        }
        return $c;
    }
}

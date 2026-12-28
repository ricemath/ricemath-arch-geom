<?php

declare(strict_types=1);

// Replays the case files that the Java replay test reads, with the same tolerances.

require __DIR__ . '/check.php';

use RiceMath\ArchGeom\{ArchGeom, ArchGeomException, Buffers, ErrorKind, FiniteOverhang, StairLimits, WindowGrid};

function num(string $text): float
{
    return match (strtolower($text)) {
        'nan' => NAN,
        'inf' => INF,
        '-inf' => -INF,
        default => (float) $text,
    };
}

/** The camel case name of a snake case name. */
function camelName(string $name): string
{
    return lcfirst(str_replace('_', '', ucwords($name, '_')));
}

/** Match the shared Rust replay: a last unpaired coordinate is not a vertex. */
function vertices(array $a, int $from): array
{
    $v = array_slice($a, $from);
    return array_slice($v, 0, intdiv(count($v), 2) * 2);
}

/** Flatten a result to numbers. */
function flat(mixed $value): array
{
    if (is_float($value) || is_int($value)) {
        return [(float) $value];
    }
    if (is_array($value)) {
        $values = [(float) count($value)];
        foreach ($value as $group) {
            array_push($values, ...flat($group));
        }
        return $values;
    }
    return array_map(static fn ($x) => (float) $x, $value->toArray());
}

/** Call the PHP function for one case. */
function run(string $name, array $a, string $sfx): array
{
    $m = camelName($name) . $sfx;
    $call = static fn (array $args) => ArchGeom::$m(...$args);
    switch ($name) {
        case 'stair_check':
            return flat(ArchGeom::$m($a[0], $a[1], new StairLimits(...array_slice($a, 2, 6))));
        case 'polygon_props':
            return flat(ArchGeom::$m(vertices($a, 0)));
        case 'polygon_volume_under_plane':
            return flat(ArchGeom::$m(vertices($a, 3), $a[0], $a[1], $a[2]));
        case 'hip_roof_framing':
            return flat(Buffers::$m($a[0], $a[1], $a[2], $a[3]));
        case 'overhang_fins_shade':
            $plate = new FiniteOverhang($a[0], $a[1], $a[2], $a[3]);
            return [ArchGeom::$m($plate, $a[4], $a[5], $a[6], $a[11], $a[12]) * $a[5] * $a[6]];
        case 'window_grid_shade':
            $plate = new FiniteOverhang($a[0], $a[1], $a[2], $a[3]);
            $grid = new WindowGrid($a[5], $a[6], $a[7], $a[8], (int) $a[9], (int) $a[10]);
            return flat(Buffers::$m($plate, $a[4], $grid, $a[11], $a[12]));
        default:
            $count = (new ReflectionMethod(ArchGeom::class, $m))->getNumberOfParameters();
            return flat($call(array_slice($a, 0, $count)));
    }
}

$rows = [];

function replay(string $file, bool $f32): void
{
    global $rows;
    $header = true;
    $eps = $f32 ? 2.0 ** -23 : 2.0 ** -52;
    foreach (file($file, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if ($line === '' || $line[0] === '#') {
            continue;
        }
        $c = explode("\t", $line);
        if ($header) {
            check($line === "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx", "columns of {$file}");
            $header = false;
            continue;
        }
        if ($c[1] !== '-') {
            continue;
        }
        $args = array_map('num', explode(',', $c[3]));
        if ($c[0] === 'overhang_fins_shade') {
            $c[5] = str_replace(['window_width', 'window_height'], ['width', 'height'], $c[5]);
        }
        $at = ($f32 ? 'f32 ' : 'f64 ') . $c[0] . ' ' . $c[2];
        $key = $c[0] . ($f32 ? '/f32' : '/f64');
        $rows[$key] = ($rows[$key] ?? 0) + 1;
        try {
            $values = run($c[0], $args, $f32 ? 'F32' : '');
            if ($c[5] !== '-') {
                check(false, "{$at}: want {$c[5]} got a result");
                continue;
            }
            $y = $values[(int) $c[4]] ?? NAN;
            $o = num($c[6]);
            $bound = num($c[8]) * $eps * num($c[7]);
            check(abs($y - $o) <= $bound || ($y === $o), "{$at}: got {$y} oracle {$o} bound {$bound}");
            if ($c[9] !== '-') {
                $x = num($c[9]);
                check(abs($y - $x) <= $bound + abs($x - $o), "{$at}: route x got {$y} x {$x}");
            }
        } catch (ArchGeomException $e) {
            if (str_starts_with($c[5], 'InvalidInput:')) {
                check($e->kind === ErrorKind::InvalidInput && $e->field === substr($c[5], 13), "{$at}: want {$c[5]} got {$e->getMessage()}");
            } else {
                check($c[5] === 'NotFinite' && $e->kind === ErrorKind::NotFinite, "{$at}: want {$c[5]} got {$e->getMessage()}");
            }
        }
    }
}

$root = repoRoot();
replay("{$root}/tests/fixtures/cases.tsv", false);
replay("{$root}/tests/fixtures/cases_f32.tsv", true);
foreach (['stair_winder', 'stair_headroom', 'rust/rafter_cuts', 'rust/framing', 'rust/shade_window'] as $file) {
    replay("{$root}/tests/data/{$file}.tsv", false);
    replay("{$root}/tests/data/{$file}_f32.tsv", true);
}
foreach (['pitch_angle', 'stair_check', 'polygon_props', 'shadow_angles', 'hip_valley', 'arc_from_chord_rise', 'fin_shade'] as $name) {
    check(($rows["{$name}/f64"] ?? 0) > 0, "no f64 rows of {$name}");
    check(($rows["{$name}/f32"] ?? 0) > 0, "no f32 rows of {$name}");
}
foreach (headerFunctions() as $name) {
    if (str_starts_with($name, 'rm_archgeom_') && !str_ends_with($name, '_f32')) {
        $base = substr($name, strlen('rm_archgeom_'));
        if (!isset($rows["{$base}/f64"]) && !in_array($base, ['error_kind', 'error_kind_name', 'version'], true)) {
            echo "no replay data: {$base}: the Java replay reads no case rows for it\n";
        }
    }
}
echo 'rows replayed: ' . array_sum($rows) . "\n";
finish('replay');

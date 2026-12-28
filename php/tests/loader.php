<?php

declare(strict_types=1);

// The loader: order of the places, the text of the error, and no PHP message.

require __DIR__ . '/check.php';

use RiceMath\ArchGeom\Native;

$lib = libraryPath();
check($lib !== '' && is_file($lib), 'RICEMATH_ARCH_GEOM_LIB must name the built library');

$dir = sys_get_temp_dir() . '/ricemath-php-loader-' . getmypid();
mkdir($dir);
$probe = $dir . '/probe.php';
file_put_contents($probe, "<?php\ndeclare(strict_types=1);\nrequire " . var_export(dirname(__DIR__) . '/src/autoload.php', true)
    . ";\nuse RiceMath\\ArchGeom\\ArchGeom;\necho ArchGeom::rafterLength(4.0, 0.75), \"\\n\";\n");

[$code, $out, $err] = runPhp($probe, ['RICEMATH_ARCH_GEOM_LIB' => $lib]);
check($code === 0 && trim($out) === '5' && $err === '', "load from the variable: code {$code} out {$out} err {$err}");

[$code, $out, $err] = runPhp($probe, ['RICEMATH_ARCH_GEOM_LIB' => $dir . '/missing.so']);
check($code !== 0 && str_contains($out . $err, $dir . '/missing.so'), 'the error names the file of the variable');
check(str_contains($out . $err, 'php/lib/' . Native::fileName()), 'the error names php/lib');
check(str_contains($out . $err, 'RICEMATH_ARCH_GEOM_LIB'), 'the error names the variable');

[$code, $out, $err] = runPhp($probe, ['RICEMATH_ARCH_GEOM_LIB' => $lib], ['-d', 'ffi.enable=0']);
check($code !== 0 && str_contains($out . $err, 'ffi.enable'), 'ffi.enable=0 gives an error that names ffi.enable');

putenv('RICEMATH_ARCH_GEOM_LIB=/a/b.so');
$places = Native::candidates();
check($places[0] === '/a/b.so' && str_ends_with($places[1], '/php/lib/' . Native::fileName()) && $places[2] === Native::fileName(), 'order: variable, php/lib, system search');
unlink($probe);
rmdir($dir);
finish('loader');

<?php

declare(strict_types=1);

// The page php/README.md: no preparation marker, one table line for each function, the example runs.

require __DIR__ . '/check.php';

$page = (string) file_get_contents(repoRoot() . '/php/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says that the package is in preparation');
check(str_contains($page, '## Release notes'), 'the page has no Release notes');

$names = headerFunctions();
foreach ($names as $name) {
    if (!str_starts_with($name, 'rm_archgeom_') || str_ends_with($name, '_f32')) {
        continue;
    }
    $base = substr($name, strlen('rm_archgeom_'));
    if (in_array($base, ['error_kind', 'error_kind_name', 'version'], true)) {
        continue;
    }
    $camel = lcfirst(str_replace('_', '', ucwords($base, '_')));
    $row = preg_match('/^\| .*`(?:\w+::)?' . $camel . '`.*\|.*\|.*\|$/m', $page) === 1;
    $omitted = preg_match('/^Not in this (?:language|package)[^\n]*: .*\b' . preg_quote($base, '/') . '\b/m', $page) === 1;
    check($row || $omitted, "the page has no table line and no omission for {$base}");
}
check(preg_match_all('/`Uncertain::\w+U`/', $page) > 10, 'the table names the uncertain forms');

$count = (int) preg_match_all('/```php\n(.*?)```\s*\n+Its output:\s*\n+```text\n(.*?)```/s', $page, $pairs, PREG_SET_ORDER);
check($count >= 1, 'the page needs a php block, "Its output:" and a text block');
$dir = repoRoot() . '/target/php';
is_dir($dir) || mkdir($dir, 0777, true);
foreach ($pairs as $n => $pair) {
    $file = "{$dir}/example{$n}.php";
    file_put_contents($file, $pair[1]);
    [$code, $out, $err] = runPhp($file, ['RICEMATH_ARCH_GEOM_LIB' => libraryPath()]);
    check($code === 0 && $err === '', "example {$n} ends with code {$code}: {$err}{$out}");
    check($out === $pair[2], "the output of example {$n} is not the output of the page:\n{$out}---\n{$pair[2]}");
}
echo "examples run: {$count}\n";
finish('page');

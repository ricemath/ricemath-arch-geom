<?php

declare(strict_types=1);

// Each C function of the headers needs a call in php/src or a line in php/not-in-this-package.tsv.

require __DIR__ . '/check.php';

$names = headerFunctions();
check($names !== [], 'no function name was found in the C headers');

$source = '';
foreach (glob(dirname(__DIR__) . '/src/*.php') ?: [] as $file) {
    $source .= (string) file_get_contents($file);
}
$listed = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
    $parts = explode("\t", $line);
    check(count($parts) === 2 && trim($parts[1]) !== '', "not-in-this-package.tsv needs function, tab, reason: {$line}");
    $listed[$parts[0]] = $parts[1] ?? '';
}
$called = 0;
foreach ($names as $name) {
    $has = str_contains($source, "->{$name}(");
    $called += $has ? 1 : 0;
    check($has || isset($listed[$name]), "function {$name} has no call in php/src and no line in not-in-this-package.tsv");
    check(!($has && isset($listed[$name])), "function {$name} has a call and a line in not-in-this-package.tsv");
}
foreach (array_keys($listed) as $name) {
    check(in_array($name, $names, true), "not-in-this-package.tsv names {$name}, which is not in the headers");
    echo "not in this package: {$name}: {$listed[$name]}\n";
}
echo "functions in the headers: " . count($names) . ", with a call: {$called}, with a reason: " . count($listed) . "\n";
finish('coverage');

<?php

declare(strict_types=1);

// Shared helpers of the plain test programs. Every test requires this file.

error_reporting(E_ALL);
ini_set('display_errors', '1');
set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    fwrite(STDERR, "PHP message ({$no}): {$text} in {$file}:{$line}\n");
    exit(1);
});

require_once dirname(__DIR__) . '/src/autoload.php';

$GLOBALS['failures'] = 0;
$GLOBALS['checks'] = 0;

/** Count one check and print a failure. */
function check(bool $ok, string $message): void
{
    $GLOBALS['checks']++;
    if (!$ok) {
        $GLOBALS['failures']++;
        fwrite(STDERR, "FAIL: {$message}\n");
    }
}

/** End the test: exit code 1 when a check failed. */
function finish(string $name): never
{
    $failures = $GLOBALS['failures'];
    echo "{$name}: {$GLOBALS['checks']} checks, {$failures} failures\n";
    exit($failures === 0 ? 0 : 1);
}

/** The root folder of the repository. */
function repoRoot(): string
{
    return dirname(__DIR__, 2);
}

/** The names of the C functions in the headers. */
function headerFunctions(): array
{
    $names = [];
    foreach (['ricemath_archgeom.h', 'ricemath_arch_geom_uncertain.h'] as $header) {
        $text = (string) file_get_contents(repoRoot() . '/capi/include/' . $header);
        preg_match_all('/^(?:int32_t|const char \*)\s*(\w+)\(/m', $text, $found);
        array_push($names, ...$found[1]);
    }
    return $names;
}

/**
 * Run a PHP file in a new process.
 *
 * @param array<string, string> $env
 * @param list<string> $flags
 * @return array{0: int, 1: string, 2: string}
 */
function runPhp(string $file, array $env = [], array $flags = ['-d', 'ffi.enable=1']): array
{
    $command = [PHP_BINARY, ...$flags, '-d', 'error_reporting=-1', '-d', 'display_errors=1', $file];
    $process = proc_open($command, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, repoRoot(), $env + getenv());
    $out = (string) stream_get_contents($pipes[1]);
    $err = (string) stream_get_contents($pipes[2]);
    return [proc_close($process), $out, $err];
}

/** The C library of this run. */
function libraryPath(): string
{
    $path = getenv('RICEMATH_ARCH_GEOM_LIB');
    return is_string($path) ? $path : '';
}

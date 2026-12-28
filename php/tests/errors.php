<?php

declare(strict_types=1);

// Errors: kind, field, argument place, details; and the call after an error still works.

require __DIR__ . '/check.php';

use RiceMath\ArchGeom\{ArchGeom, ArchGeomException, Buffers, ErrorKind, Measured, StairLimits, Uncertain};

function caught(callable $call): ?ArchGeomException
{
    try {
        $call();
    } catch (ArchGeomException $e) {
        return $e;
    }
    return null;
}

$e = caught(static fn () => ArchGeom::rafterLength(-1.0, 0.75));
check($e !== null && $e->kind === ErrorKind::InvalidInput, 'negative run is an invalid input');
check($e !== null && $e->field === 'run' && $e->argument === 0 && $e->reason !== '', 'field, argument and reason of the error');
check(ArchGeom::rafterLength(4.0, 0.75) === 5.0, 'a call after an error works');

$e = caught(static fn () => ArchGeom::rafterLength(NAN, 0.75));
check($e !== null && $e->kind !== ErrorKind::Panic, 'NaN gives an error, no panic');

$e = caught(static fn () => ArchGeom::stairCheck(0.2, 0.3, new StairLimits(0.3, 0.1, 0.2, 0.4, 0.5, 0.8)));
check($e !== null && $e->kind === ErrorKind::InvalidInput, 'a minimum above its maximum is an error');

$e = caught(static fn () => ArchGeom::truncatedPrismVolume([0, 0, 1, 0, 0], [1, 1, 1]));
check($e !== null && $e->expected === 6 && $e->found === 5, 'a short array names the expected and found counts');

$e = caught(static fn () => Buffers::hipRoofFraming(1.0, 6.0, 0.25, 0.4));
check($e !== null && $e->kind === ErrorKind::InvalidInput, 'a hip roof with length below width is an error');

$e = caught(static fn () => Uncertain::rafterLengthU(new Measured(4.0, -1.0), new Measured(0.75, 0.0)));
check($e !== null && $e->kind === ErrorKind::BadStdDev, 'a negative standard deviation is BadStdDev');

$e = caught(static fn () => Uncertain::rafterLengthPropagate([new Measured(4.0, 0.1)]));
check($e !== null && $e->expected === 2 && $e->found === 1, 'a wrong count of inputs names the counts');

$e = caught(static fn () => Uncertain::rafterLengthPropagate([new Measured(4.0, 0.1), new Measured(0.75, 0.0)], [1.0, 0.5, 0.2, 1.0]));
check($e !== null && $e->kind === ErrorKind::BadCorrelation, 'a correlation that is not symmetric is BadCorrelation');

$ok = Uncertain::rafterLengthU(new Measured(4.0, 0.1), new Measured(0.75, 0.0));
check($ok->value === 5.0 && $ok->stdDev > 0.0 && $ok->note === 0 && $ok->noteText() === '', 'a measured result with no note');
check($ok->isUnavailable() === false, 'a normal result is available');
check(ArchGeom::version() !== '', 'the version is not empty');
finish('errors');

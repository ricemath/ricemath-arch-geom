<?php

declare(strict_types=1);

namespace RiceMath\ArchGeom;

use RuntimeException;

/** The error of a call. The fields are those of the error detail of the C library. */
final class ArchGeomException extends RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly int $argument = -1,
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        $where = $field === '' ? '' : " ({$field})";
        parent::__construct("{$kind->name}{$where}: {$reason}");
    }
}

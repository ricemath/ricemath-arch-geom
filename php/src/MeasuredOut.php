<?php

declare(strict_types=1);

namespace RiceMath\ArchGeom;

use FFI\CData;

/**
 * A result number with its standard deviation and a note.
 * A note of 0 means nothing to report. Read `noteText()` on every result.
 */
final readonly class MeasuredOut
{
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
    ) {
    }

    /** Read a result of the C library. */
    public static function fromC(CData $c): self
    {
        return new self($c->value, $c->std_dev, $c->note);
    }

    /** The note in words, or an empty text when there is no note. */
    public function noteText(): string
    {
        return $this->note === 0 ? '' : Native::noteText($this->note);
    }

    /** True when the value and the standard deviation are not available. */
    public function isUnavailable(): bool
    {
        return is_nan($this->value);
    }
}

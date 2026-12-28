<?php

declare(strict_types=1);

namespace RiceMath\ArchGeom;

/** A number with its standard deviation, in the unit of the number. */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev = 0.0)
    {
    }
}

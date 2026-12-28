<?php

declare(strict_types=1);

namespace RiceMath\ArchGeom;

/** The shaded area of each window of a grid, row by row from the top, and their sum. */
final readonly class WindowGridShade
{
    /** @param list<float> $cells */
    public function __construct(public array $cells, public float $total)
    {
    }

    /** @return list<float> the cells, then the sum */
    public function toArray(): array
    {
        return [...$this->cells, $this->total];
    }
}

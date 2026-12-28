<?php
// DO NOT EDIT. Written by tools/gen_php.py from the C headers.

declare(strict_types=1);

namespace RiceMath\ArchGeom;

/** A HipValleyResult value. */
final readonly class HipValleyResult
{
    public function __construct(
        public float $planLength,
        public float $length,
        public float $pitch,
        public float $planAngle,
        public float $dihedral,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A ArcSegment value. */
final readonly class ArcSegment
{
    public function __construct(
        public float $radius,
        public float $angle,
        public float $chord,
        public float $rise,
        public float $arcLength,
        public float $area,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A StairLayoutResult value. */
final readonly class StairLayoutResult
{
    public function __construct(
        public int $risers,
        public float $riser,
        public int $treads,
        public float $totalRun,
        public float $angle,
        public float $nosingLine,
        public float $stepSum,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A StairCheckResult value. */
final readonly class StairCheckResult
{
    public function __construct(
        public bool $riserOk,
        public bool $treadOk,
        public bool $stepSumOk,
        public bool $allOk,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A StairDesignResult value. */
final readonly class StairDesignResult
{
    public function __construct(
        public int $risers,
        public float $riser,
        public int $treads,
        public float $totalRun,
        public float $angle,
        public float $nosingLine,
        public float $stepSum,
        public bool $riserOk,
        public bool $treadOk,
        public bool $stepSumOk,
        public bool $allOk,
        public float $openingStart,
        public bool $hasOpeningStart,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A RoofAreasResult value. */
final readonly class RoofAreasResult
{
    public function __construct(
        public float $planArea,
        public float $roofArea,
        public float $eaveLength,
        public float $ridgeLength,
        public float $rakeLength,
        public float $hipLength,
        public float $gableWallArea,
        public float $rise,
        public float $rafterLength,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A RampLayoutResult value. */
final readonly class RampLayoutResult
{
    public function __construct(
        public int $runs,
        public float $runRise,
        public float $runLength,
        public float $slopeLength,
        public float $totalLength,
        public float $angle,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A CurvedRampSlopesResult value. */
final readonly class CurvedRampSlopesResult
{
    public function __construct(
        public float $inner,
        public float $centre,
        public float $outer,
        public float $centreLength,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A RampCheckResult value. */
final readonly class RampCheckResult
{
    public function __construct(
        public bool $slopeOk,
        public bool $riseOk,
        public bool $allOk,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A PolygonPropsResult value. */
final readonly class PolygonPropsResult
{
    public function __construct(
        public float $area,
        public float $signedArea,
        public float $perimeter,
        public float $cx,
        public float $cy,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A ShadowAnglesResult value. */
final readonly class ShadowAnglesResult
{
    public function __construct(
        public float $horizontal,
        public float $vertical,
        public bool $facing,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A StairLimits value. */
final readonly class StairLimits
{
    public function __construct(
        public float $riserMin,
        public float $riserMax,
        public float $treadMin,
        public float $treadMax,
        public float $stepSumMin,
        public float $stepSumMax,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A SpiralStairLayoutResult value. */
final readonly class SpiralStairLayoutResult
{
    public function __construct(
        public int $risers,
        public float $riser,
        public int $treads,
        public float $treadAngle,
        public float $walklineTread,
        public float $walklineAngle,
        public float $risePerTurn,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A FiniteOverhang value. */
final readonly class FiniteOverhang
{
    public function __construct(
        public float $projection,
        public float $gap,
        public float $left,
        public float $right,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A WinderTreadResult value. */
final readonly class WinderTreadResult
{
    public function __construct(
        public float $narrowWidth,
        public float $walklineWidth,
        public float $wideWidth,
        public float $area,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A FlightClearanceResult value. */
final readonly class FlightClearanceResult
{
    public function __construct(
        public float $vertical,
        public float $normal,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A LandingLayoutResult value. */
final readonly class LandingLayoutResult
{
    public function __construct(
        public int $risers,
        public int $flights,
        public int $landings,
        public int $risersLongest,
        public int $risersShortest,
        public float $riser,
        public float $landingHeight,
        public float $totalRun,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A RafterCutsResult value. */
final readonly class RafterCutsResult
{
    public function __construct(
        public float $backingA,
        public float $backingB,
        public float $sideCutA,
        public float $sideCutB,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A WindowGrid value. */
final readonly class WindowGrid
{
    public function __construct(
        public float $windowWidth,
        public float $windowHeight,
        public float $spacingX,
        public float $spacingY,
        public int $columns,
        public int $rows,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A RafterGroup value. */
final readonly class RafterGroup
{
    public function __construct(
        public int $kind,
        public int $count,
        public float $length,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A MeasuredOverhang value. */
final readonly class MeasuredOverhang
{
    public function __construct(
        public Measured $projection,
        public Measured $gap,
        public Measured $left,
        public Measured $right,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A HipValleyMeasured value. */
final readonly class HipValleyMeasured
{
    public function __construct(
        public MeasuredOut $planLength,
        public MeasuredOut $length,
        public MeasuredOut $pitch,
        public MeasuredOut $planAngle,
        public MeasuredOut $dihedral,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A HipValleyAtCornerMeasured value. */
final readonly class HipValleyAtCornerMeasured
{
    public function __construct(
        public MeasuredOut $planLength,
        public MeasuredOut $length,
        public MeasuredOut $pitch,
        public MeasuredOut $planAngle,
        public MeasuredOut $dihedral,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A ArcFromChordRiseMeasured value. */
final readonly class ArcFromChordRiseMeasured
{
    public function __construct(
        public MeasuredOut $radius,
        public MeasuredOut $angle,
        public MeasuredOut $chord,
        public MeasuredOut $rise,
        public MeasuredOut $arcLength,
        public MeasuredOut $area,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A ArcFromRadiusAngleMeasured value. */
final readonly class ArcFromRadiusAngleMeasured
{
    public function __construct(
        public MeasuredOut $radius,
        public MeasuredOut $angle,
        public MeasuredOut $chord,
        public MeasuredOut $rise,
        public MeasuredOut $arcLength,
        public MeasuredOut $area,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A StairLayoutMeasured value. */
final readonly class StairLayoutMeasured
{
    public function __construct(
        public MeasuredOut $risers,
        public MeasuredOut $riser,
        public MeasuredOut $treads,
        public MeasuredOut $totalRun,
        public MeasuredOut $angle,
        public MeasuredOut $nosingLine,
        public MeasuredOut $stepSum,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A SpiralStairLayoutMeasured value. */
final readonly class SpiralStairLayoutMeasured
{
    public function __construct(
        public MeasuredOut $risers,
        public MeasuredOut $riser,
        public MeasuredOut $treads,
        public MeasuredOut $treadAngle,
        public MeasuredOut $walklineTread,
        public MeasuredOut $walklineAngle,
        public MeasuredOut $risePerTurn,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A RampLayoutMeasured value. */
final readonly class RampLayoutMeasured
{
    public function __construct(
        public MeasuredOut $runs,
        public MeasuredOut $runRise,
        public MeasuredOut $runLength,
        public MeasuredOut $slopeLength,
        public MeasuredOut $totalLength,
        public MeasuredOut $angle,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A CurvedRampSlopesMeasured value. */
final readonly class CurvedRampSlopesMeasured
{
    public function __construct(
        public MeasuredOut $inner,
        public MeasuredOut $centre,
        public MeasuredOut $outer,
        public MeasuredOut $centreLength,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A ShadowAnglesMeasured value. */
final readonly class ShadowAnglesMeasured
{
    public function __construct(
        public MeasuredOut $horizontal,
        public MeasuredOut $vertical,
        public MeasuredOut $facing,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A RafterCutsMeasured value. */
final readonly class RafterCutsMeasured
{
    public function __construct(
        public MeasuredOut $backingA,
        public MeasuredOut $backingB,
        public MeasuredOut $sideCutA,
        public MeasuredOut $sideCutB,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A WinderTreadMeasured value. */
final readonly class WinderTreadMeasured
{
    public function __construct(
        public MeasuredOut $narrowWidth,
        public MeasuredOut $walklineWidth,
        public MeasuredOut $wideWidth,
        public MeasuredOut $area,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A FlightClearHeightMeasured value. */
final readonly class FlightClearHeightMeasured
{
    public function __construct(
        public MeasuredOut $vertical,
        public MeasuredOut $normal,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

/** A StairLandingsMeasured value. */
final readonly class StairLandingsMeasured
{
    public function __construct(
        public MeasuredOut $risers,
        public MeasuredOut $flights,
        public MeasuredOut $riser,
        public MeasuredOut $landingHeight,
        public MeasuredOut $totalRun,
    ) {
    }

    /** @return list<float|int|bool|MeasuredOut> */
    public function toArray(): array
    {
        return array_values(get_object_vars($this));
    }
}

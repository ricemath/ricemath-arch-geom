using System;

namespace RiceMath.ArchGeom;

public static unsafe partial class ArchGeom
{
    /// <summary>The angle of a slope, in radians.</summary>
    public static double PitchAngle(double rise, double run)
    {
        double result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.PitchAngle(rise, run, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static float PitchAngle(float rise, float run)
    {
        float result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.PitchAngleF32(rise, run, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>The pitch from an angle in radians, as rise per unit run.</summary>
    public static double PitchFromAngle(double angle)
    {
        double result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.PitchFromAngle(angle, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static float PitchFromAngle(float angle)
    {
        float result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.PitchFromAngleF32(angle, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>The dimensionless slope factor.</summary>
    public static double SlopeFactor(double pitch)
    {
        double result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.SlopeFactor(pitch, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static float SlopeFactor(float pitch)
    {
        float result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.SlopeFactorF32(pitch, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>The rafter length, in length units.</summary>
    public static double RafterLength(double run, double pitch)
    {
        double result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.RafterLength(run, pitch, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static float RafterLength(float run, float pitch)
    {
        float result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.RafterLengthF32(run, pitch, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>The hip or valley geometry, in length units and radians.</summary>
    public static HipValleyResult HipValley(double rise, double pitchA, double pitchB)
    {
        HipValleyResult result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.HipValley(rise, pitchA, pitchB, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static HipValleyResultF32 HipValley(float rise, float pitchA, float pitchB)
    {
        HipValleyResultF32 result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.HipValleyF32(rise, pitchA, pitchB, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>The roof area, in squared length units.</summary>
    public static double RoofSurfaceArea(double planArea, double pitch)
    {
        double result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.RoofSurfaceArea(planArea, pitch, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static float RoofSurfaceArea(float planArea, float pitch)
    {
        float result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.RoofSurfaceAreaF32(planArea, pitch, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>The gable area, in squared length units.</summary>
    public static double GableEndArea(double span, double pitch)
    {
        double result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.GableEndArea(span, pitch, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static float GableEndArea(float span, float pitch)
    {
        float result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.GableEndAreaF32(span, pitch, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>The prismoidal volume, in cubed length units.</summary>
    public static double PrismoidalVolume(double a1, double am, double a2, double length)
    {
        double result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.PrismoidalVolume(a1, am, a2, length, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static float PrismoidalVolume(float a1, float am, float a2, float length)
    {
        float result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.PrismoidalVolumeF32(a1, am, a2, length, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>The average end area volume, in cubed length units.</summary>
    public static double AverageEndAreaVolume(double a1, double a2, double length)
    {
        double result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.AverageEndAreaVolume(a1, a2, length, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static float AverageEndAreaVolume(float a1, float a2, float length)
    {
        float result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.AverageEndAreaVolumeF32(a1, a2, length, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>The frustum volume, in cubed length units.</summary>
    public static double FrustumVolume(double a1, double a2, double height)
    {
        double result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.FrustumVolume(a1, a2, height, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static float FrustumVolume(float a1, float a2, float height)
    {
        float result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.FrustumVolumeF32(a1, a2, height, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>The cone frustum volume, in cubed length units.</summary>
    public static double ConeFrustumVolume(double r1, double r2, double height)
    {
        double result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.ConeFrustumVolume(r1, r2, height, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static float ConeFrustumVolume(float r1, float r2, float height)
    {
        float result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.ConeFrustumVolumeF32(r1, r2, height, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>The spherical cap volume, in cubed length units.</summary>
    public static double SphericalCapVolume(double radius, double height)
    {
        double result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.SphericalCapVolume(radius, height, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static float SphericalCapVolume(float radius, float height)
    {
        float result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.SphericalCapVolumeF32(radius, height, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>The arc geometry, in length units, radians and squared length units.</summary>
    public static ArcSegment ArcFromChordRise(double chord, double rise)
    {
        ArcSegment result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.ArcFromChordRise(chord, rise, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static ArcSegmentF32 ArcFromChordRise(float chord, float rise)
    {
        ArcSegmentF32 result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.ArcFromChordRiseF32(chord, rise, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>The arc geometry, in length units, radians and squared length units.</summary>
    public static ArcSegment ArcFromRadiusAngle(double radius, double angle)
    {
        ArcSegment result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.ArcFromRadiusAngle(radius, angle, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static ArcSegmentF32 ArcFromRadiusAngle(float radius, float angle)
    {
        ArcSegmentF32 result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.ArcFromRadiusAngleF32(radius, angle, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>A straight stair layout, in length units and radians.</summary>
    public static StairLayoutResult StairLayout(double totalRise, double maxRiser, double tread)
    {
        StairLayoutResult result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.StairLayout(totalRise, maxRiser, tread, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static StairLayoutResultF32 StairLayout(float totalRise, float maxRiser, float tread)
    {
        StairLayoutResultF32 result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.StairLayoutF32(totalRise, maxRiser, tread, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>Checks a stair against caller-supplied limits.</summary>
    public static StairCheckResult StairCheck(double riser, double tread, StairLimits limits)
    {
        StairLimits limits_c = limits;
        StairCheckNative result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.StairCheck(riser, tread, &limits_c, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return new StairCheckResult(result.RiserOk != 0, result.TreadOk != 0, result.StepSumOk != 0, result.AllOk != 0);
    }

    /// <summary></summary>
    public static StairCheckResult StairCheck(float riser, float tread, StairLimitsF32 limits)
    {
        StairLimitsF32 limits_c = limits;
        StairCheckNative result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.StairCheckF32(riser, tread, &limits_c, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return new StairCheckResult(result.RiserOk != 0, result.TreadOk != 0, result.StepSumOk != 0, result.AllOk != 0);
    }

    /// <summary>A ramp layout, in length units and radians.</summary>
    public static RampLayoutResult RampLayout(double totalRise, double maxSlope, double maxRunRise, double landing)
    {
        RampLayoutResult result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.RampLayout(totalRise, maxSlope, maxRunRise, landing, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static RampLayoutResultF32 RampLayout(float totalRise, float maxSlope, float maxRunRise, float landing)
    {
        RampLayoutResultF32 result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.RampLayoutF32(totalRise, maxSlope, maxRunRise, landing, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>Checks a ramp against caller-supplied limits.</summary>
    public static RampCheckResult RampCheck(double rise, double run, double maxSlope, double maxRunRise)
    {
        RampCheckNative result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.RampCheck(rise, run, maxSlope, maxRunRise, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return new RampCheckResult(result.SlopeOk != 0, result.RiseOk != 0, result.AllOk != 0);
    }

    /// <summary></summary>
    public static RampCheckResult RampCheck(float rise, float run, float maxSlope, float maxRunRise)
    {
        RampCheckNative result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.RampCheckF32(rise, run, maxSlope, maxRunRise, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return new RampCheckResult(result.SlopeOk != 0, result.RiseOk != 0, result.AllOk != 0);
    }

    /// <summary>Polygon properties; `vertices` holds `2 * vertices_len` numbers as x,y pairs.</summary>
    public static PolygonPropsResult PolygonProps(ReadOnlySpan<double> vertices)
    {
        PolygonPropsResult result = default;
        ErrorDetailNative detail = default;
        int code;
        fixed (double* vertices_p = Helpers.NonEmpty(vertices))
        {
            code = Native.PolygonProps(vertices_p, Helpers.Pairs(vertices, "vertices"), &result, &detail);
        }
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static PolygonPropsResultF32 PolygonProps(ReadOnlySpan<float> vertices)
    {
        PolygonPropsResultF32 result = default;
        ErrorDetailNative detail = default;
        int code;
        fixed (float* vertices_p = Helpers.NonEmpty(vertices))
        {
            code = Native.PolygonPropsF32(vertices_p, Helpers.Pairs(vertices, "vertices"), &result, &detail);
        }
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>Volume in cubed units; `vertices` holds `2 * vertices_len` numbers as x,y pairs.</summary>
    public static double PolygonVolumeUnderPlane(ReadOnlySpan<double> vertices, double z0, double gx, double gy)
    {
        double result = default;
        ErrorDetailNative detail = default;
        int code;
        fixed (double* vertices_p = Helpers.NonEmpty(vertices))
        {
            code = Native.PolygonVolumeUnderPlane(vertices_p, Helpers.Pairs(vertices, "vertices"), z0, gx, gy, &result, &detail);
        }
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static float PolygonVolumeUnderPlane(ReadOnlySpan<float> vertices, float z0, float gx, float gy)
    {
        float result = default;
        ErrorDetailNative detail = default;
        int code;
        fixed (float* vertices_p = Helpers.NonEmpty(vertices))
        {
            code = Native.PolygonVolumeUnderPlaneF32(vertices_p, Helpers.Pairs(vertices, "vertices"), z0, gx, gy, &result, &detail);
        }
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>Shadow angles in radians relative to the wall normal.</summary>
    public static ShadowAnglesResult ShadowAngles(double altitude, double azimuth, double wallAzimuth)
    {
        ShadowAnglesResult result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.ShadowAngles(altitude, azimuth, wallAzimuth, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static ShadowAnglesResultF32 ShadowAngles(float altitude, float azimuth, float wallAzimuth)
    {
        ShadowAnglesResultF32 result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.ShadowAnglesF32(altitude, azimuth, wallAzimuth, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>Fraction of window height shaded by an overhang.</summary>
    public static double OverhangShade(double projection, double gap, double height, double verticalAngle)
    {
        double result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.OverhangShade(projection, gap, height, verticalAngle, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static float OverhangShade(float projection, float gap, float height, float verticalAngle)
    {
        float result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.OverhangShadeF32(projection, gap, height, verticalAngle, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>Overhang projection in length units for a shading fraction.</summary>
    public static double OverhangProjection(double gap, double height, double verticalAngle, double fraction)
    {
        double result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.OverhangProjection(gap, height, verticalAngle, fraction, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static float OverhangProjection(float gap, float height, float verticalAngle, float fraction)
    {
        float result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.OverhangProjectionF32(gap, height, verticalAngle, fraction, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>Fraction of window width shaded by a fin.</summary>
    public static double FinShade(double projection, double gap, double width, double horizontalAngle)
    {
        double result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.FinShade(projection, gap, width, horizontalAngle, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static float FinShade(float projection, float gap, float width, float horizontalAngle)
    {
        float result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.FinShadeF32(projection, gap, width, horizontalAngle, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>The running slopes and centreline length of a curved ramp.</summary>
    public static CurvedRampSlopesResult CurvedRampSlopes(double rise, double turn, double centreRadius, double width)
    {
        CurvedRampSlopesResult result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.CurvedRampSlopes(rise, turn, centreRadius, width, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static CurvedRampSlopesResultF32 CurvedRampSlopes(float rise, float turn, float centreRadius, float width)
    {
        CurvedRampSlopesResultF32 result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.CurvedRampSlopesF32(rise, turn, centreRadius, width, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>The resultant of perpendicular running and cross slopes.</summary>
    public static double ResultantSlope(double running, double cross)
    {
        double result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.ResultantSlope(running, cross, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static float ResultantSlope(float running, float cross)
    {
        float result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.ResultantSlopeF32(running, cross, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>The hip or valley geometry at a corner angle in radians.</summary>
    public static HipValleyResult HipValleyAtCorner(double rise, double pitchA, double pitchB, double corner)
    {
        HipValleyResult result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.HipValleyAtCorner(rise, pitchA, pitchB, corner, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static HipValleyResultF32 HipValleyAtCorner(float rise, float pitchA, float pitchB, float corner)
    {
        HipValleyResultF32 result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.HipValleyAtCornerF32(rise, pitchA, pitchB, corner, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>Shaded window fraction for a finite overhang.</summary>
    public static double FiniteOverhangShade(FiniteOverhang overhang, double width, double height, double verticalAngle, double horizontalAngle)
    {
        FiniteOverhang overhang_c = overhang;
        double result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.FiniteOverhangShade(&overhang_c, width, height, verticalAngle, horizontalAngle, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static float FiniteOverhangShade(FiniteOverhangF32 overhang, float width, float height, float verticalAngle, float horizontalAngle)
    {
        FiniteOverhangF32 overhang_c = overhang;
        float result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.FiniteOverhangShadeF32(&overhang_c, width, height, verticalAngle, horizontalAngle, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>A spiral stair layout in length units and radians.</summary>
    public static SpiralStairLayoutResult SpiralStairLayout(double totalRise, double maxRiser, double turn, double walklineRadius)
    {
        SpiralStairLayoutResult result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.SpiralStairLayout(totalRise, maxRiser, turn, walklineRadius, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static SpiralStairLayoutResultF32 SpiralStairLayout(float totalRise, float maxRiser, float turn, float walklineRadius)
    {
        SpiralStairLayoutResultF32 result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.SpiralStairLayoutF32(totalRise, maxRiser, turn, walklineRadius, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>A winder tread: widths at three lines and the plan area, in length units.</summary>
    public static WinderTreadResult WinderTread(double angle, double innerDistance, double stairWidth, double walklineDistance)
    {
        WinderTreadResult result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.WinderTread(angle, innerDistance, stairWidth, walklineDistance, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static WinderTreadResultF32 WinderTread(float angle, float innerDistance, float stairWidth, float walklineDistance)
    {
        WinderTreadResultF32 result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.WinderTreadF32(angle, innerDistance, stairWidth, walklineDistance, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>Clear heights over a straight flight, in length units.</summary>
    public static FlightClearanceResult FlightClearHeight(double totalRise, double totalRun, double openingStart, double openingHeight)
    {
        FlightClearanceResult result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.FlightClearHeight(totalRise, totalRun, openingStart, openingHeight, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static FlightClearanceResultF32 FlightClearHeight(float totalRise, float totalRun, float openingStart, float openingHeight)
    {
        FlightClearanceResultF32 result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.FlightClearHeightF32(totalRise, totalRun, openingStart, openingHeight, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>Clear height over a winder, in length units.</summary>
    public static double WinderClearHeight(double turn, double winderRise, double openingAngle, double openingHeight)
    {
        double result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.WinderClearHeight(turn, winderRise, openingAngle, openingHeight, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static float WinderClearHeight(float turn, float winderRise, float openingAngle, float openingHeight)
    {
        float result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.WinderClearHeightF32(turn, winderRise, openingAngle, openingHeight, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>Start of a floor opening that keeps a minimum clear height, in length units.</summary>
    public static double HeadroomOpeningStart(double totalRise, double totalRun, double openingHeight, double minClear)
    {
        double result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.HeadroomOpeningStart(totalRise, totalRun, openingHeight, minClear, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static float HeadroomOpeningStart(float totalRise, float totalRun, float openingHeight, float minClear)
    {
        float result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.HeadroomOpeningStartF32(totalRise, totalRun, openingHeight, minClear, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>A stair layout with landings, in length units.</summary>
    public static LandingLayoutResult StairLandings(double totalRise, double maxRiser, double maxFlightRise, double treadDepth, double landingDepth)
    {
        LandingLayoutResult result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.StairLandings(totalRise, maxRiser, maxFlightRise, treadDepth, landingDepth, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static LandingLayoutResultF32 StairLandings(float totalRise, float maxRiser, float maxFlightRise, float treadDepth, float landingDepth)
    {
        LandingLayoutResultF32 result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.StairLandingsF32(totalRise, maxRiser, maxFlightRise, treadDepth, landingDepth, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>Backing and side cut angles of a hip or valley rafter, in radians.</summary>
    public static RafterCutsResult RafterCuts(double pitchA, double pitchB)
    {
        RafterCutsResult result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.RafterCuts(pitchA, pitchB, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static RafterCutsResultF32 RafterCuts(float pitchA, float pitchB)
    {
        RafterCutsResultF32 result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.RafterCutsF32(pitchA, pitchB, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary>Fraction of a window shaded by an overhang and a fin on each side.</summary>
    public static double OverhangFinsShade(FiniteOverhang overhang, double finProjection, double width, double height, double verticalAngle, double horizontalAngle)
    {
        FiniteOverhang overhang_c = overhang;
        double result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.OverhangFinsShade(&overhang_c, finProjection, width, height, verticalAngle, horizontalAngle, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

    /// <summary></summary>
    public static float OverhangFinsShade(FiniteOverhangF32 overhang, float finProjection, float width, float height, float verticalAngle, float horizontalAngle)
    {
        FiniteOverhangF32 overhang_c = overhang;
        float result = default;
        ErrorDetailNative detail = default;
        int code;
        code = Native.OverhangFinsShadeF32(&overhang_c, finProjection, width, height, verticalAngle, horizontalAngle, &result, &detail);
        ArchGeomException.ThrowIfFailed(code, in detail);
        return result;
    }

}
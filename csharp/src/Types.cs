using System.Runtime.InteropServices;

namespace RiceMath.ArchGeom;

/// <summary>The C struct hip_valley_result.</summary>
public readonly record struct HipValleyResult(double PlanLength, double Length, double Pitch, double PlanAngle, double Dihedral);

/// <summary>The C struct hip_valley_result_f32.</summary>
public readonly record struct HipValleyResultF32(float PlanLength, float Length, float Pitch, float PlanAngle, float Dihedral);

/// <summary>The C struct arc_segment.</summary>
public readonly record struct ArcSegment(double Radius, double Angle, double Chord, double Rise, double ArcLength, double Area);

/// <summary>The C struct arc_segment_f32.</summary>
public readonly record struct ArcSegmentF32(float Radius, float Angle, float Chord, float Rise, float ArcLength, float Area);

/// <summary>The C struct stair_layout_result.</summary>
public readonly record struct StairLayoutResult(uint Risers, double Riser, uint Treads, double TotalRun, double Angle, double NosingLine, double StepSum);

/// <summary>The C struct stair_layout_result_f32.</summary>
public readonly record struct StairLayoutResultF32(uint Risers, float Riser, uint Treads, float TotalRun, float Angle, float NosingLine, float StepSum);

/// <summary>The C struct ramp_layout_result.</summary>
public readonly record struct RampLayoutResult(uint Runs, double RunRise, double RunLength, double SlopeLength, double TotalLength, double Angle);

/// <summary>The C struct ramp_layout_result_f32.</summary>
public readonly record struct RampLayoutResultF32(uint Runs, float RunRise, float RunLength, float SlopeLength, float TotalLength, float Angle);

/// <summary>The C struct curved_ramp_slopes_result.</summary>
public readonly record struct CurvedRampSlopesResult(double Inner, double Centre, double Outer, double CentreLength);

/// <summary>The C struct curved_ramp_slopes_result_f32.</summary>
public readonly record struct CurvedRampSlopesResultF32(float Inner, float Centre, float Outer, float CentreLength);

/// <summary>The C struct polygon_props_result.</summary>
public readonly record struct PolygonPropsResult(double Area, double SignedArea, double Perimeter, double Cx, double Cy);

/// <summary>The C struct polygon_props_result_f32.</summary>
public readonly record struct PolygonPropsResultF32(float Area, float SignedArea, float Perimeter, float Cx, float Cy);

/// <summary>The C struct shadow_angles_result.</summary>
public readonly record struct ShadowAnglesResult(double Horizontal, double Vertical, int Facing);

/// <summary>The C struct shadow_angles_result_f32.</summary>
public readonly record struct ShadowAnglesResultF32(float Horizontal, float Vertical, int Facing);

/// <summary>The C struct stair_limits.</summary>
public readonly record struct StairLimits(double RiserMin, double RiserMax, double TreadMin, double TreadMax, double StepSumMin, double StepSumMax);

/// <summary>The C struct stair_limits_f32.</summary>
public readonly record struct StairLimitsF32(float RiserMin, float RiserMax, float TreadMin, float TreadMax, float StepSumMin, float StepSumMax);

/// <summary>The C struct spiral_stair_layout_result.</summary>
public readonly record struct SpiralStairLayoutResult(uint Risers, double Riser, uint Treads, double TreadAngle, double WalklineTread, double WalklineAngle, double RisePerTurn);

/// <summary>The C struct spiral_stair_layout_result_f32.</summary>
public readonly record struct SpiralStairLayoutResultF32(uint Risers, float Riser, uint Treads, float TreadAngle, float WalklineTread, float WalklineAngle, float RisePerTurn);

/// <summary>The C struct finite_overhang.</summary>
public readonly record struct FiniteOverhang(double Projection, double Gap, double Left, double Right);

/// <summary>The C struct finite_overhang_f32.</summary>
public readonly record struct FiniteOverhangF32(float Projection, float Gap, float Left, float Right);

/// <summary>The C struct winder_tread_result.</summary>
public readonly record struct WinderTreadResult(double NarrowWidth, double WalklineWidth, double WideWidth, double Area);

/// <summary>The C struct winder_tread_result_f32.</summary>
public readonly record struct WinderTreadResultF32(float NarrowWidth, float WalklineWidth, float WideWidth, float Area);

/// <summary>The C struct flight_clearance_result.</summary>
public readonly record struct FlightClearanceResult(double Vertical, double Normal);

/// <summary>The C struct flight_clearance_result_f32.</summary>
public readonly record struct FlightClearanceResultF32(float Vertical, float Normal);

/// <summary>The C struct landing_layout_result.</summary>
public readonly record struct LandingLayoutResult(uint Risers, uint Flights, uint Landings, uint RisersLongest, uint RisersShortest, double Riser, double LandingHeight, double TotalRun);

/// <summary>The C struct landing_layout_result_f32.</summary>
public readonly record struct LandingLayoutResultF32(uint Risers, uint Flights, uint Landings, uint RisersLongest, uint RisersShortest, float Riser, float LandingHeight, float TotalRun);

/// <summary>The C struct rafter_cuts_result.</summary>
public readonly record struct RafterCutsResult(double BackingA, double BackingB, double SideCutA, double SideCutB);

/// <summary>The C struct rafter_cuts_result_f32.</summary>
public readonly record struct RafterCutsResultF32(float BackingA, float BackingB, float SideCutA, float SideCutB);

/// <summary>The C struct window_grid.</summary>
public readonly record struct WindowGrid(double WindowWidth, double WindowHeight, double SpacingX, double SpacingY, uint Columns, uint Rows);

/// <summary>The C struct window_grid_f32.</summary>
public readonly record struct WindowGridF32(float WindowWidth, float WindowHeight, float SpacingX, float SpacingY, uint Columns, uint Rows);

/// <summary>The C struct rafter_group.</summary>
public readonly record struct RafterGroup(uint Kind, uint Count, double Length);

/// <summary>The C struct rafter_group_f32.</summary>
public readonly record struct RafterGroupF32(uint Kind, uint Count, float Length);

/// <summary>Cell areas and the sum of a window grid shade.</summary>
public sealed record WindowGridShadeResult(double[] Cells, double Total);

/// <summary>Cell areas and the sum of a window grid shade.</summary>
public sealed record WindowGridShadeResultF32(float[] Cells, float Total);

/// <summary>The checks of a stair against caller limits.</summary>
public readonly record struct StairCheckResult(bool RiserOk, bool TreadOk, bool StepSumOk, bool AllOk);

/// <summary>The checks of a ramp against caller limits.</summary>
public readonly record struct RampCheckResult(bool SlopeOk, bool RiseOk, bool AllOk);

[StructLayout(LayoutKind.Sequential)]
internal readonly struct StairCheckNative
{
    public readonly int RiserOk;
    public readonly int TreadOk;
    public readonly int StepSumOk;
    public readonly int AllOk;
}

[StructLayout(LayoutKind.Sequential)]
internal readonly struct RampCheckNative
{
    public readonly int SlopeOk;
    public readonly int RiseOk;
    public readonly int AllOk;
}

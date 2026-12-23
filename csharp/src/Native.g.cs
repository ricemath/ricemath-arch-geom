using System.Runtime.InteropServices;

namespace RiceMath.ArchGeom;

internal static unsafe partial class Native
{
    [LibraryImport(Library, EntryPoint = "rm_archgeom_pitch_angle")]
    internal static partial int PitchAngle(double rise, double run, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_pitch_angle_f32")]
    internal static partial int PitchAngleF32(float rise, float run, float* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_pitch_from_angle")]
    internal static partial int PitchFromAngle(double angle, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_pitch_from_angle_f32")]
    internal static partial int PitchFromAngleF32(float angle, float* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_slope_factor")]
    internal static partial int SlopeFactor(double pitch, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_slope_factor_f32")]
    internal static partial int SlopeFactorF32(float pitch, float* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_rafter_length")]
    internal static partial int RafterLength(double run, double pitch, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_rafter_length_f32")]
    internal static partial int RafterLengthF32(float run, float pitch, float* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_hip_valley")]
    internal static partial int HipValley(double rise, double pitchA, double pitchB, HipValleyResult* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_hip_valley_f32")]
    internal static partial int HipValleyF32(float rise, float pitchA, float pitchB, HipValleyResultF32* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_roof_surface_area")]
    internal static partial int RoofSurfaceArea(double planArea, double pitch, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_roof_surface_area_f32")]
    internal static partial int RoofSurfaceAreaF32(float planArea, float pitch, float* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_gable_end_area")]
    internal static partial int GableEndArea(double span, double pitch, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_gable_end_area_f32")]
    internal static partial int GableEndAreaF32(float span, float pitch, float* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_prismoidal_volume")]
    internal static partial int PrismoidalVolume(double a1, double am, double a2, double length, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_prismoidal_volume_f32")]
    internal static partial int PrismoidalVolumeF32(float a1, float am, float a2, float length, float* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_average_end_area_volume")]
    internal static partial int AverageEndAreaVolume(double a1, double a2, double length, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_average_end_area_volume_f32")]
    internal static partial int AverageEndAreaVolumeF32(float a1, float a2, float length, float* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_frustum_volume")]
    internal static partial int FrustumVolume(double a1, double a2, double height, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_frustum_volume_f32")]
    internal static partial int FrustumVolumeF32(float a1, float a2, float height, float* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_cone_frustum_volume")]
    internal static partial int ConeFrustumVolume(double r1, double r2, double height, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_cone_frustum_volume_f32")]
    internal static partial int ConeFrustumVolumeF32(float r1, float r2, float height, float* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_spherical_cap_volume")]
    internal static partial int SphericalCapVolume(double radius, double height, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_spherical_cap_volume_f32")]
    internal static partial int SphericalCapVolumeF32(float radius, float height, float* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_arc_from_chord_rise")]
    internal static partial int ArcFromChordRise(double chord, double rise, ArcSegment* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_arc_from_chord_rise_f32")]
    internal static partial int ArcFromChordRiseF32(float chord, float rise, ArcSegmentF32* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_arc_from_radius_angle")]
    internal static partial int ArcFromRadiusAngle(double radius, double angle, ArcSegment* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_arc_from_radius_angle_f32")]
    internal static partial int ArcFromRadiusAngleF32(float radius, float angle, ArcSegmentF32* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_stair_layout")]
    internal static partial int StairLayout(double totalRise, double maxRiser, double tread, StairLayoutResult* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_stair_layout_f32")]
    internal static partial int StairLayoutF32(float totalRise, float maxRiser, float tread, StairLayoutResultF32* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_stair_check")]
    internal static partial int StairCheck(double riser, double tread, StairLimits* limits, StairCheckNative* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_stair_check_f32")]
    internal static partial int StairCheckF32(float riser, float tread, StairLimitsF32* limits, StairCheckNative* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_ramp_layout")]
    internal static partial int RampLayout(double totalRise, double maxSlope, double maxRunRise, double landing, RampLayoutResult* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_ramp_layout_f32")]
    internal static partial int RampLayoutF32(float totalRise, float maxSlope, float maxRunRise, float landing, RampLayoutResultF32* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_ramp_check")]
    internal static partial int RampCheck(double rise, double run, double maxSlope, double maxRunRise, RampCheckNative* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_ramp_check_f32")]
    internal static partial int RampCheckF32(float rise, float run, float maxSlope, float maxRunRise, RampCheckNative* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_polygon_props")]
    internal static partial int PolygonProps(double* vertices, nuint verticesLen, PolygonPropsResult* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_polygon_props_f32")]
    internal static partial int PolygonPropsF32(float* vertices, nuint verticesLen, PolygonPropsResultF32* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_polygon_volume_under_plane")]
    internal static partial int PolygonVolumeUnderPlane(double* vertices, nuint verticesLen, double z0, double gx, double gy, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_polygon_volume_under_plane_f32")]
    internal static partial int PolygonVolumeUnderPlaneF32(float* vertices, nuint verticesLen, float z0, float gx, float gy, float* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_shadow_angles")]
    internal static partial int ShadowAngles(double altitude, double azimuth, double wallAzimuth, ShadowAnglesResult* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_shadow_angles_f32")]
    internal static partial int ShadowAnglesF32(float altitude, float azimuth, float wallAzimuth, ShadowAnglesResultF32* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_overhang_shade")]
    internal static partial int OverhangShade(double projection, double gap, double height, double verticalAngle, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_overhang_shade_f32")]
    internal static partial int OverhangShadeF32(float projection, float gap, float height, float verticalAngle, float* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_overhang_projection")]
    internal static partial int OverhangProjection(double gap, double height, double verticalAngle, double fraction, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_overhang_projection_f32")]
    internal static partial int OverhangProjectionF32(float gap, float height, float verticalAngle, float fraction, float* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_fin_shade")]
    internal static partial int FinShade(double projection, double gap, double width, double horizontalAngle, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_fin_shade_f32")]
    internal static partial int FinShadeF32(float projection, float gap, float width, float horizontalAngle, float* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_polygon_with_holes_props")]
    internal static partial int PolygonWithHolesProps(double* outer, nuint outerLen, double** holes, nuint* holeLens, nuint holeCount, PolygonPropsResult* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_polygon_with_holes_props_f32")]
    internal static partial int PolygonWithHolesPropsF32(float* outer, nuint outerLen, float** holes, nuint* holeLens, nuint holeCount, PolygonPropsResultF32* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_curved_ramp_slopes")]
    internal static partial int CurvedRampSlopes(double rise, double turn, double centreRadius, double width, CurvedRampSlopesResult* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_curved_ramp_slopes_f32")]
    internal static partial int CurvedRampSlopesF32(float rise, float turn, float centreRadius, float width, CurvedRampSlopesResultF32* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_resultant_slope")]
    internal static partial int ResultantSlope(double running, double cross, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_resultant_slope_f32")]
    internal static partial int ResultantSlopeF32(float running, float cross, float* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_hip_valley_at_corner")]
    internal static partial int HipValleyAtCorner(double rise, double pitchA, double pitchB, double corner, HipValleyResult* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_hip_valley_at_corner_f32")]
    internal static partial int HipValleyAtCornerF32(float rise, float pitchA, float pitchB, float corner, HipValleyResultF32* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_finite_overhang_shade")]
    internal static partial int FiniteOverhangShade(FiniteOverhang* overhang, double width, double height, double verticalAngle, double horizontalAngle, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_finite_overhang_shade_f32")]
    internal static partial int FiniteOverhangShadeF32(FiniteOverhangF32* overhang, float width, float height, float verticalAngle, float horizontalAngle, float* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_spiral_stair_layout")]
    internal static partial int SpiralStairLayout(double totalRise, double maxRiser, double turn, double walklineRadius, SpiralStairLayoutResult* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_spiral_stair_layout_f32")]
    internal static partial int SpiralStairLayoutF32(float totalRise, float maxRiser, float turn, float walklineRadius, SpiralStairLayoutResultF32* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_polygon_offset")]
    internal static partial int PolygonOffset(double* vertices, nuint verticesLen, double distance, double miterLimit, double* output, nuint outputLen, nuint* count, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_polygon_offset_f32")]
    internal static partial int PolygonOffsetF32(float* vertices, nuint verticesLen, float distance, float miterLimit, float* output, nuint outputLen, nuint* count, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_polygon_triangulate")]
    internal static partial int PolygonTriangulate(double* vertices, nuint verticesLen, nuint* output, nuint outputLen, nuint* scratch, nuint scratchLen, nuint* count, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_polygon_triangulate_f32")]
    internal static partial int PolygonTriangulateF32(float* vertices, nuint verticesLen, nuint* output, nuint outputLen, nuint* scratch, nuint scratchLen, nuint* count, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_polygon_clip_half_plane")]
    internal static partial int PolygonClipHalfPlane(double* vertices, nuint verticesLen, double* lineStart, double* lineEnd, double* output, nuint outputLen, nuint* count, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_polygon_clip_half_plane_f32")]
    internal static partial int PolygonClipHalfPlaneF32(float* vertices, nuint verticesLen, float* lineStart, float* lineEnd, float* output, nuint outputLen, nuint* count, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_polygon_clip_convex")]
    internal static partial int PolygonClipConvex(double* vertices, nuint verticesLen, double* clip, nuint clipLen, double* output, nuint outputLen, double* scratchA, nuint scratchALen, double* scratchB, nuint scratchBLen, nuint* count, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_polygon_clip_convex_f32")]
    internal static partial int PolygonClipConvexF32(float* vertices, nuint verticesLen, float* clip, nuint clipLen, float* output, nuint outputLen, float* scratchA, nuint scratchALen, float* scratchB, nuint scratchBLen, nuint* count, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_grid_volume")]
    internal static partial int GridVolume(double* heights, nuint heightsLen, nuint columns, double dx, double dy, double datum, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_grid_volume_f32")]
    internal static partial int GridVolumeF32(float* heights, nuint heightsLen, nuint columns, float dx, float dy, float datum, float* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_truncated_prism_volume")]
    internal static partial int TruncatedPrismVolume(double* vertices, double* heights, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_truncated_prism_volume_f32")]
    internal static partial int TruncatedPrismVolumeF32(float* vertices, float* heights, float* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_winder_tread")]
    internal static partial int WinderTread(double angle, double innerDistance, double stairWidth, double walklineDistance, WinderTreadResult* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_winder_tread_f32")]
    internal static partial int WinderTreadF32(float angle, float innerDistance, float stairWidth, float walklineDistance, WinderTreadResultF32* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_flight_clear_height")]
    internal static partial int FlightClearHeight(double totalRise, double totalRun, double openingStart, double openingHeight, FlightClearanceResult* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_flight_clear_height_f32")]
    internal static partial int FlightClearHeightF32(float totalRise, float totalRun, float openingStart, float openingHeight, FlightClearanceResultF32* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_winder_clear_height")]
    internal static partial int WinderClearHeight(double turn, double winderRise, double openingAngle, double openingHeight, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_winder_clear_height_f32")]
    internal static partial int WinderClearHeightF32(float turn, float winderRise, float openingAngle, float openingHeight, float* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_headroom_opening_start")]
    internal static partial int HeadroomOpeningStart(double totalRise, double totalRun, double openingHeight, double minClear, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_headroom_opening_start_f32")]
    internal static partial int HeadroomOpeningStartF32(float totalRise, float totalRun, float openingHeight, float minClear, float* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_stair_landings")]
    internal static partial int StairLandings(double totalRise, double maxRiser, double maxFlightRise, double treadDepth, double landingDepth, LandingLayoutResult* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_stair_landings_f32")]
    internal static partial int StairLandingsF32(float totalRise, float maxRiser, float maxFlightRise, float treadDepth, float landingDepth, LandingLayoutResultF32* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_rafter_cuts")]
    internal static partial int RafterCuts(double pitchA, double pitchB, RafterCutsResult* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_rafter_cuts_f32")]
    internal static partial int RafterCutsF32(float pitchA, float pitchB, RafterCutsResultF32* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_hip_roof_framing")]
    internal static partial int HipRoofFraming(double length, double width, double pitch, double spacing, RafterGroup* groups, nuint outLen, nuint* written, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_hip_roof_framing_f32")]
    internal static partial int HipRoofFramingF32(float length, float width, float pitch, float spacing, RafterGroupF32* groups, nuint outLen, nuint* written, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_overhang_fins_shade")]
    internal static partial int OverhangFinsShade(FiniteOverhang* overhang, double finProjection, double width, double height, double verticalAngle, double horizontalAngle, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_overhang_fins_shade_f32")]
    internal static partial int OverhangFinsShadeF32(FiniteOverhangF32* overhang, float finProjection, float width, float height, float verticalAngle, float horizontalAngle, float* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_window_grid_shade")]
    internal static partial int WindowGridShade(FiniteOverhang* overhang, double finProjection, WindowGrid* grid, double verticalAngle, double horizontalAngle, double* cells, nuint outLen, double* output, ErrorDetailNative* detail);

    [LibraryImport(Library, EntryPoint = "rm_archgeom_window_grid_shade_f32")]
    internal static partial int WindowGridShadeF32(FiniteOverhangF32* overhang, float finProjection, WindowGridF32* grid, float verticalAngle, float horizontalAngle, float* cells, nuint outLen, float* output, ErrorDetailNative* detail);

}
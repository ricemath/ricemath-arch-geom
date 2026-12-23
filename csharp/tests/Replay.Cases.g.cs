using System;

namespace RiceMath.ArchGeom.Tests;

internal static partial class ReplayTest
{
    private static double[] Run(string name, double[] a, bool f32)
    {
        switch (name)
        {
            case "pitch_angle":
                return f32 ? Flat(ArchGeom.PitchAngle(F(0), F(1))) : Flat(ArchGeom.PitchAngle(a[0], a[1]));
            case "pitch_from_angle":
                return f32 ? Flat(ArchGeom.PitchFromAngle(F(0))) : Flat(ArchGeom.PitchFromAngle(a[0]));
            case "slope_factor":
                return f32 ? Flat(ArchGeom.SlopeFactor(F(0))) : Flat(ArchGeom.SlopeFactor(a[0]));
            case "rafter_length":
                return f32 ? Flat(ArchGeom.RafterLength(F(0), F(1))) : Flat(ArchGeom.RafterLength(a[0], a[1]));
            case "hip_valley":
                return f32 ? Flat(ArchGeom.HipValley(F(0), F(1), F(2))) : Flat(ArchGeom.HipValley(a[0], a[1], a[2]));
            case "roof_surface_area":
                return f32 ? Flat(ArchGeom.RoofSurfaceArea(F(0), F(1))) : Flat(ArchGeom.RoofSurfaceArea(a[0], a[1]));
            case "gable_end_area":
                return f32 ? Flat(ArchGeom.GableEndArea(F(0), F(1))) : Flat(ArchGeom.GableEndArea(a[0], a[1]));
            case "prismoidal_volume":
                return f32 ? Flat(ArchGeom.PrismoidalVolume(F(0), F(1), F(2), F(3))) : Flat(ArchGeom.PrismoidalVolume(a[0], a[1], a[2], a[3]));
            case "average_end_area_volume":
                return f32 ? Flat(ArchGeom.AverageEndAreaVolume(F(0), F(1), F(2))) : Flat(ArchGeom.AverageEndAreaVolume(a[0], a[1], a[2]));
            case "frustum_volume":
                return f32 ? Flat(ArchGeom.FrustumVolume(F(0), F(1), F(2))) : Flat(ArchGeom.FrustumVolume(a[0], a[1], a[2]));
            case "cone_frustum_volume":
                return f32 ? Flat(ArchGeom.ConeFrustumVolume(F(0), F(1), F(2))) : Flat(ArchGeom.ConeFrustumVolume(a[0], a[1], a[2]));
            case "spherical_cap_volume":
                return f32 ? Flat(ArchGeom.SphericalCapVolume(F(0), F(1))) : Flat(ArchGeom.SphericalCapVolume(a[0], a[1]));
            case "arc_from_chord_rise":
                return f32 ? Flat(ArchGeom.ArcFromChordRise(F(0), F(1))) : Flat(ArchGeom.ArcFromChordRise(a[0], a[1]));
            case "arc_from_radius_angle":
                return f32 ? Flat(ArchGeom.ArcFromRadiusAngle(F(0), F(1))) : Flat(ArchGeom.ArcFromRadiusAngle(a[0], a[1]));
            case "stair_layout":
                return f32 ? Flat(ArchGeom.StairLayout(F(0), F(1), F(2))) : Flat(ArchGeom.StairLayout(a[0], a[1], a[2]));
            case "stair_check":
                return f32 ? Flat(ArchGeom.StairCheck(F(0), F(1), new StairLimitsF32(F(2), F(3), F(4), F(5), F(6), F(7)))) : Flat(ArchGeom.StairCheck(a[0], a[1], new StairLimits(a[2], a[3], a[4], a[5], a[6], a[7])));
            case "ramp_layout":
                return f32 ? Flat(ArchGeom.RampLayout(F(0), F(1), F(2), F(3))) : Flat(ArchGeom.RampLayout(a[0], a[1], a[2], a[3]));
            case "ramp_check":
                return f32 ? Flat(ArchGeom.RampCheck(F(0), F(1), F(2), F(3))) : Flat(ArchGeom.RampCheck(a[0], a[1], a[2], a[3]));
            case "polygon_props":
                return f32 ? Flat(ArchGeom.PolygonProps(Fs(Verts(a, 0)))) : Flat(ArchGeom.PolygonProps((Verts(a, 0))));
            case "polygon_volume_under_plane":
                return f32 ? Flat(ArchGeom.PolygonVolumeUnderPlane(Fs(Verts(a, 3)), F(0), F(1), F(2))) : Flat(ArchGeom.PolygonVolumeUnderPlane((Verts(a, 3)), a[0], a[1], a[2]));
            case "shadow_angles":
                return f32 ? Flat(ArchGeom.ShadowAngles(F(0), F(1), F(2))) : Flat(ArchGeom.ShadowAngles(a[0], a[1], a[2]));
            case "overhang_shade":
                return f32 ? Flat(ArchGeom.OverhangShade(F(0), F(1), F(2), F(3))) : Flat(ArchGeom.OverhangShade(a[0], a[1], a[2], a[3]));
            case "overhang_projection":
                return f32 ? Flat(ArchGeom.OverhangProjection(F(0), F(1), F(2), F(3))) : Flat(ArchGeom.OverhangProjection(a[0], a[1], a[2], a[3]));
            case "fin_shade":
                return f32 ? Flat(ArchGeom.FinShade(F(0), F(1), F(2), F(3))) : Flat(ArchGeom.FinShade(a[0], a[1], a[2], a[3]));
            case "curved_ramp_slopes":
                return f32 ? Flat(ArchGeom.CurvedRampSlopes(F(0), F(1), F(2), F(3))) : Flat(ArchGeom.CurvedRampSlopes(a[0], a[1], a[2], a[3]));
            case "resultant_slope":
                return f32 ? Flat(ArchGeom.ResultantSlope(F(0), F(1))) : Flat(ArchGeom.ResultantSlope(a[0], a[1]));
            case "hip_valley_at_corner":
                return f32 ? Flat(ArchGeom.HipValleyAtCorner(F(0), F(1), F(2), F(3))) : Flat(ArchGeom.HipValleyAtCorner(a[0], a[1], a[2], a[3]));
            case "spiral_stair_layout":
                return f32 ? Flat(ArchGeom.SpiralStairLayout(F(0), F(1), F(2), F(3))) : Flat(ArchGeom.SpiralStairLayout(a[0], a[1], a[2], a[3]));
            case "winder_tread":
                return f32 ? Flat(ArchGeom.WinderTread(F(0), F(1), F(2), F(3))) : Flat(ArchGeom.WinderTread(a[0], a[1], a[2], a[3]));
            case "flight_clear_height":
                return f32 ? Flat(ArchGeom.FlightClearHeight(F(0), F(1), F(2), F(3))) : Flat(ArchGeom.FlightClearHeight(a[0], a[1], a[2], a[3]));
            case "winder_clear_height":
                return f32 ? Flat(ArchGeom.WinderClearHeight(F(0), F(1), F(2), F(3))) : Flat(ArchGeom.WinderClearHeight(a[0], a[1], a[2], a[3]));
            case "headroom_opening_start":
                return f32 ? Flat(ArchGeom.HeadroomOpeningStart(F(0), F(1), F(2), F(3))) : Flat(ArchGeom.HeadroomOpeningStart(a[0], a[1], a[2], a[3]));
            case "stair_landings":
                return f32 ? Flat(ArchGeom.StairLandings(F(0), F(1), F(2), F(3), F(4))) : Flat(ArchGeom.StairLandings(a[0], a[1], a[2], a[3], a[4]));
            case "rafter_cuts":
                return f32 ? Flat(ArchGeom.RafterCuts(F(0), F(1))) : Flat(ArchGeom.RafterCuts(a[0], a[1]));
            case "hip_roof_framing":
                return f32 ? Flat(ArchGeom.HipRoofFraming(F(0), F(1), F(2), F(3))) : Flat(ArchGeom.HipRoofFraming(a[0], a[1], a[2], a[3]));
            case "overhang_fins_shade":
                return f32 ? Flat(ArchGeom.OverhangFinsShade(new FiniteOverhangF32(F(0), F(1), F(2), F(3)), F(4), F(5), F(6), F(11), F(12)) * F(5) * F(6)) : Flat(ArchGeom.OverhangFinsShade(new FiniteOverhang(a[0], a[1], a[2], a[3]), a[4], a[5], a[6], a[11], a[12]) * a[5] * a[6]);
            case "window_grid_shade":
                return f32 ? Flat(ArchGeom.WindowGridShade(new FiniteOverhangF32(F(0), F(1), F(2), F(3)), F(4), new WindowGridF32(F(5), F(6), F(7), F(8), (uint)a[9], (uint)a[10]), F(11), F(12))) : Flat(ArchGeom.WindowGridShade(new FiniteOverhang(a[0], a[1], a[2], a[3]), a[4], new WindowGrid(a[5], a[6], a[7], a[8], (uint)a[9], (uint)a[10]), a[11], a[12]));
            default:
                throw new ArgumentException("no C# call for " + name);
        }
    }
}

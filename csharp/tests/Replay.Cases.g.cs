using System;

namespace RiceMath.ArchGeom.Tests;

internal static partial class ReplayTest
{
    private static double[] Run(string name, double[] a, bool f32)
    {
        switch (name)
        {
            case "pitch_angle":
                return f32 ? Flat(ArchGeom.PitchAngle((float)a[0], (float)a[1])) : Flat(ArchGeom.PitchAngle(a[0], a[1]));
            case "pitch_from_angle":
                return f32 ? Flat(ArchGeom.PitchFromAngle((float)a[0])) : Flat(ArchGeom.PitchFromAngle(a[0]));
            case "slope_factor":
                return f32 ? Flat(ArchGeom.SlopeFactor((float)a[0])) : Flat(ArchGeom.SlopeFactor(a[0]));
            case "rafter_length":
                return f32 ? Flat(ArchGeom.RafterLength((float)a[0], (float)a[1])) : Flat(ArchGeom.RafterLength(a[0], a[1]));
            case "hip_valley":
                return f32 ? Flat(ArchGeom.HipValley((float)a[0], (float)a[1], (float)a[2])) : Flat(ArchGeom.HipValley(a[0], a[1], a[2]));
            case "roof_surface_area":
                return f32 ? Flat(ArchGeom.RoofSurfaceArea((float)a[0], (float)a[1])) : Flat(ArchGeom.RoofSurfaceArea(a[0], a[1]));
            case "gable_end_area":
                return f32 ? Flat(ArchGeom.GableEndArea((float)a[0], (float)a[1])) : Flat(ArchGeom.GableEndArea(a[0], a[1]));
            case "prismoidal_volume":
                return f32 ? Flat(ArchGeom.PrismoidalVolume((float)a[0], (float)a[1], (float)a[2], (float)a[3])) : Flat(ArchGeom.PrismoidalVolume(a[0], a[1], a[2], a[3]));
            case "average_end_area_volume":
                return f32 ? Flat(ArchGeom.AverageEndAreaVolume((float)a[0], (float)a[1], (float)a[2])) : Flat(ArchGeom.AverageEndAreaVolume(a[0], a[1], a[2]));
            case "frustum_volume":
                return f32 ? Flat(ArchGeom.FrustumVolume((float)a[0], (float)a[1], (float)a[2])) : Flat(ArchGeom.FrustumVolume(a[0], a[1], a[2]));
            case "cone_frustum_volume":
                return f32 ? Flat(ArchGeom.ConeFrustumVolume((float)a[0], (float)a[1], (float)a[2])) : Flat(ArchGeom.ConeFrustumVolume(a[0], a[1], a[2]));
            case "spherical_cap_volume":
                return f32 ? Flat(ArchGeom.SphericalCapVolume((float)a[0], (float)a[1])) : Flat(ArchGeom.SphericalCapVolume(a[0], a[1]));
            case "arc_from_chord_rise":
                return f32 ? Flat(ArchGeom.ArcFromChordRise((float)a[0], (float)a[1])) : Flat(ArchGeom.ArcFromChordRise(a[0], a[1]));
            case "arc_from_radius_angle":
                return f32 ? Flat(ArchGeom.ArcFromRadiusAngle((float)a[0], (float)a[1])) : Flat(ArchGeom.ArcFromRadiusAngle(a[0], a[1]));
            case "stair_layout":
                return f32 ? Flat(ArchGeom.StairLayout((float)a[0], (float)a[1], (float)a[2])) : Flat(ArchGeom.StairLayout(a[0], a[1], a[2]));
            case "stair_check":
                return f32 ? Flat(ArchGeom.StairCheck((float)a[0], (float)a[1], new StairLimitsF32((float)a[2], (float)a[3], (float)a[4], (float)a[5], (float)a[6], (float)a[7]))) : Flat(ArchGeom.StairCheck(a[0], a[1], new StairLimits(a[2], a[3], a[4], a[5], a[6], a[7])));
            case "ramp_layout":
                return f32 ? Flat(ArchGeom.RampLayout((float)a[0], (float)a[1], (float)a[2], (float)a[3])) : Flat(ArchGeom.RampLayout(a[0], a[1], a[2], a[3]));
            case "ramp_check":
                return f32 ? Flat(ArchGeom.RampCheck((float)a[0], (float)a[1], (float)a[2], (float)a[3])) : Flat(ArchGeom.RampCheck(a[0], a[1], a[2], a[3]));
            case "polygon_props":
                return f32 ? Flat(ArchGeom.PolygonProps(Fs(Verts(a, 0)))) : Flat(ArchGeom.PolygonProps((Verts(a, 0))));
            case "polygon_volume_under_plane":
                return f32 ? Flat(ArchGeom.PolygonVolumeUnderPlane(Fs(Verts(a, 3)), (float)a[0], (float)a[1], (float)a[2])) : Flat(ArchGeom.PolygonVolumeUnderPlane((Verts(a, 3)), a[0], a[1], a[2]));
            case "shadow_angles":
                return f32 ? Flat(ArchGeom.ShadowAngles((float)a[0], (float)a[1], (float)a[2])) : Flat(ArchGeom.ShadowAngles(a[0], a[1], a[2]));
            case "overhang_shade":
                return f32 ? Flat(ArchGeom.OverhangShade((float)a[0], (float)a[1], (float)a[2], (float)a[3])) : Flat(ArchGeom.OverhangShade(a[0], a[1], a[2], a[3]));
            case "overhang_projection":
                return f32 ? Flat(ArchGeom.OverhangProjection((float)a[0], (float)a[1], (float)a[2], (float)a[3])) : Flat(ArchGeom.OverhangProjection(a[0], a[1], a[2], a[3]));
            case "fin_shade":
                return f32 ? Flat(ArchGeom.FinShade((float)a[0], (float)a[1], (float)a[2], (float)a[3])) : Flat(ArchGeom.FinShade(a[0], a[1], a[2], a[3]));
            case "curved_ramp_slopes":
                return f32 ? Flat(ArchGeom.CurvedRampSlopes((float)a[0], (float)a[1], (float)a[2], (float)a[3])) : Flat(ArchGeom.CurvedRampSlopes(a[0], a[1], a[2], a[3]));
            case "resultant_slope":
                return f32 ? Flat(ArchGeom.ResultantSlope((float)a[0], (float)a[1])) : Flat(ArchGeom.ResultantSlope(a[0], a[1]));
            case "hip_valley_at_corner":
                return f32 ? Flat(ArchGeom.HipValleyAtCorner((float)a[0], (float)a[1], (float)a[2], (float)a[3])) : Flat(ArchGeom.HipValleyAtCorner(a[0], a[1], a[2], a[3]));
            case "spiral_stair_layout":
                return f32 ? Flat(ArchGeom.SpiralStairLayout((float)a[0], (float)a[1], (float)a[2], (float)a[3])) : Flat(ArchGeom.SpiralStairLayout(a[0], a[1], a[2], a[3]));
            case "winder_tread":
                return f32 ? Flat(ArchGeom.WinderTread((float)a[0], (float)a[1], (float)a[2], (float)a[3])) : Flat(ArchGeom.WinderTread(a[0], a[1], a[2], a[3]));
            case "flight_clear_height":
                return f32 ? Flat(ArchGeom.FlightClearHeight((float)a[0], (float)a[1], (float)a[2], (float)a[3])) : Flat(ArchGeom.FlightClearHeight(a[0], a[1], a[2], a[3]));
            case "winder_clear_height":
                return f32 ? Flat(ArchGeom.WinderClearHeight((float)a[0], (float)a[1], (float)a[2], (float)a[3])) : Flat(ArchGeom.WinderClearHeight(a[0], a[1], a[2], a[3]));
            case "headroom_opening_start":
                return f32 ? Flat(ArchGeom.HeadroomOpeningStart((float)a[0], (float)a[1], (float)a[2], (float)a[3])) : Flat(ArchGeom.HeadroomOpeningStart(a[0], a[1], a[2], a[3]));
            case "stair_landings":
                return f32 ? Flat(ArchGeom.StairLandings((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4])) : Flat(ArchGeom.StairLandings(a[0], a[1], a[2], a[3], a[4]));
            case "rafter_cuts":
                return f32 ? Flat(ArchGeom.RafterCuts((float)a[0], (float)a[1])) : Flat(ArchGeom.RafterCuts(a[0], a[1]));
            case "hip_roof_framing":
                return f32 ? Flat(ArchGeom.HipRoofFraming((float)a[0], (float)a[1], (float)a[2], (float)a[3])) : Flat(ArchGeom.HipRoofFraming(a[0], a[1], a[2], a[3]));
            case "overhang_fins_shade":
                return f32 ? Flat(ArchGeom.OverhangFinsShade(new FiniteOverhangF32((float)a[0], (float)a[1], (float)a[2], (float)a[3]), (float)a[4], (float)a[5], (float)a[6], (float)a[11], (float)a[12]) * (float)a[5] * (float)a[6]) : Flat(ArchGeom.OverhangFinsShade(new FiniteOverhang(a[0], a[1], a[2], a[3]), a[4], a[5], a[6], a[11], a[12]) * a[5] * a[6]);
            case "window_grid_shade":
                return f32 ? Flat(ArchGeom.WindowGridShade(new FiniteOverhangF32((float)a[0], (float)a[1], (float)a[2], (float)a[3]), (float)a[4], new WindowGridF32((float)a[5], (float)a[6], (float)a[7], (float)a[8], (uint)a[9], (uint)a[10]), (float)a[11], (float)a[12])) : Flat(ArchGeom.WindowGridShade(new FiniteOverhang(a[0], a[1], a[2], a[3]), a[4], new WindowGrid(a[5], a[6], a[7], a[8], (uint)a[9], (uint)a[10]), a[11], a[12]));
            default:
                throw new ArgumentException("no C# call for " + name);
        }
    }
}

// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import RiceMathArchGeom

func even(_ a: [Double], _ from: Int) -> [Int] {
    Array(stride(from: from, to: from + (a.count - from) / 2 * 2, by: 1))
}

/// Calls the Double form of a function by its C name, or returns nil.
func replayCallF64(_ name: String, _ a: [Double]) throws -> [Double]? {
    func r(_ i: Int) -> Double { Double(a[i]) }
    switch name {
    case "pitch_angle":
        let value = try pitchAngle(rise: r(0), run: r(1))
        return [Double(value)]
    case "pitch_from_angle":
        let value = try pitchFromAngle(angle: r(0))
        return [Double(value)]
    case "slope_factor":
        let value = try slopeFactor(pitch: r(0))
        return [Double(value)]
    case "rafter_length":
        let value = try rafterLength(run: r(0), pitch: r(1))
        return [Double(value)]
    case "hip_valley":
        let value = try hipValley(rise: r(0), pitchA: r(1), pitchB: r(2))
        return value.values
    case "roof_surface_area":
        let value = try roofSurfaceArea(planArea: r(0), pitch: r(1))
        return [Double(value)]
    case "gable_end_area":
        let value = try gableEndArea(span: r(0), pitch: r(1))
        return [Double(value)]
    case "prismoidal_volume":
        let value = try prismoidalVolume(a1: r(0), am: r(1), a2: r(2), length: r(3))
        return [Double(value)]
    case "average_end_area_volume":
        let value = try averageEndAreaVolume(a1: r(0), a2: r(1), length: r(2))
        return [Double(value)]
    case "frustum_volume":
        let value = try frustumVolume(a1: r(0), a2: r(1), height: r(2))
        return [Double(value)]
    case "cone_frustum_volume":
        let value = try coneFrustumVolume(r1: r(0), r2: r(1), height: r(2))
        return [Double(value)]
    case "spherical_cap_volume":
        let value = try sphericalCapVolume(radius: r(0), height: r(1))
        return [Double(value)]
    case "arc_from_chord_rise":
        let value = try arcFromChordRise(chord: r(0), rise: r(1))
        return value.values
    case "arc_from_radius_angle":
        let value = try arcFromRadiusAngle(radius: r(0), angle: r(1))
        return value.values
    case "stair_layout":
        let value = try stairLayout(totalRise: r(0), maxRiser: r(1), tread: r(2))
        return value.values
    case "stair_check":
        let value = try stairCheck(riser: r(0), tread: r(1), limits: StairLimits(riserMin: r(2), riserMax: r(3), treadMin: r(4), treadMax: r(5), stepSumMin: r(6), stepSumMax: r(7)))
        return value.values
    case "stair_design":
        let value = try stairDesign(totalRise: r(0), maxRiser: r(1), tread: r(2), openingHeight: r(3), minClear: r(4))
        return value.values
    case "ramp_layout":
        let value = try rampLayout(totalRise: r(0), maxSlope: r(1), maxRunRise: r(2), landing: r(3))
        return value.values
    case "ramp_check":
        let value = try rampCheck(rise: r(0), run: r(1), maxSlope: r(2), maxRunRise: r(3))
        return value.values
    case "polygon_props":
        let value = try polygonProps(vertices: even(a, 0).map { r($0) })
        return value.values
    case "polygon_volume_under_plane":
        let value = try polygonVolumeUnderPlane(vertices: even(a, 3).map { r($0) }, z0: r(0), gx: r(1), gy: r(2))
        return [Double(value)]
    case "shadow_angles":
        let value = try shadowAngles(altitude: r(0), azimuth: r(1), wallAzimuth: r(2))
        return value.values
    case "overhang_shade":
        let value = try overhangShade(projection: r(0), gap: r(1), height: r(2), verticalAngle: r(3))
        return [Double(value)]
    case "overhang_projection":
        let value = try overhangProjection(gap: r(0), height: r(1), verticalAngle: r(2), fraction: r(3))
        return [Double(value)]
    case "fin_shade":
        let value = try finShade(projection: r(0), gap: r(1), width: r(2), horizontalAngle: r(3))
        return [Double(value)]
    case "curved_ramp_slopes":
        let value = try curvedRampSlopes(rise: r(0), turn: r(1), centreRadius: r(2), width: r(3))
        return value.values
    case "resultant_slope":
        let value = try resultantSlope(running: r(0), cross: r(1))
        return [Double(value)]
    case "hip_valley_at_corner":
        let value = try hipValleyAtCorner(rise: r(0), pitchA: r(1), pitchB: r(2), corner: r(3))
        return value.values
    case "finite_overhang_shade":
        let value = try finiteOverhangShade(width: r(0), height: r(1), verticalAngle: r(2), horizontalAngle: r(3))
        return [Double(value)]
    case "spiral_stair_layout":
        let value = try spiralStairLayout(totalRise: r(0), maxRiser: r(1), turn: r(2), walklineRadius: r(3))
        return value.values
    case "truncated_prism_volume":
        let value = try truncatedPrismVolume()
        return [Double(value)]
    case "winder_tread":
        let value = try winderTread(angle: r(0), innerDistance: r(1), stairWidth: r(2), walklineDistance: r(3))
        return value.values
    case "flight_clear_height":
        let value = try flightClearHeight(totalRise: r(0), totalRun: r(1), openingStart: r(2), openingHeight: r(3))
        return value.values
    case "winder_clear_height":
        let value = try winderClearHeight(turn: r(0), winderRise: r(1), openingAngle: r(2), openingHeight: r(3))
        return [Double(value)]
    case "headroom_opening_start":
        let value = try headroomOpeningStart(totalRise: r(0), totalRun: r(1), openingHeight: r(2), minClear: r(3))
        return [Double(value)]
    case "stair_landings":
        let value = try stairLandings(totalRise: r(0), maxRiser: r(1), maxFlightRise: r(2), treadDepth: r(3), landingDepth: r(4))
        return value.values
    case "rafter_cuts":
        let value = try rafterCuts(pitchA: r(0), pitchB: r(1))
        return value.values
    case "overhang_fins_shade":
        let value = try overhangFinsShade(overhang: FiniteOverhang(projection: r(0), gap: r(1), left: r(2), right: r(3)), finProjection: r(4), width: r(5), height: r(6), verticalAngle: r(11), horizontalAngle: r(12))
        return [Double(value)]
    default: return nil
    }
}

/// Calls the Float form of a function by its C name, or returns nil.
func replayCallF32(_ name: String, _ a: [Double]) throws -> [Double]? {
    func r(_ i: Int) -> Float { Float(a[i]) }
    switch name {
    case "pitch_angle":
        let value = try pitchAngle(rise: r(0), run: r(1))
        return [Double(value)]
    case "pitch_from_angle":
        let value = try pitchFromAngle(angle: r(0))
        return [Double(value)]
    case "slope_factor":
        let value = try slopeFactor(pitch: r(0))
        return [Double(value)]
    case "rafter_length":
        let value = try rafterLength(run: r(0), pitch: r(1))
        return [Double(value)]
    case "hip_valley":
        let value = try hipValley(rise: r(0), pitchA: r(1), pitchB: r(2))
        return value.values
    case "roof_surface_area":
        let value = try roofSurfaceArea(planArea: r(0), pitch: r(1))
        return [Double(value)]
    case "gable_end_area":
        let value = try gableEndArea(span: r(0), pitch: r(1))
        return [Double(value)]
    case "prismoidal_volume":
        let value = try prismoidalVolume(a1: r(0), am: r(1), a2: r(2), length: r(3))
        return [Double(value)]
    case "average_end_area_volume":
        let value = try averageEndAreaVolume(a1: r(0), a2: r(1), length: r(2))
        return [Double(value)]
    case "frustum_volume":
        let value = try frustumVolume(a1: r(0), a2: r(1), height: r(2))
        return [Double(value)]
    case "cone_frustum_volume":
        let value = try coneFrustumVolume(r1: r(0), r2: r(1), height: r(2))
        return [Double(value)]
    case "spherical_cap_volume":
        let value = try sphericalCapVolume(radius: r(0), height: r(1))
        return [Double(value)]
    case "arc_from_chord_rise":
        let value = try arcFromChordRise(chord: r(0), rise: r(1))
        return value.values
    case "arc_from_radius_angle":
        let value = try arcFromRadiusAngle(radius: r(0), angle: r(1))
        return value.values
    case "stair_layout":
        let value = try stairLayout(totalRise: r(0), maxRiser: r(1), tread: r(2))
        return value.values
    case "stair_check":
        let value = try stairCheck(riser: r(0), tread: r(1), limits: StairLimitsF32(riserMin: r(2), riserMax: r(3), treadMin: r(4), treadMax: r(5), stepSumMin: r(6), stepSumMax: r(7)))
        return value.values
    case "stair_design":
        let value = try stairDesign(totalRise: r(0), maxRiser: r(1), tread: r(2), openingHeight: r(3), minClear: r(4))
        return value.values
    case "ramp_layout":
        let value = try rampLayout(totalRise: r(0), maxSlope: r(1), maxRunRise: r(2), landing: r(3))
        return value.values
    case "ramp_check":
        let value = try rampCheck(rise: r(0), run: r(1), maxSlope: r(2), maxRunRise: r(3))
        return value.values
    case "polygon_props":
        let value = try polygonProps(vertices: even(a, 0).map { r($0) })
        return value.values
    case "polygon_volume_under_plane":
        let value = try polygonVolumeUnderPlane(vertices: even(a, 3).map { r($0) }, z0: r(0), gx: r(1), gy: r(2))
        return [Double(value)]
    case "shadow_angles":
        let value = try shadowAngles(altitude: r(0), azimuth: r(1), wallAzimuth: r(2))
        return value.values
    case "overhang_shade":
        let value = try overhangShade(projection: r(0), gap: r(1), height: r(2), verticalAngle: r(3))
        return [Double(value)]
    case "overhang_projection":
        let value = try overhangProjection(gap: r(0), height: r(1), verticalAngle: r(2), fraction: r(3))
        return [Double(value)]
    case "fin_shade":
        let value = try finShade(projection: r(0), gap: r(1), width: r(2), horizontalAngle: r(3))
        return [Double(value)]
    case "curved_ramp_slopes":
        let value = try curvedRampSlopes(rise: r(0), turn: r(1), centreRadius: r(2), width: r(3))
        return value.values
    case "resultant_slope":
        let value = try resultantSlope(running: r(0), cross: r(1))
        return [Double(value)]
    case "hip_valley_at_corner":
        let value = try hipValleyAtCorner(rise: r(0), pitchA: r(1), pitchB: r(2), corner: r(3))
        return value.values
    case "finite_overhang_shade":
        let value = try finiteOverhangShade(width: r(0), height: r(1), verticalAngle: r(2), horizontalAngle: r(3))
        return [Double(value)]
    case "spiral_stair_layout":
        let value = try spiralStairLayout(totalRise: r(0), maxRiser: r(1), turn: r(2), walklineRadius: r(3))
        return value.values
    case "truncated_prism_volume":
        let value = try truncatedPrismVolume()
        return [Double(value)]
    case "winder_tread":
        let value = try winderTread(angle: r(0), innerDistance: r(1), stairWidth: r(2), walklineDistance: r(3))
        return value.values
    case "flight_clear_height":
        let value = try flightClearHeight(totalRise: r(0), totalRun: r(1), openingStart: r(2), openingHeight: r(3))
        return value.values
    case "winder_clear_height":
        let value = try winderClearHeight(turn: r(0), winderRise: r(1), openingAngle: r(2), openingHeight: r(3))
        return [Double(value)]
    case "headroom_opening_start":
        let value = try headroomOpeningStart(totalRise: r(0), totalRun: r(1), openingHeight: r(2), minClear: r(3))
        return [Double(value)]
    case "stair_landings":
        let value = try stairLandings(totalRise: r(0), maxRiser: r(1), maxFlightRise: r(2), treadDepth: r(3), landingDepth: r(4))
        return value.values
    case "rafter_cuts":
        let value = try rafterCuts(pitchA: r(0), pitchB: r(1))
        return value.values
    case "overhang_fins_shade":
        let value = try overhangFinsShade(overhang: FiniteOverhangF32(projection: r(0), gap: r(1), left: r(2), right: r(3)), finProjection: r(4), width: r(5), height: r(6), verticalAngle: r(11), horizontalAngle: r(12))
        return [Double(value)]
    default: return nil
    }
}

let replayNames: [String] = ["arc_from_chord_rise", "arc_from_radius_angle", "average_end_area_volume", "cone_frustum_volume", "curved_ramp_slopes", "fin_shade", "finite_overhang_shade", "flight_clear_height", "frustum_volume", "gable_end_area", "headroom_opening_start", "hip_valley", "hip_valley_at_corner", "overhang_fins_shade", "overhang_projection", "overhang_shade", "pitch_angle", "pitch_from_angle", "polygon_props", "polygon_volume_under_plane", "prismoidal_volume", "rafter_cuts", "rafter_length", "ramp_check", "ramp_layout", "resultant_slope", "roof_surface_area", "shadow_angles", "slope_factor", "spherical_cap_volume", "spiral_stair_layout", "stair_check", "stair_design", "stair_landings", "stair_layout", "truncated_prism_volume", "winder_clear_height", "winder_tread"]

// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import CRiceMathArchGeom

/// The angle of a slope, in radians.
public func pitchAngle(rise: Double, run: Double) throws -> Double {
    var out: Double = 0
    try callChecked { rm_archgeom_pitch_angle(rise, run, &out, $0) }
    return out
}

/// Calls `rm_archgeom_pitch_angle_f32`.
public func pitchAngle(rise: Float, run: Float) throws -> Float {
    var out: Float = 0
    try callChecked { rm_archgeom_pitch_angle_f32(rise, run, &out, $0) }
    return out
}

/// The pitch from an angle in radians, as rise per unit run.
public func pitchFromAngle(angle: Double) throws -> Double {
    var out: Double = 0
    try callChecked { rm_archgeom_pitch_from_angle(angle, &out, $0) }
    return out
}

/// Calls `rm_archgeom_pitch_from_angle_f32`.
public func pitchFromAngle(angle: Float) throws -> Float {
    var out: Float = 0
    try callChecked { rm_archgeom_pitch_from_angle_f32(angle, &out, $0) }
    return out
}

/// The dimensionless slope factor.
public func slopeFactor(pitch: Double) throws -> Double {
    var out: Double = 0
    try callChecked { rm_archgeom_slope_factor(pitch, &out, $0) }
    return out
}

/// Calls `rm_archgeom_slope_factor_f32`.
public func slopeFactor(pitch: Float) throws -> Float {
    var out: Float = 0
    try callChecked { rm_archgeom_slope_factor_f32(pitch, &out, $0) }
    return out
}

/// The rafter length, in length units.
public func rafterLength(run: Double, pitch: Double) throws -> Double {
    var out: Double = 0
    try callChecked { rm_archgeom_rafter_length(run, pitch, &out, $0) }
    return out
}

/// Calls `rm_archgeom_rafter_length_f32`.
public func rafterLength(run: Float, pitch: Float) throws -> Float {
    var out: Float = 0
    try callChecked { rm_archgeom_rafter_length_f32(run, pitch, &out, $0) }
    return out
}

/// The hip or valley geometry, in length units and radians.
public func hipValley(rise: Double, pitchA: Double, pitchB: Double) throws -> HipValleyResult {
    var out = rm_archgeom_hip_valley_result()
    try callChecked { rm_archgeom_hip_valley(rise, pitchA, pitchB, &out, $0) }
    return HipValleyResult(out)
}

/// Calls `rm_archgeom_hip_valley_f32`.
public func hipValley(rise: Float, pitchA: Float, pitchB: Float) throws -> HipValleyResultF32 {
    var out = rm_archgeom_hip_valley_result_f32()
    try callChecked { rm_archgeom_hip_valley_f32(rise, pitchA, pitchB, &out, $0) }
    return HipValleyResultF32(out)
}

/// The roof area, in squared length units.
public func roofSurfaceArea(planArea: Double, pitch: Double) throws -> Double {
    var out: Double = 0
    try callChecked { rm_archgeom_roof_surface_area(planArea, pitch, &out, $0) }
    return out
}

/// Calls `rm_archgeom_roof_surface_area_f32`.
public func roofSurfaceArea(planArea: Float, pitch: Float) throws -> Float {
    var out: Float = 0
    try callChecked { rm_archgeom_roof_surface_area_f32(planArea, pitch, &out, $0) }
    return out
}

/// The gable area, in squared length units.
public func gableEndArea(span: Double, pitch: Double) throws -> Double {
    var out: Double = 0
    try callChecked { rm_archgeom_gable_end_area(span, pitch, &out, $0) }
    return out
}

/// Calls `rm_archgeom_gable_end_area_f32`.
public func gableEndArea(span: Float, pitch: Float) throws -> Float {
    var out: Float = 0
    try callChecked { rm_archgeom_gable_end_area_f32(span, pitch, &out, $0) }
    return out
}

/// The prismoidal volume, in cubed length units.
public func prismoidalVolume(a1: Double, am: Double, a2: Double, length: Double) throws -> Double {
    var out: Double = 0
    try callChecked { rm_archgeom_prismoidal_volume(a1, am, a2, length, &out, $0) }
    return out
}

/// Calls `rm_archgeom_prismoidal_volume_f32`.
public func prismoidalVolume(a1: Float, am: Float, a2: Float, length: Float) throws -> Float {
    var out: Float = 0
    try callChecked { rm_archgeom_prismoidal_volume_f32(a1, am, a2, length, &out, $0) }
    return out
}

/// The average end area volume, in cubed length units.
public func averageEndAreaVolume(a1: Double, a2: Double, length: Double) throws -> Double {
    var out: Double = 0
    try callChecked { rm_archgeom_average_end_area_volume(a1, a2, length, &out, $0) }
    return out
}

/// Calls `rm_archgeom_average_end_area_volume_f32`.
public func averageEndAreaVolume(a1: Float, a2: Float, length: Float) throws -> Float {
    var out: Float = 0
    try callChecked { rm_archgeom_average_end_area_volume_f32(a1, a2, length, &out, $0) }
    return out
}

/// The frustum volume, in cubed length units.
public func frustumVolume(a1: Double, a2: Double, height: Double) throws -> Double {
    var out: Double = 0
    try callChecked { rm_archgeom_frustum_volume(a1, a2, height, &out, $0) }
    return out
}

/// Calls `rm_archgeom_frustum_volume_f32`.
public func frustumVolume(a1: Float, a2: Float, height: Float) throws -> Float {
    var out: Float = 0
    try callChecked { rm_archgeom_frustum_volume_f32(a1, a2, height, &out, $0) }
    return out
}

/// The cone frustum volume, in cubed length units.
public func coneFrustumVolume(r1: Double, r2: Double, height: Double) throws -> Double {
    var out: Double = 0
    try callChecked { rm_archgeom_cone_frustum_volume(r1, r2, height, &out, $0) }
    return out
}

/// Calls `rm_archgeom_cone_frustum_volume_f32`.
public func coneFrustumVolume(r1: Float, r2: Float, height: Float) throws -> Float {
    var out: Float = 0
    try callChecked { rm_archgeom_cone_frustum_volume_f32(r1, r2, height, &out, $0) }
    return out
}

/// The spherical cap volume, in cubed length units.
public func sphericalCapVolume(radius: Double, height: Double) throws -> Double {
    var out: Double = 0
    try callChecked { rm_archgeom_spherical_cap_volume(radius, height, &out, $0) }
    return out
}

/// Calls `rm_archgeom_spherical_cap_volume_f32`.
public func sphericalCapVolume(radius: Float, height: Float) throws -> Float {
    var out: Float = 0
    try callChecked { rm_archgeom_spherical_cap_volume_f32(radius, height, &out, $0) }
    return out
}

/// The arc geometry, in length units, radians and squared length units.
public func arcFromChordRise(chord: Double, rise: Double) throws -> ArcSegment {
    var out = rm_archgeom_arc_segment()
    try callChecked { rm_archgeom_arc_from_chord_rise(chord, rise, &out, $0) }
    return ArcSegment(out)
}

/// Calls `rm_archgeom_arc_from_chord_rise_f32`.
public func arcFromChordRise(chord: Float, rise: Float) throws -> ArcSegmentF32 {
    var out = rm_archgeom_arc_segment_f32()
    try callChecked { rm_archgeom_arc_from_chord_rise_f32(chord, rise, &out, $0) }
    return ArcSegmentF32(out)
}

/// The arc geometry, in length units, radians and squared length units.
public func arcFromRadiusAngle(radius: Double, angle: Double) throws -> ArcSegment {
    var out = rm_archgeom_arc_segment()
    try callChecked { rm_archgeom_arc_from_radius_angle(radius, angle, &out, $0) }
    return ArcSegment(out)
}

/// Calls `rm_archgeom_arc_from_radius_angle_f32`.
public func arcFromRadiusAngle(radius: Float, angle: Float) throws -> ArcSegmentF32 {
    var out = rm_archgeom_arc_segment_f32()
    try callChecked { rm_archgeom_arc_from_radius_angle_f32(radius, angle, &out, $0) }
    return ArcSegmentF32(out)
}

/// A straight stair layout, in length units and radians.
public func stairLayout(totalRise: Double, maxRiser: Double, tread: Double) throws -> StairLayoutResult {
    var out = rm_archgeom_stair_layout_result()
    try callChecked { rm_archgeom_stair_layout(totalRise, maxRiser, tread, &out, $0) }
    return StairLayoutResult(out)
}

/// Calls `rm_archgeom_stair_layout_f32`.
public func stairLayout(totalRise: Float, maxRiser: Float, tread: Float) throws -> StairLayoutResultF32 {
    var out = rm_archgeom_stair_layout_result_f32()
    try callChecked { rm_archgeom_stair_layout_f32(totalRise, maxRiser, tread, &out, $0) }
    return StairLayoutResultF32(out)
}

/// Checks a stair against caller-supplied limits.
public func stairCheck(riser: Double, tread: Double, limits: StairLimits) throws -> StairCheckResult {
    var c_limits = limits.c
    var out = rm_archgeom_stair_check_result()
    try callChecked { rm_archgeom_stair_check(riser, tread, &c_limits, &out, $0) }
    return StairCheckResult(out)
}

/// Calls `rm_archgeom_stair_check_f32`.
public func stairCheck(riser: Float, tread: Float, limits: StairLimitsF32) throws -> StairCheckResult {
    var c_limits = limits.c
    var out = rm_archgeom_stair_check_result()
    try callChecked { rm_archgeom_stair_check_f32(riser, tread, &c_limits, &out, $0) }
    return StairCheckResult(out)
}

/// A complete straight stair: layout, three checks and the opening start; `has_opening_start` is 0 when absent.
public func stairDesign(totalRise: Double, maxRiser: Double, tread: Double, limits: StairLimits, openingHeight: Double, minClear: Double) throws -> StairDesignResult {
    var c_limits = limits.c
    var out = rm_archgeom_stair_design_result()
    try callChecked { rm_archgeom_stair_design(totalRise, maxRiser, tread, &c_limits, openingHeight, minClear, &out, $0) }
    return StairDesignResult(out)
}

/// Calls `rm_archgeom_stair_design_f32`.
public func stairDesign(totalRise: Float, maxRiser: Float, tread: Float, limits: StairLimitsF32, openingHeight: Float, minClear: Float) throws -> StairDesignResultF32 {
    var c_limits = limits.c
    var out = rm_archgeom_stair_design_result_f32()
    try callChecked { rm_archgeom_stair_design_f32(totalRise, maxRiser, tread, &c_limits, openingHeight, minClear, &out, $0) }
    return StairDesignResultF32(out)
}

/// Areas and lengths of a rectangle roof; `kind` is `RM_ARCHGEOM_ROOF_GABLE` or `RM_ARCHGEOM_ROOF_HIP`.
public func roofAreas(kind: RoofKind, length: Double, width: Double, pitch: Double, overhang: Double) throws -> RoofAreasResult {
    var out = rm_archgeom_roof_areas_result()
    try callChecked { rm_archgeom_roof_areas(kind.rawValue, length, width, pitch, overhang, &out, $0) }
    return RoofAreasResult(out)
}

/// Calls `rm_archgeom_roof_areas_f32`.
public func roofAreas(kind: RoofKind, length: Float, width: Float, pitch: Float, overhang: Float) throws -> RoofAreasResultF32 {
    var out = rm_archgeom_roof_areas_result_f32()
    try callChecked { rm_archgeom_roof_areas_f32(kind.rawValue, length, width, pitch, overhang, &out, $0) }
    return RoofAreasResultF32(out)
}

/// A ramp layout, in length units and radians.
public func rampLayout(totalRise: Double, maxSlope: Double, maxRunRise: Double, landing: Double) throws -> RampLayoutResult {
    var out = rm_archgeom_ramp_layout_result()
    try callChecked { rm_archgeom_ramp_layout(totalRise, maxSlope, maxRunRise, landing, &out, $0) }
    return RampLayoutResult(out)
}

/// Calls `rm_archgeom_ramp_layout_f32`.
public func rampLayout(totalRise: Float, maxSlope: Float, maxRunRise: Float, landing: Float) throws -> RampLayoutResultF32 {
    var out = rm_archgeom_ramp_layout_result_f32()
    try callChecked { rm_archgeom_ramp_layout_f32(totalRise, maxSlope, maxRunRise, landing, &out, $0) }
    return RampLayoutResultF32(out)
}

/// Checks a ramp against caller-supplied limits.
public func rampCheck(rise: Double, run: Double, maxSlope: Double, maxRunRise: Double) throws -> RampCheckResult {
    var out = rm_archgeom_ramp_check_result()
    try callChecked { rm_archgeom_ramp_check(rise, run, maxSlope, maxRunRise, &out, $0) }
    return RampCheckResult(out)
}

/// Calls `rm_archgeom_ramp_check_f32`.
public func rampCheck(rise: Float, run: Float, maxSlope: Float, maxRunRise: Float) throws -> RampCheckResult {
    var out = rm_archgeom_ramp_check_result()
    try callChecked { rm_archgeom_ramp_check_f32(rise, run, maxSlope, maxRunRise, &out, $0) }
    return RampCheckResult(out)
}

/// Polygon properties; `vertices` holds `2 * vertices_len` numbers as x,y pairs.
public func polygonProps(vertices: [Double]) throws -> PolygonPropsResult {
    var out = rm_archgeom_polygon_props_result()
    try vertices.withUnsafeBufferPointer { p_vertices in
        try callChecked { rm_archgeom_polygon_props(p_vertices.baseAddress, p_vertices.count / 2, &out, $0) }
    }
    return PolygonPropsResult(out)
}

/// Calls `rm_archgeom_polygon_props_f32`.
public func polygonProps(vertices: [Float]) throws -> PolygonPropsResultF32 {
    var out = rm_archgeom_polygon_props_result_f32()
    try vertices.withUnsafeBufferPointer { p_vertices in
        try callChecked { rm_archgeom_polygon_props_f32(p_vertices.baseAddress, p_vertices.count / 2, &out, $0) }
    }
    return PolygonPropsResultF32(out)
}

/// Volume in cubed units; `vertices` holds `2 * vertices_len` numbers as x,y pairs.
public func polygonVolumeUnderPlane(vertices: [Double], z0: Double, gx: Double, gy: Double) throws -> Double {
    var out: Double = 0
    try vertices.withUnsafeBufferPointer { p_vertices in
        try callChecked { rm_archgeom_polygon_volume_under_plane(p_vertices.baseAddress, p_vertices.count / 2, z0, gx, gy, &out, $0) }
    }
    return out
}

/// Calls `rm_archgeom_polygon_volume_under_plane_f32`.
public func polygonVolumeUnderPlane(vertices: [Float], z0: Float, gx: Float, gy: Float) throws -> Float {
    var out: Float = 0
    try vertices.withUnsafeBufferPointer { p_vertices in
        try callChecked { rm_archgeom_polygon_volume_under_plane_f32(p_vertices.baseAddress, p_vertices.count / 2, z0, gx, gy, &out, $0) }
    }
    return out
}

/// Shadow angles in radians relative to the wall normal.
public func shadowAngles(altitude: Double, azimuth: Double, wallAzimuth: Double) throws -> ShadowAnglesResult {
    var out = rm_archgeom_shadow_angles_result()
    try callChecked { rm_archgeom_shadow_angles(altitude, azimuth, wallAzimuth, &out, $0) }
    return ShadowAnglesResult(out)
}

/// Calls `rm_archgeom_shadow_angles_f32`.
public func shadowAngles(altitude: Float, azimuth: Float, wallAzimuth: Float) throws -> ShadowAnglesResultF32 {
    var out = rm_archgeom_shadow_angles_result_f32()
    try callChecked { rm_archgeom_shadow_angles_f32(altitude, azimuth, wallAzimuth, &out, $0) }
    return ShadowAnglesResultF32(out)
}

/// Fraction of window height shaded by an overhang.
public func overhangShade(projection: Double, gap: Double, height: Double, verticalAngle: Double) throws -> Double {
    var out: Double = 0
    try callChecked { rm_archgeom_overhang_shade(projection, gap, height, verticalAngle, &out, $0) }
    return out
}

/// Calls `rm_archgeom_overhang_shade_f32`.
public func overhangShade(projection: Float, gap: Float, height: Float, verticalAngle: Float) throws -> Float {
    var out: Float = 0
    try callChecked { rm_archgeom_overhang_shade_f32(projection, gap, height, verticalAngle, &out, $0) }
    return out
}

/// Overhang projection in length units for a shading fraction.
public func overhangProjection(gap: Double, height: Double, verticalAngle: Double, fraction: Double) throws -> Double {
    var out: Double = 0
    try callChecked { rm_archgeom_overhang_projection(gap, height, verticalAngle, fraction, &out, $0) }
    return out
}

/// Calls `rm_archgeom_overhang_projection_f32`.
public func overhangProjection(gap: Float, height: Float, verticalAngle: Float, fraction: Float) throws -> Float {
    var out: Float = 0
    try callChecked { rm_archgeom_overhang_projection_f32(gap, height, verticalAngle, fraction, &out, $0) }
    return out
}

/// Fraction of window width shaded by a fin.
public func finShade(projection: Double, gap: Double, width: Double, horizontalAngle: Double) throws -> Double {
    var out: Double = 0
    try callChecked { rm_archgeom_fin_shade(projection, gap, width, horizontalAngle, &out, $0) }
    return out
}

/// Calls `rm_archgeom_fin_shade_f32`.
public func finShade(projection: Float, gap: Float, width: Float, horizontalAngle: Float) throws -> Float {
    var out: Float = 0
    try callChecked { rm_archgeom_fin_shade_f32(projection, gap, width, horizontalAngle, &out, $0) }
    return out
}

/// The running slopes and centreline length of a curved ramp.
public func curvedRampSlopes(rise: Double, turn: Double, centreRadius: Double, width: Double) throws -> CurvedRampSlopesResult {
    var out = rm_archgeom_curved_ramp_slopes_result()
    try callChecked { rm_archgeom_curved_ramp_slopes(rise, turn, centreRadius, width, &out, $0) }
    return CurvedRampSlopesResult(out)
}

/// Calls `rm_archgeom_curved_ramp_slopes_f32`.
public func curvedRampSlopes(rise: Float, turn: Float, centreRadius: Float, width: Float) throws -> CurvedRampSlopesResultF32 {
    var out = rm_archgeom_curved_ramp_slopes_result_f32()
    try callChecked { rm_archgeom_curved_ramp_slopes_f32(rise, turn, centreRadius, width, &out, $0) }
    return CurvedRampSlopesResultF32(out)
}

/// The resultant of perpendicular running and cross slopes.
public func resultantSlope(running: Double, cross: Double) throws -> Double {
    var out: Double = 0
    try callChecked { rm_archgeom_resultant_slope(running, cross, &out, $0) }
    return out
}

/// Calls `rm_archgeom_resultant_slope_f32`.
public func resultantSlope(running: Float, cross: Float) throws -> Float {
    var out: Float = 0
    try callChecked { rm_archgeom_resultant_slope_f32(running, cross, &out, $0) }
    return out
}

/// The hip or valley geometry at a corner angle in radians.
public func hipValleyAtCorner(rise: Double, pitchA: Double, pitchB: Double, corner: Double) throws -> HipValleyResult {
    var out = rm_archgeom_hip_valley_result()
    try callChecked { rm_archgeom_hip_valley_at_corner(rise, pitchA, pitchB, corner, &out, $0) }
    return HipValleyResult(out)
}

/// Calls `rm_archgeom_hip_valley_at_corner_f32`.
public func hipValleyAtCorner(rise: Float, pitchA: Float, pitchB: Float, corner: Float) throws -> HipValleyResultF32 {
    var out = rm_archgeom_hip_valley_result_f32()
    try callChecked { rm_archgeom_hip_valley_at_corner_f32(rise, pitchA, pitchB, corner, &out, $0) }
    return HipValleyResultF32(out)
}

/// Shaded window fraction for a finite overhang.
public func finiteOverhangShade(overhang: FiniteOverhang, width: Double, height: Double, verticalAngle: Double, horizontalAngle: Double) throws -> Double {
    var c_overhang = overhang.c
    var out: Double = 0
    try callChecked { rm_archgeom_finite_overhang_shade(&c_overhang, width, height, verticalAngle, horizontalAngle, &out, $0) }
    return out
}

/// Calls `rm_archgeom_finite_overhang_shade_f32`.
public func finiteOverhangShade(overhang: FiniteOverhangF32, width: Float, height: Float, verticalAngle: Float, horizontalAngle: Float) throws -> Float {
    var c_overhang = overhang.c
    var out: Float = 0
    try callChecked { rm_archgeom_finite_overhang_shade_f32(&c_overhang, width, height, verticalAngle, horizontalAngle, &out, $0) }
    return out
}

/// A spiral stair layout in length units and radians.
public func spiralStairLayout(totalRise: Double, maxRiser: Double, turn: Double, walklineRadius: Double) throws -> SpiralStairLayoutResult {
    var out = rm_archgeom_spiral_stair_layout_result()
    try callChecked { rm_archgeom_spiral_stair_layout(totalRise, maxRiser, turn, walklineRadius, &out, $0) }
    return SpiralStairLayoutResult(out)
}

/// Calls `rm_archgeom_spiral_stair_layout_f32`.
public func spiralStairLayout(totalRise: Float, maxRiser: Float, turn: Float, walklineRadius: Float) throws -> SpiralStairLayoutResultF32 {
    var out = rm_archgeom_spiral_stair_layout_result_f32()
    try callChecked { rm_archgeom_spiral_stair_layout_f32(totalRise, maxRiser, turn, walklineRadius, &out, $0) }
    return SpiralStairLayoutResultF32(out)
}

/// Signed grid volume; heights holds `heights_len` row-major numbers, with columns per row.
public func gridVolume(heights: [Double], columns: Int, dx: Double, dy: Double, datum: Double) throws -> Double {
    var out: Double = 0
    try heights.withUnsafeBufferPointer { p_heights in
        try callChecked { rm_archgeom_grid_volume(p_heights.baseAddress, p_heights.count, columns, dx, dy, datum, &out, $0) }
    }
    return out
}

/// Calls `rm_archgeom_grid_volume_f32`.
public func gridVolume(heights: [Float], columns: Int, dx: Float, dy: Float, datum: Float) throws -> Float {
    var out: Float = 0
    try heights.withUnsafeBufferPointer { p_heights in
        try callChecked { rm_archgeom_grid_volume_f32(p_heights.baseAddress, p_heights.count, columns, dx, dy, datum, &out, $0) }
    }
    return out
}

/// Signed triangular prism volume; vertices holds three x,y pairs and heights holds three numbers.
public func truncatedPrismVolume(vertices: [Double], heights: [Double]) throws -> Double {
    guard vertices.count == 6 else { throw ArchGeomError.count("vertices", expected: 6, found: vertices.count) }
    guard heights.count == 3 else { throw ArchGeomError.count("heights", expected: 3, found: heights.count) }
    var out: Double = 0
    try vertices.withUnsafeBufferPointer { p_vertices in
        try heights.withUnsafeBufferPointer { p_heights in
            try callChecked { rm_archgeom_truncated_prism_volume(p_vertices.baseAddress, p_heights.baseAddress, &out, $0) }
        }
    }
    return out
}

/// Calls `rm_archgeom_truncated_prism_volume_f32`.
public func truncatedPrismVolume(vertices: [Float], heights: [Float]) throws -> Float {
    guard vertices.count == 6 else { throw ArchGeomError.count("vertices", expected: 6, found: vertices.count) }
    guard heights.count == 3 else { throw ArchGeomError.count("heights", expected: 3, found: heights.count) }
    var out: Float = 0
    try vertices.withUnsafeBufferPointer { p_vertices in
        try heights.withUnsafeBufferPointer { p_heights in
            try callChecked { rm_archgeom_truncated_prism_volume_f32(p_vertices.baseAddress, p_heights.baseAddress, &out, $0) }
        }
    }
    return out
}

/// A winder tread: widths at three lines and the plan area, in length units.
public func winderTread(angle: Double, innerDistance: Double, stairWidth: Double, walklineDistance: Double) throws -> WinderTreadResult {
    var out = rm_archgeom_winder_tread_result()
    try callChecked { rm_archgeom_winder_tread(angle, innerDistance, stairWidth, walklineDistance, &out, $0) }
    return WinderTreadResult(out)
}

/// Calls `rm_archgeom_winder_tread_f32`.
public func winderTread(angle: Float, innerDistance: Float, stairWidth: Float, walklineDistance: Float) throws -> WinderTreadResultF32 {
    var out = rm_archgeom_winder_tread_result_f32()
    try callChecked { rm_archgeom_winder_tread_f32(angle, innerDistance, stairWidth, walklineDistance, &out, $0) }
    return WinderTreadResultF32(out)
}

/// Clear heights over a straight flight, in length units.
public func flightClearHeight(totalRise: Double, totalRun: Double, openingStart: Double, openingHeight: Double) throws -> FlightClearanceResult {
    var out = rm_archgeom_flight_clearance_result()
    try callChecked { rm_archgeom_flight_clear_height(totalRise, totalRun, openingStart, openingHeight, &out, $0) }
    return FlightClearanceResult(out)
}

/// Calls `rm_archgeom_flight_clear_height_f32`.
public func flightClearHeight(totalRise: Float, totalRun: Float, openingStart: Float, openingHeight: Float) throws -> FlightClearanceResultF32 {
    var out = rm_archgeom_flight_clearance_result_f32()
    try callChecked { rm_archgeom_flight_clear_height_f32(totalRise, totalRun, openingStart, openingHeight, &out, $0) }
    return FlightClearanceResultF32(out)
}

/// Clear height over a winder, in length units.
public func winderClearHeight(turn: Double, winderRise: Double, openingAngle: Double, openingHeight: Double) throws -> Double {
    var out: Double = 0
    try callChecked { rm_archgeom_winder_clear_height(turn, winderRise, openingAngle, openingHeight, &out, $0) }
    return out
}

/// Calls `rm_archgeom_winder_clear_height_f32`.
public func winderClearHeight(turn: Float, winderRise: Float, openingAngle: Float, openingHeight: Float) throws -> Float {
    var out: Float = 0
    try callChecked { rm_archgeom_winder_clear_height_f32(turn, winderRise, openingAngle, openingHeight, &out, $0) }
    return out
}

/// Start of a floor opening that keeps a minimum clear height, in length units.
public func headroomOpeningStart(totalRise: Double, totalRun: Double, openingHeight: Double, minClear: Double) throws -> Double {
    var out: Double = 0
    try callChecked { rm_archgeom_headroom_opening_start(totalRise, totalRun, openingHeight, minClear, &out, $0) }
    return out
}

/// Calls `rm_archgeom_headroom_opening_start_f32`.
public func headroomOpeningStart(totalRise: Float, totalRun: Float, openingHeight: Float, minClear: Float) throws -> Float {
    var out: Float = 0
    try callChecked { rm_archgeom_headroom_opening_start_f32(totalRise, totalRun, openingHeight, minClear, &out, $0) }
    return out
}

/// A stair layout with landings, in length units.
public func stairLandings(totalRise: Double, maxRiser: Double, maxFlightRise: Double, treadDepth: Double, landingDepth: Double) throws -> LandingLayoutResult {
    var out = rm_archgeom_landing_layout_result()
    try callChecked { rm_archgeom_stair_landings(totalRise, maxRiser, maxFlightRise, treadDepth, landingDepth, &out, $0) }
    return LandingLayoutResult(out)
}

/// Calls `rm_archgeom_stair_landings_f32`.
public func stairLandings(totalRise: Float, maxRiser: Float, maxFlightRise: Float, treadDepth: Float, landingDepth: Float) throws -> LandingLayoutResultF32 {
    var out = rm_archgeom_landing_layout_result_f32()
    try callChecked { rm_archgeom_stair_landings_f32(totalRise, maxRiser, maxFlightRise, treadDepth, landingDepth, &out, $0) }
    return LandingLayoutResultF32(out)
}

/// Backing and side cut angles of a hip or valley rafter, in radians.
public func rafterCuts(pitchA: Double, pitchB: Double) throws -> RafterCutsResult {
    var out = rm_archgeom_rafter_cuts_result()
    try callChecked { rm_archgeom_rafter_cuts(pitchA, pitchB, &out, $0) }
    return RafterCutsResult(out)
}

/// Calls `rm_archgeom_rafter_cuts_f32`.
public func rafterCuts(pitchA: Float, pitchB: Float) throws -> RafterCutsResultF32 {
    var out = rm_archgeom_rafter_cuts_result_f32()
    try callChecked { rm_archgeom_rafter_cuts_f32(pitchA, pitchB, &out, $0) }
    return RafterCutsResultF32(out)
}

/// Fraction of a window shaded by an overhang and a fin on each side.
public func overhangFinsShade(overhang: FiniteOverhang, finProjection: Double, width: Double, height: Double, verticalAngle: Double, horizontalAngle: Double) throws -> Double {
    var c_overhang = overhang.c
    var out: Double = 0
    try callChecked { rm_archgeom_overhang_fins_shade(&c_overhang, finProjection, width, height, verticalAngle, horizontalAngle, &out, $0) }
    return out
}

/// Calls `rm_archgeom_overhang_fins_shade_f32`.
public func overhangFinsShade(overhang: FiniteOverhangF32, finProjection: Float, width: Float, height: Float, verticalAngle: Float, horizontalAngle: Float) throws -> Float {
    var c_overhang = overhang.c
    var out: Float = 0
    try callChecked { rm_archgeom_overhang_fins_shade_f32(&c_overhang, finProjection, width, height, verticalAngle, horizontalAngle, &out, $0) }
    return out
}

/// Pitch angle with uncertainty. Plain order. outputs: angle
public func pitchAngle(rise: Measured, run: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    try callChecked { rm_arch_geom_pitch_angle_u(rise.c, run.c, &out, $0) }
    return MeasuredOut(out)
}

/// Calls `rm_arch_geom_pitch_angle_f32_u`.
public func pitchAngle(rise: MeasuredF32, run: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    try callChecked { rm_arch_geom_pitch_angle_f32_u(rise.c, run.c, &out, $0) }
    return MeasuredOutF32(out)
}

/// Pitch from angle with uncertainty. Plain order. outputs: pitch
public func pitchFromAngle(angle: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    try callChecked { rm_arch_geom_pitch_from_angle_u(angle.c, &out, $0) }
    return MeasuredOut(out)
}

/// Calls `rm_arch_geom_pitch_from_angle_f32_u`.
public func pitchFromAngle(angle: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    try callChecked { rm_arch_geom_pitch_from_angle_f32_u(angle.c, &out, $0) }
    return MeasuredOutF32(out)
}

/// Slope factor with uncertainty. Plain order. outputs: slope_factor
public func slopeFactor(pitch: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    try callChecked { rm_arch_geom_slope_factor_u(pitch.c, &out, $0) }
    return MeasuredOut(out)
}

/// Calls `rm_arch_geom_slope_factor_f32_u`.
public func slopeFactor(pitch: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    try callChecked { rm_arch_geom_slope_factor_f32_u(pitch.c, &out, $0) }
    return MeasuredOutF32(out)
}

/// Rafter length with uncertainty. Plain order. outputs: length
public func rafterLength(run: Measured, pitch: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    try callChecked { rm_arch_geom_rafter_length_u(run.c, pitch.c, &out, $0) }
    return MeasuredOut(out)
}

/// Calls `rm_arch_geom_rafter_length_f32_u`.
public func rafterLength(run: MeasuredF32, pitch: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    try callChecked { rm_arch_geom_rafter_length_f32_u(run.c, pitch.c, &out, $0) }
    return MeasuredOutF32(out)
}

/// Calls `rm_arch_geom_hip_valley_u`.
public func hipValley(rise: Measured, pitchA: Measured, pitchB: Measured) throws -> HipValleyMeasured {
    var out = rm_arch_geom_hip_valley_measured()
    try callChecked { rm_arch_geom_hip_valley_u(rise.c, pitchA.c, pitchB.c, &out, $0) }
    return HipValleyMeasured(out)
}

/// Calls `rm_arch_geom_hip_valley_f32_u`.
public func hipValley(rise: MeasuredF32, pitchA: MeasuredF32, pitchB: MeasuredF32) throws -> HipValleyMeasuredF32 {
    var out = rm_arch_geom_hip_valley_measured_f32()
    try callChecked { rm_arch_geom_hip_valley_f32_u(rise.c, pitchA.c, pitchB.c, &out, $0) }
    return HipValleyMeasuredF32(out)
}

/// Calls `rm_arch_geom_hip_valley_at_corner_u`.
public func hipValleyAtCorner(rise: Measured, pitchA: Measured, pitchB: Measured, corner: Measured) throws -> HipValleyAtCornerMeasured {
    var out = rm_arch_geom_hip_valley_at_corner_measured()
    try callChecked { rm_arch_geom_hip_valley_at_corner_u(rise.c, pitchA.c, pitchB.c, corner.c, &out, $0) }
    return HipValleyAtCornerMeasured(out)
}

/// Calls `rm_arch_geom_hip_valley_at_corner_f32_u`.
public func hipValleyAtCorner(rise: MeasuredF32, pitchA: MeasuredF32, pitchB: MeasuredF32, corner: MeasuredF32) throws -> HipValleyAtCornerMeasuredF32 {
    var out = rm_arch_geom_hip_valley_at_corner_measured_f32()
    try callChecked { rm_arch_geom_hip_valley_at_corner_f32_u(rise.c, pitchA.c, pitchB.c, corner.c, &out, $0) }
    return HipValleyAtCornerMeasuredF32(out)
}

/// Roof area with uncertainty. Plain order. outputs: area
public func roofSurfaceArea(planArea: Measured, pitch: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    try callChecked { rm_arch_geom_roof_surface_area_u(planArea.c, pitch.c, &out, $0) }
    return MeasuredOut(out)
}

/// Calls `rm_arch_geom_roof_surface_area_f32_u`.
public func roofSurfaceArea(planArea: MeasuredF32, pitch: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    try callChecked { rm_arch_geom_roof_surface_area_f32_u(planArea.c, pitch.c, &out, $0) }
    return MeasuredOutF32(out)
}

/// Gable area with uncertainty. Plain order. outputs: area
public func gableEndArea(span: Measured, pitch: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    try callChecked { rm_arch_geom_gable_end_area_u(span.c, pitch.c, &out, $0) }
    return MeasuredOut(out)
}

/// Calls `rm_arch_geom_gable_end_area_f32_u`.
public func gableEndArea(span: MeasuredF32, pitch: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    try callChecked { rm_arch_geom_gable_end_area_f32_u(span.c, pitch.c, &out, $0) }
    return MeasuredOutF32(out)
}

/// Prismoidal volume with uncertainty. Plain order. outputs: volume
public func prismoidalVolume(a1: Measured, am: Measured, a2: Measured, length: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    try callChecked { rm_arch_geom_prismoidal_volume_u(a1.c, am.c, a2.c, length.c, &out, $0) }
    return MeasuredOut(out)
}

/// Calls `rm_arch_geom_prismoidal_volume_f32_u`.
public func prismoidalVolume(a1: MeasuredF32, am: MeasuredF32, a2: MeasuredF32, length: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    try callChecked { rm_arch_geom_prismoidal_volume_f32_u(a1.c, am.c, a2.c, length.c, &out, $0) }
    return MeasuredOutF32(out)
}

/// Average end area volume with uncertainty. Plain order. outputs: volume
public func averageEndAreaVolume(a1: Measured, a2: Measured, length: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    try callChecked { rm_arch_geom_average_end_area_volume_u(a1.c, a2.c, length.c, &out, $0) }
    return MeasuredOut(out)
}

/// Calls `rm_arch_geom_average_end_area_volume_f32_u`.
public func averageEndAreaVolume(a1: MeasuredF32, a2: MeasuredF32, length: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    try callChecked { rm_arch_geom_average_end_area_volume_f32_u(a1.c, a2.c, length.c, &out, $0) }
    return MeasuredOutF32(out)
}

/// Frustum volume with uncertainty. Plain order. outputs: volume
public func frustumVolume(a1: Measured, a2: Measured, height: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    try callChecked { rm_arch_geom_frustum_volume_u(a1.c, a2.c, height.c, &out, $0) }
    return MeasuredOut(out)
}

/// Calls `rm_arch_geom_frustum_volume_f32_u`.
public func frustumVolume(a1: MeasuredF32, a2: MeasuredF32, height: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    try callChecked { rm_arch_geom_frustum_volume_f32_u(a1.c, a2.c, height.c, &out, $0) }
    return MeasuredOutF32(out)
}

/// Cone frustum volume with uncertainty. Plain order. outputs: volume
public func coneFrustumVolume(r1: Measured, r2: Measured, height: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    try callChecked { rm_arch_geom_cone_frustum_volume_u(r1.c, r2.c, height.c, &out, $0) }
    return MeasuredOut(out)
}

/// Calls `rm_arch_geom_cone_frustum_volume_f32_u`.
public func coneFrustumVolume(r1: MeasuredF32, r2: MeasuredF32, height: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    try callChecked { rm_arch_geom_cone_frustum_volume_f32_u(r1.c, r2.c, height.c, &out, $0) }
    return MeasuredOutF32(out)
}

/// Truncated prism volume with uncertainty. Plain order. outputs: volume
public func truncatedPrismVolume(x1: Measured, y1: Measured, x2: Measured, y2: Measured, x3: Measured, y3: Measured, h1: Measured, h2: Measured, h3: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    try callChecked { rm_arch_geom_truncated_prism_volume_u(x1.c, y1.c, x2.c, y2.c, x3.c, y3.c, h1.c, h2.c, h3.c, &out, $0) }
    return MeasuredOut(out)
}

/// Calls `rm_arch_geom_truncated_prism_volume_f32_u`.
public func truncatedPrismVolume(x1: MeasuredF32, y1: MeasuredF32, x2: MeasuredF32, y2: MeasuredF32, x3: MeasuredF32, y3: MeasuredF32, h1: MeasuredF32, h2: MeasuredF32, h3: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    try callChecked { rm_arch_geom_truncated_prism_volume_f32_u(x1.c, y1.c, x2.c, y2.c, x3.c, y3.c, h1.c, h2.c, h3.c, &out, $0) }
    return MeasuredOutF32(out)
}

/// Spherical cap volume with uncertainty. Plain order. outputs: volume
public func sphericalCapVolume(radius: Measured, height: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    try callChecked { rm_arch_geom_spherical_cap_volume_u(radius.c, height.c, &out, $0) }
    return MeasuredOut(out)
}

/// Calls `rm_arch_geom_spherical_cap_volume_f32_u`.
public func sphericalCapVolume(radius: MeasuredF32, height: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    try callChecked { rm_arch_geom_spherical_cap_volume_f32_u(radius.c, height.c, &out, $0) }
    return MeasuredOutF32(out)
}

/// Calls `rm_arch_geom_arc_from_chord_rise_u`.
public func arcFromChordRise(chord: Measured, rise: Measured) throws -> ArcFromChordRiseMeasured {
    var out = rm_arch_geom_arc_from_chord_rise_measured()
    try callChecked { rm_arch_geom_arc_from_chord_rise_u(chord.c, rise.c, &out, $0) }
    return ArcFromChordRiseMeasured(out)
}

/// Calls `rm_arch_geom_arc_from_chord_rise_f32_u`.
public func arcFromChordRise(chord: MeasuredF32, rise: MeasuredF32) throws -> ArcFromChordRiseMeasuredF32 {
    var out = rm_arch_geom_arc_from_chord_rise_measured_f32()
    try callChecked { rm_arch_geom_arc_from_chord_rise_f32_u(chord.c, rise.c, &out, $0) }
    return ArcFromChordRiseMeasuredF32(out)
}

/// Calls `rm_arch_geom_arc_from_radius_angle_u`.
public func arcFromRadiusAngle(radius: Measured, angle: Measured) throws -> ArcFromRadiusAngleMeasured {
    var out = rm_arch_geom_arc_from_radius_angle_measured()
    try callChecked { rm_arch_geom_arc_from_radius_angle_u(radius.c, angle.c, &out, $0) }
    return ArcFromRadiusAngleMeasured(out)
}

/// Calls `rm_arch_geom_arc_from_radius_angle_f32_u`.
public func arcFromRadiusAngle(radius: MeasuredF32, angle: MeasuredF32) throws -> ArcFromRadiusAngleMeasuredF32 {
    var out = rm_arch_geom_arc_from_radius_angle_measured_f32()
    try callChecked { rm_arch_geom_arc_from_radius_angle_f32_u(radius.c, angle.c, &out, $0) }
    return ArcFromRadiusAngleMeasuredF32(out)
}

/// Calls `rm_arch_geom_stair_layout_u`.
public func stairLayout(totalRise: Measured, maxRiser: Measured, tread: Measured) throws -> StairLayoutMeasured {
    var out = rm_arch_geom_stair_layout_measured()
    try callChecked { rm_arch_geom_stair_layout_u(totalRise.c, maxRiser.c, tread.c, &out, $0) }
    return StairLayoutMeasured(out)
}

/// Calls `rm_arch_geom_stair_layout_f32_u`.
public func stairLayout(totalRise: MeasuredF32, maxRiser: MeasuredF32, tread: MeasuredF32) throws -> StairLayoutMeasuredF32 {
    var out = rm_arch_geom_stair_layout_measured_f32()
    try callChecked { rm_arch_geom_stair_layout_f32_u(totalRise.c, maxRiser.c, tread.c, &out, $0) }
    return StairLayoutMeasuredF32(out)
}

/// Calls `rm_arch_geom_spiral_stair_layout_u`.
public func spiralStairLayout(totalRise: Measured, maxRiser: Measured, turn: Measured, walklineRadius: Measured) throws -> SpiralStairLayoutMeasured {
    var out = rm_arch_geom_spiral_stair_layout_measured()
    try callChecked { rm_arch_geom_spiral_stair_layout_u(totalRise.c, maxRiser.c, turn.c, walklineRadius.c, &out, $0) }
    return SpiralStairLayoutMeasured(out)
}

/// Calls `rm_arch_geom_spiral_stair_layout_f32_u`.
public func spiralStairLayout(totalRise: MeasuredF32, maxRiser: MeasuredF32, turn: MeasuredF32, walklineRadius: MeasuredF32) throws -> SpiralStairLayoutMeasuredF32 {
    var out = rm_arch_geom_spiral_stair_layout_measured_f32()
    try callChecked { rm_arch_geom_spiral_stair_layout_f32_u(totalRise.c, maxRiser.c, turn.c, walklineRadius.c, &out, $0) }
    return SpiralStairLayoutMeasuredF32(out)
}

/// Calls `rm_arch_geom_ramp_layout_u`.
public func rampLayout(totalRise: Measured, maxSlope: Measured, maxRunRise: Measured, landing: Measured) throws -> RampLayoutMeasured {
    var out = rm_arch_geom_ramp_layout_measured()
    try callChecked { rm_arch_geom_ramp_layout_u(totalRise.c, maxSlope.c, maxRunRise.c, landing.c, &out, $0) }
    return RampLayoutMeasured(out)
}

/// Calls `rm_arch_geom_ramp_layout_f32_u`.
public func rampLayout(totalRise: MeasuredF32, maxSlope: MeasuredF32, maxRunRise: MeasuredF32, landing: MeasuredF32) throws -> RampLayoutMeasuredF32 {
    var out = rm_arch_geom_ramp_layout_measured_f32()
    try callChecked { rm_arch_geom_ramp_layout_f32_u(totalRise.c, maxSlope.c, maxRunRise.c, landing.c, &out, $0) }
    return RampLayoutMeasuredF32(out)
}

/// Calls `rm_arch_geom_curved_ramp_slopes_u`.
public func curvedRampSlopes(rise: Measured, turn: Measured, centreRadius: Measured, width: Measured) throws -> CurvedRampSlopesMeasured {
    var out = rm_arch_geom_curved_ramp_slopes_measured()
    try callChecked { rm_arch_geom_curved_ramp_slopes_u(rise.c, turn.c, centreRadius.c, width.c, &out, $0) }
    return CurvedRampSlopesMeasured(out)
}

/// Calls `rm_arch_geom_curved_ramp_slopes_f32_u`.
public func curvedRampSlopes(rise: MeasuredF32, turn: MeasuredF32, centreRadius: MeasuredF32, width: MeasuredF32) throws -> CurvedRampSlopesMeasuredF32 {
    var out = rm_arch_geom_curved_ramp_slopes_measured_f32()
    try callChecked { rm_arch_geom_curved_ramp_slopes_f32_u(rise.c, turn.c, centreRadius.c, width.c, &out, $0) }
    return CurvedRampSlopesMeasuredF32(out)
}

/// Resultant slope with uncertainty. Plain order. outputs: slope
public func resultantSlope(running: Measured, cross: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    try callChecked { rm_arch_geom_resultant_slope_u(running.c, cross.c, &out, $0) }
    return MeasuredOut(out)
}

/// Calls `rm_arch_geom_resultant_slope_f32_u`.
public func resultantSlope(running: MeasuredF32, cross: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    try callChecked { rm_arch_geom_resultant_slope_f32_u(running.c, cross.c, &out, $0) }
    return MeasuredOutF32(out)
}

/// Calls `rm_arch_geom_shadow_angles_u`.
public func shadowAngles(altitude: Measured, azimuth: Measured, wallAzimuth: Measured) throws -> ShadowAnglesMeasured {
    var out = rm_arch_geom_shadow_angles_measured()
    try callChecked { rm_arch_geom_shadow_angles_u(altitude.c, azimuth.c, wallAzimuth.c, &out, $0) }
    return ShadowAnglesMeasured(out)
}

/// Calls `rm_arch_geom_shadow_angles_f32_u`.
public func shadowAngles(altitude: MeasuredF32, azimuth: MeasuredF32, wallAzimuth: MeasuredF32) throws -> ShadowAnglesMeasuredF32 {
    var out = rm_arch_geom_shadow_angles_measured_f32()
    try callChecked { rm_arch_geom_shadow_angles_f32_u(altitude.c, azimuth.c, wallAzimuth.c, &out, $0) }
    return ShadowAnglesMeasuredF32(out)
}

/// Overhang shade fraction with uncertainty. Plain order. outputs: fraction
public func overhangShade(projection: Measured, gap: Measured, height: Measured, verticalAngle: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    try callChecked { rm_arch_geom_overhang_shade_u(projection.c, gap.c, height.c, verticalAngle.c, &out, $0) }
    return MeasuredOut(out)
}

/// Calls `rm_arch_geom_overhang_shade_f32_u`.
public func overhangShade(projection: MeasuredF32, gap: MeasuredF32, height: MeasuredF32, verticalAngle: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    try callChecked { rm_arch_geom_overhang_shade_f32_u(projection.c, gap.c, height.c, verticalAngle.c, &out, $0) }
    return MeasuredOutF32(out)
}

/// Overhang projection with uncertainty. Plain order. outputs: projection
public func overhangProjection(gap: Measured, height: Measured, verticalAngle: Measured, fraction: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    try callChecked { rm_arch_geom_overhang_projection_u(gap.c, height.c, verticalAngle.c, fraction.c, &out, $0) }
    return MeasuredOut(out)
}

/// Calls `rm_arch_geom_overhang_projection_f32_u`.
public func overhangProjection(gap: MeasuredF32, height: MeasuredF32, verticalAngle: MeasuredF32, fraction: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    try callChecked { rm_arch_geom_overhang_projection_f32_u(gap.c, height.c, verticalAngle.c, fraction.c, &out, $0) }
    return MeasuredOutF32(out)
}

/// Fin shade fraction with uncertainty. Plain order. outputs: fraction
public func finShade(projection: Measured, gap: Measured, width: Measured, horizontalAngle: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    try callChecked { rm_arch_geom_fin_shade_u(projection.c, gap.c, width.c, horizontalAngle.c, &out, $0) }
    return MeasuredOut(out)
}

/// Calls `rm_arch_geom_fin_shade_f32_u`.
public func finShade(projection: MeasuredF32, gap: MeasuredF32, width: MeasuredF32, horizontalAngle: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    try callChecked { rm_arch_geom_fin_shade_f32_u(projection.c, gap.c, width.c, horizontalAngle.c, &out, $0) }
    return MeasuredOutF32(out)
}

/// Finite overhang shade with uncertainty; the plate fields come first. Plain order. outputs: fraction
public func finiteOverhangShade(overhang: MeasuredOverhang, width: Measured, height: Measured, verticalAngle: Measured, horizontalAngle: Measured) throws -> MeasuredOut {
    var c_overhang = overhang.c
    var out = rm_measured_out()
    try callChecked { rm_arch_geom_finite_overhang_shade_u(&c_overhang, width.c, height.c, verticalAngle.c, horizontalAngle.c, &out, $0) }
    return MeasuredOut(out)
}

/// Calls `rm_arch_geom_finite_overhang_shade_f32_u`.
public func finiteOverhangShade(overhang: MeasuredOverhangF32, width: MeasuredF32, height: MeasuredF32, verticalAngle: MeasuredF32, horizontalAngle: MeasuredF32) throws -> MeasuredOutF32 {
    var c_overhang = overhang.c
    var out = rm_measured_out_f32()
    try callChecked { rm_arch_geom_finite_overhang_shade_f32_u(&c_overhang, width.c, height.c, verticalAngle.c, horizontalAngle.c, &out, $0) }
    return MeasuredOutF32(out)
}

/// Overhang and fins shade with uncertainty; the plate fields come first. Plain order. outputs: fraction
public func overhangFinsShade(overhang: MeasuredOverhang, finProjection: Measured, width: Measured, height: Measured, verticalAngle: Measured, horizontalAngle: Measured) throws -> MeasuredOut {
    var c_overhang = overhang.c
    var out = rm_measured_out()
    try callChecked { rm_arch_geom_overhang_fins_shade_u(&c_overhang, finProjection.c, width.c, height.c, verticalAngle.c, horizontalAngle.c, &out, $0) }
    return MeasuredOut(out)
}

/// Calls `rm_arch_geom_overhang_fins_shade_f32_u`.
public func overhangFinsShade(overhang: MeasuredOverhangF32, finProjection: MeasuredF32, width: MeasuredF32, height: MeasuredF32, verticalAngle: MeasuredF32, horizontalAngle: MeasuredF32) throws -> MeasuredOutF32 {
    var c_overhang = overhang.c
    var out = rm_measured_out_f32()
    try callChecked { rm_arch_geom_overhang_fins_shade_f32_u(&c_overhang, finProjection.c, width.c, height.c, verticalAngle.c, horizontalAngle.c, &out, $0) }
    return MeasuredOutF32(out)
}

/// Calls `rm_arch_geom_rafter_cuts_u`.
public func rafterCuts(pitchA: Measured, pitchB: Measured) throws -> RafterCutsMeasured {
    var out = rm_arch_geom_rafter_cuts_measured()
    try callChecked { rm_arch_geom_rafter_cuts_u(pitchA.c, pitchB.c, &out, $0) }
    return RafterCutsMeasured(out)
}

/// Calls `rm_arch_geom_rafter_cuts_f32_u`.
public func rafterCuts(pitchA: MeasuredF32, pitchB: MeasuredF32) throws -> RafterCutsMeasuredF32 {
    var out = rm_arch_geom_rafter_cuts_measured_f32()
    try callChecked { rm_arch_geom_rafter_cuts_f32_u(pitchA.c, pitchB.c, &out, $0) }
    return RafterCutsMeasuredF32(out)
}

/// Calls `rm_arch_geom_winder_tread_u`.
public func winderTread(angle: Measured, innerDistance: Measured, stairWidth: Measured, walklineDistance: Measured) throws -> WinderTreadMeasured {
    var out = rm_arch_geom_winder_tread_measured()
    try callChecked { rm_arch_geom_winder_tread_u(angle.c, innerDistance.c, stairWidth.c, walklineDistance.c, &out, $0) }
    return WinderTreadMeasured(out)
}

/// Calls `rm_arch_geom_winder_tread_f32_u`.
public func winderTread(angle: MeasuredF32, innerDistance: MeasuredF32, stairWidth: MeasuredF32, walklineDistance: MeasuredF32) throws -> WinderTreadMeasuredF32 {
    var out = rm_arch_geom_winder_tread_measured_f32()
    try callChecked { rm_arch_geom_winder_tread_f32_u(angle.c, innerDistance.c, stairWidth.c, walklineDistance.c, &out, $0) }
    return WinderTreadMeasuredF32(out)
}

/// Calls `rm_arch_geom_flight_clear_height_u`.
public func flightClearHeight(totalRise: Measured, totalRun: Measured, openingStart: Measured, openingHeight: Measured) throws -> FlightClearHeightMeasured {
    var out = rm_arch_geom_flight_clear_height_measured()
    try callChecked { rm_arch_geom_flight_clear_height_u(totalRise.c, totalRun.c, openingStart.c, openingHeight.c, &out, $0) }
    return FlightClearHeightMeasured(out)
}

/// Calls `rm_arch_geom_flight_clear_height_f32_u`.
public func flightClearHeight(totalRise: MeasuredF32, totalRun: MeasuredF32, openingStart: MeasuredF32, openingHeight: MeasuredF32) throws -> FlightClearHeightMeasuredF32 {
    var out = rm_arch_geom_flight_clear_height_measured_f32()
    try callChecked { rm_arch_geom_flight_clear_height_f32_u(totalRise.c, totalRun.c, openingStart.c, openingHeight.c, &out, $0) }
    return FlightClearHeightMeasuredF32(out)
}

/// Winder clear height with uncertainty. Plain order. outputs: clear_height
public func winderClearHeight(turn: Measured, winderRise: Measured, openingAngle: Measured, openingHeight: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    try callChecked { rm_arch_geom_winder_clear_height_u(turn.c, winderRise.c, openingAngle.c, openingHeight.c, &out, $0) }
    return MeasuredOut(out)
}

/// Calls `rm_arch_geom_winder_clear_height_f32_u`.
public func winderClearHeight(turn: MeasuredF32, winderRise: MeasuredF32, openingAngle: MeasuredF32, openingHeight: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    try callChecked { rm_arch_geom_winder_clear_height_f32_u(turn.c, winderRise.c, openingAngle.c, openingHeight.c, &out, $0) }
    return MeasuredOutF32(out)
}

/// Headroom opening start with uncertainty. Plain order. outputs: opening_start
public func headroomOpeningStart(totalRise: Measured, totalRun: Measured, openingHeight: Measured, minClear: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    try callChecked { rm_arch_geom_headroom_opening_start_u(totalRise.c, totalRun.c, openingHeight.c, minClear.c, &out, $0) }
    return MeasuredOut(out)
}

/// Calls `rm_arch_geom_headroom_opening_start_f32_u`.
public func headroomOpeningStart(totalRise: MeasuredF32, totalRun: MeasuredF32, openingHeight: MeasuredF32, minClear: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    try callChecked { rm_arch_geom_headroom_opening_start_f32_u(totalRise.c, totalRun.c, openingHeight.c, minClear.c, &out, $0) }
    return MeasuredOutF32(out)
}

/// Calls `rm_arch_geom_stair_landings_u`.
public func stairLandings(totalRise: Measured, maxRiser: Measured, maxFlightRise: Measured, treadDepth: Measured, landingDepth: Measured) throws -> StairLandingsMeasured {
    var out = rm_arch_geom_stair_landings_measured()
    try callChecked { rm_arch_geom_stair_landings_u(totalRise.c, maxRiser.c, maxFlightRise.c, treadDepth.c, landingDepth.c, &out, $0) }
    return StairLandingsMeasured(out)
}

/// Calls `rm_arch_geom_stair_landings_f32_u`.
public func stairLandings(totalRise: MeasuredF32, maxRiser: MeasuredF32, maxFlightRise: MeasuredF32, treadDepth: MeasuredF32, landingDepth: MeasuredF32) throws -> StairLandingsMeasuredF32 {
    var out = rm_arch_geom_stair_landings_measured_f32()
    try callChecked { rm_arch_geom_stair_landings_f32_u(totalRise.c, maxRiser.c, maxFlightRise.c, treadDepth.c, landingDepth.c, &out, $0) }
    return StairLandingsMeasuredF32(out)
}

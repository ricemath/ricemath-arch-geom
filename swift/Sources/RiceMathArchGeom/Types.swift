// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import CRiceMathArchGeom

/// The Swift form of `rm_archgeom_hip_valley_result`.
public struct HipValleyResult: Sendable, Equatable {
    public var planLength: Double
    public var length: Double
    public var pitch: Double
    public var planAngle: Double
    public var dihedral: Double
    public init(planLength: Double, length: Double, pitch: Double, planAngle: Double, dihedral: Double) {
        self.planLength = planLength
        self.length = length
        self.pitch = pitch
        self.planAngle = planAngle
        self.dihedral = dihedral
    }
    init(_ c: rm_archgeom_hip_valley_result) {
        planLength = c.plan_length
        length = c.length
        pitch = c.pitch
        planAngle = c.plan_angle
        dihedral = c.dihedral
    }
    var c: rm_archgeom_hip_valley_result { rm_archgeom_hip_valley_result(plan_length: planLength, length: length, pitch: pitch, plan_angle: planAngle, dihedral: dihedral) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(planLength)]
        all += [Double(length)]
        all += [Double(pitch)]
        all += [Double(planAngle)]
        all += [Double(dihedral)]
        return all
    }
}

/// The Swift form of `rm_archgeom_hip_valley_result_f32`.
public struct HipValleyResultF32: Sendable, Equatable {
    public var planLength: Float
    public var length: Float
    public var pitch: Float
    public var planAngle: Float
    public var dihedral: Float
    public init(planLength: Float, length: Float, pitch: Float, planAngle: Float, dihedral: Float) {
        self.planLength = planLength
        self.length = length
        self.pitch = pitch
        self.planAngle = planAngle
        self.dihedral = dihedral
    }
    init(_ c: rm_archgeom_hip_valley_result_f32) {
        planLength = c.plan_length
        length = c.length
        pitch = c.pitch
        planAngle = c.plan_angle
        dihedral = c.dihedral
    }
    var c: rm_archgeom_hip_valley_result_f32 { rm_archgeom_hip_valley_result_f32(plan_length: planLength, length: length, pitch: pitch, plan_angle: planAngle, dihedral: dihedral) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(planLength)]
        all += [Double(length)]
        all += [Double(pitch)]
        all += [Double(planAngle)]
        all += [Double(dihedral)]
        return all
    }
}

/// The Swift form of `rm_archgeom_arc_segment`.
public struct ArcSegment: Sendable, Equatable {
    public var radius: Double
    public var angle: Double
    public var chord: Double
    public var rise: Double
    public var arcLength: Double
    public var area: Double
    public init(radius: Double, angle: Double, chord: Double, rise: Double, arcLength: Double, area: Double) {
        self.radius = radius
        self.angle = angle
        self.chord = chord
        self.rise = rise
        self.arcLength = arcLength
        self.area = area
    }
    init(_ c: rm_archgeom_arc_segment) {
        radius = c.radius
        angle = c.angle
        chord = c.chord
        rise = c.rise
        arcLength = c.arc_length
        area = c.area
    }
    var c: rm_archgeom_arc_segment { rm_archgeom_arc_segment(radius: radius, angle: angle, chord: chord, rise: rise, arc_length: arcLength, area: area) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(radius)]
        all += [Double(angle)]
        all += [Double(chord)]
        all += [Double(rise)]
        all += [Double(arcLength)]
        all += [Double(area)]
        return all
    }
}

/// The Swift form of `rm_archgeom_arc_segment_f32`.
public struct ArcSegmentF32: Sendable, Equatable {
    public var radius: Float
    public var angle: Float
    public var chord: Float
    public var rise: Float
    public var arcLength: Float
    public var area: Float
    public init(radius: Float, angle: Float, chord: Float, rise: Float, arcLength: Float, area: Float) {
        self.radius = radius
        self.angle = angle
        self.chord = chord
        self.rise = rise
        self.arcLength = arcLength
        self.area = area
    }
    init(_ c: rm_archgeom_arc_segment_f32) {
        radius = c.radius
        angle = c.angle
        chord = c.chord
        rise = c.rise
        arcLength = c.arc_length
        area = c.area
    }
    var c: rm_archgeom_arc_segment_f32 { rm_archgeom_arc_segment_f32(radius: radius, angle: angle, chord: chord, rise: rise, arc_length: arcLength, area: area) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(radius)]
        all += [Double(angle)]
        all += [Double(chord)]
        all += [Double(rise)]
        all += [Double(arcLength)]
        all += [Double(area)]
        return all
    }
}

/// The Swift form of `rm_archgeom_stair_layout_result`.
public struct StairLayoutResult: Sendable, Equatable {
    public var risers: UInt32
    public var riser: Double
    public var treads: UInt32
    public var totalRun: Double
    public var angle: Double
    public var nosingLine: Double
    public var stepSum: Double
    public init(risers: UInt32, riser: Double, treads: UInt32, totalRun: Double, angle: Double, nosingLine: Double, stepSum: Double) {
        self.risers = risers
        self.riser = riser
        self.treads = treads
        self.totalRun = totalRun
        self.angle = angle
        self.nosingLine = nosingLine
        self.stepSum = stepSum
    }
    init(_ c: rm_archgeom_stair_layout_result) {
        risers = c.risers
        riser = c.riser
        treads = c.treads
        totalRun = c.total_run
        angle = c.angle
        nosingLine = c.nosing_line
        stepSum = c.step_sum
    }
    var c: rm_archgeom_stair_layout_result { rm_archgeom_stair_layout_result(risers: risers, riser: riser, treads: treads, total_run: totalRun, angle: angle, nosing_line: nosingLine, step_sum: stepSum) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(risers)]
        all += [Double(riser)]
        all += [Double(treads)]
        all += [Double(totalRun)]
        all += [Double(angle)]
        all += [Double(nosingLine)]
        all += [Double(stepSum)]
        return all
    }
}

/// The Swift form of `rm_archgeom_stair_layout_result_f32`.
public struct StairLayoutResultF32: Sendable, Equatable {
    public var risers: UInt32
    public var riser: Float
    public var treads: UInt32
    public var totalRun: Float
    public var angle: Float
    public var nosingLine: Float
    public var stepSum: Float
    public init(risers: UInt32, riser: Float, treads: UInt32, totalRun: Float, angle: Float, nosingLine: Float, stepSum: Float) {
        self.risers = risers
        self.riser = riser
        self.treads = treads
        self.totalRun = totalRun
        self.angle = angle
        self.nosingLine = nosingLine
        self.stepSum = stepSum
    }
    init(_ c: rm_archgeom_stair_layout_result_f32) {
        risers = c.risers
        riser = c.riser
        treads = c.treads
        totalRun = c.total_run
        angle = c.angle
        nosingLine = c.nosing_line
        stepSum = c.step_sum
    }
    var c: rm_archgeom_stair_layout_result_f32 { rm_archgeom_stair_layout_result_f32(risers: risers, riser: riser, treads: treads, total_run: totalRun, angle: angle, nosing_line: nosingLine, step_sum: stepSum) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(risers)]
        all += [Double(riser)]
        all += [Double(treads)]
        all += [Double(totalRun)]
        all += [Double(angle)]
        all += [Double(nosingLine)]
        all += [Double(stepSum)]
        return all
    }
}

/// The Swift form of `rm_archgeom_stair_check_result`.
public struct StairCheckResult: Sendable, Equatable {
    public var riserOk: Bool
    public var treadOk: Bool
    public var stepSumOk: Bool
    public var allOk: Bool
    public init(riserOk: Bool, treadOk: Bool, stepSumOk: Bool, allOk: Bool) {
        self.riserOk = riserOk
        self.treadOk = treadOk
        self.stepSumOk = stepSumOk
        self.allOk = allOk
    }
    init(_ c: rm_archgeom_stair_check_result) {
        riserOk = c.riser_ok != 0
        treadOk = c.tread_ok != 0
        stepSumOk = c.step_sum_ok != 0
        allOk = c.all_ok != 0
    }
    var c: rm_archgeom_stair_check_result { rm_archgeom_stair_check_result(riser_ok: riserOk ? 1 : 0, tread_ok: treadOk ? 1 : 0, step_sum_ok: stepSumOk ? 1 : 0, all_ok: allOk ? 1 : 0) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [riserOk ? 1 : 0]
        all += [treadOk ? 1 : 0]
        all += [stepSumOk ? 1 : 0]
        all += [allOk ? 1 : 0]
        return all
    }
}

/// The Swift form of `rm_archgeom_stair_design_result`.
public struct StairDesignResult: Sendable, Equatable {
    public var risers: UInt32
    public var riser: Double
    public var treads: UInt32
    public var totalRun: Double
    public var angle: Double
    public var nosingLine: Double
    public var stepSum: Double
    public var riserOk: Bool
    public var treadOk: Bool
    public var stepSumOk: Bool
    public var allOk: Bool
    public var openingStart: Double
    public var hasOpeningStart: Bool
    public init(risers: UInt32, riser: Double, treads: UInt32, totalRun: Double, angle: Double, nosingLine: Double, stepSum: Double, riserOk: Bool, treadOk: Bool, stepSumOk: Bool, allOk: Bool, openingStart: Double, hasOpeningStart: Bool) {
        self.risers = risers
        self.riser = riser
        self.treads = treads
        self.totalRun = totalRun
        self.angle = angle
        self.nosingLine = nosingLine
        self.stepSum = stepSum
        self.riserOk = riserOk
        self.treadOk = treadOk
        self.stepSumOk = stepSumOk
        self.allOk = allOk
        self.openingStart = openingStart
        self.hasOpeningStart = hasOpeningStart
    }
    init(_ c: rm_archgeom_stair_design_result) {
        risers = c.risers
        riser = c.riser
        treads = c.treads
        totalRun = c.total_run
        angle = c.angle
        nosingLine = c.nosing_line
        stepSum = c.step_sum
        riserOk = c.riser_ok != 0
        treadOk = c.tread_ok != 0
        stepSumOk = c.step_sum_ok != 0
        allOk = c.all_ok != 0
        openingStart = c.opening_start
        hasOpeningStart = c.has_opening_start != 0
    }
    var c: rm_archgeom_stair_design_result { rm_archgeom_stair_design_result(risers: risers, riser: riser, treads: treads, total_run: totalRun, angle: angle, nosing_line: nosingLine, step_sum: stepSum, riser_ok: riserOk ? 1 : 0, tread_ok: treadOk ? 1 : 0, step_sum_ok: stepSumOk ? 1 : 0, all_ok: allOk ? 1 : 0, opening_start: openingStart, has_opening_start: hasOpeningStart ? 1 : 0) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(risers)]
        all += [Double(riser)]
        all += [Double(treads)]
        all += [Double(totalRun)]
        all += [Double(angle)]
        all += [Double(nosingLine)]
        all += [Double(stepSum)]
        all += [riserOk ? 1 : 0]
        all += [treadOk ? 1 : 0]
        all += [stepSumOk ? 1 : 0]
        all += [allOk ? 1 : 0]
        all += [Double(openingStart)]
        all += [hasOpeningStart ? 1 : 0]
        return all
    }
}

/// The Swift form of `rm_archgeom_stair_design_result_f32`.
public struct StairDesignResultF32: Sendable, Equatable {
    public var risers: UInt32
    public var riser: Float
    public var treads: UInt32
    public var totalRun: Float
    public var angle: Float
    public var nosingLine: Float
    public var stepSum: Float
    public var riserOk: Bool
    public var treadOk: Bool
    public var stepSumOk: Bool
    public var allOk: Bool
    public var openingStart: Float
    public var hasOpeningStart: Bool
    public init(risers: UInt32, riser: Float, treads: UInt32, totalRun: Float, angle: Float, nosingLine: Float, stepSum: Float, riserOk: Bool, treadOk: Bool, stepSumOk: Bool, allOk: Bool, openingStart: Float, hasOpeningStart: Bool) {
        self.risers = risers
        self.riser = riser
        self.treads = treads
        self.totalRun = totalRun
        self.angle = angle
        self.nosingLine = nosingLine
        self.stepSum = stepSum
        self.riserOk = riserOk
        self.treadOk = treadOk
        self.stepSumOk = stepSumOk
        self.allOk = allOk
        self.openingStart = openingStart
        self.hasOpeningStart = hasOpeningStart
    }
    init(_ c: rm_archgeom_stair_design_result_f32) {
        risers = c.risers
        riser = c.riser
        treads = c.treads
        totalRun = c.total_run
        angle = c.angle
        nosingLine = c.nosing_line
        stepSum = c.step_sum
        riserOk = c.riser_ok != 0
        treadOk = c.tread_ok != 0
        stepSumOk = c.step_sum_ok != 0
        allOk = c.all_ok != 0
        openingStart = c.opening_start
        hasOpeningStart = c.has_opening_start != 0
    }
    var c: rm_archgeom_stair_design_result_f32 { rm_archgeom_stair_design_result_f32(risers: risers, riser: riser, treads: treads, total_run: totalRun, angle: angle, nosing_line: nosingLine, step_sum: stepSum, riser_ok: riserOk ? 1 : 0, tread_ok: treadOk ? 1 : 0, step_sum_ok: stepSumOk ? 1 : 0, all_ok: allOk ? 1 : 0, opening_start: openingStart, has_opening_start: hasOpeningStart ? 1 : 0) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(risers)]
        all += [Double(riser)]
        all += [Double(treads)]
        all += [Double(totalRun)]
        all += [Double(angle)]
        all += [Double(nosingLine)]
        all += [Double(stepSum)]
        all += [riserOk ? 1 : 0]
        all += [treadOk ? 1 : 0]
        all += [stepSumOk ? 1 : 0]
        all += [allOk ? 1 : 0]
        all += [Double(openingStart)]
        all += [hasOpeningStart ? 1 : 0]
        return all
    }
}

/// The Swift form of `rm_archgeom_roof_areas_result`.
public struct RoofAreasResult: Sendable, Equatable {
    public var planArea: Double
    public var roofArea: Double
    public var eaveLength: Double
    public var ridgeLength: Double
    public var rakeLength: Double
    public var hipLength: Double
    public var gableWallArea: Double
    public var rise: Double
    public var rafterLength: Double
    public init(planArea: Double, roofArea: Double, eaveLength: Double, ridgeLength: Double, rakeLength: Double, hipLength: Double, gableWallArea: Double, rise: Double, rafterLength: Double) {
        self.planArea = planArea
        self.roofArea = roofArea
        self.eaveLength = eaveLength
        self.ridgeLength = ridgeLength
        self.rakeLength = rakeLength
        self.hipLength = hipLength
        self.gableWallArea = gableWallArea
        self.rise = rise
        self.rafterLength = rafterLength
    }
    init(_ c: rm_archgeom_roof_areas_result) {
        planArea = c.plan_area
        roofArea = c.roof_area
        eaveLength = c.eave_length
        ridgeLength = c.ridge_length
        rakeLength = c.rake_length
        hipLength = c.hip_length
        gableWallArea = c.gable_wall_area
        rise = c.rise
        rafterLength = c.rafter_length
    }
    var c: rm_archgeom_roof_areas_result { rm_archgeom_roof_areas_result(plan_area: planArea, roof_area: roofArea, eave_length: eaveLength, ridge_length: ridgeLength, rake_length: rakeLength, hip_length: hipLength, gable_wall_area: gableWallArea, rise: rise, rafter_length: rafterLength) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(planArea)]
        all += [Double(roofArea)]
        all += [Double(eaveLength)]
        all += [Double(ridgeLength)]
        all += [Double(rakeLength)]
        all += [Double(hipLength)]
        all += [Double(gableWallArea)]
        all += [Double(rise)]
        all += [Double(rafterLength)]
        return all
    }
}

/// The Swift form of `rm_archgeom_roof_areas_result_f32`.
public struct RoofAreasResultF32: Sendable, Equatable {
    public var planArea: Float
    public var roofArea: Float
    public var eaveLength: Float
    public var ridgeLength: Float
    public var rakeLength: Float
    public var hipLength: Float
    public var gableWallArea: Float
    public var rise: Float
    public var rafterLength: Float
    public init(planArea: Float, roofArea: Float, eaveLength: Float, ridgeLength: Float, rakeLength: Float, hipLength: Float, gableWallArea: Float, rise: Float, rafterLength: Float) {
        self.planArea = planArea
        self.roofArea = roofArea
        self.eaveLength = eaveLength
        self.ridgeLength = ridgeLength
        self.rakeLength = rakeLength
        self.hipLength = hipLength
        self.gableWallArea = gableWallArea
        self.rise = rise
        self.rafterLength = rafterLength
    }
    init(_ c: rm_archgeom_roof_areas_result_f32) {
        planArea = c.plan_area
        roofArea = c.roof_area
        eaveLength = c.eave_length
        ridgeLength = c.ridge_length
        rakeLength = c.rake_length
        hipLength = c.hip_length
        gableWallArea = c.gable_wall_area
        rise = c.rise
        rafterLength = c.rafter_length
    }
    var c: rm_archgeom_roof_areas_result_f32 { rm_archgeom_roof_areas_result_f32(plan_area: planArea, roof_area: roofArea, eave_length: eaveLength, ridge_length: ridgeLength, rake_length: rakeLength, hip_length: hipLength, gable_wall_area: gableWallArea, rise: rise, rafter_length: rafterLength) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(planArea)]
        all += [Double(roofArea)]
        all += [Double(eaveLength)]
        all += [Double(ridgeLength)]
        all += [Double(rakeLength)]
        all += [Double(hipLength)]
        all += [Double(gableWallArea)]
        all += [Double(rise)]
        all += [Double(rafterLength)]
        return all
    }
}

/// The Swift form of `rm_archgeom_ramp_layout_result`.
public struct RampLayoutResult: Sendable, Equatable {
    public var runs: UInt32
    public var runRise: Double
    public var runLength: Double
    public var slopeLength: Double
    public var totalLength: Double
    public var angle: Double
    public init(runs: UInt32, runRise: Double, runLength: Double, slopeLength: Double, totalLength: Double, angle: Double) {
        self.runs = runs
        self.runRise = runRise
        self.runLength = runLength
        self.slopeLength = slopeLength
        self.totalLength = totalLength
        self.angle = angle
    }
    init(_ c: rm_archgeom_ramp_layout_result) {
        runs = c.runs
        runRise = c.run_rise
        runLength = c.run_length
        slopeLength = c.slope_length
        totalLength = c.total_length
        angle = c.angle
    }
    var c: rm_archgeom_ramp_layout_result { rm_archgeom_ramp_layout_result(runs: runs, run_rise: runRise, run_length: runLength, slope_length: slopeLength, total_length: totalLength, angle: angle) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(runs)]
        all += [Double(runRise)]
        all += [Double(runLength)]
        all += [Double(slopeLength)]
        all += [Double(totalLength)]
        all += [Double(angle)]
        return all
    }
}

/// The Swift form of `rm_archgeom_ramp_layout_result_f32`.
public struct RampLayoutResultF32: Sendable, Equatable {
    public var runs: UInt32
    public var runRise: Float
    public var runLength: Float
    public var slopeLength: Float
    public var totalLength: Float
    public var angle: Float
    public init(runs: UInt32, runRise: Float, runLength: Float, slopeLength: Float, totalLength: Float, angle: Float) {
        self.runs = runs
        self.runRise = runRise
        self.runLength = runLength
        self.slopeLength = slopeLength
        self.totalLength = totalLength
        self.angle = angle
    }
    init(_ c: rm_archgeom_ramp_layout_result_f32) {
        runs = c.runs
        runRise = c.run_rise
        runLength = c.run_length
        slopeLength = c.slope_length
        totalLength = c.total_length
        angle = c.angle
    }
    var c: rm_archgeom_ramp_layout_result_f32 { rm_archgeom_ramp_layout_result_f32(runs: runs, run_rise: runRise, run_length: runLength, slope_length: slopeLength, total_length: totalLength, angle: angle) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(runs)]
        all += [Double(runRise)]
        all += [Double(runLength)]
        all += [Double(slopeLength)]
        all += [Double(totalLength)]
        all += [Double(angle)]
        return all
    }
}

/// The Swift form of `rm_archgeom_curved_ramp_slopes_result`.
public struct CurvedRampSlopesResult: Sendable, Equatable {
    public var inner: Double
    public var centre: Double
    public var outer: Double
    public var centreLength: Double
    public init(inner: Double, centre: Double, outer: Double, centreLength: Double) {
        self.inner = inner
        self.centre = centre
        self.outer = outer
        self.centreLength = centreLength
    }
    init(_ c: rm_archgeom_curved_ramp_slopes_result) {
        inner = c.inner
        centre = c.centre
        outer = c.outer
        centreLength = c.centre_length
    }
    var c: rm_archgeom_curved_ramp_slopes_result { rm_archgeom_curved_ramp_slopes_result(inner: inner, centre: centre, outer: outer, centre_length: centreLength) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(inner)]
        all += [Double(centre)]
        all += [Double(outer)]
        all += [Double(centreLength)]
        return all
    }
}

/// The Swift form of `rm_archgeom_curved_ramp_slopes_result_f32`.
public struct CurvedRampSlopesResultF32: Sendable, Equatable {
    public var inner: Float
    public var centre: Float
    public var outer: Float
    public var centreLength: Float
    public init(inner: Float, centre: Float, outer: Float, centreLength: Float) {
        self.inner = inner
        self.centre = centre
        self.outer = outer
        self.centreLength = centreLength
    }
    init(_ c: rm_archgeom_curved_ramp_slopes_result_f32) {
        inner = c.inner
        centre = c.centre
        outer = c.outer
        centreLength = c.centre_length
    }
    var c: rm_archgeom_curved_ramp_slopes_result_f32 { rm_archgeom_curved_ramp_slopes_result_f32(inner: inner, centre: centre, outer: outer, centre_length: centreLength) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(inner)]
        all += [Double(centre)]
        all += [Double(outer)]
        all += [Double(centreLength)]
        return all
    }
}

/// The Swift form of `rm_archgeom_ramp_check_result`.
public struct RampCheckResult: Sendable, Equatable {
    public var slopeOk: Bool
    public var riseOk: Bool
    public var allOk: Bool
    public init(slopeOk: Bool, riseOk: Bool, allOk: Bool) {
        self.slopeOk = slopeOk
        self.riseOk = riseOk
        self.allOk = allOk
    }
    init(_ c: rm_archgeom_ramp_check_result) {
        slopeOk = c.slope_ok != 0
        riseOk = c.rise_ok != 0
        allOk = c.all_ok != 0
    }
    var c: rm_archgeom_ramp_check_result { rm_archgeom_ramp_check_result(slope_ok: slopeOk ? 1 : 0, rise_ok: riseOk ? 1 : 0, all_ok: allOk ? 1 : 0) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [slopeOk ? 1 : 0]
        all += [riseOk ? 1 : 0]
        all += [allOk ? 1 : 0]
        return all
    }
}

/// The Swift form of `rm_archgeom_polygon_props_result`.
public struct PolygonPropsResult: Sendable, Equatable {
    public var area: Double
    public var signedArea: Double
    public var perimeter: Double
    public var cx: Double
    public var cy: Double
    public init(area: Double, signedArea: Double, perimeter: Double, cx: Double, cy: Double) {
        self.area = area
        self.signedArea = signedArea
        self.perimeter = perimeter
        self.cx = cx
        self.cy = cy
    }
    init(_ c: rm_archgeom_polygon_props_result) {
        area = c.area
        signedArea = c.signed_area
        perimeter = c.perimeter
        cx = c.cx
        cy = c.cy
    }
    var c: rm_archgeom_polygon_props_result { rm_archgeom_polygon_props_result(area: area, signed_area: signedArea, perimeter: perimeter, cx: cx, cy: cy) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(area)]
        all += [Double(signedArea)]
        all += [Double(perimeter)]
        all += [Double(cx)]
        all += [Double(cy)]
        return all
    }
}

/// The Swift form of `rm_archgeom_polygon_props_result_f32`.
public struct PolygonPropsResultF32: Sendable, Equatable {
    public var area: Float
    public var signedArea: Float
    public var perimeter: Float
    public var cx: Float
    public var cy: Float
    public init(area: Float, signedArea: Float, perimeter: Float, cx: Float, cy: Float) {
        self.area = area
        self.signedArea = signedArea
        self.perimeter = perimeter
        self.cx = cx
        self.cy = cy
    }
    init(_ c: rm_archgeom_polygon_props_result_f32) {
        area = c.area
        signedArea = c.signed_area
        perimeter = c.perimeter
        cx = c.cx
        cy = c.cy
    }
    var c: rm_archgeom_polygon_props_result_f32 { rm_archgeom_polygon_props_result_f32(area: area, signed_area: signedArea, perimeter: perimeter, cx: cx, cy: cy) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(area)]
        all += [Double(signedArea)]
        all += [Double(perimeter)]
        all += [Double(cx)]
        all += [Double(cy)]
        return all
    }
}

/// The Swift form of `rm_archgeom_shadow_angles_result`.
public struct ShadowAnglesResult: Sendable, Equatable {
    public var horizontal: Double
    public var vertical: Double
    public var facing: Int32
    public init(horizontal: Double, vertical: Double, facing: Int32) {
        self.horizontal = horizontal
        self.vertical = vertical
        self.facing = facing
    }
    init(_ c: rm_archgeom_shadow_angles_result) {
        horizontal = c.horizontal
        vertical = c.vertical
        facing = c.facing
    }
    var c: rm_archgeom_shadow_angles_result { rm_archgeom_shadow_angles_result(horizontal: horizontal, vertical: vertical, facing: facing) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(horizontal)]
        all += [Double(vertical)]
        all += [Double(facing)]
        return all
    }
}

/// The Swift form of `rm_archgeom_shadow_angles_result_f32`.
public struct ShadowAnglesResultF32: Sendable, Equatable {
    public var horizontal: Float
    public var vertical: Float
    public var facing: Int32
    public init(horizontal: Float, vertical: Float, facing: Int32) {
        self.horizontal = horizontal
        self.vertical = vertical
        self.facing = facing
    }
    init(_ c: rm_archgeom_shadow_angles_result_f32) {
        horizontal = c.horizontal
        vertical = c.vertical
        facing = c.facing
    }
    var c: rm_archgeom_shadow_angles_result_f32 { rm_archgeom_shadow_angles_result_f32(horizontal: horizontal, vertical: vertical, facing: facing) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(horizontal)]
        all += [Double(vertical)]
        all += [Double(facing)]
        return all
    }
}

/// The Swift form of `rm_archgeom_stair_limits`.
public struct StairLimits: Sendable, Equatable {
    public var riserMin: Double
    public var riserMax: Double
    public var treadMin: Double
    public var treadMax: Double
    public var stepSumMin: Double
    public var stepSumMax: Double
    public init(riserMin: Double, riserMax: Double, treadMin: Double, treadMax: Double, stepSumMin: Double, stepSumMax: Double) {
        self.riserMin = riserMin
        self.riserMax = riserMax
        self.treadMin = treadMin
        self.treadMax = treadMax
        self.stepSumMin = stepSumMin
        self.stepSumMax = stepSumMax
    }
    init(_ c: rm_archgeom_stair_limits) {
        riserMin = c.riser_min
        riserMax = c.riser_max
        treadMin = c.tread_min
        treadMax = c.tread_max
        stepSumMin = c.step_sum_min
        stepSumMax = c.step_sum_max
    }
    var c: rm_archgeom_stair_limits { rm_archgeom_stair_limits(riser_min: riserMin, riser_max: riserMax, tread_min: treadMin, tread_max: treadMax, step_sum_min: stepSumMin, step_sum_max: stepSumMax) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(riserMin)]
        all += [Double(riserMax)]
        all += [Double(treadMin)]
        all += [Double(treadMax)]
        all += [Double(stepSumMin)]
        all += [Double(stepSumMax)]
        return all
    }
}

/// The Swift form of `rm_archgeom_stair_limits_f32`.
public struct StairLimitsF32: Sendable, Equatable {
    public var riserMin: Float
    public var riserMax: Float
    public var treadMin: Float
    public var treadMax: Float
    public var stepSumMin: Float
    public var stepSumMax: Float
    public init(riserMin: Float, riserMax: Float, treadMin: Float, treadMax: Float, stepSumMin: Float, stepSumMax: Float) {
        self.riserMin = riserMin
        self.riserMax = riserMax
        self.treadMin = treadMin
        self.treadMax = treadMax
        self.stepSumMin = stepSumMin
        self.stepSumMax = stepSumMax
    }
    init(_ c: rm_archgeom_stair_limits_f32) {
        riserMin = c.riser_min
        riserMax = c.riser_max
        treadMin = c.tread_min
        treadMax = c.tread_max
        stepSumMin = c.step_sum_min
        stepSumMax = c.step_sum_max
    }
    var c: rm_archgeom_stair_limits_f32 { rm_archgeom_stair_limits_f32(riser_min: riserMin, riser_max: riserMax, tread_min: treadMin, tread_max: treadMax, step_sum_min: stepSumMin, step_sum_max: stepSumMax) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(riserMin)]
        all += [Double(riserMax)]
        all += [Double(treadMin)]
        all += [Double(treadMax)]
        all += [Double(stepSumMin)]
        all += [Double(stepSumMax)]
        return all
    }
}

/// The Swift form of `rm_archgeom_spiral_stair_layout_result`.
public struct SpiralStairLayoutResult: Sendable, Equatable {
    public var risers: UInt32
    public var riser: Double
    public var treads: UInt32
    public var treadAngle: Double
    public var walklineTread: Double
    public var walklineAngle: Double
    public var risePerTurn: Double
    public init(risers: UInt32, riser: Double, treads: UInt32, treadAngle: Double, walklineTread: Double, walklineAngle: Double, risePerTurn: Double) {
        self.risers = risers
        self.riser = riser
        self.treads = treads
        self.treadAngle = treadAngle
        self.walklineTread = walklineTread
        self.walklineAngle = walklineAngle
        self.risePerTurn = risePerTurn
    }
    init(_ c: rm_archgeom_spiral_stair_layout_result) {
        risers = c.risers
        riser = c.riser
        treads = c.treads
        treadAngle = c.tread_angle
        walklineTread = c.walkline_tread
        walklineAngle = c.walkline_angle
        risePerTurn = c.rise_per_turn
    }
    var c: rm_archgeom_spiral_stair_layout_result { rm_archgeom_spiral_stair_layout_result(risers: risers, riser: riser, treads: treads, tread_angle: treadAngle, walkline_tread: walklineTread, walkline_angle: walklineAngle, rise_per_turn: risePerTurn) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(risers)]
        all += [Double(riser)]
        all += [Double(treads)]
        all += [Double(treadAngle)]
        all += [Double(walklineTread)]
        all += [Double(walklineAngle)]
        all += [Double(risePerTurn)]
        return all
    }
}

/// The Swift form of `rm_archgeom_spiral_stair_layout_result_f32`.
public struct SpiralStairLayoutResultF32: Sendable, Equatable {
    public var risers: UInt32
    public var riser: Float
    public var treads: UInt32
    public var treadAngle: Float
    public var walklineTread: Float
    public var walklineAngle: Float
    public var risePerTurn: Float
    public init(risers: UInt32, riser: Float, treads: UInt32, treadAngle: Float, walklineTread: Float, walklineAngle: Float, risePerTurn: Float) {
        self.risers = risers
        self.riser = riser
        self.treads = treads
        self.treadAngle = treadAngle
        self.walklineTread = walklineTread
        self.walklineAngle = walklineAngle
        self.risePerTurn = risePerTurn
    }
    init(_ c: rm_archgeom_spiral_stair_layout_result_f32) {
        risers = c.risers
        riser = c.riser
        treads = c.treads
        treadAngle = c.tread_angle
        walklineTread = c.walkline_tread
        walklineAngle = c.walkline_angle
        risePerTurn = c.rise_per_turn
    }
    var c: rm_archgeom_spiral_stair_layout_result_f32 { rm_archgeom_spiral_stair_layout_result_f32(risers: risers, riser: riser, treads: treads, tread_angle: treadAngle, walkline_tread: walklineTread, walkline_angle: walklineAngle, rise_per_turn: risePerTurn) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(risers)]
        all += [Double(riser)]
        all += [Double(treads)]
        all += [Double(treadAngle)]
        all += [Double(walklineTread)]
        all += [Double(walklineAngle)]
        all += [Double(risePerTurn)]
        return all
    }
}

/// The Swift form of `rm_archgeom_finite_overhang`.
public struct FiniteOverhang: Sendable, Equatable {
    public var projection: Double
    public var gap: Double
    public var left: Double
    public var right: Double
    public init(projection: Double, gap: Double, left: Double, right: Double) {
        self.projection = projection
        self.gap = gap
        self.left = left
        self.right = right
    }
    init(_ c: rm_archgeom_finite_overhang) {
        projection = c.projection
        gap = c.gap
        left = c.left
        right = c.right
    }
    var c: rm_archgeom_finite_overhang { rm_archgeom_finite_overhang(projection: projection, gap: gap, left: left, right: right) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(projection)]
        all += [Double(gap)]
        all += [Double(left)]
        all += [Double(right)]
        return all
    }
}

/// The Swift form of `rm_archgeom_finite_overhang_f32`.
public struct FiniteOverhangF32: Sendable, Equatable {
    public var projection: Float
    public var gap: Float
    public var left: Float
    public var right: Float
    public init(projection: Float, gap: Float, left: Float, right: Float) {
        self.projection = projection
        self.gap = gap
        self.left = left
        self.right = right
    }
    init(_ c: rm_archgeom_finite_overhang_f32) {
        projection = c.projection
        gap = c.gap
        left = c.left
        right = c.right
    }
    var c: rm_archgeom_finite_overhang_f32 { rm_archgeom_finite_overhang_f32(projection: projection, gap: gap, left: left, right: right) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(projection)]
        all += [Double(gap)]
        all += [Double(left)]
        all += [Double(right)]
        return all
    }
}

/// The Swift form of `rm_archgeom_winder_tread_result`.
public struct WinderTreadResult: Sendable, Equatable {
    public var narrowWidth: Double
    public var walklineWidth: Double
    public var wideWidth: Double
    public var area: Double
    public init(narrowWidth: Double, walklineWidth: Double, wideWidth: Double, area: Double) {
        self.narrowWidth = narrowWidth
        self.walklineWidth = walklineWidth
        self.wideWidth = wideWidth
        self.area = area
    }
    init(_ c: rm_archgeom_winder_tread_result) {
        narrowWidth = c.narrow_width
        walklineWidth = c.walkline_width
        wideWidth = c.wide_width
        area = c.area
    }
    var c: rm_archgeom_winder_tread_result { rm_archgeom_winder_tread_result(narrow_width: narrowWidth, walkline_width: walklineWidth, wide_width: wideWidth, area: area) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(narrowWidth)]
        all += [Double(walklineWidth)]
        all += [Double(wideWidth)]
        all += [Double(area)]
        return all
    }
}

/// The Swift form of `rm_archgeom_winder_tread_result_f32`.
public struct WinderTreadResultF32: Sendable, Equatable {
    public var narrowWidth: Float
    public var walklineWidth: Float
    public var wideWidth: Float
    public var area: Float
    public init(narrowWidth: Float, walklineWidth: Float, wideWidth: Float, area: Float) {
        self.narrowWidth = narrowWidth
        self.walklineWidth = walklineWidth
        self.wideWidth = wideWidth
        self.area = area
    }
    init(_ c: rm_archgeom_winder_tread_result_f32) {
        narrowWidth = c.narrow_width
        walklineWidth = c.walkline_width
        wideWidth = c.wide_width
        area = c.area
    }
    var c: rm_archgeom_winder_tread_result_f32 { rm_archgeom_winder_tread_result_f32(narrow_width: narrowWidth, walkline_width: walklineWidth, wide_width: wideWidth, area: area) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(narrowWidth)]
        all += [Double(walklineWidth)]
        all += [Double(wideWidth)]
        all += [Double(area)]
        return all
    }
}

/// The Swift form of `rm_archgeom_flight_clearance_result`.
public struct FlightClearanceResult: Sendable, Equatable {
    public var vertical: Double
    public var normal: Double
    public init(vertical: Double, normal: Double) {
        self.vertical = vertical
        self.normal = normal
    }
    init(_ c: rm_archgeom_flight_clearance_result) {
        vertical = c.vertical
        normal = c.normal
    }
    var c: rm_archgeom_flight_clearance_result { rm_archgeom_flight_clearance_result(vertical: vertical, normal: normal) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(vertical)]
        all += [Double(normal)]
        return all
    }
}

/// The Swift form of `rm_archgeom_flight_clearance_result_f32`.
public struct FlightClearanceResultF32: Sendable, Equatable {
    public var vertical: Float
    public var normal: Float
    public init(vertical: Float, normal: Float) {
        self.vertical = vertical
        self.normal = normal
    }
    init(_ c: rm_archgeom_flight_clearance_result_f32) {
        vertical = c.vertical
        normal = c.normal
    }
    var c: rm_archgeom_flight_clearance_result_f32 { rm_archgeom_flight_clearance_result_f32(vertical: vertical, normal: normal) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(vertical)]
        all += [Double(normal)]
        return all
    }
}

/// The Swift form of `rm_archgeom_landing_layout_result`.
public struct LandingLayoutResult: Sendable, Equatable {
    public var risers: UInt32
    public var flights: UInt32
    public var landings: UInt32
    public var risersLongest: UInt32
    public var risersShortest: UInt32
    public var riser: Double
    public var landingHeight: Double
    public var totalRun: Double
    public init(risers: UInt32, flights: UInt32, landings: UInt32, risersLongest: UInt32, risersShortest: UInt32, riser: Double, landingHeight: Double, totalRun: Double) {
        self.risers = risers
        self.flights = flights
        self.landings = landings
        self.risersLongest = risersLongest
        self.risersShortest = risersShortest
        self.riser = riser
        self.landingHeight = landingHeight
        self.totalRun = totalRun
    }
    init(_ c: rm_archgeom_landing_layout_result) {
        risers = c.risers
        flights = c.flights
        landings = c.landings
        risersLongest = c.risers_longest
        risersShortest = c.risers_shortest
        riser = c.riser
        landingHeight = c.landing_height
        totalRun = c.total_run
    }
    var c: rm_archgeom_landing_layout_result { rm_archgeom_landing_layout_result(risers: risers, flights: flights, landings: landings, risers_longest: risersLongest, risers_shortest: risersShortest, riser: riser, landing_height: landingHeight, total_run: totalRun) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(risers)]
        all += [Double(flights)]
        all += [Double(landings)]
        all += [Double(risersLongest)]
        all += [Double(risersShortest)]
        all += [Double(riser)]
        all += [Double(landingHeight)]
        all += [Double(totalRun)]
        return all
    }
}

/// The Swift form of `rm_archgeom_landing_layout_result_f32`.
public struct LandingLayoutResultF32: Sendable, Equatable {
    public var risers: UInt32
    public var flights: UInt32
    public var landings: UInt32
    public var risersLongest: UInt32
    public var risersShortest: UInt32
    public var riser: Float
    public var landingHeight: Float
    public var totalRun: Float
    public init(risers: UInt32, flights: UInt32, landings: UInt32, risersLongest: UInt32, risersShortest: UInt32, riser: Float, landingHeight: Float, totalRun: Float) {
        self.risers = risers
        self.flights = flights
        self.landings = landings
        self.risersLongest = risersLongest
        self.risersShortest = risersShortest
        self.riser = riser
        self.landingHeight = landingHeight
        self.totalRun = totalRun
    }
    init(_ c: rm_archgeom_landing_layout_result_f32) {
        risers = c.risers
        flights = c.flights
        landings = c.landings
        risersLongest = c.risers_longest
        risersShortest = c.risers_shortest
        riser = c.riser
        landingHeight = c.landing_height
        totalRun = c.total_run
    }
    var c: rm_archgeom_landing_layout_result_f32 { rm_archgeom_landing_layout_result_f32(risers: risers, flights: flights, landings: landings, risers_longest: risersLongest, risers_shortest: risersShortest, riser: riser, landing_height: landingHeight, total_run: totalRun) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(risers)]
        all += [Double(flights)]
        all += [Double(landings)]
        all += [Double(risersLongest)]
        all += [Double(risersShortest)]
        all += [Double(riser)]
        all += [Double(landingHeight)]
        all += [Double(totalRun)]
        return all
    }
}

/// The Swift form of `rm_archgeom_rafter_cuts_result`.
public struct RafterCutsResult: Sendable, Equatable {
    public var backingA: Double
    public var backingB: Double
    public var sideCutA: Double
    public var sideCutB: Double
    public init(backingA: Double, backingB: Double, sideCutA: Double, sideCutB: Double) {
        self.backingA = backingA
        self.backingB = backingB
        self.sideCutA = sideCutA
        self.sideCutB = sideCutB
    }
    init(_ c: rm_archgeom_rafter_cuts_result) {
        backingA = c.backing_a
        backingB = c.backing_b
        sideCutA = c.side_cut_a
        sideCutB = c.side_cut_b
    }
    var c: rm_archgeom_rafter_cuts_result { rm_archgeom_rafter_cuts_result(backing_a: backingA, backing_b: backingB, side_cut_a: sideCutA, side_cut_b: sideCutB) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(backingA)]
        all += [Double(backingB)]
        all += [Double(sideCutA)]
        all += [Double(sideCutB)]
        return all
    }
}

/// The Swift form of `rm_archgeom_rafter_cuts_result_f32`.
public struct RafterCutsResultF32: Sendable, Equatable {
    public var backingA: Float
    public var backingB: Float
    public var sideCutA: Float
    public var sideCutB: Float
    public init(backingA: Float, backingB: Float, sideCutA: Float, sideCutB: Float) {
        self.backingA = backingA
        self.backingB = backingB
        self.sideCutA = sideCutA
        self.sideCutB = sideCutB
    }
    init(_ c: rm_archgeom_rafter_cuts_result_f32) {
        backingA = c.backing_a
        backingB = c.backing_b
        sideCutA = c.side_cut_a
        sideCutB = c.side_cut_b
    }
    var c: rm_archgeom_rafter_cuts_result_f32 { rm_archgeom_rafter_cuts_result_f32(backing_a: backingA, backing_b: backingB, side_cut_a: sideCutA, side_cut_b: sideCutB) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(backingA)]
        all += [Double(backingB)]
        all += [Double(sideCutA)]
        all += [Double(sideCutB)]
        return all
    }
}

/// The Swift form of `rm_archgeom_window_grid`.
public struct WindowGrid: Sendable, Equatable {
    public var windowWidth: Double
    public var windowHeight: Double
    public var spacingX: Double
    public var spacingY: Double
    public var columns: UInt32
    public var rows: UInt32
    public init(windowWidth: Double, windowHeight: Double, spacingX: Double, spacingY: Double, columns: UInt32, rows: UInt32) {
        self.windowWidth = windowWidth
        self.windowHeight = windowHeight
        self.spacingX = spacingX
        self.spacingY = spacingY
        self.columns = columns
        self.rows = rows
    }
    init(_ c: rm_archgeom_window_grid) {
        windowWidth = c.window_width
        windowHeight = c.window_height
        spacingX = c.spacing_x
        spacingY = c.spacing_y
        columns = c.columns
        rows = c.rows
    }
    var c: rm_archgeom_window_grid { rm_archgeom_window_grid(window_width: windowWidth, window_height: windowHeight, spacing_x: spacingX, spacing_y: spacingY, columns: columns, rows: rows) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(windowWidth)]
        all += [Double(windowHeight)]
        all += [Double(spacingX)]
        all += [Double(spacingY)]
        all += [Double(columns)]
        all += [Double(rows)]
        return all
    }
}

/// The Swift form of `rm_archgeom_window_grid_f32`.
public struct WindowGridF32: Sendable, Equatable {
    public var windowWidth: Float
    public var windowHeight: Float
    public var spacingX: Float
    public var spacingY: Float
    public var columns: UInt32
    public var rows: UInt32
    public init(windowWidth: Float, windowHeight: Float, spacingX: Float, spacingY: Float, columns: UInt32, rows: UInt32) {
        self.windowWidth = windowWidth
        self.windowHeight = windowHeight
        self.spacingX = spacingX
        self.spacingY = spacingY
        self.columns = columns
        self.rows = rows
    }
    init(_ c: rm_archgeom_window_grid_f32) {
        windowWidth = c.window_width
        windowHeight = c.window_height
        spacingX = c.spacing_x
        spacingY = c.spacing_y
        columns = c.columns
        rows = c.rows
    }
    var c: rm_archgeom_window_grid_f32 { rm_archgeom_window_grid_f32(window_width: windowWidth, window_height: windowHeight, spacing_x: spacingX, spacing_y: spacingY, columns: columns, rows: rows) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(windowWidth)]
        all += [Double(windowHeight)]
        all += [Double(spacingX)]
        all += [Double(spacingY)]
        all += [Double(columns)]
        all += [Double(rows)]
        return all
    }
}

/// The Swift form of `rm_archgeom_rafter_group`.
public struct RafterGroup: Sendable, Equatable {
    public var kind: UInt32
    public var count: UInt32
    public var length: Double
    public init(kind: UInt32, count: UInt32, length: Double) {
        self.kind = kind
        self.count = count
        self.length = length
    }
    init(_ c: rm_archgeom_rafter_group) {
        kind = c.kind
        count = c.count
        length = c.length
    }
    var c: rm_archgeom_rafter_group { rm_archgeom_rafter_group(kind: kind, count: count, length: length) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(kind)]
        all += [Double(count)]
        all += [Double(length)]
        return all
    }
}

/// The Swift form of `rm_archgeom_rafter_group_f32`.
public struct RafterGroupF32: Sendable, Equatable {
    public var kind: UInt32
    public var count: UInt32
    public var length: Float
    public init(kind: UInt32, count: UInt32, length: Float) {
        self.kind = kind
        self.count = count
        self.length = length
    }
    init(_ c: rm_archgeom_rafter_group_f32) {
        kind = c.kind
        count = c.count
        length = c.length
    }
    var c: rm_archgeom_rafter_group_f32 { rm_archgeom_rafter_group_f32(kind: kind, count: count, length: length) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(kind)]
        all += [Double(count)]
        all += [Double(length)]
        return all
    }
}

/// The Swift form of `rm_measured`.
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public init(value: Double, stdDev: Double) {
        self.value = value
        self.stdDev = stdDev
    }
    init(_ c: rm_measured) {
        value = c.value
        stdDev = c.std_dev
    }
    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(value)]
        all += [Double(stdDev)]
        return all
    }
}

/// The Swift form of `rm_measured_out`.
public struct MeasuredOut: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public var note: Int32
    public init(value: Double, stdDev: Double, note: Int32) {
        self.value = value
        self.stdDev = stdDev
        self.note = note
    }
    init(_ c: rm_measured_out) {
        value = c.value
        stdDev = c.std_dev
        note = c.note
    }
    var c: rm_measured_out { rm_measured_out(value: value, std_dev: stdDev, note: note) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(value)]
        all += [Double(stdDev)]
        all += [Double(note)]
        return all
    }
}

/// The Swift form of `rm_measured_f32`.
public struct MeasuredF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public init(value: Float, stdDev: Float) {
        self.value = value
        self.stdDev = stdDev
    }
    init(_ c: rm_measured_f32) {
        value = c.value
        stdDev = c.std_dev
    }
    var c: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(value)]
        all += [Double(stdDev)]
        return all
    }
}

/// The Swift form of `rm_measured_out_f32`.
public struct MeasuredOutF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public var note: Int32
    public init(value: Float, stdDev: Float, note: Int32) {
        self.value = value
        self.stdDev = stdDev
        self.note = note
    }
    init(_ c: rm_measured_out_f32) {
        value = c.value
        stdDev = c.std_dev
        note = c.note
    }
    var c: rm_measured_out_f32 { rm_measured_out_f32(value: value, std_dev: stdDev, note: note) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += [Double(value)]
        all += [Double(stdDev)]
        all += [Double(note)]
        return all
    }
}

/// The Swift form of `rm_arch_geom_measured_overhang`.
public struct MeasuredOverhang: Sendable, Equatable {
    public var projection: Measured
    public var gap: Measured
    public var left: Measured
    public var right: Measured
    public init(projection: Measured, gap: Measured, left: Measured, right: Measured) {
        self.projection = projection
        self.gap = gap
        self.left = left
        self.right = right
    }
    init(_ c: rm_arch_geom_measured_overhang) {
        projection = Measured(c.projection)
        gap = Measured(c.gap)
        left = Measured(c.left)
        right = Measured(c.right)
    }
    var c: rm_arch_geom_measured_overhang { rm_arch_geom_measured_overhang(projection: projection.c, gap: gap.c, left: left.c, right: right.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += projection.values
        all += gap.values
        all += left.values
        all += right.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_measured_overhang_f32`.
public struct MeasuredOverhangF32: Sendable, Equatable {
    public var projection: MeasuredF32
    public var gap: MeasuredF32
    public var left: MeasuredF32
    public var right: MeasuredF32
    public init(projection: MeasuredF32, gap: MeasuredF32, left: MeasuredF32, right: MeasuredF32) {
        self.projection = projection
        self.gap = gap
        self.left = left
        self.right = right
    }
    init(_ c: rm_arch_geom_measured_overhang_f32) {
        projection = MeasuredF32(c.projection)
        gap = MeasuredF32(c.gap)
        left = MeasuredF32(c.left)
        right = MeasuredF32(c.right)
    }
    var c: rm_arch_geom_measured_overhang_f32 { rm_arch_geom_measured_overhang_f32(projection: projection.c, gap: gap.c, left: left.c, right: right.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += projection.values
        all += gap.values
        all += left.values
        all += right.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_hip_valley_measured`.
public struct HipValleyMeasured: Sendable, Equatable {
    public var planLength: MeasuredOut
    public var length: MeasuredOut
    public var pitch: MeasuredOut
    public var planAngle: MeasuredOut
    public var dihedral: MeasuredOut
    public init(planLength: MeasuredOut, length: MeasuredOut, pitch: MeasuredOut, planAngle: MeasuredOut, dihedral: MeasuredOut) {
        self.planLength = planLength
        self.length = length
        self.pitch = pitch
        self.planAngle = planAngle
        self.dihedral = dihedral
    }
    init(_ c: rm_arch_geom_hip_valley_measured) {
        planLength = MeasuredOut(c.plan_length)
        length = MeasuredOut(c.length)
        pitch = MeasuredOut(c.pitch)
        planAngle = MeasuredOut(c.plan_angle)
        dihedral = MeasuredOut(c.dihedral)
    }
    var c: rm_arch_geom_hip_valley_measured { rm_arch_geom_hip_valley_measured(plan_length: planLength.c, length: length.c, pitch: pitch.c, plan_angle: planAngle.c, dihedral: dihedral.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += planLength.values
        all += length.values
        all += pitch.values
        all += planAngle.values
        all += dihedral.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_hip_valley_measured_f32`.
public struct HipValleyMeasuredF32: Sendable, Equatable {
    public var planLength: MeasuredOutF32
    public var length: MeasuredOutF32
    public var pitch: MeasuredOutF32
    public var planAngle: MeasuredOutF32
    public var dihedral: MeasuredOutF32
    public init(planLength: MeasuredOutF32, length: MeasuredOutF32, pitch: MeasuredOutF32, planAngle: MeasuredOutF32, dihedral: MeasuredOutF32) {
        self.planLength = planLength
        self.length = length
        self.pitch = pitch
        self.planAngle = planAngle
        self.dihedral = dihedral
    }
    init(_ c: rm_arch_geom_hip_valley_measured_f32) {
        planLength = MeasuredOutF32(c.plan_length)
        length = MeasuredOutF32(c.length)
        pitch = MeasuredOutF32(c.pitch)
        planAngle = MeasuredOutF32(c.plan_angle)
        dihedral = MeasuredOutF32(c.dihedral)
    }
    var c: rm_arch_geom_hip_valley_measured_f32 { rm_arch_geom_hip_valley_measured_f32(plan_length: planLength.c, length: length.c, pitch: pitch.c, plan_angle: planAngle.c, dihedral: dihedral.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += planLength.values
        all += length.values
        all += pitch.values
        all += planAngle.values
        all += dihedral.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_hip_valley_at_corner_measured`.
public struct HipValleyAtCornerMeasured: Sendable, Equatable {
    public var planLength: MeasuredOut
    public var length: MeasuredOut
    public var pitch: MeasuredOut
    public var planAngle: MeasuredOut
    public var dihedral: MeasuredOut
    public init(planLength: MeasuredOut, length: MeasuredOut, pitch: MeasuredOut, planAngle: MeasuredOut, dihedral: MeasuredOut) {
        self.planLength = planLength
        self.length = length
        self.pitch = pitch
        self.planAngle = planAngle
        self.dihedral = dihedral
    }
    init(_ c: rm_arch_geom_hip_valley_at_corner_measured) {
        planLength = MeasuredOut(c.plan_length)
        length = MeasuredOut(c.length)
        pitch = MeasuredOut(c.pitch)
        planAngle = MeasuredOut(c.plan_angle)
        dihedral = MeasuredOut(c.dihedral)
    }
    var c: rm_arch_geom_hip_valley_at_corner_measured { rm_arch_geom_hip_valley_at_corner_measured(plan_length: planLength.c, length: length.c, pitch: pitch.c, plan_angle: planAngle.c, dihedral: dihedral.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += planLength.values
        all += length.values
        all += pitch.values
        all += planAngle.values
        all += dihedral.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_hip_valley_at_corner_measured_f32`.
public struct HipValleyAtCornerMeasuredF32: Sendable, Equatable {
    public var planLength: MeasuredOutF32
    public var length: MeasuredOutF32
    public var pitch: MeasuredOutF32
    public var planAngle: MeasuredOutF32
    public var dihedral: MeasuredOutF32
    public init(planLength: MeasuredOutF32, length: MeasuredOutF32, pitch: MeasuredOutF32, planAngle: MeasuredOutF32, dihedral: MeasuredOutF32) {
        self.planLength = planLength
        self.length = length
        self.pitch = pitch
        self.planAngle = planAngle
        self.dihedral = dihedral
    }
    init(_ c: rm_arch_geom_hip_valley_at_corner_measured_f32) {
        planLength = MeasuredOutF32(c.plan_length)
        length = MeasuredOutF32(c.length)
        pitch = MeasuredOutF32(c.pitch)
        planAngle = MeasuredOutF32(c.plan_angle)
        dihedral = MeasuredOutF32(c.dihedral)
    }
    var c: rm_arch_geom_hip_valley_at_corner_measured_f32 { rm_arch_geom_hip_valley_at_corner_measured_f32(plan_length: planLength.c, length: length.c, pitch: pitch.c, plan_angle: planAngle.c, dihedral: dihedral.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += planLength.values
        all += length.values
        all += pitch.values
        all += planAngle.values
        all += dihedral.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_arc_from_chord_rise_measured`.
public struct ArcFromChordRiseMeasured: Sendable, Equatable {
    public var radius: MeasuredOut
    public var angle: MeasuredOut
    public var chord: MeasuredOut
    public var rise: MeasuredOut
    public var arcLength: MeasuredOut
    public var area: MeasuredOut
    public init(radius: MeasuredOut, angle: MeasuredOut, chord: MeasuredOut, rise: MeasuredOut, arcLength: MeasuredOut, area: MeasuredOut) {
        self.radius = radius
        self.angle = angle
        self.chord = chord
        self.rise = rise
        self.arcLength = arcLength
        self.area = area
    }
    init(_ c: rm_arch_geom_arc_from_chord_rise_measured) {
        radius = MeasuredOut(c.radius)
        angle = MeasuredOut(c.angle)
        chord = MeasuredOut(c.chord)
        rise = MeasuredOut(c.rise)
        arcLength = MeasuredOut(c.arc_length)
        area = MeasuredOut(c.area)
    }
    var c: rm_arch_geom_arc_from_chord_rise_measured { rm_arch_geom_arc_from_chord_rise_measured(radius: radius.c, angle: angle.c, chord: chord.c, rise: rise.c, arc_length: arcLength.c, area: area.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += radius.values
        all += angle.values
        all += chord.values
        all += rise.values
        all += arcLength.values
        all += area.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_arc_from_chord_rise_measured_f32`.
public struct ArcFromChordRiseMeasuredF32: Sendable, Equatable {
    public var radius: MeasuredOutF32
    public var angle: MeasuredOutF32
    public var chord: MeasuredOutF32
    public var rise: MeasuredOutF32
    public var arcLength: MeasuredOutF32
    public var area: MeasuredOutF32
    public init(radius: MeasuredOutF32, angle: MeasuredOutF32, chord: MeasuredOutF32, rise: MeasuredOutF32, arcLength: MeasuredOutF32, area: MeasuredOutF32) {
        self.radius = radius
        self.angle = angle
        self.chord = chord
        self.rise = rise
        self.arcLength = arcLength
        self.area = area
    }
    init(_ c: rm_arch_geom_arc_from_chord_rise_measured_f32) {
        radius = MeasuredOutF32(c.radius)
        angle = MeasuredOutF32(c.angle)
        chord = MeasuredOutF32(c.chord)
        rise = MeasuredOutF32(c.rise)
        arcLength = MeasuredOutF32(c.arc_length)
        area = MeasuredOutF32(c.area)
    }
    var c: rm_arch_geom_arc_from_chord_rise_measured_f32 { rm_arch_geom_arc_from_chord_rise_measured_f32(radius: radius.c, angle: angle.c, chord: chord.c, rise: rise.c, arc_length: arcLength.c, area: area.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += radius.values
        all += angle.values
        all += chord.values
        all += rise.values
        all += arcLength.values
        all += area.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_arc_from_radius_angle_measured`.
public struct ArcFromRadiusAngleMeasured: Sendable, Equatable {
    public var radius: MeasuredOut
    public var angle: MeasuredOut
    public var chord: MeasuredOut
    public var rise: MeasuredOut
    public var arcLength: MeasuredOut
    public var area: MeasuredOut
    public init(radius: MeasuredOut, angle: MeasuredOut, chord: MeasuredOut, rise: MeasuredOut, arcLength: MeasuredOut, area: MeasuredOut) {
        self.radius = radius
        self.angle = angle
        self.chord = chord
        self.rise = rise
        self.arcLength = arcLength
        self.area = area
    }
    init(_ c: rm_arch_geom_arc_from_radius_angle_measured) {
        radius = MeasuredOut(c.radius)
        angle = MeasuredOut(c.angle)
        chord = MeasuredOut(c.chord)
        rise = MeasuredOut(c.rise)
        arcLength = MeasuredOut(c.arc_length)
        area = MeasuredOut(c.area)
    }
    var c: rm_arch_geom_arc_from_radius_angle_measured { rm_arch_geom_arc_from_radius_angle_measured(radius: radius.c, angle: angle.c, chord: chord.c, rise: rise.c, arc_length: arcLength.c, area: area.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += radius.values
        all += angle.values
        all += chord.values
        all += rise.values
        all += arcLength.values
        all += area.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_arc_from_radius_angle_measured_f32`.
public struct ArcFromRadiusAngleMeasuredF32: Sendable, Equatable {
    public var radius: MeasuredOutF32
    public var angle: MeasuredOutF32
    public var chord: MeasuredOutF32
    public var rise: MeasuredOutF32
    public var arcLength: MeasuredOutF32
    public var area: MeasuredOutF32
    public init(radius: MeasuredOutF32, angle: MeasuredOutF32, chord: MeasuredOutF32, rise: MeasuredOutF32, arcLength: MeasuredOutF32, area: MeasuredOutF32) {
        self.radius = radius
        self.angle = angle
        self.chord = chord
        self.rise = rise
        self.arcLength = arcLength
        self.area = area
    }
    init(_ c: rm_arch_geom_arc_from_radius_angle_measured_f32) {
        radius = MeasuredOutF32(c.radius)
        angle = MeasuredOutF32(c.angle)
        chord = MeasuredOutF32(c.chord)
        rise = MeasuredOutF32(c.rise)
        arcLength = MeasuredOutF32(c.arc_length)
        area = MeasuredOutF32(c.area)
    }
    var c: rm_arch_geom_arc_from_radius_angle_measured_f32 { rm_arch_geom_arc_from_radius_angle_measured_f32(radius: radius.c, angle: angle.c, chord: chord.c, rise: rise.c, arc_length: arcLength.c, area: area.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += radius.values
        all += angle.values
        all += chord.values
        all += rise.values
        all += arcLength.values
        all += area.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_stair_layout_measured`.
public struct StairLayoutMeasured: Sendable, Equatable {
    public var risers: MeasuredOut
    public var riser: MeasuredOut
    public var treads: MeasuredOut
    public var totalRun: MeasuredOut
    public var angle: MeasuredOut
    public var nosingLine: MeasuredOut
    public var stepSum: MeasuredOut
    public init(risers: MeasuredOut, riser: MeasuredOut, treads: MeasuredOut, totalRun: MeasuredOut, angle: MeasuredOut, nosingLine: MeasuredOut, stepSum: MeasuredOut) {
        self.risers = risers
        self.riser = riser
        self.treads = treads
        self.totalRun = totalRun
        self.angle = angle
        self.nosingLine = nosingLine
        self.stepSum = stepSum
    }
    init(_ c: rm_arch_geom_stair_layout_measured) {
        risers = MeasuredOut(c.risers)
        riser = MeasuredOut(c.riser)
        treads = MeasuredOut(c.treads)
        totalRun = MeasuredOut(c.total_run)
        angle = MeasuredOut(c.angle)
        nosingLine = MeasuredOut(c.nosing_line)
        stepSum = MeasuredOut(c.step_sum)
    }
    var c: rm_arch_geom_stair_layout_measured { rm_arch_geom_stair_layout_measured(risers: risers.c, riser: riser.c, treads: treads.c, total_run: totalRun.c, angle: angle.c, nosing_line: nosingLine.c, step_sum: stepSum.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += risers.values
        all += riser.values
        all += treads.values
        all += totalRun.values
        all += angle.values
        all += nosingLine.values
        all += stepSum.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_stair_layout_measured_f32`.
public struct StairLayoutMeasuredF32: Sendable, Equatable {
    public var risers: MeasuredOutF32
    public var riser: MeasuredOutF32
    public var treads: MeasuredOutF32
    public var totalRun: MeasuredOutF32
    public var angle: MeasuredOutF32
    public var nosingLine: MeasuredOutF32
    public var stepSum: MeasuredOutF32
    public init(risers: MeasuredOutF32, riser: MeasuredOutF32, treads: MeasuredOutF32, totalRun: MeasuredOutF32, angle: MeasuredOutF32, nosingLine: MeasuredOutF32, stepSum: MeasuredOutF32) {
        self.risers = risers
        self.riser = riser
        self.treads = treads
        self.totalRun = totalRun
        self.angle = angle
        self.nosingLine = nosingLine
        self.stepSum = stepSum
    }
    init(_ c: rm_arch_geom_stair_layout_measured_f32) {
        risers = MeasuredOutF32(c.risers)
        riser = MeasuredOutF32(c.riser)
        treads = MeasuredOutF32(c.treads)
        totalRun = MeasuredOutF32(c.total_run)
        angle = MeasuredOutF32(c.angle)
        nosingLine = MeasuredOutF32(c.nosing_line)
        stepSum = MeasuredOutF32(c.step_sum)
    }
    var c: rm_arch_geom_stair_layout_measured_f32 { rm_arch_geom_stair_layout_measured_f32(risers: risers.c, riser: riser.c, treads: treads.c, total_run: totalRun.c, angle: angle.c, nosing_line: nosingLine.c, step_sum: stepSum.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += risers.values
        all += riser.values
        all += treads.values
        all += totalRun.values
        all += angle.values
        all += nosingLine.values
        all += stepSum.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_spiral_stair_layout_measured`.
public struct SpiralStairLayoutMeasured: Sendable, Equatable {
    public var risers: MeasuredOut
    public var riser: MeasuredOut
    public var treads: MeasuredOut
    public var treadAngle: MeasuredOut
    public var walklineTread: MeasuredOut
    public var walklineAngle: MeasuredOut
    public var risePerTurn: MeasuredOut
    public init(risers: MeasuredOut, riser: MeasuredOut, treads: MeasuredOut, treadAngle: MeasuredOut, walklineTread: MeasuredOut, walklineAngle: MeasuredOut, risePerTurn: MeasuredOut) {
        self.risers = risers
        self.riser = riser
        self.treads = treads
        self.treadAngle = treadAngle
        self.walklineTread = walklineTread
        self.walklineAngle = walklineAngle
        self.risePerTurn = risePerTurn
    }
    init(_ c: rm_arch_geom_spiral_stair_layout_measured) {
        risers = MeasuredOut(c.risers)
        riser = MeasuredOut(c.riser)
        treads = MeasuredOut(c.treads)
        treadAngle = MeasuredOut(c.tread_angle)
        walklineTread = MeasuredOut(c.walkline_tread)
        walklineAngle = MeasuredOut(c.walkline_angle)
        risePerTurn = MeasuredOut(c.rise_per_turn)
    }
    var c: rm_arch_geom_spiral_stair_layout_measured { rm_arch_geom_spiral_stair_layout_measured(risers: risers.c, riser: riser.c, treads: treads.c, tread_angle: treadAngle.c, walkline_tread: walklineTread.c, walkline_angle: walklineAngle.c, rise_per_turn: risePerTurn.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += risers.values
        all += riser.values
        all += treads.values
        all += treadAngle.values
        all += walklineTread.values
        all += walklineAngle.values
        all += risePerTurn.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_spiral_stair_layout_measured_f32`.
public struct SpiralStairLayoutMeasuredF32: Sendable, Equatable {
    public var risers: MeasuredOutF32
    public var riser: MeasuredOutF32
    public var treads: MeasuredOutF32
    public var treadAngle: MeasuredOutF32
    public var walklineTread: MeasuredOutF32
    public var walklineAngle: MeasuredOutF32
    public var risePerTurn: MeasuredOutF32
    public init(risers: MeasuredOutF32, riser: MeasuredOutF32, treads: MeasuredOutF32, treadAngle: MeasuredOutF32, walklineTread: MeasuredOutF32, walklineAngle: MeasuredOutF32, risePerTurn: MeasuredOutF32) {
        self.risers = risers
        self.riser = riser
        self.treads = treads
        self.treadAngle = treadAngle
        self.walklineTread = walklineTread
        self.walklineAngle = walklineAngle
        self.risePerTurn = risePerTurn
    }
    init(_ c: rm_arch_geom_spiral_stair_layout_measured_f32) {
        risers = MeasuredOutF32(c.risers)
        riser = MeasuredOutF32(c.riser)
        treads = MeasuredOutF32(c.treads)
        treadAngle = MeasuredOutF32(c.tread_angle)
        walklineTread = MeasuredOutF32(c.walkline_tread)
        walklineAngle = MeasuredOutF32(c.walkline_angle)
        risePerTurn = MeasuredOutF32(c.rise_per_turn)
    }
    var c: rm_arch_geom_spiral_stair_layout_measured_f32 { rm_arch_geom_spiral_stair_layout_measured_f32(risers: risers.c, riser: riser.c, treads: treads.c, tread_angle: treadAngle.c, walkline_tread: walklineTread.c, walkline_angle: walklineAngle.c, rise_per_turn: risePerTurn.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += risers.values
        all += riser.values
        all += treads.values
        all += treadAngle.values
        all += walklineTread.values
        all += walklineAngle.values
        all += risePerTurn.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_ramp_layout_measured`.
public struct RampLayoutMeasured: Sendable, Equatable {
    public var runs: MeasuredOut
    public var runRise: MeasuredOut
    public var runLength: MeasuredOut
    public var slopeLength: MeasuredOut
    public var totalLength: MeasuredOut
    public var angle: MeasuredOut
    public init(runs: MeasuredOut, runRise: MeasuredOut, runLength: MeasuredOut, slopeLength: MeasuredOut, totalLength: MeasuredOut, angle: MeasuredOut) {
        self.runs = runs
        self.runRise = runRise
        self.runLength = runLength
        self.slopeLength = slopeLength
        self.totalLength = totalLength
        self.angle = angle
    }
    init(_ c: rm_arch_geom_ramp_layout_measured) {
        runs = MeasuredOut(c.runs)
        runRise = MeasuredOut(c.run_rise)
        runLength = MeasuredOut(c.run_length)
        slopeLength = MeasuredOut(c.slope_length)
        totalLength = MeasuredOut(c.total_length)
        angle = MeasuredOut(c.angle)
    }
    var c: rm_arch_geom_ramp_layout_measured { rm_arch_geom_ramp_layout_measured(runs: runs.c, run_rise: runRise.c, run_length: runLength.c, slope_length: slopeLength.c, total_length: totalLength.c, angle: angle.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += runs.values
        all += runRise.values
        all += runLength.values
        all += slopeLength.values
        all += totalLength.values
        all += angle.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_ramp_layout_measured_f32`.
public struct RampLayoutMeasuredF32: Sendable, Equatable {
    public var runs: MeasuredOutF32
    public var runRise: MeasuredOutF32
    public var runLength: MeasuredOutF32
    public var slopeLength: MeasuredOutF32
    public var totalLength: MeasuredOutF32
    public var angle: MeasuredOutF32
    public init(runs: MeasuredOutF32, runRise: MeasuredOutF32, runLength: MeasuredOutF32, slopeLength: MeasuredOutF32, totalLength: MeasuredOutF32, angle: MeasuredOutF32) {
        self.runs = runs
        self.runRise = runRise
        self.runLength = runLength
        self.slopeLength = slopeLength
        self.totalLength = totalLength
        self.angle = angle
    }
    init(_ c: rm_arch_geom_ramp_layout_measured_f32) {
        runs = MeasuredOutF32(c.runs)
        runRise = MeasuredOutF32(c.run_rise)
        runLength = MeasuredOutF32(c.run_length)
        slopeLength = MeasuredOutF32(c.slope_length)
        totalLength = MeasuredOutF32(c.total_length)
        angle = MeasuredOutF32(c.angle)
    }
    var c: rm_arch_geom_ramp_layout_measured_f32 { rm_arch_geom_ramp_layout_measured_f32(runs: runs.c, run_rise: runRise.c, run_length: runLength.c, slope_length: slopeLength.c, total_length: totalLength.c, angle: angle.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += runs.values
        all += runRise.values
        all += runLength.values
        all += slopeLength.values
        all += totalLength.values
        all += angle.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_curved_ramp_slopes_measured`.
public struct CurvedRampSlopesMeasured: Sendable, Equatable {
    public var inner: MeasuredOut
    public var centre: MeasuredOut
    public var outer: MeasuredOut
    public var centreLength: MeasuredOut
    public init(inner: MeasuredOut, centre: MeasuredOut, outer: MeasuredOut, centreLength: MeasuredOut) {
        self.inner = inner
        self.centre = centre
        self.outer = outer
        self.centreLength = centreLength
    }
    init(_ c: rm_arch_geom_curved_ramp_slopes_measured) {
        inner = MeasuredOut(c.inner)
        centre = MeasuredOut(c.centre)
        outer = MeasuredOut(c.outer)
        centreLength = MeasuredOut(c.centre_length)
    }
    var c: rm_arch_geom_curved_ramp_slopes_measured { rm_arch_geom_curved_ramp_slopes_measured(inner: inner.c, centre: centre.c, outer: outer.c, centre_length: centreLength.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += inner.values
        all += centre.values
        all += outer.values
        all += centreLength.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_curved_ramp_slopes_measured_f32`.
public struct CurvedRampSlopesMeasuredF32: Sendable, Equatable {
    public var inner: MeasuredOutF32
    public var centre: MeasuredOutF32
    public var outer: MeasuredOutF32
    public var centreLength: MeasuredOutF32
    public init(inner: MeasuredOutF32, centre: MeasuredOutF32, outer: MeasuredOutF32, centreLength: MeasuredOutF32) {
        self.inner = inner
        self.centre = centre
        self.outer = outer
        self.centreLength = centreLength
    }
    init(_ c: rm_arch_geom_curved_ramp_slopes_measured_f32) {
        inner = MeasuredOutF32(c.inner)
        centre = MeasuredOutF32(c.centre)
        outer = MeasuredOutF32(c.outer)
        centreLength = MeasuredOutF32(c.centre_length)
    }
    var c: rm_arch_geom_curved_ramp_slopes_measured_f32 { rm_arch_geom_curved_ramp_slopes_measured_f32(inner: inner.c, centre: centre.c, outer: outer.c, centre_length: centreLength.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += inner.values
        all += centre.values
        all += outer.values
        all += centreLength.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_shadow_angles_measured`.
public struct ShadowAnglesMeasured: Sendable, Equatable {
    public var horizontal: MeasuredOut
    public var vertical: MeasuredOut
    public var facing: MeasuredOut
    public init(horizontal: MeasuredOut, vertical: MeasuredOut, facing: MeasuredOut) {
        self.horizontal = horizontal
        self.vertical = vertical
        self.facing = facing
    }
    init(_ c: rm_arch_geom_shadow_angles_measured) {
        horizontal = MeasuredOut(c.horizontal)
        vertical = MeasuredOut(c.vertical)
        facing = MeasuredOut(c.facing)
    }
    var c: rm_arch_geom_shadow_angles_measured { rm_arch_geom_shadow_angles_measured(horizontal: horizontal.c, vertical: vertical.c, facing: facing.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += horizontal.values
        all += vertical.values
        all += facing.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_shadow_angles_measured_f32`.
public struct ShadowAnglesMeasuredF32: Sendable, Equatable {
    public var horizontal: MeasuredOutF32
    public var vertical: MeasuredOutF32
    public var facing: MeasuredOutF32
    public init(horizontal: MeasuredOutF32, vertical: MeasuredOutF32, facing: MeasuredOutF32) {
        self.horizontal = horizontal
        self.vertical = vertical
        self.facing = facing
    }
    init(_ c: rm_arch_geom_shadow_angles_measured_f32) {
        horizontal = MeasuredOutF32(c.horizontal)
        vertical = MeasuredOutF32(c.vertical)
        facing = MeasuredOutF32(c.facing)
    }
    var c: rm_arch_geom_shadow_angles_measured_f32 { rm_arch_geom_shadow_angles_measured_f32(horizontal: horizontal.c, vertical: vertical.c, facing: facing.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += horizontal.values
        all += vertical.values
        all += facing.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_rafter_cuts_measured`.
public struct RafterCutsMeasured: Sendable, Equatable {
    public var backingA: MeasuredOut
    public var backingB: MeasuredOut
    public var sideCutA: MeasuredOut
    public var sideCutB: MeasuredOut
    public init(backingA: MeasuredOut, backingB: MeasuredOut, sideCutA: MeasuredOut, sideCutB: MeasuredOut) {
        self.backingA = backingA
        self.backingB = backingB
        self.sideCutA = sideCutA
        self.sideCutB = sideCutB
    }
    init(_ c: rm_arch_geom_rafter_cuts_measured) {
        backingA = MeasuredOut(c.backing_a)
        backingB = MeasuredOut(c.backing_b)
        sideCutA = MeasuredOut(c.side_cut_a)
        sideCutB = MeasuredOut(c.side_cut_b)
    }
    var c: rm_arch_geom_rafter_cuts_measured { rm_arch_geom_rafter_cuts_measured(backing_a: backingA.c, backing_b: backingB.c, side_cut_a: sideCutA.c, side_cut_b: sideCutB.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += backingA.values
        all += backingB.values
        all += sideCutA.values
        all += sideCutB.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_rafter_cuts_measured_f32`.
public struct RafterCutsMeasuredF32: Sendable, Equatable {
    public var backingA: MeasuredOutF32
    public var backingB: MeasuredOutF32
    public var sideCutA: MeasuredOutF32
    public var sideCutB: MeasuredOutF32
    public init(backingA: MeasuredOutF32, backingB: MeasuredOutF32, sideCutA: MeasuredOutF32, sideCutB: MeasuredOutF32) {
        self.backingA = backingA
        self.backingB = backingB
        self.sideCutA = sideCutA
        self.sideCutB = sideCutB
    }
    init(_ c: rm_arch_geom_rafter_cuts_measured_f32) {
        backingA = MeasuredOutF32(c.backing_a)
        backingB = MeasuredOutF32(c.backing_b)
        sideCutA = MeasuredOutF32(c.side_cut_a)
        sideCutB = MeasuredOutF32(c.side_cut_b)
    }
    var c: rm_arch_geom_rafter_cuts_measured_f32 { rm_arch_geom_rafter_cuts_measured_f32(backing_a: backingA.c, backing_b: backingB.c, side_cut_a: sideCutA.c, side_cut_b: sideCutB.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += backingA.values
        all += backingB.values
        all += sideCutA.values
        all += sideCutB.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_winder_tread_measured`.
public struct WinderTreadMeasured: Sendable, Equatable {
    public var narrowWidth: MeasuredOut
    public var walklineWidth: MeasuredOut
    public var wideWidth: MeasuredOut
    public var area: MeasuredOut
    public init(narrowWidth: MeasuredOut, walklineWidth: MeasuredOut, wideWidth: MeasuredOut, area: MeasuredOut) {
        self.narrowWidth = narrowWidth
        self.walklineWidth = walklineWidth
        self.wideWidth = wideWidth
        self.area = area
    }
    init(_ c: rm_arch_geom_winder_tread_measured) {
        narrowWidth = MeasuredOut(c.narrow_width)
        walklineWidth = MeasuredOut(c.walkline_width)
        wideWidth = MeasuredOut(c.wide_width)
        area = MeasuredOut(c.area)
    }
    var c: rm_arch_geom_winder_tread_measured { rm_arch_geom_winder_tread_measured(narrow_width: narrowWidth.c, walkline_width: walklineWidth.c, wide_width: wideWidth.c, area: area.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += narrowWidth.values
        all += walklineWidth.values
        all += wideWidth.values
        all += area.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_winder_tread_measured_f32`.
public struct WinderTreadMeasuredF32: Sendable, Equatable {
    public var narrowWidth: MeasuredOutF32
    public var walklineWidth: MeasuredOutF32
    public var wideWidth: MeasuredOutF32
    public var area: MeasuredOutF32
    public init(narrowWidth: MeasuredOutF32, walklineWidth: MeasuredOutF32, wideWidth: MeasuredOutF32, area: MeasuredOutF32) {
        self.narrowWidth = narrowWidth
        self.walklineWidth = walklineWidth
        self.wideWidth = wideWidth
        self.area = area
    }
    init(_ c: rm_arch_geom_winder_tread_measured_f32) {
        narrowWidth = MeasuredOutF32(c.narrow_width)
        walklineWidth = MeasuredOutF32(c.walkline_width)
        wideWidth = MeasuredOutF32(c.wide_width)
        area = MeasuredOutF32(c.area)
    }
    var c: rm_arch_geom_winder_tread_measured_f32 { rm_arch_geom_winder_tread_measured_f32(narrow_width: narrowWidth.c, walkline_width: walklineWidth.c, wide_width: wideWidth.c, area: area.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += narrowWidth.values
        all += walklineWidth.values
        all += wideWidth.values
        all += area.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_flight_clear_height_measured`.
public struct FlightClearHeightMeasured: Sendable, Equatable {
    public var vertical: MeasuredOut
    public var normal: MeasuredOut
    public init(vertical: MeasuredOut, normal: MeasuredOut) {
        self.vertical = vertical
        self.normal = normal
    }
    init(_ c: rm_arch_geom_flight_clear_height_measured) {
        vertical = MeasuredOut(c.vertical)
        normal = MeasuredOut(c.normal)
    }
    var c: rm_arch_geom_flight_clear_height_measured { rm_arch_geom_flight_clear_height_measured(vertical: vertical.c, normal: normal.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += vertical.values
        all += normal.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_flight_clear_height_measured_f32`.
public struct FlightClearHeightMeasuredF32: Sendable, Equatable {
    public var vertical: MeasuredOutF32
    public var normal: MeasuredOutF32
    public init(vertical: MeasuredOutF32, normal: MeasuredOutF32) {
        self.vertical = vertical
        self.normal = normal
    }
    init(_ c: rm_arch_geom_flight_clear_height_measured_f32) {
        vertical = MeasuredOutF32(c.vertical)
        normal = MeasuredOutF32(c.normal)
    }
    var c: rm_arch_geom_flight_clear_height_measured_f32 { rm_arch_geom_flight_clear_height_measured_f32(vertical: vertical.c, normal: normal.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += vertical.values
        all += normal.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_stair_landings_measured`.
public struct StairLandingsMeasured: Sendable, Equatable {
    public var risers: MeasuredOut
    public var flights: MeasuredOut
    public var riser: MeasuredOut
    public var landingHeight: MeasuredOut
    public var totalRun: MeasuredOut
    public init(risers: MeasuredOut, flights: MeasuredOut, riser: MeasuredOut, landingHeight: MeasuredOut, totalRun: MeasuredOut) {
        self.risers = risers
        self.flights = flights
        self.riser = riser
        self.landingHeight = landingHeight
        self.totalRun = totalRun
    }
    init(_ c: rm_arch_geom_stair_landings_measured) {
        risers = MeasuredOut(c.risers)
        flights = MeasuredOut(c.flights)
        riser = MeasuredOut(c.riser)
        landingHeight = MeasuredOut(c.landing_height)
        totalRun = MeasuredOut(c.total_run)
    }
    var c: rm_arch_geom_stair_landings_measured { rm_arch_geom_stair_landings_measured(risers: risers.c, flights: flights.c, riser: riser.c, landing_height: landingHeight.c, total_run: totalRun.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += risers.values
        all += flights.values
        all += riser.values
        all += landingHeight.values
        all += totalRun.values
        return all
    }
}

/// The Swift form of `rm_arch_geom_stair_landings_measured_f32`.
public struct StairLandingsMeasuredF32: Sendable, Equatable {
    public var risers: MeasuredOutF32
    public var flights: MeasuredOutF32
    public var riser: MeasuredOutF32
    public var landingHeight: MeasuredOutF32
    public var totalRun: MeasuredOutF32
    public init(risers: MeasuredOutF32, flights: MeasuredOutF32, riser: MeasuredOutF32, landingHeight: MeasuredOutF32, totalRun: MeasuredOutF32) {
        self.risers = risers
        self.flights = flights
        self.riser = riser
        self.landingHeight = landingHeight
        self.totalRun = totalRun
    }
    init(_ c: rm_arch_geom_stair_landings_measured_f32) {
        risers = MeasuredOutF32(c.risers)
        flights = MeasuredOutF32(c.flights)
        riser = MeasuredOutF32(c.riser)
        landingHeight = MeasuredOutF32(c.landing_height)
        totalRun = MeasuredOutF32(c.total_run)
    }
    var c: rm_arch_geom_stair_landings_measured_f32 { rm_arch_geom_stair_landings_measured_f32(risers: risers.c, flights: flights.c, riser: riser.c, landing_height: landingHeight.c, total_run: totalRun.c) }
    /// The numbers of the record in the order of the C struct.
    public var values: [Double] {
        var all: [Double] = []
        all += risers.values
        all += flights.values
        all += riser.values
        all += landingHeight.values
        all += totalRun.values
        return all
    }
}

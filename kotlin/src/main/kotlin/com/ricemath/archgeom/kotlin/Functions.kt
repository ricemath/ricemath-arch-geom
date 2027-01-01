// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.

package com.ricemath.archgeom.kotlin

import com.ricemath.archgeom.ArchGeom

/**
 * Gives the version of the C library.
 *
 * @return the version text
 */
fun libraryVersion(): String =
    ArchGeom.libraryVersion()

/**
 * The angle of a slope, in radians.
 *
 * @param rise the rise input, as on the page of this function
 * @param run the run input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun pitchAngle(rise: Double, run: Double): Double =
    ArchGeom.pitchAngle(rise, run)

/**
 * The angle of a slope, in radians. Float form.
 *
 * @param rise the rise input, as on the page of this function
 * @param run the run input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun pitchAngle(rise: Float, run: Float): Float =
    ArchGeom.pitchAngle(rise, run)

/**
 * The pitch from an angle in radians, as rise per unit run.
 *
 * @param angle the angle input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun pitchFromAngle(angle: Double): Double =
    ArchGeom.pitchFromAngle(angle)

/**
 * The pitch from an angle in radians, as rise per unit run. Float form.
 *
 * @param angle the angle input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun pitchFromAngle(angle: Float): Float =
    ArchGeom.pitchFromAngle(angle)

/**
 * The dimensionless slope factor.
 *
 * @param pitch the pitch input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun slopeFactor(pitch: Double): Double =
    ArchGeom.slopeFactor(pitch)

/**
 * The dimensionless slope factor. Float form.
 *
 * @param pitch the pitch input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun slopeFactor(pitch: Float): Float =
    ArchGeom.slopeFactor(pitch)

/**
 * The rafter length, in length units.
 *
 * @param run the run input, as on the page of this function
 * @param pitch the pitch input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun rafterLength(run: Double, pitch: Double): Double =
    ArchGeom.rafterLength(run, pitch)

/**
 * The rafter length, in length units. Float form.
 *
 * @param run the run input, as on the page of this function
 * @param pitch the pitch input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun rafterLength(run: Float, pitch: Float): Float =
    ArchGeom.rafterLength(run, pitch)

/**
 * The hip or valley geometry, in length units and radians.
 *
 * @param rise the rise input, as on the page of this function
 * @param pitchA the pitchA input, as on the page of this function
 * @param pitchB the pitchB input, as on the page of this function
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun hipValley(rise: Double, pitchA: Double, pitchB: Double): HipValleyResult =
    ArchGeom.hipValley(rise, pitchA, pitchB)

/**
 * The hip or valley geometry, in length units and radians. Float form.
 *
 * @param rise the rise input, as on the page of this function
 * @param pitchA the pitchA input, as on the page of this function
 * @param pitchB the pitchB input, as on the page of this function
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun hipValley(rise: Float, pitchA: Float, pitchB: Float): HipValleyResult =
    ArchGeom.hipValley(rise, pitchA, pitchB)

/**
 * The roof area, in squared length units.
 *
 * @param planArea the planArea input, as on the page of this function
 * @param pitch the pitch input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun roofSurfaceArea(planArea: Double, pitch: Double): Double =
    ArchGeom.roofSurfaceArea(planArea, pitch)

/**
 * The roof area, in squared length units. Float form.
 *
 * @param planArea the planArea input, as on the page of this function
 * @param pitch the pitch input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun roofSurfaceArea(planArea: Float, pitch: Float): Float =
    ArchGeom.roofSurfaceArea(planArea, pitch)

/**
 * The gable area, in squared length units.
 *
 * @param span the span input, as on the page of this function
 * @param pitch the pitch input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun gableEndArea(span: Double, pitch: Double): Double =
    ArchGeom.gableEndArea(span, pitch)

/**
 * The gable area, in squared length units. Float form.
 *
 * @param span the span input, as on the page of this function
 * @param pitch the pitch input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun gableEndArea(span: Float, pitch: Float): Float =
    ArchGeom.gableEndArea(span, pitch)

/**
 * The prismoidal volume, in cubed length units.
 *
 * @param a1 the a1 input, as on the page of this function
 * @param am the am input, as on the page of this function
 * @param a2 the a2 input, as on the page of this function
 * @param length the length input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun prismoidalVolume(a1: Double, am: Double, a2: Double, length: Double): Double =
    ArchGeom.prismoidalVolume(a1, am, a2, length)

/**
 * The prismoidal volume, in cubed length units. Float form.
 *
 * @param a1 the a1 input, as on the page of this function
 * @param am the am input, as on the page of this function
 * @param a2 the a2 input, as on the page of this function
 * @param length the length input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun prismoidalVolume(a1: Float, am: Float, a2: Float, length: Float): Float =
    ArchGeom.prismoidalVolume(a1, am, a2, length)

/**
 * The average end area volume, in cubed length units.
 *
 * @param a1 the a1 input, as on the page of this function
 * @param a2 the a2 input, as on the page of this function
 * @param length the length input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun averageEndAreaVolume(a1: Double, a2: Double, length: Double): Double =
    ArchGeom.averageEndAreaVolume(a1, a2, length)

/**
 * The average end area volume, in cubed length units. Float form.
 *
 * @param a1 the a1 input, as on the page of this function
 * @param a2 the a2 input, as on the page of this function
 * @param length the length input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun averageEndAreaVolume(a1: Float, a2: Float, length: Float): Float =
    ArchGeom.averageEndAreaVolume(a1, a2, length)

/**
 * The frustum volume, in cubed length units.
 *
 * @param a1 the a1 input, as on the page of this function
 * @param a2 the a2 input, as on the page of this function
 * @param height the height input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun frustumVolume(a1: Double, a2: Double, height: Double): Double =
    ArchGeom.frustumVolume(a1, a2, height)

/**
 * The frustum volume, in cubed length units. Float form.
 *
 * @param a1 the a1 input, as on the page of this function
 * @param a2 the a2 input, as on the page of this function
 * @param height the height input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun frustumVolume(a1: Float, a2: Float, height: Float): Float =
    ArchGeom.frustumVolume(a1, a2, height)

/**
 * The cone frustum volume, in cubed length units.
 *
 * @param r1 the r1 input, as on the page of this function
 * @param r2 the r2 input, as on the page of this function
 * @param height the height input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun coneFrustumVolume(r1: Double, r2: Double, height: Double): Double =
    ArchGeom.coneFrustumVolume(r1, r2, height)

/**
 * The cone frustum volume, in cubed length units. Float form.
 *
 * @param r1 the r1 input, as on the page of this function
 * @param r2 the r2 input, as on the page of this function
 * @param height the height input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun coneFrustumVolume(r1: Float, r2: Float, height: Float): Float =
    ArchGeom.coneFrustumVolume(r1, r2, height)

/**
 * The spherical cap volume, in cubed length units.
 *
 * @param radius the radius input, as on the page of this function
 * @param height the height input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun sphericalCapVolume(radius: Double, height: Double): Double =
    ArchGeom.sphericalCapVolume(radius, height)

/**
 * The spherical cap volume, in cubed length units. Float form.
 *
 * @param radius the radius input, as on the page of this function
 * @param height the height input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun sphericalCapVolume(radius: Float, height: Float): Float =
    ArchGeom.sphericalCapVolume(radius, height)

/**
 * The arc geometry, in length units, radians and squared length units.
 *
 * @param chord the chord input, as on the page of this function
 * @param rise the rise input, as on the page of this function
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun arcFromChordRise(chord: Double, rise: Double): ArcSegment =
    ArchGeom.arcFromChordRise(chord, rise)

/**
 * The arc geometry, in length units, radians and squared length units. Float form.
 *
 * @param chord the chord input, as on the page of this function
 * @param rise the rise input, as on the page of this function
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun arcFromChordRise(chord: Float, rise: Float): ArcSegment =
    ArchGeom.arcFromChordRise(chord, rise)

/**
 * The arc geometry, in length units, radians and squared length units.
 *
 * @param radius the radius input, as on the page of this function
 * @param angle the angle input, as on the page of this function
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun arcFromRadiusAngle(radius: Double, angle: Double): ArcSegment =
    ArchGeom.arcFromRadiusAngle(radius, angle)

/**
 * The arc geometry, in length units, radians and squared length units. Float form.
 *
 * @param radius the radius input, as on the page of this function
 * @param angle the angle input, as on the page of this function
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun arcFromRadiusAngle(radius: Float, angle: Float): ArcSegment =
    ArchGeom.arcFromRadiusAngle(radius, angle)

/**
 * A straight stair layout, in length units and radians.
 *
 * @param totalRise the totalRise input, as on the page of this function
 * @param maxRiser the maxRiser input, as on the page of this function
 * @param tread the tread input, as on the page of this function
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun stairLayout(totalRise: Double, maxRiser: Double, tread: Double): StairLayoutResult =
    ArchGeom.stairLayout(totalRise, maxRiser, tread)

/**
 * A straight stair layout, in length units and radians. Float form.
 *
 * @param totalRise the totalRise input, as on the page of this function
 * @param maxRiser the maxRiser input, as on the page of this function
 * @param tread the tread input, as on the page of this function
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun stairLayout(totalRise: Float, maxRiser: Float, tread: Float): StairLayoutResult =
    ArchGeom.stairLayout(totalRise, maxRiser, tread)

/**
 * Checks a stair against caller-supplied limits.
 *
 * @param riser the riser input, as on the page of this function
 * @param tread the tread input, as on the page of this function
 * @param limits the limits that you give; the library has no limit of its own
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun stairCheck(riser: Double, tread: Double, limits: StairLimits): StairCheckResult =
    ArchGeom.stairCheck(riser, tread, limits)

/**
 * Checks a stair against caller-supplied limits. Float form.
 *
 * @param riser the riser input, as on the page of this function
 * @param tread the tread input, as on the page of this function
 * @param limits the limits that you give; the library has no limit of its own
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun stairCheck(riser: Float, tread: Float, limits: StairLimits): StairCheckResult =
    ArchGeom.stairCheck(riser, tread, limits)

/**
 * A ramp layout, in length units and radians.
 *
 * @param totalRise the totalRise input, as on the page of this function
 * @param maxSlope the maxSlope input, as on the page of this function
 * @param maxRunRise the maxRunRise input, as on the page of this function
 * @param landing the landing input, as on the page of this function
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun rampLayout(totalRise: Double, maxSlope: Double, maxRunRise: Double, landing: Double): RampLayoutResult =
    ArchGeom.rampLayout(totalRise, maxSlope, maxRunRise, landing)

/**
 * A ramp layout, in length units and radians. Float form.
 *
 * @param totalRise the totalRise input, as on the page of this function
 * @param maxSlope the maxSlope input, as on the page of this function
 * @param maxRunRise the maxRunRise input, as on the page of this function
 * @param landing the landing input, as on the page of this function
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun rampLayout(totalRise: Float, maxSlope: Float, maxRunRise: Float, landing: Float): RampLayoutResult =
    ArchGeom.rampLayout(totalRise, maxSlope, maxRunRise, landing)

/**
 * Checks a ramp against caller-supplied limits.
 *
 * @param rise the rise input, as on the page of this function
 * @param run the run input, as on the page of this function
 * @param maxSlope the maxSlope input, as on the page of this function
 * @param maxRunRise the maxRunRise input, as on the page of this function
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun rampCheck(rise: Double, run: Double, maxSlope: Double, maxRunRise: Double): RampCheckResult =
    ArchGeom.rampCheck(rise, run, maxSlope, maxRunRise)

/**
 * Checks a ramp against caller-supplied limits. Float form.
 *
 * @param rise the rise input, as on the page of this function
 * @param run the run input, as on the page of this function
 * @param maxSlope the maxSlope input, as on the page of this function
 * @param maxRunRise the maxRunRise input, as on the page of this function
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun rampCheck(rise: Float, run: Float, maxSlope: Float, maxRunRise: Float): RampCheckResult =
    ArchGeom.rampCheck(rise, run, maxSlope, maxRunRise)

/**
 * Polygon properties; `vertices` holds `2 * vertices_len` numbers as x,y pairs.
 *
 * @param vertices the vertices as x,y pairs in one array
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun polygonProps(vertices: DoubleArray): PolygonProps =
    ArchGeom.polygonProps(vertices)

/**
 * Polygon properties; `vertices` holds `2 * vertices_len` numbers as x,y pairs. Float form.
 *
 * @param vertices the vertices as x,y pairs in one array
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun polygonProps(vertices: FloatArray): PolygonProps =
    ArchGeom.polygonProps(vertices)

/**
 * Volume in cubed units; `vertices` holds `2 * vertices_len` numbers as x,y pairs.
 *
 * @param vertices the vertices as x,y pairs in one array
 * @param z0 the z0 input, as on the page of this function
 * @param gx the gx input, as on the page of this function
 * @param gy the gy input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun polygonVolumeUnderPlane(vertices: DoubleArray, z0: Double, gx: Double, gy: Double): Double =
    ArchGeom.polygonVolumeUnderPlane(vertices, z0, gx, gy)

/**
 * Volume in cubed units; `vertices` holds `2 * vertices_len` numbers as x,y pairs. Float form.
 *
 * @param vertices the vertices as x,y pairs in one array
 * @param z0 the z0 input, as on the page of this function
 * @param gx the gx input, as on the page of this function
 * @param gy the gy input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun polygonVolumeUnderPlane(vertices: FloatArray, z0: Float, gx: Float, gy: Float): Float =
    ArchGeom.polygonVolumeUnderPlane(vertices, z0, gx, gy)

/**
 * Shadow angles in radians relative to the wall normal.
 *
 * @param altitude the altitude input, as on the page of this function
 * @param azimuth the azimuth input, as on the page of this function
 * @param wallAzimuth the wallAzimuth input, as on the page of this function
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun shadowAngles(altitude: Double, azimuth: Double, wallAzimuth: Double): ShadowAngles =
    ArchGeom.shadowAngles(altitude, azimuth, wallAzimuth)

/**
 * Shadow angles in radians relative to the wall normal. Float form.
 *
 * @param altitude the altitude input, as on the page of this function
 * @param azimuth the azimuth input, as on the page of this function
 * @param wallAzimuth the wallAzimuth input, as on the page of this function
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun shadowAngles(altitude: Float, azimuth: Float, wallAzimuth: Float): ShadowAngles =
    ArchGeom.shadowAngles(altitude, azimuth, wallAzimuth)

/**
 * Fraction of window height shaded by an overhang.
 *
 * @param projection the projection input, as on the page of this function
 * @param gap the gap input, as on the page of this function
 * @param height the height input, as on the page of this function
 * @param verticalAngle the verticalAngle input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun overhangShade(projection: Double, gap: Double, height: Double, verticalAngle: Double): Double =
    ArchGeom.overhangShade(projection, gap, height, verticalAngle)

/**
 * Fraction of window height shaded by an overhang. Float form.
 *
 * @param projection the projection input, as on the page of this function
 * @param gap the gap input, as on the page of this function
 * @param height the height input, as on the page of this function
 * @param verticalAngle the verticalAngle input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun overhangShade(projection: Float, gap: Float, height: Float, verticalAngle: Float): Float =
    ArchGeom.overhangShade(projection, gap, height, verticalAngle)

/**
 * Overhang projection in length units for a shading fraction.
 *
 * @param gap the gap input, as on the page of this function
 * @param height the height input, as on the page of this function
 * @param verticalAngle the verticalAngle input, as on the page of this function
 * @param fraction the fraction input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun overhangProjection(gap: Double, height: Double, verticalAngle: Double, fraction: Double): Double =
    ArchGeom.overhangProjection(gap, height, verticalAngle, fraction)

/**
 * Overhang projection in length units for a shading fraction. Float form.
 *
 * @param gap the gap input, as on the page of this function
 * @param height the height input, as on the page of this function
 * @param verticalAngle the verticalAngle input, as on the page of this function
 * @param fraction the fraction input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun overhangProjection(gap: Float, height: Float, verticalAngle: Float, fraction: Float): Float =
    ArchGeom.overhangProjection(gap, height, verticalAngle, fraction)

/**
 * Fraction of window width shaded by a fin.
 *
 * @param projection the projection input, as on the page of this function
 * @param gap the gap input, as on the page of this function
 * @param width the width input, as on the page of this function
 * @param horizontalAngle the horizontalAngle input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun finShade(projection: Double, gap: Double, width: Double, horizontalAngle: Double): Double =
    ArchGeom.finShade(projection, gap, width, horizontalAngle)

/**
 * Fraction of window width shaded by a fin. Float form.
 *
 * @param projection the projection input, as on the page of this function
 * @param gap the gap input, as on the page of this function
 * @param width the width input, as on the page of this function
 * @param horizontalAngle the horizontalAngle input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun finShade(projection: Float, gap: Float, width: Float, horizontalAngle: Float): Float =
    ArchGeom.finShade(projection, gap, width, horizontalAngle)

/**
 * Polygon properties of an outer ring minus holes; `outer` holds `2 * outer_len` numbers, `holes` holds `hole_count` ring pointers and `hole_lens` their vertex counts, at most 64 holes.
 *
 * @param outer the outer ring as x,y pairs in one array
 * @param holes the hole rings, each as x,y pairs in one array (at most 64 holes)
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun polygonWithHolesProps(outer: DoubleArray, holes: Array<DoubleArray>): PolygonProps =
    ArchGeom.polygonWithHolesProps(outer, holes)

/**
 * Polygon properties of an outer ring minus holes; `outer` holds `2 * outer_len` numbers, `holes` holds `hole_count` ring pointers and `hole_lens` their vertex counts, at most 64 holes. Float form.
 *
 * @param outer the outer ring as x,y pairs in one array
 * @param holes the hole rings, each as x,y pairs in one array (at most 64 holes)
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun polygonWithHolesProps(outer: FloatArray, holes: Array<FloatArray>): PolygonProps =
    ArchGeom.polygonWithHolesProps(outer, holes)

/**
 * The running slopes and centreline length of a curved ramp.
 *
 * @param rise the rise input, as on the page of this function
 * @param turn the turn input, as on the page of this function
 * @param centreRadius the centreRadius input, as on the page of this function
 * @param width the width input, as on the page of this function
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun curvedRampSlopes(rise: Double, turn: Double, centreRadius: Double, width: Double): CurvedRampSlopes =
    ArchGeom.curvedRampSlopes(rise, turn, centreRadius, width)

/**
 * The running slopes and centreline length of a curved ramp. Float form.
 *
 * @param rise the rise input, as on the page of this function
 * @param turn the turn input, as on the page of this function
 * @param centreRadius the centreRadius input, as on the page of this function
 * @param width the width input, as on the page of this function
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun curvedRampSlopes(rise: Float, turn: Float, centreRadius: Float, width: Float): CurvedRampSlopes =
    ArchGeom.curvedRampSlopes(rise, turn, centreRadius, width)

/**
 * The resultant of perpendicular running and cross slopes.
 *
 * @param running the running input, as on the page of this function
 * @param cross the cross input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun resultantSlope(running: Double, cross: Double): Double =
    ArchGeom.resultantSlope(running, cross)

/**
 * The resultant of perpendicular running and cross slopes. Float form.
 *
 * @param running the running input, as on the page of this function
 * @param cross the cross input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun resultantSlope(running: Float, cross: Float): Float =
    ArchGeom.resultantSlope(running, cross)

/**
 * The hip or valley geometry at a corner angle in radians.
 *
 * @param rise the rise input, as on the page of this function
 * @param pitchA the pitchA input, as on the page of this function
 * @param pitchB the pitchB input, as on the page of this function
 * @param corner the corner input, as on the page of this function
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun hipValleyAtCorner(rise: Double, pitchA: Double, pitchB: Double, corner: Double): HipValleyResult =
    ArchGeom.hipValleyAtCorner(rise, pitchA, pitchB, corner)

/**
 * The hip or valley geometry at a corner angle in radians. Float form.
 *
 * @param rise the rise input, as on the page of this function
 * @param pitchA the pitchA input, as on the page of this function
 * @param pitchB the pitchB input, as on the page of this function
 * @param corner the corner input, as on the page of this function
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun hipValleyAtCorner(rise: Float, pitchA: Float, pitchB: Float, corner: Float): HipValleyResult =
    ArchGeom.hipValleyAtCorner(rise, pitchA, pitchB, corner)

/**
 * Shaded window fraction for a finite overhang.
 *
 * @param overhang the overhang sizes
 * @param width the width input, as on the page of this function
 * @param height the height input, as on the page of this function
 * @param verticalAngle the verticalAngle input, as on the page of this function
 * @param horizontalAngle the horizontalAngle input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun finiteOverhangShade(overhang: FiniteOverhang, width: Double, height: Double, verticalAngle: Double, horizontalAngle: Double): Double =
    ArchGeom.finiteOverhangShade(overhang, width, height, verticalAngle, horizontalAngle)

/**
 * Shaded window fraction for a finite overhang. Float form.
 *
 * @param overhang the overhang sizes
 * @param width the width input, as on the page of this function
 * @param height the height input, as on the page of this function
 * @param verticalAngle the verticalAngle input, as on the page of this function
 * @param horizontalAngle the horizontalAngle input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun finiteOverhangShade(overhang: FiniteOverhang, width: Float, height: Float, verticalAngle: Float, horizontalAngle: Float): Float =
    ArchGeom.finiteOverhangShade(overhang, width, height, verticalAngle, horizontalAngle)

/**
 * A spiral stair layout in length units and radians.
 *
 * @param totalRise the totalRise input, as on the page of this function
 * @param maxRiser the maxRiser input, as on the page of this function
 * @param turn the turn input, as on the page of this function
 * @param walklineRadius the walklineRadius input, as on the page of this function
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun spiralStairLayout(totalRise: Double, maxRiser: Double, turn: Double, walklineRadius: Double): SpiralStairLayoutResult =
    ArchGeom.spiralStairLayout(totalRise, maxRiser, turn, walklineRadius)

/**
 * A spiral stair layout in length units and radians. Float form.
 *
 * @param totalRise the totalRise input, as on the page of this function
 * @param maxRiser the maxRiser input, as on the page of this function
 * @param turn the turn input, as on the page of this function
 * @param walklineRadius the walklineRadius input, as on the page of this function
 * @return the result record
 * @throws ArchGeomException when the library rejects an input
 */
fun spiralStairLayout(totalRise: Float, maxRiser: Float, turn: Float, walklineRadius: Float): SpiralStairLayoutResult =
    ArchGeom.spiralStairLayout(totalRise, maxRiser, turn, walklineRadius)

/**
 * Signed grid volume; heights holds `heights_len` row-major numbers, with columns per row.
 *
 * @param heights the heights, row by row
 * @param columns the number of columns in each row
 * @param dx the dx input, as on the page of this function
 * @param dy the dy input, as on the page of this function
 * @param datum the datum input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun gridVolume(heights: DoubleArray, columns: Int, dx: Double, dy: Double, datum: Double): Double =
    ArchGeom.gridVolume(heights, columns, dx, dy, datum)

/**
 * Signed grid volume; heights holds `heights_len` row-major numbers, with columns per row. Float form.
 *
 * @param heights the heights, row by row
 * @param columns the number of columns in each row
 * @param dx the dx input, as on the page of this function
 * @param dy the dy input, as on the page of this function
 * @param datum the datum input, as on the page of this function
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun gridVolume(heights: FloatArray, columns: Int, dx: Float, dy: Float, datum: Float): Float =
    ArchGeom.gridVolume(heights, columns, dx, dy, datum)

/**
 * Signed triangular prism volume; vertices holds three x,y pairs and heights holds three numbers.
 *
 * @param vertices the vertices as x,y pairs in one array
 * @param heights the heights, row by row
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun truncatedPrismVolume(vertices: DoubleArray, heights: DoubleArray): Double =
    ArchGeom.truncatedPrismVolume(vertices, heights)

/**
 * Signed triangular prism volume; vertices holds three x,y pairs and heights holds three numbers. Float form.
 *
 * @param vertices the vertices as x,y pairs in one array
 * @param heights the heights, row by row
 * @return the result
 * @throws ArchGeomException when the library rejects an input
 */
fun truncatedPrismVolume(vertices: FloatArray, heights: FloatArray): Float =
    ArchGeom.truncatedPrismVolume(vertices, heights)

/**
 * winder tread; lengths in one caller unit and angles in radians.
 *
 * @param angle finite angle input
 * @param innerDistance finite innerDistance input
 * @param stairWidth finite stairWidth input
 * @param walklineDistance finite walklineDistance input
 * @return the computed result
 * @throws ArchGeomException for invalid input or result overflow
 */
fun winderTread(angle: Double, innerDistance: Double, stairWidth: Double, walklineDistance: Double): WinderTread =
    ArchGeom.winderTread(angle, innerDistance, stairWidth, walklineDistance)

/**
 * winder tread; lengths in one caller unit and angles in radians.
 *
 * @param angle finite angle input
 * @param innerDistance finite innerDistance input
 * @param stairWidth finite stairWidth input
 * @param walklineDistance finite walklineDistance input
 * @return the computed result
 * @throws ArchGeomException for invalid input or result overflow
 */
fun winderTread(angle: Float, innerDistance: Float, stairWidth: Float, walklineDistance: Float): WinderTread =
    ArchGeom.winderTread(angle, innerDistance, stairWidth, walklineDistance)

/**
 * flight clear height; lengths in one caller unit and angles in radians.
 *
 * @param totalRise finite totalRise input
 * @param totalRun finite totalRun input
 * @param openingStart finite openingStart input
 * @param openingHeight finite openingHeight input
 * @return the computed result
 * @throws ArchGeomException for invalid input or result overflow
 */
fun flightClearHeight(totalRise: Double, totalRun: Double, openingStart: Double, openingHeight: Double): FlightClearance =
    ArchGeom.flightClearHeight(totalRise, totalRun, openingStart, openingHeight)

/**
 * flight clear height; lengths in one caller unit and angles in radians.
 *
 * @param totalRise finite totalRise input
 * @param totalRun finite totalRun input
 * @param openingStart finite openingStart input
 * @param openingHeight finite openingHeight input
 * @return the computed result
 * @throws ArchGeomException for invalid input or result overflow
 */
fun flightClearHeight(totalRise: Float, totalRun: Float, openingStart: Float, openingHeight: Float): FlightClearance =
    ArchGeom.flightClearHeight(totalRise, totalRun, openingStart, openingHeight)

/**
 * winder clear height; lengths in one caller unit and angles in radians.
 *
 * @param turn finite turn input
 * @param winderRise finite winderRise input
 * @param openingAngle finite openingAngle input
 * @param openingHeight finite openingHeight input
 * @return the computed result
 * @throws ArchGeomException for invalid input or result overflow
 */
fun winderClearHeight(turn: Double, winderRise: Double, openingAngle: Double, openingHeight: Double): Double =
    ArchGeom.winderClearHeight(turn, winderRise, openingAngle, openingHeight)

/**
 * winder clear height; lengths in one caller unit and angles in radians.
 *
 * @param turn finite turn input
 * @param winderRise finite winderRise input
 * @param openingAngle finite openingAngle input
 * @param openingHeight finite openingHeight input
 * @return the computed result
 * @throws ArchGeomException for invalid input or result overflow
 */
fun winderClearHeight(turn: Float, winderRise: Float, openingAngle: Float, openingHeight: Float): Float =
    ArchGeom.winderClearHeight(turn, winderRise, openingAngle, openingHeight)

/**
 * headroom opening start; lengths in one caller unit and angles in radians.
 *
 * @param totalRise finite totalRise input
 * @param totalRun finite totalRun input
 * @param openingHeight finite openingHeight input
 * @param minClear finite minClear input
 * @return the computed result
 * @throws ArchGeomException for invalid input or result overflow
 */
fun headroomOpeningStart(totalRise: Double, totalRun: Double, openingHeight: Double, minClear: Double): Double =
    ArchGeom.headroomOpeningStart(totalRise, totalRun, openingHeight, minClear)

/**
 * headroom opening start; lengths in one caller unit and angles in radians.
 *
 * @param totalRise finite totalRise input
 * @param totalRun finite totalRun input
 * @param openingHeight finite openingHeight input
 * @param minClear finite minClear input
 * @return the computed result
 * @throws ArchGeomException for invalid input or result overflow
 */
fun headroomOpeningStart(totalRise: Float, totalRun: Float, openingHeight: Float, minClear: Float): Float =
    ArchGeom.headroomOpeningStart(totalRise, totalRun, openingHeight, minClear)

/**
 * stair landings; lengths in one caller unit and angles in radians.
 *
 * @param totalRise finite totalRise input
 * @param maxRiser finite maxRiser input
 * @param maxFlightRise finite maxFlightRise input
 * @param treadDepth finite treadDepth input
 * @param landingDepth finite landingDepth input
 * @return the computed result
 * @throws ArchGeomException for invalid input or result overflow
 */
fun stairLandings(totalRise: Double, maxRiser: Double, maxFlightRise: Double, treadDepth: Double, landingDepth: Double): LandingLayout =
    ArchGeom.stairLandings(totalRise, maxRiser, maxFlightRise, treadDepth, landingDepth)

/**
 * stair landings; lengths in one caller unit and angles in radians.
 *
 * @param totalRise finite totalRise input
 * @param maxRiser finite maxRiser input
 * @param maxFlightRise finite maxFlightRise input
 * @param treadDepth finite treadDepth input
 * @param landingDepth finite landingDepth input
 * @return the computed result
 * @throws ArchGeomException for invalid input or result overflow
 */
fun stairLandings(totalRise: Float, maxRiser: Float, maxFlightRise: Float, treadDepth: Float, landingDepth: Float): LandingLayout =
    ArchGeom.stairLandings(totalRise, maxRiser, maxFlightRise, treadDepth, landingDepth)

/**
 * rafter cuts; lengths in one caller unit and angles in radians.
 *
 * @param pitchA finite pitchA input
 * @param pitchB finite pitchB input
 * @return the computed result
 * @throws ArchGeomException for invalid input or result overflow
 */
fun rafterCuts(pitchA: Double, pitchB: Double): RafterCuts =
    ArchGeom.rafterCuts(pitchA, pitchB)

/**
 * rafter cuts; lengths in one caller unit and angles in radians.
 *
 * @param pitchA finite pitchA input
 * @param pitchB finite pitchB input
 * @return the computed result
 * @throws ArchGeomException for invalid input or result overflow
 */
fun rafterCuts(pitchA: Float, pitchB: Float): RafterCuts =
    ArchGeom.rafterCuts(pitchA, pitchB)

/**
 * hip roof framing; lengths share one unit, angles are radians.
 *
 * @param length the length input
 * @param width the width input
 * @param pitch the pitch input
 * @param spacing the spacing input
 * @return the computed result
 * @throws ArchGeomException for invalid inputs or result overflow
 */
fun hipRoofFraming(length: Double, width: Double, pitch: Double, spacing: Double): FramingList =
    ArchGeom.hipRoofFraming(length, width, pitch, spacing)

/**
 * overhang fins shade; lengths share one unit, angles are radians.
 *
 * @param overhang the overhang input
 * @param finProjection the finProjection input
 * @param width the width input
 * @param height the height input
 * @param verticalAngle the verticalAngle input
 * @param horizontalAngle the horizontalAngle input
 * @return the computed result
 * @throws ArchGeomException for invalid inputs or result overflow
 */
fun overhangFinsShade(overhang: FiniteOverhang, finProjection: Double, width: Double, height: Double, verticalAngle: Double, horizontalAngle: Double): Double =
    ArchGeom.overhangFinsShade(overhang, finProjection, width, height, verticalAngle, horizontalAngle)

/**
 * window grid shade; lengths share one unit, angles are radians.
 *
 * @param overhang the overhang input
 * @param finProjection the finProjection input
 * @param grid the grid input
 * @param verticalAngle the verticalAngle input
 * @param horizontalAngle the horizontalAngle input
 * @return the computed result
 * @throws ArchGeomException for invalid inputs or result overflow
 */
fun windowGridShade(overhang: FiniteOverhang, finProjection: Double, grid: WindowGrid, verticalAngle: Double, horizontalAngle: Double): WindowGridShade =
    ArchGeom.windowGridShade(overhang, finProjection, grid, verticalAngle, horizontalAngle)

/**
 * hip roof framing; lengths share one unit, angles are radians.
 *
 * @param length the length input
 * @param width the width input
 * @param pitch the pitch input
 * @param spacing the spacing input
 * @return the computed result
 * @throws ArchGeomException for invalid inputs or result overflow
 */
fun hipRoofFraming(length: Float, width: Float, pitch: Float, spacing: Float): FramingList =
    ArchGeom.hipRoofFraming(length, width, pitch, spacing)

/**
 * overhang fins shade; lengths share one unit, angles are radians.
 *
 * @param overhang the overhang input
 * @param finProjection the finProjection input
 * @param width the width input
 * @param height the height input
 * @param verticalAngle the verticalAngle input
 * @param horizontalAngle the horizontalAngle input
 * @return the computed result
 * @throws ArchGeomException for invalid inputs or result overflow
 */
fun overhangFinsShade(overhang: FiniteOverhang, finProjection: Float, width: Float, height: Float, verticalAngle: Float, horizontalAngle: Float): Float =
    ArchGeom.overhangFinsShade(overhang, finProjection, width, height, verticalAngle, horizontalAngle)

/**
 * window grid shade; lengths share one unit, angles are radians.
 *
 * @param overhang the overhang input
 * @param finProjection the finProjection input
 * @param grid the grid input
 * @param verticalAngle the verticalAngle input
 * @param horizontalAngle the horizontalAngle input
 * @return the computed result
 * @throws ArchGeomException for invalid inputs or result overflow
 */
fun windowGridShade(overhang: FiniteOverhang, finProjection: Float, grid: WindowGrid, verticalAngle: Float, horizontalAngle: Float): WindowGridShade =
    ArchGeom.windowGridShade(overhang, finProjection, grid, verticalAngle, horizontalAngle)

/**
 * Triangulates a simple ring into zero-based index triples.
 * Coordinates and distance use one length unit. The miter limit is unitless.
 *
 * @param vertices flat x,y pairs of a finite simple ring
 * @return flat zero-based triangle index triples
 * @throws ArchGeomException when geometry is invalid, disconnected, vanished or self-intersecting
 */
fun polygonTriangulate(vertices: DoubleArray): LongArray =
    ArchGeom.polygonTriangulate(vertices)

/**
 * Keeps the part left of the directed line, including its boundary.
 * Coordinates and distance use one length unit. The miter limit is unitless.
 *
 * @param vertices flat x,y pairs of a finite simple ring
 * @param lineStart two coordinates of the line start
 * @param lineEnd two coordinates of the line end
 * @return flat x,y pairs; an empty array for an empty clip
 * @throws ArchGeomException when geometry is invalid, disconnected, vanished or self-intersecting
 */
fun polygonClipHalfPlane(vertices: DoubleArray, lineStart: DoubleArray, lineEnd: DoubleArray): DoubleArray =
    ArchGeom.polygonClipHalfPlane(vertices, lineStart, lineEnd)

/**
 * Clips a simple ring by a strictly convex ring of either orientation.
 * Coordinates and distance use one length unit. The miter limit is unitless.
 *
 * @param vertices flat x,y pairs of a finite simple ring
 * @param clip flat x,y pairs of the convex clip ring
 * @return flat x,y pairs; an empty array for an empty clip
 * @throws ArchGeomException when geometry is invalid, disconnected, vanished or self-intersecting
 */
fun polygonClipConvex(vertices: DoubleArray, clip: DoubleArray): DoubleArray =
    ArchGeom.polygonClipConvex(vertices, clip)

/**
 * Offsets a simple ring by a signed distance; positive distance grows it.
 * Coordinates and distance use one length unit. The miter limit is unitless.
 *
 * @param vertices flat x,y pairs of a finite simple ring
 * @param distance signed offset distance
 * @param miterLimit positive limit on the mitre ratio
 * @return flat x,y pairs; an empty array for an empty clip
 * @throws ArchGeomException when geometry is invalid, disconnected, vanished or self-intersecting
 */
fun polygonOffset(vertices: DoubleArray, distance: Double, miterLimit: Double): DoubleArray =
    ArchGeom.polygonOffset(vertices, distance, miterLimit)

/**
 * Triangulates a simple ring into zero-based index triples.
 * Coordinates and distance use one length unit. The miter limit is unitless.
 *
 * @param vertices flat x,y pairs of a finite simple ring
 * @return flat zero-based triangle index triples
 * @throws ArchGeomException when geometry is invalid, disconnected, vanished or self-intersecting
 */
fun polygonTriangulate(vertices: FloatArray): LongArray =
    ArchGeom.polygonTriangulate(vertices)

/**
 * Keeps the part left of the directed line, including its boundary.
 * Coordinates and distance use one length unit. The miter limit is unitless.
 *
 * @param vertices flat x,y pairs of a finite simple ring
 * @param lineStart two coordinates of the line start
 * @param lineEnd two coordinates of the line end
 * @return flat x,y pairs; an empty array for an empty clip
 * @throws ArchGeomException when geometry is invalid, disconnected, vanished or self-intersecting
 */
fun polygonClipHalfPlane(vertices: FloatArray, lineStart: FloatArray, lineEnd: FloatArray): FloatArray =
    ArchGeom.polygonClipHalfPlane(vertices, lineStart, lineEnd)

/**
 * Clips a simple ring by a strictly convex ring of either orientation.
 * Coordinates and distance use one length unit. The miter limit is unitless.
 *
 * @param vertices flat x,y pairs of a finite simple ring
 * @param clip flat x,y pairs of the convex clip ring
 * @return flat x,y pairs; an empty array for an empty clip
 * @throws ArchGeomException when geometry is invalid, disconnected, vanished or self-intersecting
 */
fun polygonClipConvex(vertices: FloatArray, clip: FloatArray): FloatArray =
    ArchGeom.polygonClipConvex(vertices, clip)

/**
 * Offsets a simple ring by a signed distance; positive distance grows it.
 * Coordinates and distance use one length unit. The miter limit is unitless.
 *
 * @param vertices flat x,y pairs of a finite simple ring
 * @param distance signed offset distance
 * @param miterLimit positive limit on the mitre ratio
 * @return flat x,y pairs; an empty array for an empty clip
 * @throws ArchGeomException when geometry is invalid, disconnected, vanished or self-intersecting
 */
fun polygonOffset(vertices: FloatArray, distance: Float, miterLimit: Float): FloatArray =
    ArchGeom.polygonOffset(vertices, distance, miterLimit)

/**
 * Pitch angle with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param rise the measured rise
 * @param run the measured run
 * @return the result (angle)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun pitchAngle(rise: Measured, run: Measured): PropagationResult =
    ArchGeom.pitchAngle(rise, run)

/**
 * Pitch angle with uncertainty, on arrays: it calls the C function rm_arch_geom_pitch_angle_propagate.
 *
 * @param values the nominal inputs (rise, run)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (angle)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun pitchAnglePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.pitchAnglePropagate(values, stdDevs, correlation)

/**
 * Pitch from angle with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param angle the measured angle
 * @return the result (pitch)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun pitchFromAngle(angle: Measured): PropagationResult =
    ArchGeom.pitchFromAngle(angle)

/**
 * Pitch from angle with uncertainty, on arrays: it calls the C function rm_arch_geom_pitch_from_angle_propagate.
 *
 * @param values the nominal inputs (angle)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (pitch)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun pitchFromAnglePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.pitchFromAnglePropagate(values, stdDevs, correlation)

/**
 * Slope factor with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param pitch the measured pitch
 * @return the result (slope_factor)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun slopeFactor(pitch: Measured): PropagationResult =
    ArchGeom.slopeFactor(pitch)

/**
 * Slope factor with uncertainty, on arrays: it calls the C function rm_arch_geom_slope_factor_propagate.
 *
 * @param values the nominal inputs (pitch)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (slope_factor)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun slopeFactorPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.slopeFactorPropagate(values, stdDevs, correlation)

/**
 * Rafter length with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param run the measured run
 * @param pitch the measured pitch
 * @return the result (length)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun rafterLength(run: Measured, pitch: Measured): PropagationResult =
    ArchGeom.rafterLength(run, pitch)

/**
 * Rafter length with uncertainty, on arrays: it calls the C function rm_arch_geom_rafter_length_propagate.
 *
 * @param values the nominal inputs (run, pitch)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (length)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun rafterLengthPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.rafterLengthPropagate(values, stdDevs, correlation)

/**
 * Hip or valley with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param rise the measured rise
 * @param pitchA the measured pitch_a
 * @param pitchB the measured pitch_b
 * @return the outputs (plan_length, length, pitch, plan_angle, dihedral)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun hipValley(rise: Measured, pitchA: Measured, pitchB: Measured): PropagationOutputs =
    ArchGeom.hipValley(rise, pitchA, pitchB)

/**
 * Hip or valley with uncertainty, on arrays: it calls the C function rm_arch_geom_hip_valley_propagate.
 *
 * @param values the nominal inputs (rise, pitch_a, pitch_b)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (plan_length, length, pitch, plan_angle, dihedral)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun hipValleyPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.hipValleyPropagate(values, stdDevs, correlation)

/**
 * Hip or valley at a corner with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param rise the measured rise
 * @param pitchA the measured pitch_a
 * @param pitchB the measured pitch_b
 * @param corner the measured corner
 * @return the outputs (plan_length, length, pitch, plan_angle, dihedral)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun hipValleyAtCorner(rise: Measured, pitchA: Measured, pitchB: Measured, corner: Measured): PropagationOutputs =
    ArchGeom.hipValleyAtCorner(rise, pitchA, pitchB, corner)

/**
 * Hip or valley at a corner with uncertainty, on arrays: it calls the C function rm_arch_geom_hip_valley_at_corner_propagate.
 *
 * @param values the nominal inputs (rise, pitch_a, pitch_b, corner)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (plan_length, length, pitch, plan_angle, dihedral)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun hipValleyAtCornerPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.hipValleyAtCornerPropagate(values, stdDevs, correlation)

/**
 * Roof area with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param planArea the measured plan_area
 * @param pitch the measured pitch
 * @return the result (area)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun roofSurfaceArea(planArea: Measured, pitch: Measured): PropagationResult =
    ArchGeom.roofSurfaceArea(planArea, pitch)

/**
 * Roof area with uncertainty, on arrays: it calls the C function rm_arch_geom_roof_surface_area_propagate.
 *
 * @param values the nominal inputs (plan_area, pitch)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (area)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun roofSurfaceAreaPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.roofSurfaceAreaPropagate(values, stdDevs, correlation)

/**
 * Gable area with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param span the measured span
 * @param pitch the measured pitch
 * @return the result (area)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun gableEndArea(span: Measured, pitch: Measured): PropagationResult =
    ArchGeom.gableEndArea(span, pitch)

/**
 * Gable area with uncertainty, on arrays: it calls the C function rm_arch_geom_gable_end_area_propagate.
 *
 * @param values the nominal inputs (span, pitch)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (area)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun gableEndAreaPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.gableEndAreaPropagate(values, stdDevs, correlation)

/**
 * Prismoidal volume with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param a1 the measured a1
 * @param am the measured am
 * @param a2 the measured a2
 * @param length the measured length
 * @return the result (volume)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun prismoidalVolume(a1: Measured, am: Measured, a2: Measured, length: Measured): PropagationResult =
    ArchGeom.prismoidalVolume(a1, am, a2, length)

/**
 * Prismoidal volume with uncertainty, on arrays: it calls the C function rm_arch_geom_prismoidal_volume_propagate.
 *
 * @param values the nominal inputs (a1, am, a2, length)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (volume)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun prismoidalVolumePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.prismoidalVolumePropagate(values, stdDevs, correlation)

/**
 * Average end area volume with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param a1 the measured a1
 * @param a2 the measured a2
 * @param length the measured length
 * @return the result (volume)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun averageEndAreaVolume(a1: Measured, a2: Measured, length: Measured): PropagationResult =
    ArchGeom.averageEndAreaVolume(a1, a2, length)

/**
 * Average end area volume with uncertainty, on arrays: it calls the C function rm_arch_geom_average_end_area_volume_propagate.
 *
 * @param values the nominal inputs (a1, a2, length)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (volume)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun averageEndAreaVolumePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.averageEndAreaVolumePropagate(values, stdDevs, correlation)

/**
 * Frustum volume with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param a1 the measured a1
 * @param a2 the measured a2
 * @param height the measured height
 * @return the result (volume)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun frustumVolume(a1: Measured, a2: Measured, height: Measured): PropagationResult =
    ArchGeom.frustumVolume(a1, a2, height)

/**
 * Frustum volume with uncertainty, on arrays: it calls the C function rm_arch_geom_frustum_volume_propagate.
 *
 * @param values the nominal inputs (a1, a2, height)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (volume)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun frustumVolumePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.frustumVolumePropagate(values, stdDevs, correlation)

/**
 * Cone frustum volume with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param r1 the measured r1
 * @param r2 the measured r2
 * @param height the measured height
 * @return the result (volume)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun coneFrustumVolume(r1: Measured, r2: Measured, height: Measured): PropagationResult =
    ArchGeom.coneFrustumVolume(r1, r2, height)

/**
 * Cone frustum volume with uncertainty, on arrays: it calls the C function rm_arch_geom_cone_frustum_volume_propagate.
 *
 * @param values the nominal inputs (r1, r2, height)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (volume)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun coneFrustumVolumePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.coneFrustumVolumePropagate(values, stdDevs, correlation)

/**
 * Spherical cap volume with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param radius the measured radius
 * @param height the measured height
 * @return the result (volume)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun sphericalCapVolume(radius: Measured, height: Measured): PropagationResult =
    ArchGeom.sphericalCapVolume(radius, height)

/**
 * Spherical cap volume with uncertainty, on arrays: it calls the C function rm_arch_geom_spherical_cap_volume_propagate.
 *
 * @param values the nominal inputs (radius, height)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (volume)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun sphericalCapVolumePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.sphericalCapVolumePropagate(values, stdDevs, correlation)

/**
 * Arc from chord and rise with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param chord the measured chord
 * @param rise the measured rise
 * @return the outputs (radius, angle, chord, rise, arc_length, area)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun arcFromChordRise(chord: Measured, rise: Measured): PropagationOutputs =
    ArchGeom.arcFromChordRise(chord, rise)

/**
 * Arc from chord and rise with uncertainty, on arrays: it calls the C function rm_arch_geom_arc_from_chord_rise_propagate.
 *
 * @param values the nominal inputs (chord, rise)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (radius, angle, chord, rise, arc_length, area)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun arcFromChordRisePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.arcFromChordRisePropagate(values, stdDevs, correlation)

/**
 * Arc from radius and angle with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param radius the measured radius
 * @param angle the measured angle
 * @return the outputs (radius, angle, chord, rise, arc_length, area)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun arcFromRadiusAngle(radius: Measured, angle: Measured): PropagationOutputs =
    ArchGeom.arcFromRadiusAngle(radius, angle)

/**
 * Arc from radius and angle with uncertainty, on arrays: it calls the C function rm_arch_geom_arc_from_radius_angle_propagate.
 *
 * @param values the nominal inputs (radius, angle)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (radius, angle, chord, rise, arc_length, area)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun arcFromRadiusAnglePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.arcFromRadiusAnglePropagate(values, stdDevs, correlation)

/**
 * Stair layout with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param totalRise the measured total_rise
 * @param maxRiser the measured max_riser
 * @param tread the measured tread
 * @return the outputs (risers, riser, treads, total_run, angle, nosing_line, step_sum)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun stairLayout(totalRise: Measured, maxRiser: Measured, tread: Measured): PropagationOutputs =
    ArchGeom.stairLayout(totalRise, maxRiser, tread)

/**
 * Stair layout with uncertainty, on arrays: it calls the C function rm_arch_geom_stair_layout_propagate.
 *
 * @param values the nominal inputs (total_rise, max_riser, tread)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (risers, riser, treads, total_run, angle, nosing_line, step_sum)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun stairLayoutPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.stairLayoutPropagate(values, stdDevs, correlation)

/**
 * Spiral stair layout with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param totalRise the measured total_rise
 * @param maxRiser the measured max_riser
 * @param turn the measured turn
 * @param walklineRadius the measured walkline_radius
 * @return the outputs (risers, riser, treads, tread_angle, walkline_tread, walkline_angle, rise_per_turn)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun spiralStairLayout(totalRise: Measured, maxRiser: Measured, turn: Measured, walklineRadius: Measured): PropagationOutputs =
    ArchGeom.spiralStairLayout(totalRise, maxRiser, turn, walklineRadius)

/**
 * Spiral stair layout with uncertainty, on arrays: it calls the C function rm_arch_geom_spiral_stair_layout_propagate.
 *
 * @param values the nominal inputs (total_rise, max_riser, turn, walkline_radius)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (risers, riser, treads, tread_angle, walkline_tread, walkline_angle, rise_per_turn)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun spiralStairLayoutPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.spiralStairLayoutPropagate(values, stdDevs, correlation)

/**
 * Ramp layout with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param totalRise the measured total_rise
 * @param maxSlope the measured max_slope
 * @param maxRunRise the measured max_run_rise
 * @param landing the measured landing
 * @return the outputs (runs, run_rise, run_length, slope_length, total_length, angle)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun rampLayout(totalRise: Measured, maxSlope: Measured, maxRunRise: Measured, landing: Measured): PropagationOutputs =
    ArchGeom.rampLayout(totalRise, maxSlope, maxRunRise, landing)

/**
 * Ramp layout with uncertainty, on arrays: it calls the C function rm_arch_geom_ramp_layout_propagate.
 *
 * @param values the nominal inputs (total_rise, max_slope, max_run_rise, landing)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (runs, run_rise, run_length, slope_length, total_length, angle)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun rampLayoutPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.rampLayoutPropagate(values, stdDevs, correlation)

/**
 * Curved ramp slopes with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param rise the measured rise
 * @param turn the measured turn
 * @param centreRadius the measured centre_radius
 * @param width the measured width
 * @return the outputs (inner, centre, outer, centre_length)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun curvedRampSlopes(rise: Measured, turn: Measured, centreRadius: Measured, width: Measured): PropagationOutputs =
    ArchGeom.curvedRampSlopes(rise, turn, centreRadius, width)

/**
 * Curved ramp slopes with uncertainty, on arrays: it calls the C function rm_arch_geom_curved_ramp_slopes_propagate.
 *
 * @param values the nominal inputs (rise, turn, centre_radius, width)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (inner, centre, outer, centre_length)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun curvedRampSlopesPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.curvedRampSlopesPropagate(values, stdDevs, correlation)

/**
 * Resultant slope with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param running the measured running
 * @param cross the measured cross
 * @return the result (slope)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun resultantSlope(running: Measured, cross: Measured): PropagationResult =
    ArchGeom.resultantSlope(running, cross)

/**
 * Resultant slope with uncertainty, on arrays: it calls the C function rm_arch_geom_resultant_slope_propagate.
 *
 * @param values the nominal inputs (running, cross)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (slope)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun resultantSlopePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.resultantSlopePropagate(values, stdDevs, correlation)

/**
 * Shadow angles with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param altitude the measured altitude
 * @param azimuth the measured azimuth
 * @param wallAzimuth the measured wall_azimuth
 * @return the outputs (horizontal, vertical, facing)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun shadowAngles(altitude: Measured, azimuth: Measured, wallAzimuth: Measured): PropagationOutputs =
    ArchGeom.shadowAngles(altitude, azimuth, wallAzimuth)

/**
 * Shadow angles with uncertainty, on arrays: it calls the C function rm_arch_geom_shadow_angles_propagate.
 *
 * @param values the nominal inputs (altitude, azimuth, wall_azimuth)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (horizontal, vertical, facing)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun shadowAnglesPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.shadowAnglesPropagate(values, stdDevs, correlation)

/**
 * Overhang shade fraction with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param projection the measured projection
 * @param gap the measured gap
 * @param height the measured height
 * @param verticalAngle the measured vertical_angle
 * @return the result (fraction)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun overhangShade(projection: Measured, gap: Measured, height: Measured, verticalAngle: Measured): PropagationResult =
    ArchGeom.overhangShade(projection, gap, height, verticalAngle)

/**
 * Overhang shade fraction with uncertainty, on arrays: it calls the C function rm_arch_geom_overhang_shade_propagate.
 *
 * @param values the nominal inputs (projection, gap, height, vertical_angle)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (fraction)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun overhangShadePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.overhangShadePropagate(values, stdDevs, correlation)

/**
 * Overhang projection with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param gap the measured gap
 * @param height the measured height
 * @param verticalAngle the measured vertical_angle
 * @param fraction the measured fraction
 * @return the result (projection)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun overhangProjection(gap: Measured, height: Measured, verticalAngle: Measured, fraction: Measured): PropagationResult =
    ArchGeom.overhangProjection(gap, height, verticalAngle, fraction)

/**
 * Overhang projection with uncertainty, on arrays: it calls the C function rm_arch_geom_overhang_projection_propagate.
 *
 * @param values the nominal inputs (gap, height, vertical_angle, fraction)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (projection)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun overhangProjectionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.overhangProjectionPropagate(values, stdDevs, correlation)

/**
 * Fin shade fraction with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param projection the measured projection
 * @param gap the measured gap
 * @param width the measured width
 * @param horizontalAngle the measured horizontal_angle
 * @return the result (fraction)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun finShade(projection: Measured, gap: Measured, width: Measured, horizontalAngle: Measured): PropagationResult =
    ArchGeom.finShade(projection, gap, width, horizontalAngle)

/**
 * Fin shade fraction with uncertainty, on arrays: it calls the C function rm_arch_geom_fin_shade_propagate.
 *
 * @param values the nominal inputs (projection, gap, width, horizontal_angle)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (fraction)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun finShadePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.finShadePropagate(values, stdDevs, correlation)

/**
 * Finite overhang shade with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param overhang the measured plate sizes
 * @param width the measured width
 * @param height the measured height
 * @param verticalAngle the measured vertical_angle
 * @param horizontalAngle the measured horizontal_angle
 * @return the result (fraction)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun finiteOverhangShade(overhang: MeasuredFiniteOverhang, width: Measured, height: Measured, verticalAngle: Measured, horizontalAngle: Measured): PropagationResult =
    ArchGeom.finiteOverhangShade(overhang, width, height, verticalAngle, horizontalAngle)

/**
 * Finite overhang shade with uncertainty, on arrays: it calls the C function rm_arch_geom_finite_overhang_shade_propagate.
 *
 * @param values the nominal inputs (projection, gap, left, right, width, height, vertical_angle, horizontal_angle)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (fraction)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun finiteOverhangShadePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.finiteOverhangShadePropagate(values, stdDevs, correlation)

/**
 * Overhang and fins shade with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param overhang the measured plate sizes
 * @param finProjection the measured fin_projection
 * @param width the measured width
 * @param height the measured height
 * @param verticalAngle the measured vertical_angle
 * @param horizontalAngle the measured horizontal_angle
 * @return the result (fraction)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun overhangFinsShade(overhang: MeasuredFiniteOverhang, finProjection: Measured, width: Measured, height: Measured, verticalAngle: Measured, horizontalAngle: Measured): PropagationResult =
    ArchGeom.overhangFinsShade(overhang, finProjection, width, height, verticalAngle, horizontalAngle)

/**
 * Overhang and fins shade with uncertainty, on arrays: it calls the C function rm_arch_geom_overhang_fins_shade_propagate.
 *
 * @param values the nominal inputs (projection, gap, left, right, fin_projection, width, height, vertical_angle, horizontal_angle)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (fraction)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun overhangFinsShadePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.overhangFinsShadePropagate(values, stdDevs, correlation)

/**
 * Rafter cuts with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param pitchA the measured pitch_a
 * @param pitchB the measured pitch_b
 * @return the outputs (backing_a, backing_b, side_cut_a, side_cut_b)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun rafterCuts(pitchA: Measured, pitchB: Measured): PropagationOutputs =
    ArchGeom.rafterCuts(pitchA, pitchB)

/**
 * Rafter cuts with uncertainty, on arrays: it calls the C function rm_arch_geom_rafter_cuts_propagate.
 *
 * @param values the nominal inputs (pitch_a, pitch_b)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (backing_a, backing_b, side_cut_a, side_cut_b)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun rafterCutsPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.rafterCutsPropagate(values, stdDevs, correlation)

/**
 * Winder tread with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param angle the measured angle
 * @param innerDistance the measured inner_distance
 * @param stairWidth the measured stair_width
 * @param walklineDistance the measured walkline_distance
 * @return the outputs (narrow_width, walkline_width, wide_width, area)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun winderTread(angle: Measured, innerDistance: Measured, stairWidth: Measured, walklineDistance: Measured): PropagationOutputs =
    ArchGeom.winderTread(angle, innerDistance, stairWidth, walklineDistance)

/**
 * Winder tread with uncertainty, on arrays: it calls the C function rm_arch_geom_winder_tread_propagate.
 *
 * @param values the nominal inputs (angle, inner_distance, stair_width, walkline_distance)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (narrow_width, walkline_width, wide_width, area)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun winderTreadPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.winderTreadPropagate(values, stdDevs, correlation)

/**
 * Flight clear height with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param totalRise the measured total_rise
 * @param totalRun the measured total_run
 * @param openingStart the measured opening_start
 * @param openingHeight the measured opening_height
 * @return the outputs (vertical, normal)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun flightClearHeight(totalRise: Measured, totalRun: Measured, openingStart: Measured, openingHeight: Measured): PropagationOutputs =
    ArchGeom.flightClearHeight(totalRise, totalRun, openingStart, openingHeight)

/**
 * Flight clear height with uncertainty, on arrays: it calls the C function rm_arch_geom_flight_clear_height_propagate.
 *
 * @param values the nominal inputs (total_rise, total_run, opening_start, opening_height)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (vertical, normal)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun flightClearHeightPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.flightClearHeightPropagate(values, stdDevs, correlation)

/**
 * Winder clear height with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param turn the measured turn
 * @param winderRise the measured winder_rise
 * @param openingAngle the measured opening_angle
 * @param openingHeight the measured opening_height
 * @return the result (clear_height)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun winderClearHeight(turn: Measured, winderRise: Measured, openingAngle: Measured, openingHeight: Measured): PropagationResult =
    ArchGeom.winderClearHeight(turn, winderRise, openingAngle, openingHeight)

/**
 * Winder clear height with uncertainty, on arrays: it calls the C function rm_arch_geom_winder_clear_height_propagate.
 *
 * @param values the nominal inputs (turn, winder_rise, opening_angle, opening_height)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (clear_height)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun winderClearHeightPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.winderClearHeightPropagate(values, stdDevs, correlation)

/**
 * Headroom opening start with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param totalRise the measured total_rise
 * @param totalRun the measured total_run
 * @param openingHeight the measured opening_height
 * @param minClear the measured min_clear
 * @return the result (opening_start)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun headroomOpeningStart(totalRise: Measured, totalRun: Measured, openingHeight: Measured, minClear: Measured): PropagationResult =
    ArchGeom.headroomOpeningStart(totalRise, totalRun, openingHeight, minClear)

/**
 * Headroom opening start with uncertainty, on arrays: it calls the C function rm_arch_geom_headroom_opening_start_propagate.
 *
 * @param values the nominal inputs (total_rise, total_run, opening_height, min_clear)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (opening_start)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun headroomOpeningStartPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.headroomOpeningStartPropagate(values, stdDevs, correlation)

/**
 * Stair landings with uncertainty: one Measured argument for each plain input, in the plain order.
 * The inputs are independent; use Measured.exact for an exact input. The plain method is unchanged.
 *
 * @param totalRise the measured total_rise
 * @param maxRiser the measured max_riser
 * @param maxFlightRise the measured max_flight_rise
 * @param treadDepth the measured tread_depth
 * @param landingDepth the measured landing_depth
 * @return the outputs (risers, flights, riser, landing_height, total_run)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun stairLandings(totalRise: Measured, maxRiser: Measured, maxFlightRise: Measured, treadDepth: Measured, landingDepth: Measured): PropagationOutputs =
    ArchGeom.stairLandings(totalRise, maxRiser, maxFlightRise, treadDepth, landingDepth)

/**
 * Stair landings with uncertainty, on arrays: it calls the C function rm_arch_geom_stair_landings_propagate.
 *
 * @param values the nominal inputs (total_rise, max_riser, max_flight_rise, tread_depth, landing_depth)
 * @param stdDevs the standard deviations, in the same order
 * @param correlation the correlation matrix, square with one row for each input, or null for independent inputs
 * @return the outputs (risers, flights, riser, landing_height, total_run)
 * @throws ArchGeomException when an input is out of range or the C library cannot give a result
 */
fun stairLandingsPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): PropagationOutputs =
    ArchGeom.stairLandingsPropagate(values, stdDevs, correlation)

/**
 * Rectangular roof geometry, lengths in caller units and pitch as rise/run.
 *
 * @param kind 0 for gable, 1 for hip (requires length at least width)
 * @param length positive length
 * @param width positive width
 * @param pitch positive pitch
 * @param overhang nonnegative overhang
 * @return areas and lengths
 */
fun roofAreas(kind: Int, length: Double, width: Double, pitch: Double, overhang: Double): RoofAreas =
    ArchGeom.roofAreas(kind, length, width, pitch, overhang)

/**
 * Stair design with caller limits, in one length unit.
 *
 * @param totalRise positive total rise
 * @param maxRiser positive largest riser
 * @param tread positive tread
 * @param limits caller limits
 * @param openingHeight positive opening height
 * @param minClear positive clearance no greater than opening height
 * @return layout, checks and optional opening position
 */
fun stairDesign(totalRise: Double, maxRiser: Double, tread: Double, limits: StairLimits, openingHeight: Double, minClear: Double): StairDesign =
    ArchGeom.stairDesign(totalRise, maxRiser, tread, limits, openingHeight, minClear)

/**
 * Rectangular roof geometry, lengths in caller units and pitch as rise/run.
 *
 * @param kind 0 for gable, 1 for hip (requires length at least width)
 * @param length positive length
 * @param width positive width
 * @param pitch positive pitch
 * @param overhang nonnegative overhang
 * @return areas and lengths
 */
fun roofAreas(kind: Int, length: Float, width: Float, pitch: Float, overhang: Float): RoofAreas =
    ArchGeom.roofAreas(kind, length, width, pitch, overhang)

/**
 * Stair design with caller limits, in one length unit.
 *
 * @param totalRise positive total rise
 * @param maxRiser positive largest riser
 * @param tread positive tread
 * @param limits caller limits
 * @param openingHeight positive opening height
 * @param minClear positive clearance no greater than opening height
 * @return layout, checks and optional opening position
 */
fun stairDesign(totalRise: Float, maxRiser: Float, tread: Float, limits: StairLimits, openingHeight: Float, minClear: Float): StairDesign =
    ArchGeom.stairDesign(totalRise, maxRiser, tread, limits, openingHeight, minClear)

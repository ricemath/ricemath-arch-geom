// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.

package com.ricemath.archgeom.kotlin

import com.ricemath.archgeom.ArchGeom

/**
 * Thrown when the C library rejects an input or cannot give a result.
 */
typealias ArchGeomException = com.ricemath.archgeom.ArchGeomException

/**
 * The kind of a failure of the C library.
 */
typealias ErrorKind = com.ricemath.archgeom.ErrorKind

/**
 * A measured value with a standard deviation.
 */
typealias Measured = com.ricemath.archgeom.Measured

/**
 * The outputs of a function with more than one output, each a PropagationResult, in the order of the plain result.
 */
typealias PropagationOutputs = com.ricemath.archgeom.PropagationOutputs

/**
 * The result of a propagation: a value, its standard deviation and its gradient, or no output.
 */
typealias PropagationResult = com.ricemath.archgeom.PropagationResult

/**
 * A warning of a propagation result.
 */
typealias PropagationWarning = com.ricemath.archgeom.PropagationWarning

/**
 * The limits of a stair check, in the unit of the stair.
 */
typealias StairLimits = ArchGeom.StairLimits

/**
 * The sizes of a finite overhang, in the unit of the window.
 */
typealias FiniteOverhang = ArchGeom.FiniteOverhang

/**
 * The hip or valley result. A float call gives the float values widened to double.
 */
typealias HipValleyResult = ArchGeom.HipValleyResult

/**
 * The arc geometry. A float call gives the float values widened to double.
 */
typealias ArcSegment = ArchGeom.ArcSegment

/**
 * A straight stair layout. A float call gives the float values widened to double.
 */
typealias StairLayoutResult = ArchGeom.StairLayoutResult

/**
 * The result of a stair check. A float call gives the float values widened to double.
 */
typealias StairCheckResult = ArchGeom.StairCheckResult

/**
 * A ramp layout. A float call gives the float values widened to double.
 */
typealias RampLayoutResult = ArchGeom.RampLayoutResult

/**
 * The slopes of a curved ramp. A float call gives the float values widened to double.
 */
typealias CurvedRampSlopes = ArchGeom.CurvedRampSlopes

/**
 * The result of a ramp check. A float call gives the float values widened to double.
 */
typealias RampCheckResult = ArchGeom.RampCheckResult

/**
 * The properties of a polygon. A float call gives the float values widened to double.
 */
typealias PolygonProps = ArchGeom.PolygonProps

/**
 * The shadow angles of a wall. A float call gives the float values widened to double.
 */
typealias ShadowAngles = ArchGeom.ShadowAngles

/**
 * A spiral stair layout. A float call gives the float values widened to double.
 */
typealias SpiralStairLayoutResult = ArchGeom.SpiralStairLayoutResult

/**
 * Result fields; counts are whole numbers, angles radians and lengths caller units.
 */
typealias WinderTread = ArchGeom.WinderTread

/**
 * Result fields; counts are whole numbers, angles radians and lengths caller units.
 */
typealias FlightClearance = ArchGeom.FlightClearance

/**
 * Result fields; counts are whole numbers, angles radians and lengths caller units.
 */
typealias LandingLayout = ArchGeom.LandingLayout

/**
 * Result fields; counts are whole numbers, angles radians and lengths caller units.
 */
typealias RafterCuts = ArchGeom.RafterCuts

/**
 * Rafter group; kind 0 common, 1 hip, 2 jack.
 */
typealias RafterGroup = ArchGeom.RafterGroup

/**
 * Framing list.
 */
typealias FramingList = ArchGeom.FramingList

/**
 * Window grid sizes in caller units and whole counts.
 */
typealias WindowGrid = ArchGeom.WindowGrid

/**
 * Shaded window areas in squared caller units.
 */
typealias WindowGridShade = ArchGeom.WindowGridShade

/**
 * The measured sizes of a finite overhang.
 */
typealias MeasuredFiniteOverhang = ArchGeom.MeasuredFiniteOverhang

/**
 * Areas and lengths of a rectangular gable (kind 0) or hip (kind 1) roof.
 */
typealias RoofAreas = ArchGeom.RoofAreas

/**
 * Stair layout, caller limit checks and optional opening position.
 */
typealias StairDesign = ArchGeom.StairDesign

/**
 * Makes a measured value.
 *
 * @param value the value
 * @param stdDev the standard deviation, finite and not negative
 * @return the measured value
 */
fun measured(value: Double, stdDev: Double = 0.0): Measured =
    Measured(value, stdDev)

package com.ricemath.archgeom;

import java.lang.foreign.Arena;

/**
 * Architectural geometry: lengths, areas, volumes and window shade.
 *
 * <p>Each method calls the C library through the Foreign Function and Memory API. Use one length
 * unit; areas use its square and volumes its cube. Angles are in radians. A method with
 * {@code float} arguments calls the float form of the library. An integer literal picks the float
 * form, so write {@code 1.0} to get the double form. The library has no limit of its own: you give
 * every limit. All methods are safe to call from many threads.
 */
public final class ArchGeom {
    private ArchGeom() {
    }

    /**
     * Gives the version of the C library.
     *
     * @return the version text
     */
    public static String libraryVersion() {
        return Native.version();
    }

    /**
     * The limits of a stair check, in the unit of the stair.
     *
     * @param riserMin the least riser
     * @param riserMax the greatest riser
     * @param treadMin the least tread
     * @param treadMax the greatest tread
     * @param stepSumMin the least step sum
     * @param stepSumMax the greatest step sum
     */
    public record StairLimits(double riserMin, double riserMax, double treadMin, double treadMax,
            double stepSumMin, double stepSumMax) {
    }

    /**
     * The sizes of a finite overhang, in the unit of the window.
     *
     * @param projection how far the overhang sticks out
     * @param gap the gap between the window top and the overhang
     * @param left how far the overhang goes past the window on the left
     * @param right how far the overhang goes past the window on the right
     */
    public record FiniteOverhang(double projection, double gap, double left, double right) {
    }

    /**
     * The hip or valley result. A float call gives the float values widened to double.
     *
     * @param planLength the planLength value
     * @param length the length value
     * @param pitch the pitch value
     * @param planAngle the planAngle value
     * @param dihedral the dihedral value
     */
    public record HipValleyResult(double planLength, double length, double pitch, double planAngle, double dihedral) {
        /**
         * Gives the values in the order of the fields: a count as a number, a flag as 0 or 1.
         *
         * @return the values in an array
         */
        public double[] toArray() {
            return new double[] {planLength, length, pitch, planAngle, dihedral};
        }
    }

    /**
     * The arc geometry. A float call gives the float values widened to double.
     *
     * @param radius the radius value
     * @param angle the angle value
     * @param chord the chord value
     * @param rise the rise value
     * @param arcLength the arcLength value
     * @param area the area value
     */
    public record ArcSegment(double radius, double angle, double chord, double rise, double arcLength, double area) {
        /**
         * Gives the values in the order of the fields: a count as a number, a flag as 0 or 1.
         *
         * @return the values in an array
         */
        public double[] toArray() {
            return new double[] {radius, angle, chord, rise, arcLength, area};
        }
    }

    /**
     * A straight stair layout. A float call gives the float values widened to double.
     *
     * @param risers the risers value
     * @param riser the riser value
     * @param treads the treads value
     * @param totalRun the totalRun value
     * @param angle the angle value
     * @param nosingLine the nosingLine value
     * @param stepSum the stepSum value
     */
    public record StairLayoutResult(long risers, double riser, long treads, double totalRun, double angle, double nosingLine, double stepSum) {
        /**
         * Gives the values in the order of the fields: a count as a number, a flag as 0 or 1.
         *
         * @return the values in an array
         */
        public double[] toArray() {
            return new double[] {(double) risers, riser, (double) treads, totalRun, angle, nosingLine, stepSum};
        }
    }

    /**
     * The result of a stair check. A float call gives the float values widened to double.
     *
     * @param riserOk the riserOk value
     * @param treadOk the treadOk value
     * @param stepSumOk the stepSumOk value
     * @param allOk the allOk value
     */
    public record StairCheckResult(boolean riserOk, boolean treadOk, boolean stepSumOk, boolean allOk) {
        /**
         * Gives the values in the order of the fields: a count as a number, a flag as 0 or 1.
         *
         * @return the values in an array
         */
        public double[] toArray() {
            return new double[] {riserOk ? 1.0 : 0.0, treadOk ? 1.0 : 0.0, stepSumOk ? 1.0 : 0.0, allOk ? 1.0 : 0.0};
        }
    }

    /**
     * A ramp layout. A float call gives the float values widened to double.
     *
     * @param runs the runs value
     * @param runRise the runRise value
     * @param runLength the runLength value
     * @param slopeLength the slopeLength value
     * @param totalLength the totalLength value
     * @param angle the angle value
     */
    public record RampLayoutResult(long runs, double runRise, double runLength, double slopeLength, double totalLength, double angle) {
        /**
         * Gives the values in the order of the fields: a count as a number, a flag as 0 or 1.
         *
         * @return the values in an array
         */
        public double[] toArray() {
            return new double[] {(double) runs, runRise, runLength, slopeLength, totalLength, angle};
        }
    }

    /**
     * The slopes of a curved ramp. A float call gives the float values widened to double.
     *
     * @param inner the inner value
     * @param centre the centre value
     * @param outer the outer value
     * @param centreLength the centreLength value
     */
    public record CurvedRampSlopes(double inner, double centre, double outer, double centreLength) {
        /**
         * Gives the values in the order of the fields: a count as a number, a flag as 0 or 1.
         *
         * @return the values in an array
         */
        public double[] toArray() {
            return new double[] {inner, centre, outer, centreLength};
        }
    }

    /**
     * The result of a ramp check. A float call gives the float values widened to double.
     *
     * @param slopeOk the slopeOk value
     * @param riseOk the riseOk value
     * @param allOk the allOk value
     */
    public record RampCheckResult(boolean slopeOk, boolean riseOk, boolean allOk) {
        /**
         * Gives the values in the order of the fields: a count as a number, a flag as 0 or 1.
         *
         * @return the values in an array
         */
        public double[] toArray() {
            return new double[] {slopeOk ? 1.0 : 0.0, riseOk ? 1.0 : 0.0, allOk ? 1.0 : 0.0};
        }
    }

    /**
     * The properties of a polygon. A float call gives the float values widened to double.
     *
     * @param area the area value
     * @param signedArea the signedArea value
     * @param perimeter the perimeter value
     * @param cx the cx value
     * @param cy the cy value
     */
    public record PolygonProps(double area, double signedArea, double perimeter, double cx, double cy) {
        /**
         * Gives the values in the order of the fields: a count as a number, a flag as 0 or 1.
         *
         * @return the values in an array
         */
        public double[] toArray() {
            return new double[] {area, signedArea, perimeter, cx, cy};
        }
    }

    /**
     * The shadow angles of a wall. A float call gives the float values widened to double.
     *
     * @param horizontal the horizontal value
     * @param vertical the vertical value
     * @param facing the facing value
     */
    public record ShadowAngles(double horizontal, double vertical, boolean facing) {
        /**
         * Gives the values in the order of the fields: a count as a number, a flag as 0 or 1.
         *
         * @return the values in an array
         */
        public double[] toArray() {
            return new double[] {horizontal, vertical, facing ? 1.0 : 0.0};
        }
    }

    /**
     * A spiral stair layout. A float call gives the float values widened to double.
     *
     * @param risers the risers value
     * @param riser the riser value
     * @param treads the treads value
     * @param treadAngle the treadAngle value
     * @param walklineTread the walklineTread value
     * @param walklineAngle the walklineAngle value
     * @param risePerTurn the risePerTurn value
     */
    public record SpiralStairLayoutResult(long risers, double riser, long treads, double treadAngle, double walklineTread, double walklineAngle, double risePerTurn) {
        /**
         * Gives the values in the order of the fields: a count as a number, a flag as 0 or 1.
         *
         * @return the values in an array
         */
        public double[] toArray() {
            return new double[] {(double) risers, riser, (double) treads, treadAngle, walklineTread, walklineAngle, risePerTurn};
        }
    }

    /**
     * The angle of a slope, in radians.
     *
     * @param rise the rise input, as on the page of this function
     * @param run the run input, as on the page of this function
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static double pitchAngle(double rise, double run) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rm_archgeom_pitch_angle", false, "d", rise, run)[0];
        }
    }

    /**
     * The angle of a slope, in radians. Float form.
     *
     * @param rise the rise input, as on the page of this function
     * @param run the run input, as on the page of this function
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static float pitchAngle(float rise, float run) {
        try (Arena a = Arena.ofConfined()) {
            return (float) Native.call(a, "rm_archgeom_pitch_angle_f32", true, "d", rise, run)[0];
        }
    }

    /**
     * The pitch from an angle in radians, as rise per unit run.
     *
     * @param angle the angle input, as on the page of this function
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static double pitchFromAngle(double angle) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rm_archgeom_pitch_from_angle", false, "d", angle)[0];
        }
    }

    /**
     * The pitch from an angle in radians, as rise per unit run. Float form.
     *
     * @param angle the angle input, as on the page of this function
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static float pitchFromAngle(float angle) {
        try (Arena a = Arena.ofConfined()) {
            return (float) Native.call(a, "rm_archgeom_pitch_from_angle_f32", true, "d", angle)[0];
        }
    }

    /**
     * The dimensionless slope factor.
     *
     * @param pitch the pitch input, as on the page of this function
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static double slopeFactor(double pitch) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rm_archgeom_slope_factor", false, "d", pitch)[0];
        }
    }

    /**
     * The dimensionless slope factor. Float form.
     *
     * @param pitch the pitch input, as on the page of this function
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static float slopeFactor(float pitch) {
        try (Arena a = Arena.ofConfined()) {
            return (float) Native.call(a, "rm_archgeom_slope_factor_f32", true, "d", pitch)[0];
        }
    }

    /**
     * The rafter length, in length units.
     *
     * @param run the run input, as on the page of this function
     * @param pitch the pitch input, as on the page of this function
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static double rafterLength(double run, double pitch) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rm_archgeom_rafter_length", false, "d", run, pitch)[0];
        }
    }

    /**
     * The rafter length, in length units. Float form.
     *
     * @param run the run input, as on the page of this function
     * @param pitch the pitch input, as on the page of this function
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static float rafterLength(float run, float pitch) {
        try (Arena a = Arena.ofConfined()) {
            return (float) Native.call(a, "rm_archgeom_rafter_length_f32", true, "d", run, pitch)[0];
        }
    }

    /**
     * The hip or valley geometry, in length units and radians.
     *
     * @param rise the rise input, as on the page of this function
     * @param pitchA the pitchA input, as on the page of this function
     * @param pitchB the pitchB input, as on the page of this function
     * @return the result record
     * @throws ArchGeomException when the library rejects an input
     */
    public static HipValleyResult hipValley(double rise, double pitchA, double pitchB) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_hip_valley", false, "ddddd", rise, pitchA, pitchB);
            return new HipValleyResult(v[0], v[1], v[2], v[3], v[4]);
        }
    }

    /**
     * The hip or valley geometry, in length units and radians. Float form.
     *
     * @param rise the rise input, as on the page of this function
     * @param pitchA the pitchA input, as on the page of this function
     * @param pitchB the pitchB input, as on the page of this function
     * @return the result record
     * @throws ArchGeomException when the library rejects an input
     */
    public static HipValleyResult hipValley(float rise, float pitchA, float pitchB) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_hip_valley_f32", true, "ddddd", rise, pitchA, pitchB);
            return new HipValleyResult(v[0], v[1], v[2], v[3], v[4]);
        }
    }

    /**
     * The roof area, in squared length units.
     *
     * @param planArea the planArea input, as on the page of this function
     * @param pitch the pitch input, as on the page of this function
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static double roofSurfaceArea(double planArea, double pitch) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rm_archgeom_roof_surface_area", false, "d", planArea, pitch)[0];
        }
    }

    /**
     * The roof area, in squared length units. Float form.
     *
     * @param planArea the planArea input, as on the page of this function
     * @param pitch the pitch input, as on the page of this function
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static float roofSurfaceArea(float planArea, float pitch) {
        try (Arena a = Arena.ofConfined()) {
            return (float) Native.call(a, "rm_archgeom_roof_surface_area_f32", true, "d", planArea, pitch)[0];
        }
    }

    /**
     * The gable area, in squared length units.
     *
     * @param span the span input, as on the page of this function
     * @param pitch the pitch input, as on the page of this function
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static double gableEndArea(double span, double pitch) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rm_archgeom_gable_end_area", false, "d", span, pitch)[0];
        }
    }

    /**
     * The gable area, in squared length units. Float form.
     *
     * @param span the span input, as on the page of this function
     * @param pitch the pitch input, as on the page of this function
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static float gableEndArea(float span, float pitch) {
        try (Arena a = Arena.ofConfined()) {
            return (float) Native.call(a, "rm_archgeom_gable_end_area_f32", true, "d", span, pitch)[0];
        }
    }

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
    public static double prismoidalVolume(double a1, double am, double a2, double length) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rm_archgeom_prismoidal_volume", false, "d", a1, am, a2, length)[0];
        }
    }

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
    public static float prismoidalVolume(float a1, float am, float a2, float length) {
        try (Arena a = Arena.ofConfined()) {
            return (float) Native.call(a, "rm_archgeom_prismoidal_volume_f32", true, "d", a1, am, a2, length)[0];
        }
    }

    /**
     * The average end area volume, in cubed length units.
     *
     * @param a1 the a1 input, as on the page of this function
     * @param a2 the a2 input, as on the page of this function
     * @param length the length input, as on the page of this function
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static double averageEndAreaVolume(double a1, double a2, double length) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rm_archgeom_average_end_area_volume", false, "d", a1, a2, length)[0];
        }
    }

    /**
     * The average end area volume, in cubed length units. Float form.
     *
     * @param a1 the a1 input, as on the page of this function
     * @param a2 the a2 input, as on the page of this function
     * @param length the length input, as on the page of this function
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static float averageEndAreaVolume(float a1, float a2, float length) {
        try (Arena a = Arena.ofConfined()) {
            return (float) Native.call(a, "rm_archgeom_average_end_area_volume_f32", true, "d", a1, a2, length)[0];
        }
    }

    /**
     * The frustum volume, in cubed length units.
     *
     * @param a1 the a1 input, as on the page of this function
     * @param a2 the a2 input, as on the page of this function
     * @param height the height input, as on the page of this function
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static double frustumVolume(double a1, double a2, double height) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rm_archgeom_frustum_volume", false, "d", a1, a2, height)[0];
        }
    }

    /**
     * The frustum volume, in cubed length units. Float form.
     *
     * @param a1 the a1 input, as on the page of this function
     * @param a2 the a2 input, as on the page of this function
     * @param height the height input, as on the page of this function
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static float frustumVolume(float a1, float a2, float height) {
        try (Arena a = Arena.ofConfined()) {
            return (float) Native.call(a, "rm_archgeom_frustum_volume_f32", true, "d", a1, a2, height)[0];
        }
    }

    /**
     * The cone frustum volume, in cubed length units.
     *
     * @param r1 the r1 input, as on the page of this function
     * @param r2 the r2 input, as on the page of this function
     * @param height the height input, as on the page of this function
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static double coneFrustumVolume(double r1, double r2, double height) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rm_archgeom_cone_frustum_volume", false, "d", r1, r2, height)[0];
        }
    }

    /**
     * The cone frustum volume, in cubed length units. Float form.
     *
     * @param r1 the r1 input, as on the page of this function
     * @param r2 the r2 input, as on the page of this function
     * @param height the height input, as on the page of this function
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static float coneFrustumVolume(float r1, float r2, float height) {
        try (Arena a = Arena.ofConfined()) {
            return (float) Native.call(a, "rm_archgeom_cone_frustum_volume_f32", true, "d", r1, r2, height)[0];
        }
    }

    /**
     * The spherical cap volume, in cubed length units.
     *
     * @param radius the radius input, as on the page of this function
     * @param height the height input, as on the page of this function
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static double sphericalCapVolume(double radius, double height) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rm_archgeom_spherical_cap_volume", false, "d", radius, height)[0];
        }
    }

    /**
     * The spherical cap volume, in cubed length units. Float form.
     *
     * @param radius the radius input, as on the page of this function
     * @param height the height input, as on the page of this function
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static float sphericalCapVolume(float radius, float height) {
        try (Arena a = Arena.ofConfined()) {
            return (float) Native.call(a, "rm_archgeom_spherical_cap_volume_f32", true, "d", radius, height)[0];
        }
    }

    /**
     * The arc geometry, in length units, radians and squared length units.
     *
     * @param chord the chord input, as on the page of this function
     * @param rise the rise input, as on the page of this function
     * @return the result record
     * @throws ArchGeomException when the library rejects an input
     */
    public static ArcSegment arcFromChordRise(double chord, double rise) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_arc_from_chord_rise", false, "dddddd", chord, rise);
            return new ArcSegment(v[0], v[1], v[2], v[3], v[4], v[5]);
        }
    }

    /**
     * The arc geometry, in length units, radians and squared length units. Float form.
     *
     * @param chord the chord input, as on the page of this function
     * @param rise the rise input, as on the page of this function
     * @return the result record
     * @throws ArchGeomException when the library rejects an input
     */
    public static ArcSegment arcFromChordRise(float chord, float rise) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_arc_from_chord_rise_f32", true, "dddddd", chord, rise);
            return new ArcSegment(v[0], v[1], v[2], v[3], v[4], v[5]);
        }
    }

    /**
     * The arc geometry, in length units, radians and squared length units.
     *
     * @param radius the radius input, as on the page of this function
     * @param angle the angle input, as on the page of this function
     * @return the result record
     * @throws ArchGeomException when the library rejects an input
     */
    public static ArcSegment arcFromRadiusAngle(double radius, double angle) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_arc_from_radius_angle", false, "dddddd", radius, angle);
            return new ArcSegment(v[0], v[1], v[2], v[3], v[4], v[5]);
        }
    }

    /**
     * The arc geometry, in length units, radians and squared length units. Float form.
     *
     * @param radius the radius input, as on the page of this function
     * @param angle the angle input, as on the page of this function
     * @return the result record
     * @throws ArchGeomException when the library rejects an input
     */
    public static ArcSegment arcFromRadiusAngle(float radius, float angle) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_arc_from_radius_angle_f32", true, "dddddd", radius, angle);
            return new ArcSegment(v[0], v[1], v[2], v[3], v[4], v[5]);
        }
    }

    /**
     * A straight stair layout, in length units and radians.
     *
     * @param totalRise the totalRise input, as on the page of this function
     * @param maxRiser the maxRiser input, as on the page of this function
     * @param tread the tread input, as on the page of this function
     * @return the result record
     * @throws ArchGeomException when the library rejects an input
     */
    public static StairLayoutResult stairLayout(double totalRise, double maxRiser, double tread) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_stair_layout", false, "ududddd", totalRise, maxRiser, tread);
            return new StairLayoutResult((long) v[0], v[1], (long) v[2], v[3], v[4], v[5], v[6]);
        }
    }

    /**
     * A straight stair layout, in length units and radians. Float form.
     *
     * @param totalRise the totalRise input, as on the page of this function
     * @param maxRiser the maxRiser input, as on the page of this function
     * @param tread the tread input, as on the page of this function
     * @return the result record
     * @throws ArchGeomException when the library rejects an input
     */
    public static StairLayoutResult stairLayout(float totalRise, float maxRiser, float tread) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_stair_layout_f32", true, "ududddd", totalRise, maxRiser, tread);
            return new StairLayoutResult((long) v[0], v[1], (long) v[2], v[3], v[4], v[5], v[6]);
        }
    }

    /**
     * Checks a stair against caller-supplied limits.
     *
     * @param riser the riser input, as on the page of this function
     * @param tread the tread input, as on the page of this function
     * @param limits the limits that you give; the library has no limit of its own
     * @return the result record
     * @throws ArchGeomException when the library rejects an input
     */
    public static StairCheckResult stairCheck(double riser, double tread, StairLimits limits) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_stair_check", false, "iiii", riser, tread, Native.limits(a, limits, false));
            return new StairCheckResult(v[0] != 0.0, v[1] != 0.0, v[2] != 0.0, v[3] != 0.0);
        }
    }

    /**
     * Checks a stair against caller-supplied limits. Float form.
     *
     * @param riser the riser input, as on the page of this function
     * @param tread the tread input, as on the page of this function
     * @param limits the limits that you give; the library has no limit of its own
     * @return the result record
     * @throws ArchGeomException when the library rejects an input
     */
    public static StairCheckResult stairCheck(float riser, float tread, StairLimits limits) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_stair_check_f32", true, "iiii", riser, tread, Native.limits(a, limits, true));
            return new StairCheckResult(v[0] != 0.0, v[1] != 0.0, v[2] != 0.0, v[3] != 0.0);
        }
    }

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
    public static RampLayoutResult rampLayout(double totalRise, double maxSlope, double maxRunRise, double landing) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_ramp_layout", false, "uddddd", totalRise, maxSlope, maxRunRise, landing);
            return new RampLayoutResult((long) v[0], v[1], v[2], v[3], v[4], v[5]);
        }
    }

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
    public static RampLayoutResult rampLayout(float totalRise, float maxSlope, float maxRunRise, float landing) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_ramp_layout_f32", true, "uddddd", totalRise, maxSlope, maxRunRise, landing);
            return new RampLayoutResult((long) v[0], v[1], v[2], v[3], v[4], v[5]);
        }
    }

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
    public static RampCheckResult rampCheck(double rise, double run, double maxSlope, double maxRunRise) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_ramp_check", false, "iii", rise, run, maxSlope, maxRunRise);
            return new RampCheckResult(v[0] != 0.0, v[1] != 0.0, v[2] != 0.0);
        }
    }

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
    public static RampCheckResult rampCheck(float rise, float run, float maxSlope, float maxRunRise) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_ramp_check_f32", true, "iii", rise, run, maxSlope, maxRunRise);
            return new RampCheckResult(v[0] != 0.0, v[1] != 0.0, v[2] != 0.0);
        }
    }

    /**
     * Polygon properties; `vertices` holds `2 * vertices_len` numbers as x,y pairs.
     *
     * @param vertices the vertices as x,y pairs in one array
     * @return the result record
     * @throws ArchGeomException when the library rejects an input
     */
    public static PolygonProps polygonProps(double[] vertices) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_polygon_props", false, "ddddd", Native.reals(a, vertices), Native.pairs(vertices.length));
            return new PolygonProps(v[0], v[1], v[2], v[3], v[4]);
        }
    }

    /**
     * Polygon properties; `vertices` holds `2 * vertices_len` numbers as x,y pairs. Float form.
     *
     * @param vertices the vertices as x,y pairs in one array
     * @return the result record
     * @throws ArchGeomException when the library rejects an input
     */
    public static PolygonProps polygonProps(float[] vertices) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_polygon_props_f32", true, "ddddd", Native.reals(a, vertices), Native.pairs(vertices.length));
            return new PolygonProps(v[0], v[1], v[2], v[3], v[4]);
        }
    }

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
    public static double polygonVolumeUnderPlane(double[] vertices, double z0, double gx, double gy) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rm_archgeom_polygon_volume_under_plane", false, "d", Native.reals(a, vertices), Native.pairs(vertices.length), z0, gx, gy)[0];
        }
    }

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
    public static float polygonVolumeUnderPlane(float[] vertices, float z0, float gx, float gy) {
        try (Arena a = Arena.ofConfined()) {
            return (float) Native.call(a, "rm_archgeom_polygon_volume_under_plane_f32", true, "d", Native.reals(a, vertices), Native.pairs(vertices.length), z0, gx, gy)[0];
        }
    }

    /**
     * Shadow angles in radians relative to the wall normal.
     *
     * @param altitude the altitude input, as on the page of this function
     * @param azimuth the azimuth input, as on the page of this function
     * @param wallAzimuth the wallAzimuth input, as on the page of this function
     * @return the result record
     * @throws ArchGeomException when the library rejects an input
     */
    public static ShadowAngles shadowAngles(double altitude, double azimuth, double wallAzimuth) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_shadow_angles", false, "ddi", altitude, azimuth, wallAzimuth);
            return new ShadowAngles(v[0], v[1], v[2] != 0.0);
        }
    }

    /**
     * Shadow angles in radians relative to the wall normal. Float form.
     *
     * @param altitude the altitude input, as on the page of this function
     * @param azimuth the azimuth input, as on the page of this function
     * @param wallAzimuth the wallAzimuth input, as on the page of this function
     * @return the result record
     * @throws ArchGeomException when the library rejects an input
     */
    public static ShadowAngles shadowAngles(float altitude, float azimuth, float wallAzimuth) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_shadow_angles_f32", true, "ddi", altitude, azimuth, wallAzimuth);
            return new ShadowAngles(v[0], v[1], v[2] != 0.0);
        }
    }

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
    public static double overhangShade(double projection, double gap, double height, double verticalAngle) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rm_archgeom_overhang_shade", false, "d", projection, gap, height, verticalAngle)[0];
        }
    }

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
    public static float overhangShade(float projection, float gap, float height, float verticalAngle) {
        try (Arena a = Arena.ofConfined()) {
            return (float) Native.call(a, "rm_archgeom_overhang_shade_f32", true, "d", projection, gap, height, verticalAngle)[0];
        }
    }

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
    public static double overhangProjection(double gap, double height, double verticalAngle, double fraction) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rm_archgeom_overhang_projection", false, "d", gap, height, verticalAngle, fraction)[0];
        }
    }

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
    public static float overhangProjection(float gap, float height, float verticalAngle, float fraction) {
        try (Arena a = Arena.ofConfined()) {
            return (float) Native.call(a, "rm_archgeom_overhang_projection_f32", true, "d", gap, height, verticalAngle, fraction)[0];
        }
    }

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
    public static double finShade(double projection, double gap, double width, double horizontalAngle) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rm_archgeom_fin_shade", false, "d", projection, gap, width, horizontalAngle)[0];
        }
    }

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
    public static float finShade(float projection, float gap, float width, float horizontalAngle) {
        try (Arena a = Arena.ofConfined()) {
            return (float) Native.call(a, "rm_archgeom_fin_shade_f32", true, "d", projection, gap, width, horizontalAngle)[0];
        }
    }

    /**
     * Polygon properties of an outer ring minus holes; `outer` holds `2 * outer_len` numbers, `holes` holds `hole_count` ring pointers and `hole_lens` their vertex counts, at most 64 holes.
     *
     * @param outer the outer ring as x,y pairs in one array
     * @param holes the hole rings, each as x,y pairs in one array (at most 64 holes)
     * @return the result record
     * @throws ArchGeomException when the library rejects an input
     */
    public static PolygonProps polygonWithHolesProps(double[] outer, double[][] holes) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_polygon_with_holes_props", false, "ddddd", Native.reals(a, outer), Native.pairs(outer.length), Native.holePointers(a, holes), Native.holeLengths(a, holes), (long) holes.length);
            return new PolygonProps(v[0], v[1], v[2], v[3], v[4]);
        }
    }

    /**
     * Polygon properties of an outer ring minus holes; `outer` holds `2 * outer_len` numbers, `holes` holds `hole_count` ring pointers and `hole_lens` their vertex counts, at most 64 holes. Float form.
     *
     * @param outer the outer ring as x,y pairs in one array
     * @param holes the hole rings, each as x,y pairs in one array (at most 64 holes)
     * @return the result record
     * @throws ArchGeomException when the library rejects an input
     */
    public static PolygonProps polygonWithHolesProps(float[] outer, float[][] holes) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_polygon_with_holes_props_f32", true, "ddddd", Native.reals(a, outer), Native.pairs(outer.length), Native.holePointers(a, holes), Native.holeLengths(a, holes), (long) holes.length);
            return new PolygonProps(v[0], v[1], v[2], v[3], v[4]);
        }
    }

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
    public static CurvedRampSlopes curvedRampSlopes(double rise, double turn, double centreRadius, double width) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_curved_ramp_slopes", false, "dddd", rise, turn, centreRadius, width);
            return new CurvedRampSlopes(v[0], v[1], v[2], v[3]);
        }
    }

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
    public static CurvedRampSlopes curvedRampSlopes(float rise, float turn, float centreRadius, float width) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_curved_ramp_slopes_f32", true, "dddd", rise, turn, centreRadius, width);
            return new CurvedRampSlopes(v[0], v[1], v[2], v[3]);
        }
    }

    /**
     * The resultant of perpendicular running and cross slopes.
     *
     * @param running the running input, as on the page of this function
     * @param cross the cross input, as on the page of this function
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static double resultantSlope(double running, double cross) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rm_archgeom_resultant_slope", false, "d", running, cross)[0];
        }
    }

    /**
     * The resultant of perpendicular running and cross slopes. Float form.
     *
     * @param running the running input, as on the page of this function
     * @param cross the cross input, as on the page of this function
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static float resultantSlope(float running, float cross) {
        try (Arena a = Arena.ofConfined()) {
            return (float) Native.call(a, "rm_archgeom_resultant_slope_f32", true, "d", running, cross)[0];
        }
    }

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
    public static HipValleyResult hipValleyAtCorner(double rise, double pitchA, double pitchB, double corner) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_hip_valley_at_corner", false, "ddddd", rise, pitchA, pitchB, corner);
            return new HipValleyResult(v[0], v[1], v[2], v[3], v[4]);
        }
    }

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
    public static HipValleyResult hipValleyAtCorner(float rise, float pitchA, float pitchB, float corner) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_hip_valley_at_corner_f32", true, "ddddd", rise, pitchA, pitchB, corner);
            return new HipValleyResult(v[0], v[1], v[2], v[3], v[4]);
        }
    }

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
    public static double finiteOverhangShade(FiniteOverhang overhang, double width, double height, double verticalAngle, double horizontalAngle) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rm_archgeom_finite_overhang_shade", false, "d", Native.overhang(a, overhang, false), width, height, verticalAngle, horizontalAngle)[0];
        }
    }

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
    public static float finiteOverhangShade(FiniteOverhang overhang, float width, float height, float verticalAngle, float horizontalAngle) {
        try (Arena a = Arena.ofConfined()) {
            return (float) Native.call(a, "rm_archgeom_finite_overhang_shade_f32", true, "d", Native.overhang(a, overhang, true), width, height, verticalAngle, horizontalAngle)[0];
        }
    }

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
    public static SpiralStairLayoutResult spiralStairLayout(double totalRise, double maxRiser, double turn, double walklineRadius) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_spiral_stair_layout", false, "ududddd", totalRise, maxRiser, turn, walklineRadius);
            return new SpiralStairLayoutResult((long) v[0], v[1], (long) v[2], v[3], v[4], v[5], v[6]);
        }
    }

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
    public static SpiralStairLayoutResult spiralStairLayout(float totalRise, float maxRiser, float turn, float walklineRadius) {
        try (Arena a = Arena.ofConfined()) {
            double[] v = Native.call(a, "rm_archgeom_spiral_stair_layout_f32", true, "ududddd", totalRise, maxRiser, turn, walklineRadius);
            return new SpiralStairLayoutResult((long) v[0], v[1], (long) v[2], v[3], v[4], v[5], v[6]);
        }
    }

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
    public static double gridVolume(double[] heights, int columns, double dx, double dy, double datum) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rm_archgeom_grid_volume", false, "d", Native.reals(a, heights), (long) heights.length, Native.count(columns), dx, dy, datum)[0];
        }
    }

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
    public static float gridVolume(float[] heights, int columns, float dx, float dy, float datum) {
        try (Arena a = Arena.ofConfined()) {
            return (float) Native.call(a, "rm_archgeom_grid_volume_f32", true, "d", Native.reals(a, heights), (long) heights.length, Native.count(columns), dx, dy, datum)[0];
        }
    }

    /**
     * Signed triangular prism volume; vertices holds three x,y pairs and heights holds three numbers.
     *
     * @param vertices the vertices as x,y pairs in one array
     * @param heights the heights, row by row
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static double truncatedPrismVolume(double[] vertices, double[] heights) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rm_archgeom_truncated_prism_volume", false, "d", Native.reals(a, Native.exactly(vertices, 6, "vertices")), Native.reals(a, Native.exactly(heights, 3, "heights")))[0];
        }
    }

    /**
     * Signed triangular prism volume; vertices holds three x,y pairs and heights holds three numbers. Float form.
     *
     * @param vertices the vertices as x,y pairs in one array
     * @param heights the heights, row by row
     * @return the result
     * @throws ArchGeomException when the library rejects an input
     */
    public static float truncatedPrismVolume(float[] vertices, float[] heights) {
        try (Arena a = Arena.ofConfined()) {
            return (float) Native.call(a, "rm_archgeom_truncated_prism_volume_f32", true, "d", Native.reals(a, Native.exactly(vertices, 6, "vertices")), Native.reals(a, Native.exactly(heights, 3, "heights")))[0];
        }
    }

    /** Result fields; counts are whole numbers, angles radians and lengths caller units.
     * @param narrowWidth the narrowWidth value
     * @param walklineWidth the walklineWidth value
     * @param wideWidth the wideWidth value
     * @param area the area value
     */
    public record WinderTread(double narrowWidth, double walklineWidth, double wideWidth, double area) {
        /** Values in reference field order.
         * @return copied values
         */
        public double[] toArray() { return new double[] {narrowWidth, walklineWidth, wideWidth, area}; }
    }
    /** winder tread; lengths in one caller unit and angles in radians.
     * @param angle finite angle input
     * @param innerDistance finite innerDistance input
     * @param stairWidth finite stairWidth input
     * @param walklineDistance finite walklineDistance input
     * @return the computed result
     * @throws ArchGeomException for invalid input or result overflow
     */
    public static WinderTread winderTread(double angle, double innerDistance, double stairWidth, double walklineDistance) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = Native.call(arena, "rm_archgeom_winder_tread", false, "dddd", angle, innerDistance, stairWidth, walklineDistance);
            return new WinderTread(v[0], v[1], v[2], v[3]);
        }
    }
    /** winder tread; lengths in one caller unit and angles in radians.
     * @param angle finite angle input
     * @param innerDistance finite innerDistance input
     * @param stairWidth finite stairWidth input
     * @param walklineDistance finite walklineDistance input
     * @return the computed result
     * @throws ArchGeomException for invalid input or result overflow
     */
    public static WinderTread winderTread(float angle, float innerDistance, float stairWidth, float walklineDistance) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = Native.call(arena, "rm_archgeom_winder_tread_f32", true, "dddd", angle, innerDistance, stairWidth, walklineDistance);
            return new WinderTread(v[0], v[1], v[2], v[3]);
        }
    }
    /** Result fields; counts are whole numbers, angles radians and lengths caller units.
     * @param vertical the vertical value
     * @param normal the normal value
     */
    public record FlightClearance(double vertical, double normal) {
        /** Values in reference field order.
         * @return copied values
         */
        public double[] toArray() { return new double[] {vertical, normal}; }
    }
    /** flight clear height; lengths in one caller unit and angles in radians.
     * @param totalRise finite totalRise input
     * @param totalRun finite totalRun input
     * @param openingStart finite openingStart input
     * @param openingHeight finite openingHeight input
     * @return the computed result
     * @throws ArchGeomException for invalid input or result overflow
     */
    public static FlightClearance flightClearHeight(double totalRise, double totalRun, double openingStart, double openingHeight) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = Native.call(arena, "rm_archgeom_flight_clear_height", false, "dd", totalRise, totalRun, openingStart, openingHeight);
            return new FlightClearance(v[0], v[1]);
        }
    }
    /** flight clear height; lengths in one caller unit and angles in radians.
     * @param totalRise finite totalRise input
     * @param totalRun finite totalRun input
     * @param openingStart finite openingStart input
     * @param openingHeight finite openingHeight input
     * @return the computed result
     * @throws ArchGeomException for invalid input or result overflow
     */
    public static FlightClearance flightClearHeight(float totalRise, float totalRun, float openingStart, float openingHeight) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = Native.call(arena, "rm_archgeom_flight_clear_height_f32", true, "dd", totalRise, totalRun, openingStart, openingHeight);
            return new FlightClearance(v[0], v[1]);
        }
    }
    /** winder clear height; lengths in one caller unit and angles in radians.
     * @param turn finite turn input
     * @param winderRise finite winderRise input
     * @param openingAngle finite openingAngle input
     * @param openingHeight finite openingHeight input
     * @return the computed result
     * @throws ArchGeomException for invalid input or result overflow
     */
    public static double winderClearHeight(double turn, double winderRise, double openingAngle, double openingHeight) {
        try (Arena arena = Arena.ofConfined()) {
            return Native.call(arena, "rm_archgeom_winder_clear_height", false, "d", turn, winderRise, openingAngle, openingHeight)[0];
        }
    }
    /** winder clear height; lengths in one caller unit and angles in radians.
     * @param turn finite turn input
     * @param winderRise finite winderRise input
     * @param openingAngle finite openingAngle input
     * @param openingHeight finite openingHeight input
     * @return the computed result
     * @throws ArchGeomException for invalid input or result overflow
     */
    public static float winderClearHeight(float turn, float winderRise, float openingAngle, float openingHeight) {
        try (Arena arena = Arena.ofConfined()) {
            return (float) Native.call(arena, "rm_archgeom_winder_clear_height_f32", true, "d", turn, winderRise, openingAngle, openingHeight)[0];
        }
    }
    /** headroom opening start; lengths in one caller unit and angles in radians.
     * @param totalRise finite totalRise input
     * @param totalRun finite totalRun input
     * @param openingHeight finite openingHeight input
     * @param minClear finite minClear input
     * @return the computed result
     * @throws ArchGeomException for invalid input or result overflow
     */
    public static double headroomOpeningStart(double totalRise, double totalRun, double openingHeight, double minClear) {
        try (Arena arena = Arena.ofConfined()) {
            return Native.call(arena, "rm_archgeom_headroom_opening_start", false, "d", totalRise, totalRun, openingHeight, minClear)[0];
        }
    }
    /** headroom opening start; lengths in one caller unit and angles in radians.
     * @param totalRise finite totalRise input
     * @param totalRun finite totalRun input
     * @param openingHeight finite openingHeight input
     * @param minClear finite minClear input
     * @return the computed result
     * @throws ArchGeomException for invalid input or result overflow
     */
    public static float headroomOpeningStart(float totalRise, float totalRun, float openingHeight, float minClear) {
        try (Arena arena = Arena.ofConfined()) {
            return (float) Native.call(arena, "rm_archgeom_headroom_opening_start_f32", true, "d", totalRise, totalRun, openingHeight, minClear)[0];
        }
    }
    /** Result fields; counts are whole numbers, angles radians and lengths caller units.
     * @param risers the risers value
     * @param flights the flights value
     * @param landings the landings value
     * @param risersLongest the risersLongest value
     * @param risersShortest the risersShortest value
     * @param riser the riser value
     * @param landingHeight the landingHeight value
     * @param totalRun the totalRun value
     */
    public record LandingLayout(long risers, long flights, long landings, long risersLongest, long risersShortest, double riser, double landingHeight, double totalRun) {
        /** Values in reference field order.
         * @return copied values
         */
        public double[] toArray() { return new double[] {risers, flights, landings, risersLongest, risersShortest, riser, landingHeight, totalRun}; }
    }
    /** stair landings; lengths in one caller unit and angles in radians.
     * @param totalRise finite totalRise input
     * @param maxRiser finite maxRiser input
     * @param maxFlightRise finite maxFlightRise input
     * @param treadDepth finite treadDepth input
     * @param landingDepth finite landingDepth input
     * @return the computed result
     * @throws ArchGeomException for invalid input or result overflow
     */
    public static LandingLayout stairLandings(double totalRise, double maxRiser, double maxFlightRise, double treadDepth, double landingDepth) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = Native.call(arena, "rm_archgeom_stair_landings", false, "uuuuuddd", totalRise, maxRiser, maxFlightRise, treadDepth, landingDepth);
            return new LandingLayout((long) v[0], (long) v[1], (long) v[2], (long) v[3], (long) v[4], v[5], v[6], v[7]);
        }
    }
    /** stair landings; lengths in one caller unit and angles in radians.
     * @param totalRise finite totalRise input
     * @param maxRiser finite maxRiser input
     * @param maxFlightRise finite maxFlightRise input
     * @param treadDepth finite treadDepth input
     * @param landingDepth finite landingDepth input
     * @return the computed result
     * @throws ArchGeomException for invalid input or result overflow
     */
    public static LandingLayout stairLandings(float totalRise, float maxRiser, float maxFlightRise, float treadDepth, float landingDepth) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = Native.call(arena, "rm_archgeom_stair_landings_f32", true, "uuuuuddd", totalRise, maxRiser, maxFlightRise, treadDepth, landingDepth);
            return new LandingLayout((long) v[0], (long) v[1], (long) v[2], (long) v[3], (long) v[4], v[5], v[6], v[7]);
        }
    }
    /** Result fields; counts are whole numbers, angles radians and lengths caller units.
     * @param backingA the backingA value
     * @param backingB the backingB value
     * @param sideCutA the sideCutA value
     * @param sideCutB the sideCutB value
     */
    public record RafterCuts(double backingA, double backingB, double sideCutA, double sideCutB) {
        /** Values in reference field order.
         * @return copied values
         */
        public double[] toArray() { return new double[] {backingA, backingB, sideCutA, sideCutB}; }
    }
    /** rafter cuts; lengths in one caller unit and angles in radians.
     * @param pitchA finite pitchA input
     * @param pitchB finite pitchB input
     * @return the computed result
     * @throws ArchGeomException for invalid input or result overflow
     */
    public static RafterCuts rafterCuts(double pitchA, double pitchB) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = Native.call(arena, "rm_archgeom_rafter_cuts", false, "dddd", pitchA, pitchB);
            return new RafterCuts(v[0], v[1], v[2], v[3]);
        }
    }
    /** rafter cuts; lengths in one caller unit and angles in radians.
     * @param pitchA finite pitchA input
     * @param pitchB finite pitchB input
     * @return the computed result
     * @throws ArchGeomException for invalid input or result overflow
     */
    public static RafterCuts rafterCuts(float pitchA, float pitchB) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = Native.call(arena, "rm_archgeom_rafter_cuts_f32", true, "dddd", pitchA, pitchB);
            return new RafterCuts(v[0], v[1], v[2], v[3]);
        }
    }
    /** Rafter group; kind 0 common, 1 hip, 2 jack.
     * @param kind group kind
     * @param count rafter count
     * @param length rafter length in caller units
     */
    public record RafterGroup(long kind, long count, double length) { }
    /** Framing list.
     * @param groups groups in common, hip, jack order
     */
    public record FramingList(java.util.List<RafterGroup> groups) {
        /** Reference field order.
         * @return copied triples
         */
        public double[] toArray() {
            double[] values = new double[groups.size()*3];
            for (int i=0; i<groups.size(); i++) {
                RafterGroup g = groups.get(i);
                values[3*i]=g.kind(); values[3*i+1]=g.count(); values[3*i+2]=g.length();
            }
            return values;
        }
    }
    /** Window grid sizes in caller units and whole counts.
     * @param windowWidth window width
     * @param windowHeight window height
     * @param spacingX horizontal gap
     * @param spacingY vertical gap
     * @param columns column count
     * @param rows row count
     */
    public record WindowGrid(double windowWidth, double windowHeight, double spacingX, double spacingY,
            int columns, int rows) { }
    /** Shaded window areas in squared caller units.
     * @param cells copied row-major cell areas
     * @param total sum of areas
     */
    public record WindowGridShade(double[] cells, double total) {
        /** Reference field order.
         * @return copied cell areas and total
         */
        public double[] toArray() {
            double[] values = java.util.Arrays.copyOf(cells, cells.length+1);
            values[cells.length] = total;
            return values;
        }
    }
    /** hip roof framing; lengths share one unit, angles are radians.
     * @param length the length input
     * @param width the width input
     * @param pitch the pitch input
     * @param spacing the spacing input
     * @return the computed result
     * @throws ArchGeomException for invalid inputs or result overflow
     */
    public static FramingList hipRoofFraming(double length, double width, double pitch, double spacing) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = Native.buffer(arena, "rm_archgeom_hip_roof_framing", false, true, 1024, length, width, pitch, spacing);
            java.util.List<RafterGroup> groups = new java.util.ArrayList<>();
            for (int i=0; i<v.length; i+=3) { groups.add(new RafterGroup((long)v[i], (long)v[i+1], v[i+2])); }
            return new FramingList(java.util.List.copyOf(groups));
        }
    }
    /** overhang fins shade; lengths share one unit, angles are radians.
     * @param overhang the overhang input
     * @param finProjection the finProjection input
     * @param width the width input
     * @param height the height input
     * @param verticalAngle the verticalAngle input
     * @param horizontalAngle the horizontalAngle input
     * @return the computed result
     * @throws ArchGeomException for invalid inputs or result overflow
     */
    public static double overhangFinsShade(FiniteOverhang overhang, double finProjection, double width, double height, double verticalAngle, double horizontalAngle) {
        try (Arena arena = Arena.ofConfined()) {
            return Native.call(arena, "rm_archgeom_overhang_fins_shade", false, "d", Native.overhang(arena, overhang, false), finProjection, width, height, verticalAngle, horizontalAngle)[0];
        }
    }
    /** window grid shade; lengths share one unit, angles are radians.
     * @param overhang the overhang input
     * @param finProjection the finProjection input
     * @param grid the grid input
     * @param verticalAngle the verticalAngle input
     * @param horizontalAngle the horizontalAngle input
     * @return the computed result
     * @throws ArchGeomException for invalid inputs or result overflow
     */
    public static WindowGridShade windowGridShade(FiniteOverhang overhang, double finProjection, WindowGrid grid, double verticalAngle, double horizontalAngle) {
        try (Arena arena = Arena.ofConfined()) {
            long count = Integer.toUnsignedLong(grid.columns()) * Integer.toUnsignedLong(grid.rows());
            if (count >= 16777216L) { throw new IllegalArgumentException("grid is too large"); }
            double[] v = Native.buffer(arena, "rm_archgeom_window_grid_shade", false, false, count, Native.overhang(arena, overhang, false), finProjection, Native.grid(arena, grid, false), verticalAngle, horizontalAngle);
            return new WindowGridShade(java.util.Arrays.copyOf(v, v.length-1), v[v.length-1]);
        }
    }
    /** hip roof framing; lengths share one unit, angles are radians.
     * @param length the length input
     * @param width the width input
     * @param pitch the pitch input
     * @param spacing the spacing input
     * @return the computed result
     * @throws ArchGeomException for invalid inputs or result overflow
     */
    public static FramingList hipRoofFraming(float length, float width, float pitch, float spacing) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = Native.buffer(arena, "rm_archgeom_hip_roof_framing_f32", true, true, 1024, length, width, pitch, spacing);
            java.util.List<RafterGroup> groups = new java.util.ArrayList<>();
            for (int i=0; i<v.length; i+=3) { groups.add(new RafterGroup((long)v[i], (long)v[i+1], v[i+2])); }
            return new FramingList(java.util.List.copyOf(groups));
        }
    }
    /** overhang fins shade; lengths share one unit, angles are radians.
     * @param overhang the overhang input
     * @param finProjection the finProjection input
     * @param width the width input
     * @param height the height input
     * @param verticalAngle the verticalAngle input
     * @param horizontalAngle the horizontalAngle input
     * @return the computed result
     * @throws ArchGeomException for invalid inputs or result overflow
     */
    public static float overhangFinsShade(FiniteOverhang overhang, float finProjection, float width, float height, float verticalAngle, float horizontalAngle) {
        try (Arena arena = Arena.ofConfined()) {
            return (float) Native.call(arena, "rm_archgeom_overhang_fins_shade_f32", true, "d", Native.overhang(arena, overhang, true), finProjection, width, height, verticalAngle, horizontalAngle)[0];
        }
    }
    /** window grid shade; lengths share one unit, angles are radians.
     * @param overhang the overhang input
     * @param finProjection the finProjection input
     * @param grid the grid input
     * @param verticalAngle the verticalAngle input
     * @param horizontalAngle the horizontalAngle input
     * @return the computed result
     * @throws ArchGeomException for invalid inputs or result overflow
     */
    public static WindowGridShade windowGridShade(FiniteOverhang overhang, float finProjection, WindowGrid grid, float verticalAngle, float horizontalAngle) {
        try (Arena arena = Arena.ofConfined()) {
            long count = Integer.toUnsignedLong(grid.columns()) * Integer.toUnsignedLong(grid.rows());
            if (count >= 16777216L) { throw new IllegalArgumentException("grid is too large"); }
            double[] v = Native.buffer(arena, "rm_archgeom_window_grid_shade_f32", true, false, count, Native.overhang(arena, overhang, true), finProjection, Native.grid(arena, grid, true), verticalAngle, horizontalAngle);
            return new WindowGridShade(java.util.Arrays.copyOf(v, v.length-1), v[v.length-1]);
        }
    }
    /**
     * Triangulates a simple ring into zero-based index triples.
     * Coordinates and distance use one length unit. The miter limit is unitless.
     * @param vertices flat x,y pairs of a finite simple ring
     * @return flat zero-based triangle index triples
     * @throws ArchGeomException when geometry is invalid, disconnected, vanished or self-intersecting
     */
    public static long[] polygonTriangulate(double[] vertices) {
        try (Arena arena = Arena.ofConfined()) {
            double[] values = Native.polygon(arena, "polygon_triangulate", false, vertices);
            long[] result = new long[values.length];
            for (int i = 0; i < values.length; i++) { result[i] = (long) values[i]; }
            return result;
        }
    }

    /**
     * Keeps the part left of the directed line, including its boundary.
     * Coordinates and distance use one length unit. The miter limit is unitless.
     * @param vertices flat x,y pairs of a finite simple ring
     * @param lineStart two coordinates of the line start
     * @param lineEnd two coordinates of the line end
     * @return flat x,y pairs; an empty array for an empty clip
     * @throws ArchGeomException when geometry is invalid, disconnected, vanished or self-intersecting
     */
    public static double[] polygonClipHalfPlane(double[] vertices, double[] lineStart, double[] lineEnd) {
        try (Arena arena = Arena.ofConfined()) {
            double[] values = Native.polygon(arena, "polygon_clip_half_plane", false, vertices, lineStart, lineEnd);
            return values;
        }
    }

    /**
     * Clips a simple ring by a strictly convex ring of either orientation.
     * Coordinates and distance use one length unit. The miter limit is unitless.
     * @param vertices flat x,y pairs of a finite simple ring
     * @param clip flat x,y pairs of the convex clip ring
     * @return flat x,y pairs; an empty array for an empty clip
     * @throws ArchGeomException when geometry is invalid, disconnected, vanished or self-intersecting
     */
    public static double[] polygonClipConvex(double[] vertices, double[] clip) {
        try (Arena arena = Arena.ofConfined()) {
            double[] values = Native.polygon(arena, "polygon_clip_convex", false, vertices, clip);
            return values;
        }
    }

    /**
     * Offsets a simple ring by a signed distance; positive distance grows it.
     * Coordinates and distance use one length unit. The miter limit is unitless.
     * @param vertices flat x,y pairs of a finite simple ring
     * @param distance signed offset distance
     * @param miterLimit positive limit on the mitre ratio
     * @return flat x,y pairs; an empty array for an empty clip
     * @throws ArchGeomException when geometry is invalid, disconnected, vanished or self-intersecting
     */
    public static double[] polygonOffset(double[] vertices, double distance, double miterLimit) {
        try (Arena arena = Arena.ofConfined()) {
            double[] values = Native.polygon(arena, "polygon_offset", false, vertices, distance, miterLimit);
            return values;
        }
    }

    /**
     * Triangulates a simple ring into zero-based index triples.
     * Coordinates and distance use one length unit. The miter limit is unitless.
     * @param vertices flat x,y pairs of a finite simple ring
     * @return flat zero-based triangle index triples
     * @throws ArchGeomException when geometry is invalid, disconnected, vanished or self-intersecting
     */
    public static long[] polygonTriangulate(float[] vertices) {
        try (Arena arena = Arena.ofConfined()) {
            double[] values = Native.polygon(arena, "polygon_triangulate", true, vertices);
            long[] result = new long[values.length];
            for (int i = 0; i < values.length; i++) { result[i] = (long) values[i]; }
            return result;
        }
    }

    /**
     * Keeps the part left of the directed line, including its boundary.
     * Coordinates and distance use one length unit. The miter limit is unitless.
     * @param vertices flat x,y pairs of a finite simple ring
     * @param lineStart two coordinates of the line start
     * @param lineEnd two coordinates of the line end
     * @return flat x,y pairs; an empty array for an empty clip
     * @throws ArchGeomException when geometry is invalid, disconnected, vanished or self-intersecting
     */
    public static float[] polygonClipHalfPlane(float[] vertices, float[] lineStart, float[] lineEnd) {
        try (Arena arena = Arena.ofConfined()) {
            double[] values = Native.polygon(arena, "polygon_clip_half_plane", true, vertices, lineStart, lineEnd);
            float[] result = new float[values.length];
            for (int i = 0; i < values.length; i++) { result[i] = (float) values[i]; }
            return result;
        }
    }

    /**
     * Clips a simple ring by a strictly convex ring of either orientation.
     * Coordinates and distance use one length unit. The miter limit is unitless.
     * @param vertices flat x,y pairs of a finite simple ring
     * @param clip flat x,y pairs of the convex clip ring
     * @return flat x,y pairs; an empty array for an empty clip
     * @throws ArchGeomException when geometry is invalid, disconnected, vanished or self-intersecting
     */
    public static float[] polygonClipConvex(float[] vertices, float[] clip) {
        try (Arena arena = Arena.ofConfined()) {
            double[] values = Native.polygon(arena, "polygon_clip_convex", true, vertices, clip);
            float[] result = new float[values.length];
            for (int i = 0; i < values.length; i++) { result[i] = (float) values[i]; }
            return result;
        }
    }

    /**
     * Offsets a simple ring by a signed distance; positive distance grows it.
     * Coordinates and distance use one length unit. The miter limit is unitless.
     * @param vertices flat x,y pairs of a finite simple ring
     * @param distance signed offset distance
     * @param miterLimit positive limit on the mitre ratio
     * @return flat x,y pairs; an empty array for an empty clip
     * @throws ArchGeomException when geometry is invalid, disconnected, vanished or self-intersecting
     */
    public static float[] polygonOffset(float[] vertices, float distance, float miterLimit) {
        try (Arena arena = Arena.ofConfined()) {
            double[] values = Native.polygon(arena, "polygon_offset", true, vertices, distance, miterLimit);
            float[] result = new float[values.length];
            for (int i = 0; i < values.length; i++) { result[i] = (float) values[i]; }
            return result;
        }
    }

}

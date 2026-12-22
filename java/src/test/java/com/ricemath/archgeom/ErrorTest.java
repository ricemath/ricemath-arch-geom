package com.ricemath.archgeom;

/** Checks errors, the page example and the functions that the case files do not cover. */
public final class ErrorTest {
    private ErrorTest() {
    }

    private static boolean throwsIllegal(Runnable call) {
        try {
            call.run();
            return false;
        } catch (IllegalArgumentException e) {
            return true;
        }
    }

    private static void returnsOrFailsCleanly(String name, Runnable call) {
        try {
            call.run();
        } catch (ArchGeomException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT || e.kind() == ErrorKind.NOT_FINITE,
                    name + " failed with " + e.kind());
        }
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        Check.near(ArchGeom.rafterLength(4.0, 0.75), 5.0, 1e-12, "page example");
        try {
            ArchGeom.rafterLength(4.0, -1.0);
            Check.that(false, "a negative pitch must throw");
        } catch (ArchGeomException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
            Check.that(e.field().equals("pitch"), "field " + e.field());
            Check.that(e.argument() == 1, "argument " + e.argument());
            Check.that(!e.reason().isEmpty(), "reason");
        }
        try {
            ArchGeom.pitchAngle(Double.NaN, 1.0);
            Check.that(false, "NaN must throw");
        } catch (ArchGeomException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT, "NaN kind " + e.kind());
        }
        Check.near(ArchGeom.rafterLength(4.0, 0.75), 5.0, 1e-12, "call after an error");
        Check.that(!ArchGeom.libraryVersion().isEmpty(), "version");
        Check.that(throwsIllegal(() -> ArchGeom.polygonProps(new double[] {0, 0, 1})), "odd vertex array");
        Check.that(throwsIllegal(() -> ArchGeom.truncatedPrismVolume(new double[] {0}, new double[] {1})),
                "prism size");

        double[] outer = {0, 0, 4, 0, 4, 4, 0, 4};
        double[][] holes = {{1, 1, 3, 1, 3, 3, 1, 3}};
        Check.near(ArchGeom.polygonWithHolesProps(outer, holes).area(), 12.0, 1e-9, "area with a hole");
        float[] outerF = {0, 0, 4, 0, 4, 4, 0, 4};
        float[][] holesF = {{1, 1, 3, 1, 3, 3, 1, 3}};
        Check.near(ArchGeom.polygonWithHolesProps(outerF, holesF).area(), 12.0, 1e-4, "float area with a hole");
        double[] tri = {0, 0, 1, 0, 0, 1};
        Check.near(Math.abs(ArchGeom.truncatedPrismVolume(tri, new double[] {2, 2, 2})), 1.0, 1e-9, "prism");
        Check.near(ArchGeom.resultantSlope(0.03, 0.04), ArchGeom.resultantSlope(0.03f, 0.04f), 1e-6,
                "slope forms");
        Check.near(ArchGeom.gridVolume(new double[] {1, 1, 1, 1}, 2, 1.0, 1.0, 0.0),
                ArchGeom.gridVolume(new float[] {1, 1, 1, 1}, 2, 1.0f, 1.0f, 0.0f), 1e-6, "grid forms");
        ArchGeom.StairLimits limits = new ArchGeom.StairLimits(120, 185, 255, 330, 560, 680);
        Check.that(ArchGeom.stairCheck(175.0, 280.0, limits).allOk(), "stair check");
        ArchGeom.FiniteOverhang overhang = new ArchGeom.FiniteOverhang(0.5, 0.1, 0.2, 0.2);
        Check.near(ArchGeom.finiteOverhangShade(overhang, 1.0, 1.5, 0.8, 0.3),
                ArchGeom.finiteOverhangShade(overhang, 1.0f, 1.5f, 0.8f, 0.3f), 1e-5, "overhang forms");
        Check.near(ArchGeom.hipValleyAtCorner(1.0, 0.5, 0.5, 1.5707963267948966).length(),
                ArchGeom.hipValleyAtCorner(1.0f, 0.5f, 0.5f, 1.5707964f).length(), 1e-5, "corner forms");
        returnsOrFailsCleanly("spiral", () -> ArchGeom.spiralStairLayout(2800.0, 190.0, 6.283185307179586, 600.0));
        returnsOrFailsCleanly("curved", () -> ArchGeom.curvedRampSlopes(0.5, 1.5, 3.0, 1.2));
        Check.finish("ErrorTest");
    }
}

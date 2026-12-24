package com.ricemath.archgeom;

/** Checks that plain double and float calls compile without a cast, stay unambiguous and keep their bits. */
public final class PlainCompatTest {
    private PlainCompatTest() {
    }

    /**
     * Runs the check.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        double d = ArchGeom.pitchAngle(3.0, 12.0);
        float f = ArchGeom.pitchAngle(3.0f, 12.0f);
        Check.that(Math.abs(d - Math.atan2(3.0, 12.0)) < 1e-15, "double plain value");
        Check.that(Math.abs(f - (float) Math.atan2(3.0, 12.0)) < 1e-6f, "float plain value");
        PropagationResult exact = ArchGeom.pitchAngle(Measured.exact(3.0), Measured.exact(12.0));
        Check.that(Double.doubleToRawLongBits(exact.value()) == Double.doubleToRawLongBits(d),
                "uncertain value bits equal the plain bits");
        Check.that(exact.stdDev() == 0.0, "exact inputs give a zero standard deviation");
    }
}

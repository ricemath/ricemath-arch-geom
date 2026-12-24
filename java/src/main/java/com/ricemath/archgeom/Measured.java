package com.ricemath.archgeom;

/**
 * A measured value with a standard deviation.
 *
 * @param value the value
 * @param stdDev the standard deviation, finite and not negative
 */
public record Measured(double value, double stdDev) {
    /** Checks the standard deviation. */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw ArchGeomException.of(ErrorKind.INVALID_STD_DEV, "std_dev",
                    "the standard deviation must be finite and not negative", stdDev);
        }
    }

    /**
     * Makes an exact value, with a standard deviation of zero.
     *
     * @param value the value
     * @return the exact measured value
     */
    public static Measured exact(double value) {
        return new Measured(value, 0.0);
    }
}

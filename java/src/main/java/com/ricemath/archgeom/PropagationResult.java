package com.ricemath.archgeom;

import java.util.Arrays;
import java.util.List;

/** The result of a propagation: a value, its standard deviation and its gradient, or no output. */
public final class PropagationResult {
    private static final System.Logger LOG = System.getLogger("com.ricemath.archgeom");

    private final boolean available;
    private final double value;
    private final double stdDev;
    private final double[] gradient;
    private final String reason;
    private final List<PropagationWarning> warnings;

    private PropagationResult(boolean available, double value, double stdDev, double[] gradient,
            String reason, List<PropagationWarning> warnings) {
        this.available = available;
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        this.reason = reason;
        this.warnings = List.copyOf(warnings);
    }

    private static PropagationResult logged(PropagationResult result, System.Logger logger) {
        if (!result.warnings.isEmpty()) {
            logger.log(System.Logger.Level.WARNING, result.toString());
        }
        return result;
    }

    /**
     * Makes an available result. One WARNING is logged when there are warnings.
     *
     * @param value the value
     * @param stdDev the standard deviation
     * @param gradient the gradient, copied
     * @param warnings the warnings
     * @return the result
     */
    public static PropagationResult available(double value, double stdDev, double[] gradient,
            List<PropagationWarning> warnings) {
        return available(value, stdDev, gradient, warnings, LOG);
    }

    static PropagationResult available(double value, double stdDev, double[] gradient,
            List<PropagationWarning> warnings, System.Logger logger) {
        return logged(new PropagationResult(true, value, stdDev, gradient.clone(), "", warnings), logger);
    }

    /**
     * Makes a result with no output. One WARNING is logged when there are warnings.
     *
     * @param reason why the output is not available
     * @param warnings the warnings
     * @return the result
     */
    public static PropagationResult unavailable(String reason, List<PropagationWarning> warnings) {
        return unavailable(reason, warnings, LOG);
    }

    static PropagationResult unavailable(String reason, List<PropagationWarning> warnings,
            System.Logger logger) {
        return logged(new PropagationResult(false, Double.NaN, Double.NaN, new double[0], reason, warnings),
                logger);
    }

    /**
     * Tells whether the output is available.
     *
     * @return true when value, standard deviation and gradient can be read
     */
    public boolean isAvailable() {
        return available;
    }

    private void require(String field) {
        if (!available) {
            throw ArchGeomException.of(ErrorKind.OUTPUT_UNAVAILABLE, field, reason, Double.NaN);
        }
    }

    /**
     * Gives the value.
     *
     * @return the value
     * @throws ArchGeomException when the output is not available
     */
    public double value() {
        require("value");
        return value;
    }

    /**
     * Gives the standard deviation.
     *
     * @return the standard deviation
     * @throws ArchGeomException when the output is not available
     */
    public double stdDev() {
        require("std_dev");
        return stdDev;
    }

    /**
     * Gives the gradient.
     *
     * @return a copy of the gradient
     * @throws ArchGeomException when the output is not available
     */
    public double[] gradient() {
        require("gradient");
        return gradient.clone();
    }

    /**
     * Gives the warnings.
     *
     * @return the warnings, empty when there are none
     */
    public List<PropagationWarning> warnings() {
        return warnings;
    }

    @Override
    public String toString() {
        String body = available
                ? "value=" + value + ", stdDev=" + stdDev + ", gradient=" + Arrays.toString(gradient)
                : "unavailable: " + reason;
        return "PropagationResult[" + body + (warnings.isEmpty() ? "" : ", warnings=" + warnings) + "]";
    }
}

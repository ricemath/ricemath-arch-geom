package com.ricemath.archgeom;

/**
 * A warning of a propagation result.
 *
 * @param kind the warning kind, for example near_limit
 * @param input the name of the input that the warning concerns
 */
public record PropagationWarning(String kind, String input) {
    @Override
    public String toString() {
        return kind + " (" + input + ")";
    }
}

package com.ricemath.archgeom;

import java.util.List;

/** The outputs of a function with more than one output, each a PropagationResult, in the order of the plain result. */
public final class PropagationOutputs {
    private final List<String> names;
    private final List<PropagationResult> results;

    PropagationOutputs(List<String> names, List<PropagationResult> results) {
        this.names = List.copyOf(names);
        this.results = List.copyOf(results);
    }

    /**
     * Gives the output names, as the C library names them.
     *
     * @return the names, in order
     */
    public List<String> names() {
        return names;
    }

    /**
     * Gives the number of outputs.
     *
     * @return the count
     */
    public int size() {
        return results.size();
    }

    /**
     * Gives an output by place.
     *
     * @param index the zero-based place
     * @return the output
     */
    public PropagationResult get(int index) {
        return results.get(index);
    }

    /**
     * Gives an output by name.
     *
     * @param name the output name, for example plan_length
     * @return the output
     * @throws IllegalArgumentException when there is no such output
     */
    public PropagationResult get(String name) {
        int index = names.indexOf(name);
        if (index < 0) {
            throw new IllegalArgumentException("no output named " + name + "; the outputs are " + names);
        }
        return results.get(index);
    }

    @Override
    public String toString() {
        StringBuilder text = new StringBuilder("PropagationOutputs[");
        for (int i = 0; i < results.size(); i++) {
            text.append(i == 0 ? "" : ", ").append(names.get(i)).append('=').append(results.get(i));
        }
        return text.append(']').toString();
    }
}

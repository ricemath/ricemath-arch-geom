package com.ricemath.archgeom;

import java.util.OptionalDouble;
import java.util.OptionalLong;

/** Thrown when the C library rejects an input or cannot give a result. */
public final class ArchGeomException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    private static final int EXPECTED = 1;
    private static final int FOUND = 2;
    private static final int INDEX = 4;
    private static final int EXPECTED_VALUE = 8;
    private static final int FOUND_VALUE = 16;

    /** The category reported by the C library. */
    private final ErrorKind kind;
    /** The zero-based C argument, or -1 when none applies. */
    private final int argument;
    /** Flags indicating which optional detail fields are present. */
    private final int set;
    /** The expected count, when present. */
    private final long expected;
    /** The observed count, when present. */
    private final long found;
    /** The failing element index, when present. */
    private final long index;
    /** The expected numeric value, when present. */
    private final double expectedValue;
    /** The observed numeric value, when present. */
    private final double foundValue;
    /** The core input or struct field name. */
    private final String field;
    /** The explanation supplied by the core library. */
    private final String reason;

    ArchGeomException(ErrorKind kind, String kindName, int argument, int set, long expected,
            long found, long index, double expectedValue, double foundValue, String field,
            String reason) {
        super(kindName + ": " + field + " (argument " + argument + "): " + reason);
        this.kind = kind;
        this.argument = argument;
        this.set = set;
        this.expected = expected;
        this.found = found;
        this.index = index;
        this.expectedValue = expectedValue;
        this.foundValue = foundValue;
        this.field = field;
        this.reason = reason;
    }

    static ArchGeomException of(ErrorKind kind, String field, String reason, double found) {
        boolean has = !Double.isNaN(found);
        return new ArchGeomException(kind, kind.name(), -1, has ? FOUND_VALUE : 0, 0, 0, 0, 0.0,
                has ? found : 0.0, field, reason);
    }

    /**
     * Gives the kind of the failure.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Gives the place of the C argument that caused the failure.
     *
     * @return the zero-based place, or -1 when no argument applies
     */
    public int argument() {
        return argument;
    }

    /**
     * Gives the name of the input that caused the failure, as the core library names it.
     *
     * @return the name, or an empty text
     */
    public String field() {
        return field;
    }

    /**
     * Gives the reason of the failure.
     *
     * @return the reason text
     */
    public String reason() {
        return reason;
    }

    /**
     * Gives the expected count, when the library reports one.
     *
     * @return the count, or empty
     */
    public OptionalLong expected() {
        return (set & EXPECTED) != 0 ? OptionalLong.of(expected) : OptionalLong.empty();
    }

    /**
     * Gives the count that was found, when the library reports one.
     *
     * @return the count, or empty
     */
    public OptionalLong found() {
        return (set & FOUND) != 0 ? OptionalLong.of(found) : OptionalLong.empty();
    }

    /**
     * Gives the index of the bad item, when the library reports one.
     *
     * @return the index, or empty
     */
    public OptionalLong index() {
        return (set & INDEX) != 0 ? OptionalLong.of(index) : OptionalLong.empty();
    }

    /**
     * Gives the expected value, when the library reports one.
     *
     * @return the value, or empty
     */
    public OptionalDouble expectedValue() {
        return (set & EXPECTED_VALUE) != 0 ? OptionalDouble.of(expectedValue) : OptionalDouble.empty();
    }

    /**
     * Gives the value that was found, when the library reports one.
     *
     * @return the value, or empty
     */
    public OptionalDouble foundValue() {
        return (set & FOUND_VALUE) != 0 ? OptionalDouble.of(foundValue) : OptionalDouble.empty();
    }
}

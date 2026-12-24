package com.ricemath.archgeom;

/** The kind of a failure of the C library. */
public enum ErrorKind {
    /** An input is outside its range or is not a number. */
    INVALID_INPUT(1),
    /** The result is not a finite number. */
    NOT_FINITE(2),
    /** The library got a null pointer. */
    NULL_POINTER(3),
    /** The library caught an internal panic. */
    PANIC(4),
    /** The library gave an error that this binding does not know. */
    UNKNOWN_ERROR(5),
    /** A standard deviation is negative or not finite. */
    INVALID_STD_DEV(6),
    /** The correlation matrix is not symmetric, has no unit diagonal, is out of range or is not positive semidefinite. */
    INVALID_CORRELATION(7),
    /** No output of a propagation result is usable, or an unavailable output is read. */
    OUTPUT_UNAVAILABLE(8);

    private final int kind;

    ErrorKind(int kind) {
        this.kind = kind;
    }

    static ErrorKind of(int kind) {
        for (ErrorKind value : values()) {
            if (value.kind == kind) {
                return value;
            }
        }
        return UNKNOWN_ERROR;
    }
}

package com.ricemath.spectralest;

/** The error of a library call. It carries the error kind and the detail of the C library. */
public final class SpectralEstException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The kind of an error. */
    public enum Kind {
        /** An argument is not valid. */
        INVALID_INPUT,
        /** An array has a wrong length. */
        LENGTH,
        /** A number or a size does not fit. */
        OVERFLOW,
        /** A required array is missing. */
        NULL_POINTER,
        /** An internal error of the library. */
        INTERNAL,
        /** The native library cannot be loaded or called. */
        LIBRARY
    }

    /** The error kind. */
    private final Kind kind;
    /** The name of the argument. */
    private final String argument;
    /** The reason text. */
    private final String reason;

    /**
     * Makes an error.
     *
     * @param kind the error kind
     * @param argument the name of the argument, or an empty text
     * @param reason the rule that the call broke
     */
    public SpectralEstException(Kind kind, String argument, String reason) {
        super(kind + (argument.isEmpty() ? "" : " (" + argument + ")") + ": " + reason);
        this.kind = kind;
        this.argument = argument;
        this.reason = reason;
    }

    /**
     * Gives the error kind.
     *
     * @return the kind
     */
    public Kind kind() {
        return kind;
    }

    /**
     * Gives the name of the argument that caused the error.
     *
     * @return the argument name, or an empty text
     */
    public String argument() {
        return argument;
    }

    /**
     * Gives the rule that the call broke.
     *
     * @return the reason
     */
    public String reason() {
        return reason;
    }
}

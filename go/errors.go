package spectralest

import (
	"errors"
	"strconv"
)

// Sentinels for errors.Is. Each one matches the error type of the same name.
var (
	// ErrInvalidInput matches InvalidInputError (Rust Error::InvalidInput).
	ErrInvalidInput = errors.New("invalid input")
	// ErrLength matches LengthError (Rust Error::Length).
	ErrLength = errors.New("wrong length")
	// ErrOverflow matches OverflowError (Rust Error::Overflow).
	ErrOverflow = errors.New("overflow")
	// ErrWrite matches WriteError (Rust Error::Write).
	ErrWrite = errors.New("write error")
)

// InvalidInputError means an argument breaks an input rule.
type InvalidInputError struct {
	Name   string
	Reason string
}

// Error gives the text of the Rust Display.
func (e *InvalidInputError) Error() string { return e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// LengthError means a slice has the wrong length.
type LengthError struct {
	Name     string
	Expected int
	Found    int
}

// Error gives the text of the Rust Display.
func (e *LengthError) Error() string {
	return e.Name + ": length " + strconv.Itoa(e.Found) + ", expected " + strconv.Itoa(e.Expected)
}

// Is reports whether target is ErrLength.
func (e *LengthError) Is(target error) bool { return target == ErrLength }

// OverflowError means a result does not fit in its type.
type OverflowError struct {
	Function string
}

// Error gives the text of the Rust Display.
func (e *OverflowError) Error() string { return e.Function + ": the value does not fit" }

// Is reports whether target is ErrOverflow.
func (e *OverflowError) Is(target error) bool { return target == ErrOverflow }

// WriteError means the writer that the caller gave reported an error.
type WriteError struct{}

// Error gives the text of the Rust Display.
func (e *WriteError) Error() string { return "the writer reported an error" }

// Is reports whether target is ErrWrite.
func (e *WriteError) Is(target error) bool { return target == ErrWrite }

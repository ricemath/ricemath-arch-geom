package archgeom

import "errors"

// ErrInvalidInput identifies an argument outside its domain.
var ErrInvalidInput = errors.New("invalid input")

// ErrNotFinite identifies a result that is not finite in its type.
var ErrNotFinite = errors.New("the result is not finite in the type")

// InvalidInputError describes an invalid argument.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is matches the invalid-input sentinel.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NotFiniteError reports a result that is not finite in its type.
type NotFiniteError struct{}

func (e *NotFiniteError) Error() string { return "the result is not finite in the type" }

// Is matches the nonfinite-result sentinel.
func (e *NotFiniteError) Is(target error) bool { return target == ErrNotFinite }

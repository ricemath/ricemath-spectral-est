package spectralest

// This file ports src/uncertainty.rs: the uncertainty of a complex output, and
// the step from there to amplitude and phase.

// ComplexVariance holds the variances of the two parts of a complex value and
// their covariance (Rust ComplexVariance). The zero value is no uncertainty.
type ComplexVariance[T Float] struct {
	Re         T // the variance of the real part
	Im         T // the variance of the imaginary part
	Covariance T // the covariance of the real and the imaginary part
}

// Polar holds an amplitude and a phase with their standard uncertainties
// (Rust Polar).
type Polar[T Float] struct {
	Amplitude       T // the absolute value
	AmplitudeStdDev T // the standard uncertainty of Amplitude
	Phase           T // the angle in radians, from -pi to pi
	PhaseStdDev     T // the standard uncertainty of Phase in radians
}

// polarRoot gives the square root of v, or zero when v is not above zero.
func polarRoot[T Float](v T) T {
	if v > 0 {
		return sqrt(v)
	}
	return 0
}

// NewPolar turns a complex value and its variances into an amplitude and a
// phase, each with a standard uncertainty, by the first derivative (Rust
// polar).
//
// With a = |value|, c = Re/a and s = Im/a: the amplitude is a, its variance is
// c^2 Re + s^2 Im + 2 c s Covariance, the phase is atan2(Im, Re) in radians
// and its standard uncertainty is sqrt(s^2 Re + c^2 Im - 2 c s Covariance)/a.
// The amplitude has the unit of value; the phase is in radians.
//
// Errors: InvalidInputError naming value when it is not finite; naming
// variance when a variance is negative or a value is not finite; naming value
// when it is zero within its uncertainty: its squared amplitude is not above
// the largest variance in any direction, so the phase has no meaning.
func NewPolar[T Float](value Complex[T], variance ComplexVariance[T]) (Polar[T], error) {
	re, im, covariance := variance.Re, variance.Im, variance.Covariance
	if !isFinite(value.Re) || !isFinite(value.Im) {
		return Polar[T]{}, invalid("value", "must be finite")
	}
	ok := func(v T) bool { return isFinite(v) && v >= 0 }
	if !ok(re) || !ok(im) || !isFinite(covariance) {
		return Polar[T]{}, invalid("variance", "must be finite and not negative")
	}
	half := fromF64[T](0.5)
	largest := T((re+im)*half) + hypot(T((re-im)*half), covariance)
	amplitude := hypot(value.Re, value.Im)
	if T(amplitude*amplitude) <= largest {
		return Polar[T]{}, invalid("value", "is zero within its uncertainty")
	}
	cos, sin := value.Re/amplitude, value.Im/amplitude
	cross := cos * sin * covariance * fromF64[T](2)
	along := T(cos*cos*re) + T(sin*sin*im) + cross
	across := T(sin*sin*re) + T(cos*cos*im) - cross
	return Polar[T]{
		Amplitude:       amplitude,
		AmplitudeStdDev: polarRoot(along),
		Phase:           atan2(value.Im, value.Re),
		PhaseStdDev:     polarRoot(across) / amplitude,
	}, nil
}

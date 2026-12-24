package spectralest

// Complex is a complex number: two floats, the real part first. It ports
// Complex of src/complex.rs.
type Complex[T Float] struct {
	Re T // the real part
	Im T // the imaginary part
}

// NewComplex gives the number re + i im (Rust Complex::new).
func NewComplex[T Float](re, im T) Complex[T] { return Complex[T]{Re: re, Im: im} }

// Add gives a + b: (a.Re + b.Re, a.Im + b.Im). It cannot fail.
func (a Complex[T]) Add(b Complex[T]) Complex[T] {
	return NewComplex(a.Re+b.Re, a.Im+b.Im)
}

// Sub gives a - b: (a.Re - b.Re, a.Im - b.Im). It cannot fail.
func (a Complex[T]) Sub(b Complex[T]) Complex[T] {
	return NewComplex(a.Re-b.Re, a.Im-b.Im)
}

// Mul gives a * b: (a.Re*b.Re - a.Im*b.Im, a.Re*b.Im + a.Im*b.Re). Each
// product is rounded before the sum or difference. It cannot fail.
func (a Complex[T]) Mul(b Complex[T]) Complex[T] {
	return NewComplex(
		T(a.Re*b.Re)-T(a.Im*b.Im),
		T(a.Re*b.Im)+T(a.Im*b.Re),
	)
}

package spectralest

// This file ports the Float trait of src/float.rs. The Rust code calls libm
// for every elementary function. The Go standard library gives these results:
//
//   - round and sqrt are exact (sqrt is correctly rounded). For float32 the
//     computation in float64, then the conversion, gives the same bits as
//     roundf and sqrtf.
//   - cos, ln, exp, sinCos, atan2 and hypot are other algorithms than libm.
//     For float32 they are computed in float64 and rounded once. For float64
//     the results can differ from libm in the last bits. Every result agrees
//     with the Rust within the tolerances of the fixtures.

import "math"

// is32 reports whether T is a 32-bit float type. A float32 cannot hold 2^24+1.
func is32[T Float]() bool {
	odd := float64(1<<24 + 1)
	return T(odd) == T(odd-1)
}

// epsilon gives the machine epsilon of T: 2^-23 for float32, 2^-52 for float64.
func epsilon[T Float]() T {
	exponent := -52
	if is32[T]() {
		exponent = -23
	}
	return fromF64[T](math.Ldexp(1, exponent))
}

// fromF64 gives the value of T nearest to v (round to nearest, ties to even).
func fromF64[T Float](v float64) T { return T(v) }

// toF64 gives the value as float64 (exact).
func toF64[T Float](x T) float64 { return float64(x) }

// isFinite reports whether x is neither infinite nor NaN.
func isFinite[T Float](x T) bool {
	v := float64(x)
	return !math.IsNaN(v) && !math.IsInf(v, 0)
}

// round gives the nearest integer, a tie away from 0.
func round[T Float](x T) T { return T(math.Round(float64(x))) }

// sqrt gives the square root.
func sqrt[T Float](x T) T { return T(math.Sqrt(float64(x))) }

// cos gives the cosine of an angle in radians.
func cos[T Float](x T) T { return T(math.Cos(float64(x))) }

// ln gives the natural logarithm.
func ln[T Float](x T) T { return T(math.Log(float64(x))) }

// exp gives the exponential function.
func exp[T Float](x T) T { return T(math.Exp(float64(x))) }

// sinCos gives the sine and the cosine.
func sinCos[T Float](x T) (sin, cosine T) {
	s, c := math.Sincos(float64(x))
	return T(s), T(c)
}

// atan2 gives the angle of the point (x, y).
func atan2[T Float](y, x T) T { return T(math.Atan2(float64(y), float64(x))) }

// hypot gives the square root of x*x + y*y.
func hypot[T Float](x, y T) T { return T(math.Hypot(float64(x), float64(y))) }

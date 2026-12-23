package spectralest

import "math"

// real gives n as float64 as the Rust taper code does: a size above u32::MAX
// counts as u32::MAX.
func realOf(n int) float64 {
	if uint64(n) > math.MaxUint32 {
		return float64(uint32(math.MaxUint32))
	}
	return float64(n)
}

// overU32 reports whether a length does not fit in a u32.
func overU32(n int) bool { return uint64(n) > math.MaxUint32 }

func invalid(name, reason string) error {
	return &InvalidInputError{Name: name, Reason: reason}
}

func lengthErr(name string, expected, found int) error {
	return &LengthError{Name: name, Expected: expected, Found: found}
}

// midpoint gives (a+b)/2 for the values of this file (no overflow).
func midpoint(a, b float64) float64 { return (a + b) / 2 }

// logScaledI0 gives the log of exp(-x) I0(x). The positive series has no
// cancellation.
func logScaledI0(x float64) float64 {
	if x <= 600.0 {
		term := 1.0
		sum := 1.0
		for k := uint32(1); k < 1024; k++ {
			factor := x / (2.0 * float64(k))
			term = float64(term * (factor * factor))
			sum += term
			if term <= epsilon[float64]()*sum {
				break
			}
		}
		return math.Log(sum) - x
	}
	// The large-argument expansion avoids overflow in the series.
	term := 1.0
	sum := 1.0
	for k := uint32(1); k < 17; k++ {
		odd := float64(2*k - 1)
		term = float64(term * ((odd / x) * (odd / (8.0 * float64(k)))))
		sum += term
	}
	return float64(-0.5*(math.Log(2*math.Pi)+math.Log(x))) + math.Log(sum)
}

// Kaiser fills out with a Kaiser window (Rust kaiser). A larger beta gives
// lower side lobes and a wider main peak.
//
// It writes the symmetric Kaiser window I0(beta sqrt(1-r*r))/I0(beta) with
// r = 2*i/(n-1)-1. A one-point window is 1. The window has no unit.
//
// It returns an InvalidInputError naming "beta" unless beta is finite and
// nonnegative. It returns a LengthError naming "out" unless its length is in
// 1..=MaxUint32. On an input error, out is unchanged.
func Kaiser[T Float](beta T, out []T) error {
	b := toF64(beta)
	if !isFinite(b) || b < 0.0 {
		return invalid("beta", "must be finite and nonnegative")
	}
	n := len(out)
	if n == 0 || overU32(n) {
		return lengthErr("out", 1, n)
	}
	denominator := logScaledI0(b)
	for i := range out {
		r := realOf(min(i, n-1-i))*2.0/realOf(max(n-1, 1)) - 1.0
		root := math.Sqrt((1.0 - r) * (1.0 + r))
		logRatio := float64(b*(root-1.0)) + logScaledI0(b*root) - denominator
		value := 1.0
		if n != 1 {
			value = math.Exp(logRatio)
			if !(value < 1.0) {
				value = 1.0
			}
		}
		out[i] = fromF64[T](value)
	}
	return nil
}

// windowSums scales each sample before the summation to avoid overflow in the
// window figures. It gives the scale, the sum and the sum of squares.
func windowSums[T Float](window []T) (scale, sum, squares float64, err error) {
	if len(window) == 0 || overU32(len(window)) {
		return 0, 0, 0, lengthErr("window", 1, len(window))
	}
	for _, x := range window {
		if !isFinite(x) {
			return 0, 0, 0, invalid("window", "each value must be finite")
		}
		scale = math.Max(scale, math.Abs(toF64(x)))
	}
	if scale != 0.0 {
		for _, x := range window {
			y := toF64(x) / scale
			sum += y
			squares += float64(y * y)
		}
	}
	return scale, sum, squares, nil
}

// CoherentGain gives the mean value of a window (Rust coherent_gain):
// sum(window)/n. The value has the unit of the window.
//
// It returns an error naming "window" if the window is empty, longer than
// MaxUint32, or has a nonfinite sample.
func CoherentGain[T Float](window []T) (T, error) {
	scale, sum, _, err := windowSums(window)
	if err != nil {
		return 0, err
	}
	return fromF64[T](scale * (sum / realOf(len(window)))), nil
}

// NoiseBandwidth gives the equivalent noise bandwidth of a window in bins
// (Rust noise_bandwidth): n*sum(w*w)/sum(w)^2.
//
// It returns an error naming "window" if the window is empty, longer than
// MaxUint32, has a nonfinite sample, or has a zero sum. It returns an
// OverflowError if the result does not fit in T.
func NoiseBandwidth[T Float](window []T) (T, error) {
	_, sum, squares, err := windowSums(window)
	if err != nil {
		return 0, err
	}
	if sum == 0.0 {
		return 0, invalid("window", "sum must be nonzero")
	}
	result := fromF64[T]((squares / sum) * (realOf(len(window)) / sum))
	if !isFinite(result) {
		return 0, &OverflowError{Function: "noise_bandwidth"}
	}
	return result, nil
}

// tridiagonal is the matrix whose eigenvectors are the tapers.
type tridiagonal struct {
	n      int
	cosine float64
}

func (m tridiagonal) diagonal(i int) float64 {
	x := (realOf(m.n-1) - 2.0*realOf(i)) / realOf(m.n)
	return 0.25 * x * x * m.cosine
}

// off gives the entry between rows i-1 and i. The endpoints are zero.
func (m tridiagonal) off(i int) float64 {
	return 0.5 * (realOf(i) / realOf(m.n)) * (realOf(m.n-i) / realOf(m.n))
}

func (m tridiagonal) eigenvalue(rank int) float64 {
	lower := -1.0
	upper := 1.0
	for range 64 {
		mid := midpoint(lower, upper)
		if mid <= lower || mid >= upper {
			break
		}
		pivot := 0.0
		below := 0
		for i := range m.n {
			next := m.diagonal(i) - mid
			if i != 0 {
				next -= float64(m.off(i) * m.off(i) / pivot)
			}
			pivot = next
			if math.Abs(pivot) < 1e-30 {
				pivot = -1e-30
			}
			if pivot < 0.0 {
				below++
			}
		}
		if below <= rank {
			lower = mid
		} else {
			upper = mid
		}
	}
	return midpoint(lower, upper)
}

func (m tridiagonal) factor(eigenvalue float64, pivots, upper []float64) {
	previousUpper := 0.0
	for i := range m.n {
		p := m.diagonal(i) - eigenvalue - float64(m.off(i)*previousUpper)
		if math.Abs(p) < 1e-18 {
			p = 1e-18
		}
		pivots[i] = p
		upper[i] = m.off(i+1) / p
		previousUpper = upper[i]
	}
}

func (m tridiagonal) solve(vector, pivots, upper []float64) {
	previous := 0.0
	for i := range vector {
		vector[i] = (vector[i] - float64(m.off(i)*previous)) / pivots[i]
		previous = vector[i]
	}
	next := 0.0
	for i := len(vector) - 1; i >= 0; i-- {
		vector[i] -= float64(upper[i] * next)
		next = vector[i]
	}
}

func orthogonalize[T Float](vector []float64, previous []T, n int) {
	for range 2 {
		for start := 0; start+n <= len(previous); start += n {
			other := previous[start : start+n]
			dot := 0.0
			for i, x := range vector {
				dot += float64(x * toF64(other[i]))
			}
			for i := range vector {
				vector[i] -= float64(dot * toF64(other[i]))
			}
		}
	}
}

func parity(vector []float64, odd bool) {
	n := len(vector)
	left := vector[:n/2]
	right := vector[n/2:]
	sign := 1.0
	if odd {
		sign = -1.0
	}
	for i := range left {
		j := len(right) - 1 - i
		mean := midpoint(left[i], sign*right[j])
		left[i] = mean
		right[j] = sign * mean
	}
	if odd && n%2 == 1 && len(right) > 0 {
		right[0] = 0.0
	}
}

func concentration(vector []float64, bandwidth float64) float64 {
	result := 2.0 * bandwidth
	for lag := 1; lag < len(vector); lag++ {
		corr := 0.0
		for i := 0; i+lag < len(vector); i++ {
			corr += float64(vector[i] * vector[i+lag])
		}
		angle := 2 * math.Pi * bandwidth * realOf(lag)
		result += float64(2.0 * math.Sin(angle) / (math.Pi * realOf(lag)) * corr)
	}
	return math.Min(math.Max(result, 0.0), 1.0)
}

// dpssChecks checks the arguments of Dpss in the order of the Rust function.
// It gives the taper length n and the work size that is needed.
func dpssChecks[T Float](half T, count int, out, ratios []T, work []float64) (n int, err error) {
	if count == 0 {
		return 0, invalid("count", "must be positive")
	}
	n = len(out) / count
	if n == 0 || len(out)%count != 0 || overU32(n) {
		return 0, invalid("out", "length must be count times a positive u32 length")
	}
	if count > n {
		return 0, invalid("count", "must not exceed the taper length")
	}
	h := toF64(half)
	if !isFinite(h) || h <= 0.0 || h >= realOf(n)/2.0 {
		return 0, invalid("half_bandwidth", "must be finite and in (0, n/2)")
	}
	if len(ratios) < count {
		return 0, lengthErr("ratios", count, len(ratios))
	}
	if n > math.MaxInt/3 {
		return 0, &OverflowError{Function: "dpss"}
	}
	if len(work) < 3*n {
		return 0, lengthErr("work", 3*n, len(work))
	}
	return n, nil
}

// iterate runs the inverse iteration for taper k and leaves it in vector.
func iterate[T Float](m tridiagonal, k int, previous []T, vector, pivots, upper []float64) error {
	n := m.n
	for range 8 {
		m.solve(vector, pivots, upper)
		parity(vector, k%2 == 1)
		orthogonalize(vector, previous, n)
		squares := 0.0
		for _, x := range vector {
			squares += float64(x * x)
		}
		norm := math.Sqrt(squares)
		if !isFinite(norm) || norm == 0.0 {
			return &OverflowError{Function: "dpss"}
		}
		for i := range vector {
			vector[i] /= norm
		}
	}
	return nil
}

// Dpss makes count unit-norm discrete prolate spheroidal sequences, in order
// (Rust dpss). The length n is len(out)/count. halfBandwidth is the
// time-bandwidth product n*W (no unit). The tapers occupy consecutive blocks
// of n samples in out. The first count entries of ratios receive the band
// concentration of each taper. Even tapers have a positive sum. Odd tapers
// have a positive first lobe. It uses tridiagonal bisection and inverse
// iteration. work takes 3*n float64 values for both output types.
//
// It returns an InvalidInputError unless 1 <= count <= n <= MaxUint32,
// len(out) is divisible by count, and 0 < halfBandwidth < n/2 is finite. It
// returns a LengthError naming "ratios" or "work" if either buffer is short.
// Input errors leave out, ratios and work unchanged. It returns an
// OverflowError if the iteration cannot produce a finite norm; the buffers can
// then hold partial results.
func Dpss[T Float](halfBandwidth T, count int, out []T, ratios []T, work []float64) error {
	n, err := dpssChecks(halfBandwidth, count, out, ratios, work)
	if err != nil {
		return err
	}
	half := toF64(halfBandwidth)
	vector, pivots, upper := work[:n], work[n:2*n], work[2*n:3*n]
	m := tridiagonal{n: n, cosine: math.Cos(2 * math.Pi * half / realOf(n))}
	for k := range count {
		m.factor(m.eigenvalue(n-1-k), pivots, upper)
		for i := range vector {
			vector[i] = math.Sin(math.Pi * (realOf(i) + 0.5) * (realOf(k) + 1.0) / realOf(n))
		}
		target := out[k*n : (k+1)*n]
		if err := iterate(m, k, out[:k*n], vector, pivots, upper); err != nil {
			return err
		}
		signTest := 0.0
		if k%2 == 0 {
			for _, x := range vector {
				signTest += x
			}
		} else {
			signTest = vector[0]
		}
		sign := 1.0
		if signTest < 0.0 {
			sign = -1.0
		}
		for i, x := range vector {
			target[i] = fromF64[T](sign * x)
		}
		ratios[k] = fromF64[T](concentration(vector, half/realOf(n)))
	}
	return nil
}

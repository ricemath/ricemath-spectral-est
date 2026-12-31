package spectralest

// This file ports src/cross.rs: the periodogram, the cross power spectral
// density, the coherence and the transfer functions of two real signals. A
// product that feeds a sum is converted to float64 first, so that no platform
// fuses the two operations.

// crossSums holds the sums over the segments for one bin.
type crossSums struct{ xx, yy, re, im float64 }

type crossSetup[T Float] struct {
	x, y, window []T
	options      WelchOptions
	table        []T
	denominator  float64
	count        int
}

// CrossSpectrumScratchLen gives the number of T values of scratch that
// CrossSpectrum, Coherence, TransferH1 and TransferH2 need for segments of
// length n. The flag is false when the size does not fit in an int.
func CrossSpectrumScratchLen[T Float](n int) (int, bool) {
	return welchTableLen[T](n)
}

func crossSetupNew[T Float](x, y []T, rate T, window []T, options WelchOptions, scratch []T) (*crossSetup[T], error) {
	denominator, err := welchNormalization(rate, window, options)
	if err != nil {
		return nil, err
	}
	if err := welchBuffer("x", len(window), len(x)); err != nil {
		return nil, err
	}
	if len(y) != len(x) {
		return nil, welchLength("y", len(x), len(y))
	}
	if err := welchSamples(x); err != nil {
		return nil, err
	}
	for _, v := range y {
		if !isFinite(v) {
			return nil, welchInvalid("y", "each sample must be finite")
		}
	}
	needed, ok := welchTableLen[T](len(window))
	if !ok {
		return nil, welchOverflow()
	}
	if err := welchBuffer("scratch", needed, len(scratch)); err != nil {
		return nil, err
	}
	table := scratch[:needed]
	welchFill(table, len(window))
	hop := len(window) - options.Overlap
	count := (len(x)-len(window))/hop + 1
	if overU32(count) {
		return nil, welchOverflow()
	}
	return &crossSetup[T]{x, y, window, options, table, denominator, count}, nil
}

func (s *crossSetup[T]) bin(k int) crossSums {
	n := len(s.window)
	hop := n - s.options.Overlap
	var sum crossSums
	// A constant window and constant detrending remove DC exactly.
	// Ratios of cancellation noise are not a DC coherence or transfer.
	if k == 0 && s.options.Detrend == DetrendConstant {
		constant := true
		for _, w := range s.window {
			constant = constant && w == s.window[0]
		}
		if constant {
			return sum
		}
	}
	for i := 0; i < s.count; i++ {
		a := s.x[i*hop : i*hop+n]
		b := s.y[i*hop : i*hop+n]
		xr, xi := welchTransform(a, s.window, welchMean(a, s.options.Detrend), s.table, k)
		yr, yi := welchTransform(b, s.window, welchMean(b, s.options.Detrend), s.table, k)
		sum.xx += float64(float64(xr*xr) + float64(xi*xi))
		sum.yy += float64(float64(yr*yr) + float64(yi*yi))
		// welchTransform has the kernel exp(+i...); the kernel exp(-i...) is
		// its conjugate: conj(X) * Y with X = xr - i xi and Y = yr - i yi.
		sum.re += float64(float64(xr*yr) + float64(xi*yi))
		sum.im += float64(float64(xi*yr) - float64(xr*yi))
	}
	return sum
}

// factor turns a sum into a one-sided mean.
func (s *crossSetup[T]) factor(k int) float64 {
	return welchSide(k, len(s.window)) / float64(welchReal(s.count)*s.denominator)
}

func crossOutLen(n, found int) (int, error) {
	bins := n/2 + 1
	if err := welchBuffer("out", bins, found); err != nil {
		return 0, err
	}
	return bins, nil
}

func crossPair[T Float](re, im float64) (Complex[T], error) {
	r, err := welchFinite[T](re)
	if err != nil {
		return Complex[T]{}, err
	}
	i, err := welchFinite[T](im)
	if err != nil {
		return Complex[T]{}, err
	}
	return Complex[T]{Re: r, Im: i}, nil
}

// Periodogram gives the power spectrum of one real signal from one segment.
// The segment is all of x: len(x) must equal len(window). The result is
// ComputeWelch with no overlap on one segment. power needs n/2+1 entries and
// scratch needs n entries plus CrossSpectrumScratchLen. A different length of x
// gives an *InvalidInputError that names x.
func Periodogram[T Float](x []T, rate T, window []T, scaling Scaling, detrend Detrend, power, scratch []T) error {
	if len(x) != len(window) {
		return welchInvalid("x", "length must equal the window length")
	}
	options := WelchOptions{Overlap: 0, Detrend: detrend, Scaling: scaling}
	return ComputeWelch(x, rate, window, options, power, scratch)
}

// CrossSpectrum estimates the cross power spectral density of x and y by Welch
// averaging: out[k] is the mean over the segments of conj(X_k) * Y_k, scaled
// and made one-sided as in ComputeWelch. x is conjugated. A y that is x
// delayed by d samples has the phase -2 pi k d / n. x and y must have the same
// length. The result is the number of segments. out needs n/2+1 entries and
// scratch needs CrossSpectrumScratchLen entries. The errors are those of
// ComputeWelch; a different length of y, or a non-finite y, names y.
func CrossSpectrum[T Float](x, y []T, rate T, window []T, options WelchOptions, out []Complex[T], scratch []T) (int, error) {
	s, err := crossSetupNew(x, y, rate, window, options, scratch)
	if err != nil {
		return 0, err
	}
	bins, err := crossOutLen(len(window), len(out))
	if err != nil {
		return 0, err
	}
	for k := 0; k < bins; k++ {
		sum := s.bin(k)
		f := s.factor(k)
		if out[k], err = crossPair[T](float64(sum.re*f), float64(sum.im*f)); err != nil {
			return 0, err
		}
	}
	return s.count, nil
}

// Coherence estimates the magnitude-squared coherence of x and y, from 0 to 1.
// It has no unit. Two or more segments are needed: one segment is an
// *InvalidInputError that names x. A bin where Pxx or Pyy is zero gives 0. out
// needs n/2+1 entries. The result is the number of segments.
func Coherence[T Float](x, y []T, rate T, window []T, options WelchOptions, out, scratch []T) (int, error) {
	s, err := crossSetupNew(x, y, rate, window, options, scratch)
	if err != nil {
		return 0, err
	}
	if s.count < 2 {
		return 0, welchInvalid("x", "coherence needs two or more segments; one segment always gives 1")
	}
	bins, err := crossOutLen(len(window), len(out))
	if err != nil {
		return 0, err
	}
	for k := 0; k < bins; k++ {
		sum := s.bin(k)
		value := 0.0
		if sum.xx > 0 && sum.yy > 0 {
			value = min(float64(float64(float64(sum.re*sum.re)+float64(sum.im*sum.im))/float64(sum.xx*sum.yy)), 1.0)
		}
		if out[k], err = welchFinite[T](value); err != nil {
			return 0, err
		}
	}
	return s.count, nil
}

// TransferH1 estimates the transfer function H1 = Pxy / Pxx of a system with
// input x and output y. The unit is the unit of y over the unit of x. A bin
// where Pxx is zero gives 0. The errors are those of CrossSpectrum.
func TransferH1[T Float](x, y []T, rate T, window []T, options WelchOptions, out []Complex[T], scratch []T) (int, error) {
	s, err := crossSetupNew(x, y, rate, window, options, scratch)
	if err != nil {
		return 0, err
	}
	bins, err := crossOutLen(len(window), len(out))
	if err != nil {
		return 0, err
	}
	for k := 0; k < bins; k++ {
		sum := s.bin(k)
		out[k] = Complex[T]{}
		if sum.xx > 0 {
			if out[k], err = crossPair[T](sum.re/sum.xx, sum.im/sum.xx); err != nil {
				return 0, err
			}
		}
	}
	return s.count, nil
}

// TransferH2 estimates the transfer function H2 = Pyy / conj(Pxy) of a system
// with input x and output y. The phase has the sign of TransferH1. A bin where
// Pxy is zero gives 0. The errors are those of CrossSpectrum.
func TransferH2[T Float](x, y []T, rate T, window []T, options WelchOptions, out []Complex[T], scratch []T) (int, error) {
	s, err := crossSetupNew(x, y, rate, window, options, scratch)
	if err != nil {
		return 0, err
	}
	bins, err := crossOutLen(len(window), len(out))
	if err != nil {
		return 0, err
	}
	for k := 0; k < bins; k++ {
		sum := s.bin(k)
		m := float64(float64(sum.re*sum.re) + float64(sum.im*sum.im))
		out[k] = Complex[T]{}
		if m > 0 {
			if out[k], err = crossPair[T](float64(sum.yy*sum.re)/m, float64(sum.yy*sum.im)/m); err != nil {
				return 0, err
			}
		}
	}
	return s.count, nil
}

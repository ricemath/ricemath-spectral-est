package spectralest

// This file ports src/tone.rs: the frequency of tones to better than one
// spectrum bin. The signal is multiplied by a periodic Hann window. The
// largest bin of the direct transform gives the first estimate. Newton steps
// on the squared size of the windowed transform then find the top of the peak.
// The result is in cycles per sample, from -0.5 to 0.5. All sums use float64.
// A product that feeds a sum is converted to float64 first, so that no
// platform fuses the two operations.

import "math"

const toneTau = 2 * math.Pi

// toneReal gives n as float64; a size above u32::MAX gives +Inf.
func toneReal(n int) float64 {
	if overU32(n) {
		return math.Inf(1)
	}
	return float64(n)
}

func toneHann(j, n int) float64 {
	return 0.5 - 0.5*math.Cos(toneTau*toneReal(j)/toneReal(n))
}

func toneCheck[T Float](x, work []Complex[T]) error {
	n := len(x)
	if n < 4 {
		return lengthErr("x", 4, n)
	}
	if len(work) < n {
		return lengthErr("work", n, len(work))
	}
	if overU32(n) {
		return &OverflowError{Function: "tone"}
	}
	for _, v := range x {
		if !isFinite(v.Re) || !isFinite(v.Im) {
			return invalid("x", "each sample must be finite")
		}
	}
	return nil
}

// toneLoad puts the windowed samples in work.
func toneLoad[T Float](x, work []Complex[T]) {
	n := len(x)
	for j, v := range x {
		h := toneHann(j, n)
		work[j] = Complex[T]{Re: fromF64[T](h * toF64(v.Re)), Im: fromF64[T](h * toF64(v.Im))}
	}
}

// toneBinPower gives the transform at the bin k as a squared size.
func toneBinPower[T Float](work []Complex[T], k int) float64 {
	n := len(work)
	var re, im float64
	for j, v := range work {
		r := int(uint64(j) * uint64(k) % uint64(n))
		s, c := math.Sincos(-toneTau * toneReal(r) / toneReal(n))
		a, b := toF64(v.Re), toF64(v.Im)
		re += float64(a*c) - float64(b*s)
		im += float64(a*s) + float64(b*c)
	}
	return float64(re*re) + float64(im*im)
}

// toneSums holds the transform, its first and its second derivative.
type toneSums struct {
	x, d1, d2 [2]float64
}

func toneSumsAt[T Float](work []Complex[T], f float64) toneSums {
	var s toneSums
	for j, v := range work {
		sin, cos := math.Sincos(-toneTau * f * toneReal(j))
		a, b := toF64(v.Re), toF64(v.Im)
		tr := float64(a*cos) - float64(b*sin)
		ti := float64(a*sin) + float64(b*cos)
		t := toneTau * toneReal(j)
		s.x[0] += tr
		s.x[1] += ti
		s.d1[0] += float64(t * ti)
		s.d1[1] -= float64(t * tr)
		s.d2[0] -= float64(t * t * tr)
		s.d2[1] -= float64(t * t * ti)
	}
	return s
}

// toneSlopes gives the slope and the curvature of the squared size.
func toneSlopes(s toneSums) (slope, curve float64) {
	slope = 2 * (float64(s.x[0]*s.d1[0]) + float64(s.x[1]*s.d1[1]))
	curve = 2 * (float64(s.d1[0]*s.d1[0]) + float64(s.d1[1]*s.d1[1]) +
		float64(s.x[0]*s.d2[0]) + float64(s.x[1]*s.d2[1]))
	return slope, curve
}

// toneWrap wraps a frequency into -0.5..=0.5.
func toneWrap(f float64) float64 {
	switch {
	case f > 0.5:
		return f - 1
	case f < -0.5:
		return f + 1
	}
	return f
}

// toneStart gives the frequency of the largest bin.
func toneStart[T Float](work []Complex[T]) (float64, error) {
	n := len(work)
	bestK, bestP := 0, -1.0
	for k := range n {
		if p := toneBinPower(work, k); p > bestP {
			bestK, bestP = k, p
		}
	}
	if bestP <= 0 || math.IsNaN(bestP) || math.IsInf(bestP, 0) {
		return 0, invalid("x", "has no tone: the spectrum is zero or too large")
	}
	k := toneReal(bestK)
	if bestK*2 > n {
		return (k - toneReal(n)) / toneReal(n), nil
	}
	return k / toneReal(n), nil
}

// tonePeak gives the frequency of the strongest tone in the windowed samples.
func tonePeak[T Float](work []Complex[T]) (float64, error) {
	f, err := toneStart(work)
	if err != nil {
		return 0, err
	}
	// The peak is within one bin of the largest bin. Newton steps stay inside
	// a bracket; a step that leaves it, or a point that is not concave, gives
	// a bisection step.
	limit := 1 / toneReal(len(work))
	lo, hi := f-limit, f+limit
	for range 100 {
		slope, curve := toneSlopes(toneSumsAt(work, f))
		if slope > 0 {
			lo = f
		} else {
			hi = f
		}
		if slope == 0 {
			break
		}
		next := midpoint(lo, hi)
		if newton := f - slope/curve; curve < 0 && newton >= lo && newton <= hi {
			next = newton
		}
		step := next - f
		f = next
		if math.IsNaN(step) || math.IsInf(step, 0) || math.Abs(step) < 1e-15 {
			break
		}
	}
	return toneWrap(f), nil
}

// ToneFrequency finds the frequency of the strongest tone in a complex record,
// to better than one bin (Rust tone_frequency).
//
// The result is in cycles per sample, from -0.5 to 0.5. The rule: a periodic
// Hann window, the largest bin of the transform, then Newton steps on the
// squared size of the windowed transform. work holds the windowed samples and
// needs at least len(x) places. The function reads x and changes only work.
//
// Errors: LengthError naming x when it has fewer than 4 samples, and naming
// work when it is too short. InvalidInputError naming x when a sample is not
// finite or all samples are zero. OverflowError when len(x) does not fit in a
// u32.
func ToneFrequency[T Float](x []Complex[T], work []Complex[T]) (T, error) {
	if err := toneCheck(x, work); err != nil {
		return 0, err
	}
	work = work[:len(x)]
	toneLoad(x, work)
	f, err := tonePeak(work)
	if err != nil {
		return 0, err
	}
	return fromF64[T](f), nil
}

// toneSigma gives the standard uncertainty of sample j: the value j, or the
// first value when std has one value.
func toneSigma[T Float](std []Complex[T], j int) (re, im float64) {
	switch {
	case j < len(std):
		return toF64(std[j].Re), toF64(std[j].Im)
	case len(std) > 0:
		return toF64(std[0].Re), toF64(std[0].Im)
	}
	return 0, 0
}

func toneCheckStd[T Float](std []Complex[T], n int) error {
	if len(std) != 1 && len(std) != n {
		return lengthErr("std_dev", n, len(std))
	}
	ok := func(v T) bool { return isFinite(v) && v >= 0 }
	for _, s := range std {
		if !ok(s.Re) || !ok(s.Im) {
			return invalid("std_dev", "each value must be finite and not negative")
		}
	}
	return nil
}

// toneVariance gives the first-order variance of the frequency f.
func toneVariance[T Float](std []Complex[T], s toneSums, f float64, n int) float64 {
	var variance float64
	for j := range n {
		sin, cos := math.Sincos(-toneTau * f * toneReal(j))
		h := toneHann(j, n)
		cr, ci := h*cos, h*sin
		t := toneTau * toneReal(j)
		dr, di := t*ci, -t*cr
		gu := 2 * (float64(cr*s.d1[0]) + float64(ci*s.d1[1]) + (float64(s.x[0]*dr) + float64(s.x[1]*di)))
		gv := 2 * (float64(cr*s.d1[1]) - float64(ci*s.d1[0]) - (float64(s.x[0]*di) - float64(s.x[1]*dr)))
		su, sv := toneSigma(std, j)
		variance += float64(su*su*gu*gu) + float64(sv*sv*gv*gv)
	}
	return variance
}

// ToneFrequencyU finds the frequency of the strongest tone and gives its
// standard uncertainty (Rust tone_frequency_u).
//
// The frequency has the same bits as ToneFrequency, in cycles per sample. The
// uncertainty is the first derivative of the estimate with respect to each
// sample, in cycles per sample. stdDev has one value for all samples or one
// for each sample: the standard uncertainty of the real part in Re and of the
// imaginary part in Im. The errors of two samples are independent. A stdDev of
// zeros gives an uncertainty of zero.
//
// Errors: the errors of ToneFrequency, and LengthError or InvalidInputError
// naming std_dev when its length is not 1 and not len(x), or a value is
// negative or not finite. OverflowError when the uncertainty is not finite.
func ToneFrequencyU[T Float](x []Complex[T], stdDev []Complex[T], work []Complex[T]) (T, T, error) {
	if err := toneCheck(x, work); err != nil {
		return 0, 0, err
	}
	if err := toneCheckStd(stdDev, len(x)); err != nil {
		return 0, 0, err
	}
	n := len(x)
	work = work[:n]
	toneLoad(x, work)
	f, err := tonePeak(work)
	if err != nil {
		return 0, 0, err
	}
	s := toneSumsAt(work, f)
	_, curve := toneSlopes(s)
	u := math.Sqrt(toneVariance(stdDev, s, f, n)) / math.Abs(curve)
	if math.IsNaN(u) || math.IsInf(u, 0) {
		return 0, 0, &OverflowError{Function: "tone_frequency_u"}
	}
	return fromF64[T](f), fromF64[T](u), nil
}

// toneRemove removes the tone f from the windowed samples by its windowed
// projection.
func toneRemove[T Float](work []Complex[T], f float64) {
	n := len(work)
	s := toneSumsAt(work, f)
	area := toneReal(n) * 0.5
	ar, ai := s.x[0]/area, s.x[1]/area
	for j, v := range work {
		sin, cos := math.Sincos(toneTau * f * toneReal(j))
		h := toneHann(j, n)
		pr := h * (float64(ar*cos) - float64(ai*sin))
		pi := h * (float64(ar*sin) + float64(ai*cos))
		work[j] = Complex[T]{Re: fromF64[T](toF64(v.Re) - pr), Im: fromF64[T](toF64(v.Im) - pi)}
	}
}

// Naff finds the frequencies of the count strongest tones in a complex record,
// strongest first, in out (Rust naff).
//
// The unit is cycles per sample, from -0.5 to 0.5. Each step finds the
// strongest tone as ToneFrequency does, removes it from the samples by its
// windowed projection, and searches again. The first tone has the bits of
// ToneFrequency. Tones closer than about 4 bins are not separated well. work
// holds the windowed residual and needs at least len(x) places. After an
// error the first places of out can hold the tones found so far.
//
// Errors: the errors of ToneFrequency, and LengthError naming out when it has
// fewer than count places. InvalidInputError naming count when it is zero.
func Naff[T Float](x []Complex[T], count int, out []T, work []Complex[T]) error {
	if err := toneCheck(x, work); err != nil {
		return err
	}
	if count <= 0 {
		return invalid("count", "must be at least 1")
	}
	if len(out) < count {
		return lengthErr("out", count, len(out))
	}
	work = work[:len(x)]
	toneLoad(x, work)
	for i := range count {
		f, err := tonePeak(work)
		if err != nil {
			return err
		}
		out[i] = fromF64[T](f)
		if i+1 == count {
			break
		}
		toneRemove(work, f)
	}
	return nil
}

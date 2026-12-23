package spectralest

// This file ports src/frames.rs: whole-frame Fourier transforms and periodic
// analytic signals. A product that feeds a sum is converted to float64 first,
// so that no platform fuses the two operations.

import "math"

func frameOverflow() error { return &OverflowError{Function: "frames"} }

// frameMul gives a*b, or an OverflowError when it does not fit in an int.
func frameMul(a, b int) (int, error) {
	if a != 0 && b > math.MaxInt/a {
		return 0, frameOverflow()
	}
	return a * b, nil
}

// framePrefix gives the first n places of data, or an OverflowError.
func framePrefix[E any](data []E, n int) ([]E, error) {
	if n < 0 || n > len(data) {
		return nil, frameOverflow()
	}
	return data[:n], nil
}

func frameSize(name string, n int) error {
	if n == 0 || overU32(n) {
		return invalid(name, "length must be in 1..=u32::MAX")
	}
	return nil
}

func frameSamples[T Float](name string, x []T) error {
	for _, v := range x {
		if !isFinite(v) {
			return invalid(name, "each value must be finite")
		}
	}
	return nil
}

func frameWindowHop[T Float](window []T, hop int) error {
	if err := frameSize("window", len(window)); err != nil {
		return err
	}
	if err := frameSamples("window", window); err != nil {
		return err
	}
	if hop <= 0 {
		return invalid("hop", "must be positive")
	}
	return nil
}

func frameLayout[T Float](x, window []T, hop, out, scratch int) (int, error) {
	if err := frameWindowHop(window, hop); err != nil {
		return 0, err
	}
	if err := buffer("x", len(window), len(x)); err != nil {
		return 0, err
	}
	if err := frameSamples("x", x); err != nil {
		return 0, err
	}
	count := 1 + (len(x)-len(window))/hop
	needed, err := frameMul(count, len(window)/2+1)
	if err != nil {
		return 0, err
	}
	if err := buffer("out", needed, out); err != nil {
		return 0, err
	}
	twice, err := frameMul(len(window), 2)
	if err != nil {
		return 0, err
	}
	return count, buffer("scratch", twice, scratch)
}

// frameFinite converts v to T. A value that is not finite gives an OverflowError.
func frameFinite[T Float](v float64) (T, error) {
	r := fromF64[T](v)
	if !isFinite(r) {
		return 0, frameOverflow()
	}
	return r, nil
}

func frameComplex[T Float](re, im float64) (Complex[T], error) {
	r, err := frameFinite[T](re)
	if err != nil {
		return Complex[T]{}, err
	}
	i, err := frameFinite[T](im)
	return Complex[T]{Re: r, Im: i}, err
}

func frameLoad[T Float](x, window []T, data []Complex[T]) error {
	for j := range data {
		v, err := frameComplex[T](toF64(x[j])*toF64(window[j]), 0)
		if err != nil {
			return err
		}
		data[j] = v
	}
	return nil
}

// frameSplit gives the data and the work places of the scratch buffer.
func frameSplit[T Float](scratch []Complex[T], n int) (data, work []Complex[T], err error) {
	twice, err := frameMul(n, 2)
	if err != nil {
		return nil, nil, err
	}
	used, err := framePrefix(scratch, twice)
	if err != nil {
		return nil, nil, err
	}
	return used[:n], used[n:], nil
}

// Stft cuts a record into frames and gives the raw one-sided Fourier
// transform of each real, windowed, whole frame (Rust stft).
//
// Frame f starts at f*hop. For bin k of a frame of n = len(window) samples:
// out = sum over j of x[start+j] window[j] exp(-2 pi i j k / n). There is no
// padding and no scale factor. It returns the frame count. out holds the
// frames in time order, each with n/2+1 bins in frequency order. Unused output
// stays unchanged. scratch needs 2*n complex places. Powers of two use an FFT;
// other lengths use a direct Fourier sum. The unit of out is the unit of x.
//
// Errors: InvalidInputError naming window for an empty, too large or
// non-finite window, hop for zero, and x for non-finite samples;
// LengthError naming x for fewer samples than one frame, and out or scratch
// for short buffers. Input errors leave out unchanged. An unrepresentable
// value gives OverflowError and can leave partial output.
func Stft[T Float](x []T, window []T, hop int, out []Complex[T], scratch []Complex[T]) (int, error) {
	count, err := frameLayout(x, window, hop, len(out), len(scratch))
	if err != nil {
		return 0, err
	}
	n := len(window)
	data, work, err := frameSplit(scratch, n)
	if err != nil {
		return 0, err
	}
	bins := n/2 + 1
	for frame := range count {
		start := frame * hop
		if err := frameLoad(x[start:start+n], window, data); err != nil {
			return 0, err
		}
		if err := frameTransform(data, work, false); err != nil {
			return 0, err
		}
		copy(out[frame*bins:(frame+1)*bins], data)
	}
	return count, nil
}

// frameWeight gives the sum of the squared window values at sample i.
func frameWeight[T Float](window []T, hop, count, i int) float64 {
	var first int
	if span := i + 1 - len(window); span > 0 {
		first = span / hop
		if span%hop != 0 {
			first++
		}
	}
	last := min(i/hop, count-1)
	var sum float64
	for frame := first; frame <= last; frame++ {
		if k := i - frame*hop; k < len(window) {
			w := toF64(window[k])
			sum += float64(w * w)
		}
	}
	return sum
}

func frameInverseLayout[T Float](x []Complex[T], window []T, hop, out, scratch int) (count, covered int, err error) {
	if err := frameWindowHop(window, hop); err != nil {
		return 0, 0, err
	}
	n := len(window)
	bins := n/2 + 1
	if len(x) == 0 || len(x)%bins != 0 {
		return 0, 0, invalid("x", "must contain whole one-sided frames")
	}
	for _, v := range x {
		if !isFinite(v.Re) || !isFinite(v.Im) {
			return 0, 0, invalid("x", "each part must be finite")
		}
	}
	if hop > n && len(x) > bins {
		return 0, 0, invalid("hop", "leaves samples without a frame")
	}
	count = len(x) / bins
	span, err := frameMul(count-1, hop)
	if err != nil || span > math.MaxInt-n {
		return 0, 0, frameOverflow()
	}
	covered = span + n
	if err := buffer("out", covered, out); err != nil {
		return 0, 0, err
	}
	if err := buffer("scratch", 2*n, scratch); err != nil {
		return 0, 0, err
	}
	return count, covered, frameCheckWeights(window, hop, count, covered)
}

func frameCheckWeights[T Float](window []T, hop, count, covered int) error {
	for i := range covered {
		w := frameWeight(window, hop, count, i)
		if w == 0 {
			return invalid("window", "window and hop leave a sample with zero weight")
		}
		if math.IsNaN(w) || math.IsInf(w, 0) {
			return frameOverflow()
		}
	}
	return nil
}

// frameInverse fills data with the full spectrum of a one-sided frame.
func frameInverse[T Float](frame, data []Complex[T]) error {
	n := len(data)
	for k := range data {
		bin := k
		if k > n/2 {
			bin = n - k
		}
		z := frame[bin]
		im := toF64(z.Im)
		switch {
		case k == 0 || (n%2 == 0 && k == n/2):
			im = 0
		case k > n/2:
			im = -im
		}
		v, err := frameComplex[T](toF64(z.Re), im)
		if err != nil {
			return err
		}
		data[k] = v
	}
	return nil
}

// Istft turns the frames of an Stft back into a signal by normalized
// overlap-add (Rust istft).
//
// x holds whole frames in the layout of Stft. The result has
// (frames-1)*hop + len(window) real samples, and Istft returns that length.
// Each inverse frame is divided by the frame length, multiplied by the window,
// then added and divided by the sum of squared windows at each sample. The
// imaginary parts of DC and Nyquist are ignored. Unused output stays
// unchanged. scratch needs 2*len(window) complex places. The unit of out is
// the unit of x.
//
// Errors: InvalidInputError naming x for empty, incomplete or non-finite
// frames, hop for zero or gaps, and window for an invalid window or a sample
// with zero total weight; LengthError naming out or scratch for short
// buffers. Input errors leave out unchanged. An unrepresentable value gives
// OverflowError and can leave partial output.
func Istft[T Float](x []Complex[T], window []T, hop int, out []T, scratch []Complex[T]) (int, error) {
	count, covered, err := frameInverseLayout(x, window, hop, len(out), len(scratch))
	if err != nil {
		return 0, err
	}
	n := len(window)
	out = out[:covered]
	clear(out)
	data, work, err := frameSplit(scratch, n)
	if err != nil {
		return 0, err
	}
	for index := range count {
		bins := n/2 + 1
		if err := frameInverse(x[index*bins:(index+1)*bins], data); err != nil {
			return 0, err
		}
		if err := frameTransform(data, work, true); err != nil {
			return 0, err
		}
		start := index * hop
		for j, z := range data {
			w := toF64(window[j])
			v, err := frameFinite[T](toF64(out[start+j]) + toF64(z.Re)*w/frameWeight(window, hop, count, start+j))
			if err != nil {
				return 0, err
			}
			out[start+j] = v
		}
	}
	return covered, nil
}

func frameAnalyticLayout[T Float](x []T, out, scratch, factor int) error {
	if err := frameSize("x", len(x)); err != nil {
		return err
	}
	if err := frameSamples("x", x); err != nil {
		return err
	}
	if err := buffer("out", len(x), out); err != nil {
		return err
	}
	needed, err := frameMul(len(x), factor)
	if err != nil {
		return err
	}
	return buffer("scratch", needed, scratch)
}

// AnalyticSignal turns a real signal into a complex one: the periodic
// analytic signal (Rust analytic_signal).
//
// It keeps DC and the Nyquist bin of an even length, doubles the positive
// frequencies and removes the negative frequencies. The real part equals x;
// the imaginary part is its periodic Hilbert transform. out needs len(x)
// places and scratch needs 2*len(x) complex places. Unused output stays
// unchanged. Powers of two use an FFT; other lengths use direct Fourier sums.
// The unit of out is the unit of x.
//
// Errors: InvalidInputError naming x for an empty, too large or non-finite
// input; LengthError naming out or scratch for short buffers. Input errors
// leave out unchanged. An unrepresentable value gives OverflowError and can
// leave partial output.
func AnalyticSignal[T Float](x []T, out []Complex[T], scratch []Complex[T]) error {
	if err := frameAnalyticLayout(x, len(out), len(scratch), 2); err != nil {
		return err
	}
	n := len(x)
	data, work, err := frameSplit(scratch, n)
	if err != nil {
		return err
	}
	for j, v := range x {
		data[j] = Complex[T]{Re: v}
	}
	if err := frameTransform(data, work, false); err != nil {
		return err
	}
	for k, v := range data {
		factor := 0.0
		switch {
		case k == 0 || (n%2 == 0 && k == n/2):
			factor = 1
		case k <= (n-1)/2:
			factor = 2
		}
		c, err := frameComplex[T](toF64(v.Re)*factor, toF64(v.Im)*factor)
		if err != nil {
			return err
		}
		data[k] = c
	}
	if err := frameTransform(data, work, true); err != nil {
		return err
	}
	for j, v := range x {
		out[j] = Complex[T]{Re: v, Im: data[j].Im}
	}
	return nil
}

func frameNoise[T Float](stdDev []T, n int) error {
	if len(stdDev) != 1 && len(stdDev) != n {
		return lengthErr("std_dev", n, len(stdDev))
	}
	for _, v := range stdDev {
		if !isFinite(v) || v < 0 {
			return invalid("std_dev", "each value must be finite and nonnegative")
		}
	}
	return nil
}

func frameSigma[T Float](stdDev []T, j int) float64 {
	if len(stdDev) == 1 {
		j = 0
	}
	if j < len(stdDev) {
		return toF64(stdDev[j])
	}
	return 0
}

// frameMidpoint gives (a+b)/2 without an overflow.
func frameMidpoint(a, b float64) float64 {
	const high = math.MaxFloat64 / 2
	if math.Abs(a) <= high && math.Abs(b) <= high {
		return (a + b) / 2
	}
	return a/2 + b/2
}

func frameStftVariance[T Float](data []Complex[T], out []ComplexVariance[T], total float64) error {
	n := len(data)
	for k := range out {
		index := k * 2
		if index == n {
			index = 0
		}
		v := data[index]
		re, im, covariance := total, 0.0, 0.0
		if !(k == 0 || (n%2 == 0 && k == n/2)) {
			re = math.Max(frameMidpoint(total, toF64(v.Re)), 0)
			im = math.Max(frameMidpoint(total, -toF64(v.Re)), 0)
			covariance = 0.5 * toF64(v.Im)
		}
		r, err := frameVariance[T](re, im, covariance)
		if err != nil {
			return err
		}
		out[k] = r
	}
	return nil
}

func frameVariance[T Float](re, im, covariance float64) (ComplexVariance[T], error) {
	a, err := frameFinite[T](re)
	if err != nil {
		return ComplexVariance[T]{}, err
	}
	b, err := frameFinite[T](im)
	if err != nil {
		return ComplexVariance[T]{}, err
	}
	c, err := frameFinite[T](covariance)
	return ComplexVariance[T]{Re: a, Im: b, Covariance: c}, err
}

// StftU gives the same frames as Stft, and the variance of each bin when the
// samples have independent errors (Rust stft_u).
//
// stdDev holds one finite nonnegative value, or one for each input sample.
// variance has the same layout and minimum length as out. Each entry gives
// the real variance, the imaginary variance and their covariance, in the
// square of the unit of x. Frames that overlap can be correlated; this
// function reports the marginal moments of each bin. A DFT of
// window^2 stdDev^2 at twice each frequency gives the moments. The values of
// out have the same bits as Stft. Zero noise gives zero moments. scratch
// needs 2*len(window) complex places.
//
// Errors: the errors of Stft. Bad noise names std_dev; a short variance
// buffer names variance. Input errors leave the outputs unchanged. Overflow
// can leave partial output.
func StftU[T Float](x []T, stdDev []T, window []T, hop int, out []Complex[T],
	variance []ComplexVariance[T], scratch []Complex[T],
) (int, error) {
	if err := frameNoise(stdDev, len(x)); err != nil {
		return 0, err
	}
	count, err := frameLayout(x, window, hop, len(out), len(scratch))
	if err != nil {
		return 0, err
	}
	n := len(window)
	bins := n/2 + 1
	needed, err := frameMul(count, bins)
	if err != nil {
		return 0, err
	}
	if err := buffer("variance", needed, len(variance)); err != nil {
		return 0, err
	}
	if _, err := Stft(x, window, hop, out, scratch); err != nil {
		return 0, err
	}
	data, work, err := frameSplit(scratch, n)
	if err != nil {
		return 0, err
	}
	for frame := range count {
		var total float64
		for j := range data {
			s := frameSigma(stdDev, frame*hop+j) * toF64(window[j])
			square := s * s
			total += square
			v, err := frameComplex[T](square, 0)
			if err != nil {
				return 0, err
			}
			data[j] = v
		}
		if err := frameTransform(data, work, false); err != nil {
			return 0, err
		}
		if err := frameStftVariance(data, variance[frame*bins:(frame+1)*bins], total); err != nil {
			return 0, err
		}
	}
	return count, nil
}

// frameHilbert gives the periodic Hilbert kernel at lag j for n samples.
func frameHilbert(j, n int) float64 {
	if j == 0 || (n%2 == 0 && j%2 == 0) {
		return 0
	}
	// The finite sine sum of the positive-frequency mask. Reflect to keep the
	// angle away from pi and preserve odd symmetry.
	if j > n/2 {
		return -frameHilbert(n-j, n)
	}
	angle := math.Pi * toneReal(j) / toneReal(n)
	s, c := math.Sincos(angle)
	switch {
	case n%2 == 0:
		return 2 * c / (toneReal(n) * s)
	case j%2 == 0:
		return -math.Tan(angle/2) / toneReal(n)
	}
	return 1 / (toneReal(n) * math.Tan(angle/2))
}

func frameAnalyticVariance[T Float](stdDev []T, variance []ComplexVariance[T], scratch []Complex[T], n int) error {
	three, err := frameMul(n, 3)
	if err != nil {
		return err
	}
	all, err := framePrefix(scratch, three)
	if err != nil {
		return err
	}
	saved := all[2*n:]
	data, work := all[:n], all[n:2*n]
	for j := range data {
		s := frameSigma(stdDev, j)
		v, err := frameComplex[T](s*s, 0)
		if err != nil {
			return err
		}
		data[j] = v
	}
	if err := frameTransform(data, work, false); err != nil {
		return err
	}
	copy(saved, data)
	for j := range data {
		h := frameHilbert(j, n)
		v, err := frameComplex[T](h*h, 0)
		if err != nil {
			return err
		}
		data[j] = v
	}
	if err := frameTransform(data, work, false); err != nil {
		return err
	}
	for j, a := range data {
		b := saved[j]
		ar, ai, br, bi := toF64(a.Re), toF64(a.Im), toF64(b.Re), toF64(b.Im)
		v, err := frameComplex[T](float64(ar*br)-float64(ai*bi), float64(ar*bi)+float64(ai*br))
		if err != nil {
			return err
		}
		data[j] = v
	}
	if err := frameTransform(data, work, true); err != nil {
		return err
	}
	return frameAnalyticStore(stdDev, variance, data)
}

func frameAnalyticStore[T Float](stdDev []T, variance []ComplexVariance[T], data []Complex[T]) error {
	for j, z := range data {
		s := frameSigma(stdDev, j)
		v, err := frameVariance[T](s*s, math.Max(toF64(z.Re), 0), 0)
		if err != nil {
			return err
		}
		variance[j] = v
	}
	return nil
}

// AnalyticSignalU gives the same output as AnalyticSignal, and the variance of
// each value when the samples have independent errors (Rust
// analytic_signal_u).
//
// stdDev holds one finite nonnegative value, or one for each input sample.
// variance needs len(x) places. The real variance is stdDev[j]^2; the
// imaginary variance is the circular convolution of the input variances with
// the squared periodic Hilbert kernel, in the square of the unit of x. The
// covariance is zero because that kernel is zero at lag zero. The convolution
// uses Fourier transforms. The values of out have the same bits as
// AnalyticSignal. Zero noise gives zero moments. scratch needs 3*len(x)
// complex places. Unused outputs stay unchanged.
//
// Errors: the errors of AnalyticSignal. Bad noise names std_dev; a short
// variance buffer names variance. Input errors leave the outputs unchanged.
// Overflow can leave partial output.
func AnalyticSignalU[T Float](x []T, stdDev []T, out []Complex[T],
	variance []ComplexVariance[T], scratch []Complex[T],
) error {
	if err := frameNoise(stdDev, len(x)); err != nil {
		return err
	}
	if err := frameAnalyticLayout(x, len(out), len(scratch), 3); err != nil {
		return err
	}
	if err := buffer("variance", len(x), len(variance)); err != nil {
		return err
	}
	if err := AnalyticSignal(x, out, scratch); err != nil {
		return err
	}
	return frameAnalyticVariance(stdDev, variance[:len(x)], scratch, len(x))
}

// Private Fourier kernels. Radix two uses butterflies; other lengths use a
// direct sum.

// framePhase gives the sine and the cosine of 2 pi k j / n. Multiples of a
// quarter turn are exact.
func framePhase(k, j, n int) (sin, cos float64) {
	r := uint64(k) * uint64(j) % uint64(n)
	un := uint64(n)
	switch {
	case r == 0:
		return 0, 1
	case 2*r == un:
		return 0, -1
	case 4*r == un:
		return 1, 0
	case 4*r == 3*un:
		return -1, 0
	}
	return math.Sincos(toneTau * float64(r) / float64(n))
}

func frameDirect[T Float](data, work []Complex[T], inverse bool) error {
	n := len(data)
	sign, scale := -1.0, 1.0
	if inverse {
		sign, scale = 1, 1/toneReal(n)
	}
	for k := range n {
		var re, im float64
		for j, v := range data {
			s, c := framePhase(k, j, n)
			vr, vi := toF64(v.Re), toF64(v.Im)
			re += (float64(vr*c) - float64(float64(sign*vi)*s)) * scale
			im += (float64(vi*c) + float64(float64(sign*vr)*s)) * scale
		}
		v, err := frameComplex[T](re, im)
		if err != nil {
			return err
		}
		work[k] = v
	}
	copy(data, work[:n])
	return nil
}

func frameButterfly[T Float](data []Complex[T], width int, inverse bool) error {
	half := width / 2
	scale := 1.0
	if inverse {
		scale = 0.5 // each inverse stage avoids an unnecessary large intermediate
	}
	for start := 0; start+width <= len(data); start += width {
		left, right := data[start:start+half], data[start+half:start+width]
		for j := range left {
			s, c := framePhase(1, j, width)
			if !inverse {
				s = -s
			}
			br, bi := toF64(right[j].Re), toF64(right[j].Im)
			re := float64(br*c) - float64(bi*s)
			im := float64(br*s) + float64(bi*c)
			ar, ai := toF64(left[j].Re), toF64(left[j].Im)
			a, err := frameComplex[T]((ar+re)*scale, (ai+im)*scale)
			if err != nil {
				return err
			}
			b, err := frameComplex[T]((ar-re)*scale, (ai-im)*scale)
			if err != nil {
				return err
			}
			left[j], right[j] = a, b
		}
	}
	return nil
}

func frameTransform[T Float](data, work []Complex[T], inverse bool) error {
	n := len(data)
	if n&(n-1) != 0 {
		return frameDirect(data, work, inverse)
	}
	j := 0
	for i := 1; i < n; i++ {
		bit := n / 2
		for j&bit != 0 {
			j ^= bit
			bit /= 2
		}
		j ^= bit
		if i < j {
			data[i], data[j] = data[j], data[i]
		}
	}
	for width := 2; width <= n; width *= 2 {
		if err := frameButterfly(data, width, inverse); err != nil {
			return err
		}
	}
	return nil
}

package spectralest

import (
	"math"
	"math/bits"
	"strconv"
)

// Scaling is the normalization of each periodogram. It ports Scaling of
// src/welch.rs. The zero value is the default, ScalingDensity.
type Scaling int

// The normalizations.
const (
	// ScalingDensity is power per unit frequency: divide by rate times the window energy.
	ScalingDensity Scaling = iota
	// ScalingSpectrum is power per bin: divide by the square of the window sum.
	ScalingSpectrum
)

// String gives the name of the scaling, or Scaling(n) for an unknown value.
func (s Scaling) String() string {
	switch s {
	case ScalingDensity:
		return "Density"
	case ScalingSpectrum:
		return "Spectrum"
	}
	return "Scaling(" + strconv.Itoa(int(s)) + ")"
}

// Detrend is the operation on each segment before the window is applied. It
// ports Detrend of src/welch.rs. The zero value is the default,
// DetrendConstant.
type Detrend int

// The detrend operations.
const (
	// DetrendConstant subtracts the unweighted segment mean.
	DetrendConstant Detrend = iota
	// DetrendNone keeps the samples.
	DetrendNone
)

// String gives the name of the operation, or Detrend(n) for an unknown value.
func (d Detrend) String() string {
	switch d {
	case DetrendNone:
		return "None"
	case DetrendConstant:
		return "Constant"
	}
	return "Detrend(" + strconv.Itoa(int(d)) + ")"
}

// WelchOptions are the Welch segment settings. The window length is the
// segment length. The zero value is the Rust default: no overlap, constant
// detrending and density scaling.
type WelchOptions struct {
	// Overlap is the number of samples shared by adjacent segments. It must be less than the window length.
	Overlap int
	// Detrend is the operation before the window is applied.
	Detrend Detrend
	// Scaling is the output normalization.
	Scaling Scaling
}

// WelchUncertainty holds the outputs of WelchU. The caller owns the slices.
// Each slice needs len(window)/2+1 entries.
type WelchUncertainty[T Float] struct {
	// StdDev is the standard uncertainty from the first derivative of power, in the unit of power.
	StdDev []T
	// Bias is the expected power of the independent input noise, in the unit of power. It is not subtracted.
	Bias []T
	// DegreesOfFreedom is the equivalent degrees of freedom for independent white Gaussian input samples. A bin whose detrended filter is zero has zero degrees of freedom.
	DegreesOfFreedom []T
}

func welchInvalid(name, reason string) error {
	return &InvalidInputError{Name: name, Reason: reason}
}

func welchLength(name string, expected, found int) error {
	return &LengthError{Name: name, Expected: expected, Found: found}
}

func welchOverflow() error { return &OverflowError{Function: "welch"} }

// welchReal gives n as a float64, or +Inf when n does not fit in 32 bits.
func welchReal(n int) float64 {
	if n < 0 || uint64(n) > math.MaxUint32 {
		return math.Inf(1)
	}
	return float64(n)
}

func welchFinite[T Float](value float64) (T, error) {
	result := fromF64[T](value)
	if !math.IsNaN(value) && !math.IsInf(value, 0) && isFinite(result) {
		return result, nil
	}
	return 0, welchOverflow()
}

func welchBuffer(name string, needed, found int) error {
	if found < needed {
		return welchLength(name, needed, found)
	}
	return nil
}

func welchSamples[T Float](x []T) error {
	for _, v := range x {
		if !isFinite(v) {
			return welchInvalid("x", "each sample must be finite")
		}
	}
	return nil
}

// welchNormalization checks rate, window and overlap and gives the
// denominator of the power.
func welchNormalization[T Float](rate T, window []T, options WelchOptions) (float64, error) {
	if !isFinite(rate) || rate <= 0 {
		return 0, welchInvalid("rate", "must be finite and positive")
	}
	if len(window) == 0 || uint64(len(window)) > math.MaxUint32 {
		return 0, welchInvalid("window", "length must be in 1..=u32::MAX")
	}
	if options.Overlap >= len(window) {
		return 0, welchInvalid("overlap", "must be less than the window length")
	}
	sum, energy := 0.0, 0.0
	for _, w := range window {
		if !isFinite(w) {
			return 0, welchInvalid("window", "each value must be finite")
		}
		sum += toF64(w)
		energy += float64(toF64(w) * toF64(w))
	}
	denominator := float64(sum * sum)
	if options.Scaling == ScalingDensity {
		denominator = float64(toF64(rate) * energy)
	}
	if denominator <= 0 || math.IsInf(denominator, 0) || math.IsNaN(denominator) {
		return 0, welchInvalid("window", "normalization must be finite and positive")
	}
	return denominator, nil
}

// welchSide gives 1 for DC and the even-length Nyquist bin, else 2.
func welchSide(k, n int) float64 {
	if k == 0 || (n%2 == 0 && k == n/2) {
		return 1.0
	}
	return 2.0
}

// welchMean gives the mean of a segment, or 0 when the detrend is off.
func welchMean[T Float](x []T, detrend Detrend) float64 {
	if detrend != DetrendConstant {
		return 0.0
	}
	sum := 0.0
	for _, v := range x {
		sum += toF64(v) / welchReal(len(x))
	}
	return sum
}

// The table of sin and cos of 2 pi r / n for r = 0 .. n. Each float64 value
// is stored as welchParts[T]() values of type T, so a float32 scratch keeps
// all 53 bits. A value has the same bits as a direct call.

func welchParts[T Float]() int {
	if is32[T]() {
		return 3
	}
	return 1
}

func welchTableLen[T Float](n int) (int, bool) {
	if n > math.MaxInt/(2*welchParts[T]()) {
		return 0, false
	}
	return 2 * n * welchParts[T](), true
}

// welchReduce gives k*j mod n without overflow.
func welchReduce(k, j, n int) int {
	if n <= 0 {
		return 0
	}
	hi, lo := bits.Mul64(uint64(k), uint64(j))
	size := uint64(n)
	_, rem := bits.Div64(hi%size, lo, size)
	return int(rem)
}

func welchAdvance(r, step, n int) int {
	if v := r + step; v < n {
		return v
	}
	return r + step - n
}

// welchExact gives sin and cos of 2 pi r / n, exact at the quarter turns.
func welchExact(r, n int) (sin, cos float64) {
	size := uint64(max(n, 1))
	u := uint64(r)
	switch {
	case u == 0:
		return 0.0, 1.0
	case u*2 == size:
		return 0.0, -1.0
	case u*4 == size:
		return 1.0, 0.0
	case u*4 == 3*size:
		return -1.0, 0.0
	}
	return math.Sincos(float64(2*math.Pi*float64(u)) / float64(size))
}

func welchSplit[T Float](x float64) [3]T {
	a := fromF64[T](x)
	rest := x - toF64(a)
	b := fromF64[T](rest)
	c := fromF64[T](rest - toF64(b))
	return [3]T{a, b, c}
}

func welchJoin[T Float](p [3]T, count int) float64 {
	if count == 1 {
		return toF64(p[0])
	}
	return toF64(p[0]) + toF64(p[1]) + toF64(p[2])
}

func welchFill[T Float](table []T, n int) {
	count := welchParts[T]()
	for r := 0; r < n && (r+1)*2*count <= len(table); r++ {
		entry := table[r*2*count : (r+1)*2*count]
		sin, cos := welchExact(r, n)
		for i, v := range welchSplit[T](sin)[:count] {
			entry[i] = v
		}
		for i, v := range welchSplit[T](cos)[:count] {
			entry[count+i] = v
		}
	}
}

func welchLookup[T Float](table []T, r int) (sin, cos float64) {
	count := welchParts[T]()
	var s, c [3]T
	if (r+1)*2*count <= len(table) {
		entry := table[r*2*count : (r+1)*2*count]
		copy(s[:], entry[:count])
		copy(c[:], entry[count:])
	}
	return welchJoin(s, count), welchJoin(c, count)
}

// welchTransform gives the real and imaginary part of the windowed sum of
// one segment at bin k.
func welchTransform[T Float](x, window []T, mean float64, table []T, k int) (re, im float64) {
	step := welchReduce(k, 1, len(window))
	r := 0
	for i, v := range x {
		if i >= len(window) {
			break
		}
		sin, cos := welchLookup(table, r)
		r = welchAdvance(r, step, len(window))
		weighted := float64((toF64(v) - mean) * toF64(window[i]))
		re += float64(weighted * cos)
		im += float64(weighted * sin)
	}
	return re, im
}

// Welch is a Welch mean accumulated from blocks. All storage belongs to the
// caller. It ports Welch of src/welch.rs.
//
// Only complete segments contribute. Incomplete final samples are ignored.
// Blocks may end at any sample. Their boundaries do not change the result
// bits.
type Welch[T Float] struct {
	window      []T
	options     WelchOptions
	power       []T
	frame       []T
	table       []T
	filled      int
	segments    uint32
	denominator float64
}

// NewWelch starts a Welch average that takes its samples in blocks (Rust
// Welch::new). Use it when the whole record does not fit in memory, or when
// data arrive over time.
//
// It starts a mean with zero complete segments and clears the used part of
// power. power needs len(window)/2+1 entries, in the unit of the samples
// squared per hertz (ScalingDensity) or squared (ScalingSpectrum). scratch
// needs len(window) entries and the table of sine and cosine values: 2*n more
// for float64, 6*n more for float32. Supply a periodic window for the usual
// Welch convention. The Welch keeps the slices; the caller must not use them
// until Finish.
//
// It gives an *InvalidInputError that names rate, window or overlap for
// invalid settings, and a *LengthError that names power or scratch for a
// short buffer. Input errors leave both buffers unchanged.
func NewWelch[T Float](rate T, window []T, options WelchOptions, power, scratch []T) (*Welch[T], error) {
	denominator, err := welchNormalization(rate, window, options)
	if err != nil {
		return nil, err
	}
	n := len(window)
	bins := n/2 + 1
	if err := welchBuffer("power", bins, len(power)); err != nil {
		return nil, err
	}
	tableLen, ok := welchTableLen[T](n)
	if !ok || tableLen > math.MaxInt-n {
		return nil, welchOverflow()
	}
	needed := tableLen + n
	if err := welchBuffer("scratch", needed, len(scratch)); err != nil {
		return nil, err
	}
	used := scratch[:needed]
	w := &Welch[T]{
		window:      window,
		options:     options,
		power:       power[:bins],
		frame:       used[:n],
		table:       used[n:],
		denominator: denominator,
	}
	welchFill(w.table, n)
	clear(w.power)
	return w, nil
}

// Push adds a block of samples, in time order, to a running Welch average
// (Rust Welch::push). An empty block has no effect.
//
// It gives an *InvalidInputError that names x for a non-finite sample and
// leaves the state unchanged. More than 2^32-1 complete segments, or a power
// sum that does not fit, gives an *OverflowError. Discard the state after an
// overflow.
func (w *Welch[T]) Push(x []T) error {
	if err := welchSamples(x); err != nil {
		return err
	}
	for _, value := range x {
		if w.filled >= len(w.frame) {
			return welchLength("scratch", w.filled+1, len(w.frame))
		}
		w.frame[w.filled] = value
		w.filled++
		if w.filled == len(w.window) {
			if err := w.addSegment(); err != nil {
				return err
			}
			hop := len(w.window) - w.options.Overlap
			copy(w.frame, w.frame[hop:])
			w.filled = w.options.Overlap
		}
	}
	return nil
}

func (w *Welch[T]) addSegment() error {
	if w.segments == math.MaxUint32 {
		return welchOverflow()
	}
	w.segments++
	mean := welchMean(w.frame, w.options.Detrend)
	for k, sum := range w.power {
		re, im := welchTransform(w.frame, w.window, mean, w.table, k)
		v, err := welchFinite[T](toF64(sum) + float64(re*re) + float64(im*im))
		if err != nil {
			return err
		}
		w.power[k] = v
	}
	return nil
}

// Finish ends a running Welch average and writes the mean power (Rust
// Welch::finish). The mean is in the original power buffer. It returns the
// number of segments. Unused buffer entries are unchanged.
//
// It gives an *InvalidInputError that names x if no complete segment was
// supplied. A result that does not fit gives an *OverflowError; some outputs
// may then be written.
func (w *Welch[T]) Finish() (int, error) {
	if w.segments == 0 {
		return 0, welchInvalid("x", "needs one complete segment")
	}
	for k, value := range w.power {
		v := toF64(value) / float64(w.segments) * welchSide(k, len(w.window)) / w.denominator
		out, err := welchFinite[T](v)
		if err != nil {
			return 0, err
		}
		w.power[k] = out
	}
	return int(w.segments), nil
}

// ComputeWelch estimates how the power of a record spreads over frequency, and
// reduces the noise by averaging (Rust welch). Use it for a long, evenly
// timed record.
//
// It computes the mean of complete, one-sided real periodograms. The segment
// length is n = len(window), with hop n - options.Overlap. Supply a periodic
// window. There is no padding. Trailing incomplete samples are ignored. One
// full-length segment is a periodogram. Frequencies are k*rate/n in the unit
// of rate. Interior bins are doubled; DC and the even-length Nyquist bin are
// not. With ScalingDensity the power is divided by rate times the window
// energy: unit of x squared per unit of rate. With ScalingSpectrum it is
// divided by the square of the window sum: unit of x squared.
//
// power needs n/2+1 entries; scratch needs n entries and the table of sine
// and cosine values: 2*n more for float64, 6*n more for float32. Extra
// entries are unchanged.
//
// It gives an *InvalidInputError that names x for non-finite samples or fewer
// than n samples (a *LengthError), rate unless finite and positive, window
// unless its length is in 1..=2^32-1 with finite entries and positive finite
// normalization, and overlap unless less than n. A short buffer gives a
// *LengthError that names power or scratch. Input errors leave outputs
// unchanged. An unrepresentable power sum or result gives an *OverflowError
// and may leave partial output. At most 2^32-1 segments are supported.
func ComputeWelch[T Float](x []T, rate T, window []T, options WelchOptions, power []T, scratch []T) error {
	if _, err := welchNormalization(rate, window, options); err != nil {
		return err
	}
	if err := welchBuffer("x", len(window), len(x)); err != nil {
		return err
	}
	if err := welchSamples(x); err != nil {
		return err
	}
	state, err := NewWelch(rate, window, options, power, scratch)
	if err != nil {
		return err
	}
	if err := state.Push(x); err != nil {
		return err
	}
	_, err = state.Finish()
	return err
}

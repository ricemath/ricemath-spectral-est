package spectralest

import (
	"math"
	"strconv"
)

// Tapers selects the Slepian tapers of the multitaper functions.
type Tapers[T Float] struct {
	// HalfBandwidth is the time-bandwidth product n*W (no unit).
	HalfBandwidth T
	// Count is the number of tapers, in 1..=n.
	Count int
}

// Weighting selects how the multitaper functions combine the tapers.
type Weighting int

const (
	// WeightingEqual gives every taper the weight 1.
	WeightingEqual Weighting = iota
	// WeightingAdaptive uses the adaptive weights of Thomson (1982).
	WeightingAdaptive
)

// String gives the name of the weighting.
func (w Weighting) String() string {
	switch w {
	case WeightingEqual:
		return "Equal"
	case WeightingAdaptive:
		return "Adaptive"
	default:
		return "Weighting(" + strconv.Itoa(int(w)) + ")"
	}
}

// MultitaperUncertainty holds the output slices of MultitaperU. Each slice
// takes n/2+1 values.
type MultitaperUncertainty[T Float] struct {
	// StdDev is the standard deviation of the power, in the unit of power.
	StdDev []T
	// Bias is the mean excess of the power from the noise, in the unit of power.
	Bias []T
	// DegreesOfFreedom is the equivalent degrees of freedom of each bin.
	DegreesOfFreedom []T
}

func overflowMT() error { return &OverflowError{Function: "multitaper"} }

// finiteMT converts value to T. A nonfinite value gives an OverflowError.
func finiteMT[T Float](value float64) (T, error) {
	result := fromF64[T](value)
	if isFinite(value) && isFinite(result) {
		return result, nil
	}
	return 0, overflowMT()
}

func buffer(name string, needed, found int) error {
	if found < needed {
		return lengthErr(name, needed, found)
	}
	return nil
}

// checkMT checks the arguments that all functions share and gives the number
// of bins, n/2+1.
func checkMT[T Float](x []T, rate T, tapers Tapers[T]) (int, error) {
	if !isFinite(rate) || rate <= 0 {
		return 0, invalid("rate", "must be finite and positive")
	}
	n := len(x)
	if n == 0 || overU32(n) {
		return 0, invalid("x", "length must be in 1..=u32::MAX")
	}
	for _, v := range x {
		if !isFinite(v) {
			return 0, invalid("x", "each sample must be finite")
		}
	}
	if tapers.Count == 0 || tapers.Count > n {
		return 0, invalid("tapers", "count must be in 1..=n")
	}
	half := toF64(tapers.HalfBandwidth)
	if !(isFinite(half) && half > 0.0 && half < realOf(n)/2.0) {
		return 0, invalid("tapers", "half_bandwidth must be in (0, n/2)")
	}
	return n/2 + 1, nil
}

// neededMT gives the scratch size count*(n+4) + 3*n + 2*n, or an overflow.
func neededMT(n, count int) (int, error) {
	if n > math.MaxInt/(count+5) || count > math.MaxInt/(n+4) {
		return 0, overflowMT()
	}
	total := count*(n+4) + 5*n
	if total < 0 {
		return 0, overflowMT()
	}
	return total, nil
}

// workMT is the scratch of the multitaper functions, cut into its parts.
type workMT struct {
	tapers, ratios []float64
	re, im, weight []float64
	table          []float64
}

// reduce gives k*j mod n for n > 0, and 0 for n = 0.
func reduce(k, j, n int) int {
	if n == 0 {
		return 0
	}
	return int(uint64(k) * uint64(j) % uint64(n))
}

// advance gives (r + step) mod n for r and step below n.
func advance(r, step, n int) int {
	if v := r + step; v < n {
		return v
	}
	return r + step - n
}

// exact gives (sin, cos) of 2 pi r / n, with exact values at the quadrants.
func exact(r, n int) (sin, cosine float64) {
	size := max(n, 1)
	switch {
	case r == 0:
		return 0.0, 1.0
	case 2*r == size:
		return 0.0, -1.0
	case 4*r == size:
		return 1.0, 0.0
	case 4*r == 3*size:
		return -1.0, 0.0
	}
	return math.Sincos(2 * math.Pi * float64(r) / float64(size))
}

// fillTable fills a table of 2*n values with (sin, cos) of 2 pi r / n.
func fillTable(table []float64, n int) {
	for r := 0; r < n && 2*r+1 < len(table); r++ {
		table[2*r], table[2*r+1] = exact(r, n)
	}
}

// lookup reads (sin, cos) for the position r from a table of fillTable.
func lookup(table []float64, r int) (sin, cosine float64) {
	if 2*r+1 >= len(table) {
		return 0, 0
	}
	return table[2*r], table[2*r+1]
}

func prepare[T Float](n int, tapers Tapers[T], scratch []float64) (*workMT, error) {
	count := tapers.Count
	total, err := neededMT(n, count)
	if err != nil {
		return nil, err
	}
	if err := buffer("scratch", total, len(scratch)); err != nil {
		return nil, err
	}
	used := scratch[:total]
	block := used[:n*count]
	rest := used[n*count:]
	w := &workMT{tapers: block, ratios: rest[:count]}
	rest = rest[count:]
	dpssWork := rest[:3*n]
	rest = rest[3*n:]
	w.re, w.im, w.weight = rest[:count], rest[count:2*count], rest[2*count:3*count]
	w.table = rest[3*count:][:2*n]
	fillTable(w.table, n)
	if err := Dpss(toF64(tapers.HalfBandwidth), count, block, w.ratios, dpssWork); err != nil {
		return nil, err
	}
	return w, nil
}

// transforms computes the tapered Fourier sums of bin k for every taper.
func transforms[T Float](x []T, w *workMT, k int) {
	n := len(x)
	step := reduce(k, 1, n)
	for t := range w.re {
		taper := w.tapers[t*n : (t+1)*n]
		sumRe, sumIm := 0.0, 0.0
		r := 0
		for j, v := range x {
			sin, cosine := lookup(w.table, r)
			r = advance(r, step, n)
			weighted := toF64(v) * taper[j]
			sumRe += float64(weighted * cosine)
			sumIm += float64(weighted * sin)
		}
		w.re[t] = sumRe
		w.im[t] = sumIm
	}
}

func single(re, im, rate float64) float64 {
	return (float64(re*re) + float64(im*im)) / rate
}

func (w *workMT) setWeights(s, noise float64) float64 {
	bottom := 0.0
	for i, lambda := range w.ratios {
		denominator := float64(lambda*s) + float64((1.0-lambda)*noise)
		if denominator > 0.0 {
			d := math.Sqrt(lambda) * s / denominator
			w.weight[i] = d * d
		} else {
			w.weight[i] = 0.0
		}
		bottom += w.weight[i]
	}
	return bottom
}

func (w *workMT) weightedMean(rate float64) float64 {
	top := 0.0
	bottom := 0.0
	for i, wt := range w.weight {
		top += float64(wt * single(w.re[i], w.im[i], rate))
		bottom += wt
	}
	return top / bottom
}

// adapt combines the taper values of one bin. It gives the power.
func (w *workMT) adapt(noise, rate float64, adaptive bool) float64 {
	if !adaptive {
		for i := range w.weight {
			w.weight[i] = 1.0
		}
		return w.weightedMean(rate)
	}
	first := min(len(w.re), 2)
	s := 0.0
	for i := range first {
		s += single(w.re[i], w.im[i], rate)
	}
	s /= realOf(first)
	for range 2000 {
		if w.setWeights(s, noise) <= 0.0 {
			break
		}
		next := w.weightedMean(rate)
		change := math.Abs(next - s)
		s = next
		if change <= 1e-13*math.Abs(s) {
			break
		}
	}
	// The weights of the final value are the ones the derivative holds.
	if w.setWeights(s, noise) > 0.0 {
		return w.weightedMean(rate)
	}
	return s
}

// noiseLevel gives the mean square of x divided by the rate.
func noiseLevel[T Float](x []T, rate float64) float64 {
	sum := 0.0
	for _, v := range x {
		sum += float64(toF64(v) * toF64(v))
	}
	return sum / realOf(len(x)) / rate
}

func runMT[T Float](x []T, rate T, tapers Tapers[T], adaptive bool, power []T, scratch []float64) error {
	bins, err := checkMT(x, rate, tapers)
	if err != nil {
		return err
	}
	if err := buffer("power", bins, len(power)); err != nil {
		return err
	}
	w, err := prepare(len(x), tapers, scratch)
	if err != nil {
		return err
	}
	r := toF64(rate)
	noise := noiseLevel(x, r)
	for k := range bins {
		transforms(x, w, k)
		p, err := finiteMT[T](w.adapt(noise, r, adaptive))
		if err != nil {
			return err
		}
		power[k] = p
	}
	return nil
}

// Multitaper gives the power spectral density with equal taper weights (Rust
// multitaper), after Thomson (1982). For each bin k in 0..=n/2 it averages
// |sum_j x[j] h_t[j] exp(-2 pi i j k/n)|^2 / rate over the tapers h_t. The
// unit of power is the unit of x squared per unit of rate. power takes n/2+1
// values. scratch takes count*(n+4) + 5*n float64 values.
//
// It returns an InvalidInputError naming "rate", "x" or "tapers" for a bad
// argument, a LengthError naming "power" or "scratch" for a short buffer, and
// an OverflowError if a result does not fit in T. Input errors leave power
// unchanged.
func Multitaper[T Float](x []T, rate T, tapers Tapers[T], power []T, scratch []float64) error {
	return runMT(x, rate, tapers, false, power, scratch)
}

// MultitaperAdaptive gives the power spectral density with the adaptive
// weights of Thomson (1982) (Rust multitaper_adaptive). The weight of taper t
// is (sqrt(l_t) S / (l_t S + (1 - l_t) N))^2, with the band concentration l_t,
// the noise level N and the power S, which the iteration finds. The unit and
// the buffers are those of Multitaper.
//
// It returns the errors of Multitaper.
func MultitaperAdaptive[T Float](x []T, rate T, tapers Tapers[T], power []T, scratch []float64) error {
	return runMT(x, rate, tapers, true, power, scratch)
}

// lineSums gives the line amplitude of bin k and the sum of the squares of the
// taper sums.
func (w *workMT) lineAmplitude(n int, flats float64) (lineRe, lineIm float64) {
	for t := range w.re {
		s := sumOf(w.tapers[t*n : (t+1)*n])
		lineRe += float64(s * w.re[t] / flats)
		lineIm += float64(s * w.im[t] / flats)
	}
	return lineRe, lineIm
}

func sumOf(v []float64) float64 {
	s := 0.0
	for _, x := range v {
		s += x
	}
	return s
}

func (w *workMT) residual(n int, lineRe, lineIm float64) float64 {
	rest := 0.0
	for t := range w.re {
		s := sumOf(w.tapers[t*n : (t+1)*n])
		dr := w.re[t] - float64(lineRe*s)
		di := w.im[t] - float64(lineIm*s)
		rest += (float64(dr*dr) + float64(di*di))
	}
	return rest
}

// MultitaperFTest gives the F statistic of Thomson (1982) for a line at each
// bin (Rust multitaper_f_test): (count-1) |A|^2 sum(s_t^2) / residual, with the
// line amplitude A and the taper sums s_t. The statistic has no unit. f takes
// n/2+1 values. scratch takes count*(n+4) + 5*n float64 values.
//
// It returns the errors of Multitaper, and an InvalidInputError naming
// "tapers" if Count is below 2. A LengthError names "f" for a short f.
func MultitaperFTest[T Float](x []T, rate T, tapers Tapers[T], f []T, scratch []float64) error {
	bins, err := checkMT(x, rate, tapers)
	if err != nil {
		return err
	}
	if err := buffer("f", bins, len(f)); err != nil {
		return err
	}
	if tapers.Count < 2 {
		return invalid("tapers", "the F-test needs at least 2 tapers")
	}
	n := len(x)
	w, err := prepare(n, tapers, scratch)
	if err != nil {
		return err
	}
	flats := 0.0
	for t := range tapers.Count {
		s := sumOf(w.tapers[t*n : (t+1)*n])
		flats += float64(s * s)
	}
	for k := range bins {
		transforms(x, w, k)
		lineRe, lineIm := w.lineAmplitude(n, flats)
		rest := w.residual(n, lineRe, lineIm)
		top := realOf(tapers.Count-1) * (float64(lineRe*lineRe) + float64(lineIm*lineIm)) * flats
		value := 0.0
		if top != 0.0 {
			v, err := finiteMT[T](top / rest)
			if err != nil {
				return err
			}
			f[k] = v
			continue
		}
		f[k] = fromF64[T](value)
	}
	return nil
}

// sigma gives the standard deviation of sample i; a single value serves all.
func sigma[T Float](stdDev []T, i int) float64 {
	switch {
	case i < len(stdDev):
		return toF64(stdDev[i])
	case len(stdDev) > 0:
		return toF64(stdDev[0])
	}
	return 0.0
}

// bin holds the results of one bin of MultitaperU.
type binU struct{ std, bias, dof float64 }

// uncertaintyBin gives the uncertainty of bin k after adapt.
func uncertaintyBin[T Float](w *workMT, stdDev []T, n, k int, rate float64) binU {
	total := sumOf(w.weight)
	squares := 0.0
	for _, wt := range w.weight {
		squares += float64(wt * wt)
	}
	variance, expected := 0.0, 0.0
	step := reduce(k, 1, n)
	r := 0
	for j := range n {
		sin, cosine := lookup(w.table, r)
		r = advance(r, step, n)
		s := sigma(stdDev, j)
		gradient := 0.0
		for t, wt := range w.weight {
			h := w.tapers[t*n+j]
			gradient += float64(wt * 2.0 * h * (float64(w.re[t]*cosine) + float64(w.im[t]*sin)))
			expected += float64(wt * h * h * s * s)
		}
		g := gradient * s / total / rate
		variance += float64(g * g)
	}
	factor := 2.0
	if k == 0 || (n%2 == 0 && k == n/2) {
		factor = 1.0
	}
	return binU{
		std:  math.Sqrt(variance),
		bias: expected / total / rate,
		dof:  factor * total * total / squares,
	}
}

// checkU checks the arguments that MultitaperU adds to the shared checks.
func checkU[T Float](n, bins int, stdDev, power []T, u MultitaperUncertainty[T]) error {
	if err := buffer("power", bins, len(power)); err != nil {
		return err
	}
	if len(stdDev) != 1 && len(stdDev) != n {
		return lengthErr("std_dev", n, len(stdDev))
	}
	for _, v := range stdDev {
		if !isFinite(v) || v < 0 {
			return invalid("std_dev", "each value must be finite and nonnegative")
		}
	}
	if err := buffer("uncertainty.std_dev", bins, len(u.StdDev)); err != nil {
		return err
	}
	if err := buffer("uncertainty.bias", bins, len(u.Bias)); err != nil {
		return err
	}
	return buffer("uncertainty.degrees_of_freedom", bins, len(u.DegreesOfFreedom))
}

// MultitaperU gives the power of Multitaper (WeightingEqual) or
// MultitaperAdaptive (WeightingAdaptive), with its uncertainty from the
// standard deviation of the samples (Rust multitaper_u). The power has the
// bits of the plain function. stdDev has one value for all samples or n
// values, in the unit of x. The linear error propagation gives
// uncertainty.StdDev (unit of power), uncertainty.Bias (the mean excess of
// the power from the noise, unit of power) and uncertainty.DegreesOfFreedom
// (no unit). Each output takes n/2+1 values.
//
// It returns the errors of Multitaper, a LengthError naming "std_dev" unless
// its length is 1 or n, an InvalidInputError naming "std_dev" for a negative
// or nonfinite value, and a LengthError naming an "uncertainty." field for a
// short slice.
func MultitaperU[T Float](x []T, stdDev []T, rate T, tapers Tapers[T], weighting Weighting,
	power []T, uncertainty MultitaperUncertainty[T], scratch []float64,
) error {
	bins, err := checkMT(x, rate, tapers)
	if err != nil {
		return err
	}
	n := len(x)
	if err := checkU(n, bins, stdDev, power, uncertainty); err != nil {
		return err
	}
	w, err := prepare(n, tapers, scratch)
	if err != nil {
		return err
	}
	r := toF64(rate)
	noise := noiseLevel(x, r)
	for k := range bins {
		transforms(x, w, k)
		p, err := finiteMT[T](w.adapt(noise, r, weighting == WeightingAdaptive))
		if err != nil {
			return err
		}
		power[k] = p
		b := uncertaintyBin(w, stdDev, n, k, r)
		if err := storeU(uncertainty, k, b); err != nil {
			return err
		}
	}
	return nil
}

// storeU writes the results of one bin. A result that does not fit gives an
// OverflowError.
func storeU[T Float](u MultitaperUncertainty[T], k int, b binU) error {
	std, err := finiteMT[T](b.std)
	if err != nil {
		return err
	}
	u.StdDev[k] = std
	bias, err := finiteMT[T](b.bias)
	if err != nil {
		return err
	}
	u.Bias[k] = bias
	dof, err := finiteMT[T](b.dof)
	if err != nil {
		return err
	}
	u.DegreesOfFreedom[k] = dof
	return nil
}

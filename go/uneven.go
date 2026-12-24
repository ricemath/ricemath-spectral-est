package spectralest

// This file ports src/uneven.rs: the Lomb-Scargle power for samples at uneven
// times. At each frequency f the model is an optional constant plus Terms
// harmonics, cos(2 pi j f t) and sin(2 pi j f t) for j = 1 to Terms. The fit is
// weighted least squares with the weights 1/stdDev^2. The power is
// 1 - chi2(waves)/chi2(no waves), where "no waves" is the weighted mean (when
// FitMean is true) or zero. The errors of two samples are independent.

import "math"

const (
	lsMaxTerms     = 4                  // the most harmonics that the functions accept
	lsMaxCols      = 2 * lsMaxTerms     // the most wave columns of the model
	lsMaxMultiples = 2 * lsMaxTerms     // the most harmonic multiples in the Gram matrix
	lsPivot        = 1e-12              // a pivot below this part of its diagonal marks a dependent column
	lsMaxPower     = lsMaxMultiples + 1 // length of the sum arrays by multiple
)

// LombScargle is the model of the fit (Rust LombScargle).
type LombScargle struct {
	Terms   int  // the number of harmonics, from 1 to 4; one term is the classical method
	FitMean bool // true to fit a constant (the weighted mean) in both models
}

// LombScargleUncertainty holds the caller-owned uncertainty outputs of
// LombScargleU (Rust LombScargleUncertainty). Each slice needs one entry for
// each frequency.
type LombScargleUncertainty[T Float] struct {
	StdDev []T // standard uncertainty of the power from the first derivative
	Bias   []T // expected power of pure noise: wave columns over the degrees of freedom
}

func lsOverflow() error { return &OverflowError{Function: "lomb_scargle"} }

// lsFinite converts v to T. It gives OverflowError when v or the result is not finite.
func lsFinite[T Float](v float64) (T, error) {
	r := fromF64[T](v)
	if math.IsNaN(v) || math.IsInf(v, 0) || !isFinite(r) {
		return 0, lsOverflow()
	}
	return r, nil
}

// lsSigma gives the standard uncertainty of sample j, or the first one, or NaN.
func lsSigma[T Float](stdDev []T, j int) float64 {
	switch {
	case j < len(stdDev):
		return float64(stdDev[j])
	case len(stdDev) > 0:
		return float64(stdDev[0])
	}
	return math.NaN()
}

func lsWeight[T Float](stdDev []T, j int) float64 {
	s := lsSigma(stdDev, j)
	return 1 / (s * s)
}

func lsValue[T Float](v []T, j int) float64 {
	if j < len(v) {
		return float64(v[j])
	}
	return math.NaN()
}

// lsPrep holds the checked inputs and the sums that do not depend on the frequency.
type lsPrep struct {
	ybar  float64 // the weighted mean of y, or 0
	base  float64 // chi2 without waves
	total float64 // the sum of the weights
}

func lsCheckOptions(options LombScargle) error {
	if options.Terms >= 1 && options.Terms <= lsMaxTerms {
		return nil
	}
	return invalid("options", "terms must be from 1 to 4")
}

func lsMeanColumns(options LombScargle) int {
	if options.FitMean {
		return 1
	}
	return 0
}

func lsAll[T Float](v []T, ok func(T) bool) bool {
	for _, x := range v {
		if !ok(x) {
			return false
		}
	}
	return true
}

// lsCheckInputs runs the checks of the Rust prepare, in its order.
func lsCheckInputs[T Float](t, y, stdDev, frequencies []T, options LombScargle) error {
	if err := lsCheckOptions(options); err != nil {
		return err
	}
	n := len(t)
	if len(y) != n {
		return lengthErr("y", n, len(y))
	}
	needed := 2*options.Terms + lsMeanColumns(options) + 1
	if n < needed {
		return lengthErr("t", needed, n)
	}
	if len(stdDev) != 1 && len(stdDev) != n {
		return lengthErr("std_dev", n, len(stdDev))
	}
	if !lsAll(stdDev, func(s T) bool { return isFinite(s) && s > 0 }) {
		return invalid("std_dev", "each value must be finite and above 0")
	}
	if !lsAll(t, isFinite[T]) {
		return invalid("t", "each time must be finite")
	}
	if !lsAll(y, isFinite[T]) {
		return invalid("y", "each value must be finite")
	}
	if !lsAll(frequencies, func(f T) bool { return isFinite(f) && f >= 0 }) {
		return invalid("frequencies", "each frequency must be finite and not negative")
	}
	return nil
}

func lsPrepare[T Float](t, y, stdDev, frequencies []T, options LombScargle) (lsPrep, error) {
	if err := lsCheckInputs(t, y, stdDev, frequencies, options); err != nil {
		return lsPrep{}, err
	}
	n := len(t)
	total, weighted := 0.0, 0.0
	for j := 0; j < n; j++ {
		w := lsWeight(stdDev, j)
		total += w
		weighted += float64(w * lsValue(y, j))
	}
	finiteSums := !math.IsInf(total, 0) && !math.IsNaN(total) && total > 0 &&
		!math.IsInf(weighted, 0) && !math.IsNaN(weighted)
	if !finiteSums {
		return lsPrep{}, invalid("std_dev", "the weights do not fit in f64")
	}
	ybar := 0.0
	if options.FitMean {
		ybar = weighted / total
	}
	base := 0.0
	for j := 0; j < n; j++ {
		d := lsValue(y, j) - ybar
		base += float64(float64(lsWeight(stdDev, j)*d) * d)
	}
	if math.IsInf(base, 0) || math.IsNaN(base) || base <= 0 {
		return lsPrep{}, invalid("y", "the samples have no variance to explain")
	}
	return lsPrep{ybar: ybar, base: base, total: total}, nil
}

func lsCheckLen(name string, needed, found int) error {
	if found < needed {
		return lengthErr(name, needed, found)
	}
	return nil
}

// lsSums holds the weighted sums at one frequency, by harmonic multiple.
type lsSums struct {
	c  [lsMaxPower]float64     // sum w cos(2 pi m f t); entry 0 is the sum of the weights
	s  [lsMaxPower]float64     // sum w sin(2 pi m f t); entry 0 is 0
	yc [lsMaxTerms + 1]float64 // sum w yc cos(2 pi j f t) with yc = y - mean
	ys [lsMaxTerms + 1]float64 // sum w yc sin(2 pi j f t)
}

func newLsSums(total float64) *lsSums {
	var s lsSums
	s.c[0] = total
	return &s
}

// column gives the sum of the weights times the column a (even: cosine, odd: sine).
func (s *lsSums) column(a int) float64 {
	if a%2 == 0 {
		return s.c[a/2+1]
	}
	return s.s[a/2+1]
}

// cross gives the sum of the weights times the column a times yc.
func (s *lsSums) cross(a int) float64 {
	if a%2 == 0 {
		return s.yc[a/2+1]
	}
	return s.ys[a/2+1]
}

// gram gives the sum of the weights times the columns a and b, by the
// product-to-sum rules.
func (s *lsSums) gram(a, b int) float64 {
	ja, jb := a/2+1, b/2+1
	sum := ja + jb
	diff := ja - jb
	if diff < 0 {
		diff = -diff
	}
	signed := -s.s[diff]
	if ja >= jb {
		signed = s.s[diff]
	}
	cd, cs, ss := s.c[diff], s.c[sum], s.s[sum]
	switch {
	case a%2 == 0 && b%2 == 0:
		return midpoint(cd, cs)
	case a%2 == 1 && b%2 == 1:
		return 0.5 * (cd - cs)
	case a%2 == 1:
		return midpoint(ss, signed)
	}
	return 0.5 * (ss - signed)
}

// lsFit is the result of the weighted fit at one frequency.
type lsFit struct {
	power     float64
	explained float64
	base      float64
	beta      [lsMaxCols]float64 // the coefficients of the centred wave columns
	centre    [lsMaxCols]float64 // the weighted mean of each wave column (0 without a mean)
	rank      int                // the number of wave columns that the fit keeps
}

// lsCholesky factors the Gram matrix. A column that depends on the earlier
// ones is dropped. It gives the factor and the dropped marks.
func lsCholesky(gram *[lsMaxCols * lsMaxCols]float64, q int) (l [lsMaxCols * lsMaxCols]float64, dropped [lsMaxCols]bool) {
	for i := 0; i < q; i++ {
		for j := 0; j <= i; j++ {
			s := gram[i*lsMaxCols+j]
			for k := 0; k < j; k++ {
				s -= float64(l[i*lsMaxCols+k] * l[j*lsMaxCols+k])
			}
			switch {
			case i == j:
				diag := gram[i*lsMaxCols+i]
				if s > lsPivot*diag && diag > 0 {
					l[i*lsMaxCols+i] = math.Sqrt(s)
					continue
				}
				l[i*lsMaxCols+i] = 1
				dropped[i] = true
				for k := 0; k < i; k++ {
					l[i*lsMaxCols+k] = 0
				}
			case dropped[j]:
				l[i*lsMaxCols+j] = 0
			default:
				l[i*lsMaxCols+j] = s / l[j*lsMaxCols+j]
			}
		}
	}
	return l, dropped
}

// lsSolve does the forward and the back substitution. It gives beta, the
// explained sum of squares and the rank.
func lsSolve(sums *lsSums, l *[lsMaxCols * lsMaxCols]float64, dropped [lsMaxCols]bool, q int) (beta [lsMaxCols]float64, explained float64, rank int) {
	var z [lsMaxCols]float64
	for i := 0; i < q; i++ {
		if dropped[i] {
			continue
		}
		rank++
		s := sums.cross(i)
		for k := 0; k < i; k++ {
			s -= float64(l[i*lsMaxCols+k] * z[k])
		}
		z[i] = s / l[i*lsMaxCols+i]
		explained += float64(z[i] * z[i])
	}
	for i := q - 1; i >= 0; i-- {
		if dropped[i] {
			continue
		}
		s := z[i]
		for k := i + 1; k < q; k++ {
			s -= float64(l[k*lsMaxCols+i] * beta[k])
		}
		beta[i] = s / l[i*lsMaxCols+i]
	}
	return beta, explained, rank
}

func lsClamp01(v float64) float64 {
	if v < 0 {
		return 0
	}
	if v > 1 {
		return 1
	}
	return v
}

func lsFitAt(sums *lsSums, base float64, options LombScargle) lsFit {
	q := 2 * options.Terms
	w := sums.c[0]
	var centre [lsMaxCols]float64
	if options.FitMean {
		for a := 0; a < q; a++ {
			centre[a] = sums.column(a) / w
		}
	}
	var gram [lsMaxCols * lsMaxCols]float64
	for a := 0; a < q; a++ {
		for b := 0; b < q; b++ {
			gram[a*lsMaxCols+b] = sums.gram(a, b) - float64(float64(w*centre[a])*centre[b])
		}
	}
	l, dropped := lsCholesky(&gram, q)
	beta, explained, rank := lsSolve(sums, &l, dropped, q)
	power := explained / base
	if !math.IsNaN(power) {
		power = lsClamp01(power)
	}
	return lsFit{power: power, explained: explained, base: base, beta: beta, centre: centre, rank: rank}
}

func lsDirectSums[T Float](t, y, stdDev []T, prep lsPrep, f float64, terms int) *lsSums {
	sums := newLsSums(0)
	for j, tj := range t {
		w := lsWeight(stdDev, j)
		d := lsValue(y, j) - prep.ybar
		x := float64(tj)
		sums.c[0] += w
		for m := 1; m <= 2*terms; m++ {
			s, c := math.Sincos(2 * math.Pi * float64(m) * f * x)
			sums.c[m] += float64(w * c)
			sums.s[m] += float64(w * s)
			if m <= terms {
				sums.yc[m] += float64(float64(w*d) * c)
				sums.ys[m] += float64(float64(w*d) * s)
			}
		}
	}
	return sums
}

// NewLombScargle gives the Lomb-Scargle power at each frequency that you ask
// for, for samples at uneven times (Rust lomb_scargle). Use it to look for a
// period in irregular data.
//
// t are the times, y the values and stdDev the standard uncertainty of each
// value (one per sample, or one for all; each finite and above 0). The weights
// are 1/stdDev^2. The power is 1 - chi2(waves)/chi2(no waves), from 0 to 1
// and without unit. frequencies are in cycles per unit of t, finite and not
// negative, in any order. power needs at least one entry for each frequency.
// The sums use float64 inside. A column that the data cannot tell from the
// others adds nothing to the power.
//
// Errors: InvalidInputError naming options (Terms not from 1 to 4); LengthError
// naming y, t or std_dev (wrong length, or fewer than 2*Terms+FitMean+1
// samples); InvalidInputError naming std_dev, t, y or frequencies (a value
// that is not finite, a std_dev not above 0, or a negative frequency) or y (no
// variance to explain); LengthError naming power (too short); OverflowError
// when a result does not fit in T. On an error power is unchanged.
func NewLombScargle[T Float](t, y, stdDev, frequencies []T, options LombScargle, power []T) error {
	prep, err := lsPrepare(t, y, stdDev, frequencies, options)
	if err != nil {
		return err
	}
	if err := lsCheckLen("power", len(frequencies), len(power)); err != nil {
		return err
	}
	// Check every result before the first write: an error leaves power unchanged.
	results := make([]float64, 0, len(frequencies))
	for _, f := range frequencies {
		sums := lsDirectSums(t, y, stdDev, prep, float64(f), options.Terms)
		p := lsFitAt(sums, prep.base, options).power
		if _, err := lsFinite[T](p); err != nil {
			return err
		}
		results = append(results, p)
	}
	for k, p := range results {
		power[k] = fromF64[T](p)
	}
	return nil
}

// FastScratchLen gives the length of the scratch buffer, in float64, that
// LombScargleFast needs for count frequencies (Rust fast_scratch_len): the
// grid length twice, plus 6*Terms*count.
//
// Errors: InvalidInputError naming options (Terms not from 1 to 4);
// InvalidInputError naming frequencies when count is below 2; OverflowError
// when the length does not fit.
func FastScratchLen(count int, options LombScargle) (int, error) {
	if err := lsCheckOptions(options); err != nil {
		return 0, err
	}
	if count < 2 {
		return 0, invalid("frequencies", "the fast method needs 2 frequencies")
	}
	grid, err := spreadGridLen(count)
	if err != nil {
		return 0, err
	}
	per := 6 * options.Terms
	if count > math.MaxInt/per || count*per > math.MaxInt-2*grid {
		return 0, lsOverflow()
	}
	return count*per + 2*grid, nil
}

// lsEvenGrid gives the first frequency and the step of an evenly spaced list.
func lsEvenGrid[T Float](frequencies []T) (first, step float64, err error) {
	k := len(frequencies)
	last := 0.0
	if k > 0 {
		first, last = float64(frequencies[0]), float64(frequencies[k-1])
	}
	step = (last - first) / float64(max(k-1, 1))
	bad := invalid("frequencies", "the frequencies must rise by an equal step")
	if math.IsNaN(step) || math.IsInf(step, 0) || step <= 0 {
		return 0, 0, bad
	}
	limit := 16 * toF64(epsilon[T]()) * math.Max(step, last)
	for i, f := range frequencies {
		if math.Abs(float64(f)-(first+float64(i)*step)) > limit {
			return 0, 0, bad
		}
	}
	return first, step, nil
}

// lsFastSums builds the sums at frequency number k from the transforms.
func lsFastSums(rest []float64, count, k int, prep lsPrep, terms int) *lsSums {
	sums := newLsSums(prep.total)
	for m := 1; m <= 2*terms; m++ {
		base := (m - 1) * 2 * count
		sums.c[m] = rest[base+k]
		sums.s[m] = rest[base+count+k]
	}
	for j := 1; j <= terms; j++ {
		base := (2*terms + j - 1) * 2 * count
		sums.yc[j] = rest[base+k]
		sums.ys[j] = rest[base+count+k]
	}
	return sums
}

// lsFastBlocks runs the 3*Terms transforms of the fast method.
func lsFastBlocks[T Float](t, y, stdDev, frequencies []T, prep lsPrep, terms int, scratch []float64) []float64 {
	count := len(frequencies)
	first, step, _ := lsEvenGrid(frequencies)
	grid, _ := spreadGridLen(count)
	gre, gim := scratch[:grid], scratch[grid:2*grid]
	rest := scratch[2*grid:]
	t0 := math.Inf(1)
	for _, v := range t {
		t0 = math.Min(t0, float64(v))
	}
	for block := 0; block < 3*terms; block++ {
		chunk := rest[block*2*count : (block+1)*2*count]
		multiple := block + 1
		if block >= 2*terms {
			multiple = block - 2*terms + 1
		}
		withY := block >= 2*terms
		coeff := func(j int) float64 {
			w := lsWeight(stdDev, j)
			if withY {
				return float64(w * (lsValue(y, j) - prep.ybar))
			}
			return w
		}
		m := float64(multiple)
		spreadTransform(t, t0, coeff, m*first, m*step, gre, gim, chunk[:count], chunk[count:])
	}
	return rest
}

// LombScargleFast gives the same result as NewLombScargle, computed quickly,
// when the frequencies are evenly spaced (Rust lomb_scargle_fast). Use it for
// a large number of frequencies.
//
// The result agrees with NewLombScargle to about 1e-10 for well-posed input.
// The method spreads the weighted samples on a periodic grid, applies an FFT
// and builds the least-squares sums of every harmonic from them. frequencies
// must rise by an equal step (to 16 times the machine epsilon of T, relative
// to the larger of the step and the last one), at least 2 of them. scratch
// needs FastScratchLen entries; its content on return is not defined. The
// power has no unit.
//
// Errors: the errors of NewLombScargle; InvalidInputError naming frequencies
// when they are not evenly spaced; LengthError naming scratch when it is too
// short. On an error power is unchanged.
func LombScargleFast[T Float](t, y, stdDev, frequencies []T, options LombScargle, power []T, scratch []float64) error {
	prep, err := lsPrepare(t, y, stdDev, frequencies, options)
	if err != nil {
		return err
	}
	count := len(frequencies)
	needed, err := FastScratchLen(count, options)
	if err != nil {
		return err
	}
	if err := lsCheckLen("power", count, len(power)); err != nil {
		return err
	}
	if _, _, err := lsEvenGrid(frequencies); err != nil {
		return err
	}
	if err := lsCheckLen("scratch", needed, len(scratch)); err != nil {
		return err
	}
	rest := lsFastBlocks(t, y, stdDev, frequencies, prep, options.Terms, scratch)
	results := make([]float64, count)
	for k := range results {
		results[k] = lsFitAt(lsFastSums(rest, count, k, prep, options.Terms), prep.base, options).power
		if _, err := lsFinite[T](results[k]); err != nil {
			return err
		}
	}
	for k, p := range results {
		power[k] = fromF64[T](p)
	}
	return nil
}

// lsDerivativeStd gives the first-derivative standard uncertainty of the
// power at one frequency.
func lsDerivativeStd[T Float](t, y, stdDev []T, prep lsPrep, f float64, options LombScargle, result *lsFit) float64 {
	q := 2 * options.Terms
	residual := math.Max(result.base-result.explained, 0)
	variance := 0.0
	for j, tj := range t {
		s := lsSigma(stdDev, j)
		w := 1 / (s * s)
		yc := lsValue(y, j) - prep.ybar
		x := float64(tj)
		model := 0.0
		for a := 0; a < q; a++ {
			sin, cos := math.Sincos(2 * math.Pi * float64(a/2+1) * f * x)
			phi := sin
			if a%2 == 0 {
				phi = cos
			}
			model += float64(result.beta[a] * (phi - result.centre[a]))
		}
		dResidual := float64(float64(2*w) * (yc - model))
		dBase := float64(2*w) * yc
		slope := (float64(residual*dBase) - float64(result.base*dResidual)) / float64(result.base*result.base)
		variance += float64(float64(slope*slope) * s * s)
	}
	return math.Sqrt(variance)
}

// LombScargleU gives the Lomb-Scargle power with its uncertainty and its noise
// bias (Rust lomb_scargle_u). Use it when the samples have a known error.
//
// stdDev gives both the weights (as in NewLombScargle) and the independent
// standard uncertainty of each sample. The power is not linear in y, so the
// uncertainty is a first-order result: the derivative of
// 1 - chi2(waves)/chi2(no waves) with respect to each y, with the weights and
// the model columns held. A power near 0 has no symmetric uncertainty. The
// bias is the mean power of pure noise, rank/(samples - FitMean), where rank
// is the number of wave columns that the fit keeps. It is returned and not
// subtracted. The power has the same bits as NewLombScargle. Power, uncertainty
// and bias have no unit.
//
// Errors: the errors of NewLombScargle; LengthError naming uncertainty.std_dev
// or uncertainty.bias when too short. After an OverflowError the outputs are
// not defined.
func LombScargleU[T Float](t, y, stdDev, frequencies []T, options LombScargle, power []T, uncertainty LombScargleUncertainty[T]) error {
	prep, err := lsPrepare(t, y, stdDev, frequencies, options)
	if err != nil {
		return err
	}
	count := len(frequencies)
	if err := lsCheckLen("power", count, len(power)); err != nil {
		return err
	}
	if err := lsCheckLen("uncertainty.std_dev", count, len(uncertainty.StdDev)); err != nil {
		return err
	}
	if err := lsCheckLen("uncertainty.bias", count, len(uncertainty.Bias)); err != nil {
		return err
	}
	dof := float64(len(t)) - float64(lsMeanColumns(options))
	for k, fk := range frequencies {
		f := float64(fk)
		sums := lsDirectSums(t, y, stdDev, prep, f, options.Terms)
		result := lsFitAt(sums, prep.base, options)
		spread := lsDerivativeStd(t, y, stdDev, prep, f, options, &result)
		if power[k], err = lsFinite[T](result.power); err != nil {
			return err
		}
		if uncertainty.StdDev[k], err = lsFinite[T](spread); err != nil {
			return err
		}
		if uncertainty.Bias[k], err = lsFinite[T](float64(result.rank) / dof); err != nil {
			return err
		}
	}
	return nil
}

// lsIncBeta gives the regularised incomplete beta function I_x(a, b) for
// a, b > 0 and 0 <= x <= 1.
func lsIncBeta(x, a, b float64) float64 {
	if x <= 0 {
		return 0
	}
	if x >= 1 {
		return 1
	}
	lg := func(v float64) float64 { r, _ := math.Lgamma(v); return r }
	front := math.Exp(lg(a+b) - lg(a) - lg(b) + float64(a*math.Log(x)) + float64(b*math.Log(1-x)))
	if x < (a+1)/(a+b+2) {
		return float64(front*lsBetaFraction(x, a, b)) / a
	}
	return 1 - float64(front*lsBetaFraction(1-x, b, a))/b
}

// lsBetaFraction is the continued fraction of the incomplete beta function
// (modified Lentz method).
func lsBetaFraction(x, a, b float64) float64 {
	const tiny = 1e-300
	guard := func(v float64) float64 {
		if math.Abs(v) < tiny {
			return tiny
		}
		return v
	}
	qab, qap, qam := a+b, a+1, a-1
	c := 1.0
	d := 1 / guard(1-float64(qab*x)/qap)
	h := d
	for i := 1; i <= 500; i++ {
		m := float64(i)
		m2 := 2 * m
		even := float64(float64(m*(b-m))*x) / float64((qam+m2)*(a+m2))
		d = 1 / guard(1+float64(even*d))
		c = guard(1 + even/c)
		h *= float64(d * c)
		odd := -float64(float64((a+m)*(qab+m))*x) / float64((a+m2)*(qap+m2))
		d = 1 / guard(1+float64(odd*d))
		c = guard(1 + odd/c)
		delta := float64(d * c)
		h *= delta
		if math.Abs(delta-1) < 1e-16 {
			break
		}
	}
	return h
}

// FalseAlarmProbability tells you how likely it is that pure noise gives a
// Lomb-Scargle power as high as the one you see (Rust false_alarm_probability).
// A small number means that the peak is probably real.
//
// For Gaussian noise the power at one fixed frequency follows a beta
// distribution with Terms and (samples - FitMean - 2*Terms)/2 as its shape
// numbers. The result is the upper tail of that distribution, a probability
// from 0 to 1 without unit. It is for one frequency chosen before the data are
// seen. To search a band, count the independent frequencies M and use
// 1 - (1-p)^M.
//
// Errors: InvalidInputError naming power when it is not finite or not in 0 to
// 1; InvalidInputError naming options when Terms is not from 1 to 4;
// LengthError naming samples when it is not above 2*Terms+FitMean;
// OverflowError when the result does not fit in T.
func FalseAlarmProbability[T Float](power T, samples int, options LombScargle) (T, error) {
	if err := lsCheckOptions(options); err != nil {
		return 0, err
	}
	p := float64(power)
	if !isFinite(power) || p < 0 || p > 1 {
		return 0, invalid("power", "the power must be from 0 to 1")
	}
	used := 2*options.Terms + lsMeanColumns(options)
	if samples <= used {
		return 0, lengthErr("samples", used+1, samples)
	}
	a := float64(options.Terms)
	b := (float64(samples) - float64(used)) / 2
	return lsFinite[T](lsIncBeta(1-p, b, a))
}

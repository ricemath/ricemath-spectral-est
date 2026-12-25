package spectralest

// This file ports src/lightcurve.rs: the structure function, the correlation
// functions and the excess variance of light curves with uneven times. All
// sums use float64, as in the Rust code.

import (
	"math"
	"sort"
)

// StructureEstimator selects the estimator of StructureFunction.
type StructureEstimator int

// The two estimators of the structure function.
const (
	// RootMeanSquare uses the mean of the squared differences.
	RootMeanSquare StructureEstimator = iota
	// MeanAbsolute uses the mean of the absolute differences.
	MeanAbsolute
)

// Interpolate selects which series InterpolatedCrossCorrelation interpolates.
type Interpolate int

// The three interpolation modes.
const (
	// InterpolateFirst interpolates the first series.
	InterpolateFirst Interpolate = iota
	// InterpolateSecond interpolates the second series.
	InterpolateSecond
	// InterpolateBoth averages the two passes.
	InterpolateBoth
)

func lcInvalid(name, reason string) error {
	return &InvalidInputError{Name: name, Reason: reason}
}

func lcAllFinite[T Float](name string, v []T) error {
	for _, x := range v {
		if !isFinite(x) {
			return lcInvalid(name, "each value must be finite")
		}
	}
	return nil
}

func lcSameLength(name string, expected, found int) error {
	if expected != found {
		return &LengthError{Name: name, Expected: expected, Found: found}
	}
	return nil
}

func lcSigma[T Float](s []T, i int) float64 {
	if len(s) == 1 {
		return toF64(s[0])
	}
	if i < len(s) {
		return toF64(s[i])
	}
	return 0
}

func lcCheckStdDev[T Float](name string, s []T, n int) error {
	if len(s) != 1 && len(s) != n {
		return &LengthError{Name: name, Expected: n, Found: len(s)}
	}
	for _, x := range s {
		if !isFinite(x) || x < 0 {
			return lcInvalid(name, "each value must be finite and 0 or more")
		}
	}
	return nil
}

func lcCheckEdges[T Float](edges []T, allowNegative bool) error {
	if len(edges) < 2 {
		return lcInvalid("lag_edges", "at least 2 edges are needed")
	}
	if err := lcAllFinite("lag_edges", edges); err != nil {
		return lcInvalid("lag_edges", "each edge must be finite")
	}
	if !allowNegative && edges[0] < 0 {
		return lcInvalid("lag_edges", "each edge must be 0 or more")
	}
	for i := 0; i+1 < len(edges); i++ {
		if edges[i] >= edges[i+1] || math.IsNaN(float64(edges[i])) || math.IsNaN(float64(edges[i+1])) {
			return lcInvalid("lag_edges", "the edges must increase strictly")
		}
	}
	return nil
}

// lcBinOf gives the bin of a lag, or -1 when the lag is outside the edges.
func lcBinOf[T Float](edges []T, lag float64) int {
	p := sort.Search(len(edges), func(i int) bool { return toF64(edges[i]) > lag })
	if p == 0 || p >= len(edges) {
		return -1
	}
	return p - 1
}

// lcZero clears the work values and the pair counts.
func lcZero(work []float64, pairs []uint64) {
	for i := range work {
		work[i] = 0
	}
	for i := range pairs {
		pairs[i] = 0
	}
}

// lcStructureFinish turns the sums of each bin into the squared structure
// function with the noise taken out.
func lcStructureFinish[T Float](squared []T, pairs []uint64, work []float64, estimator StructureEstimator) {
	for k := range squared {
		squared[k] = 0
		if pairs[k] == 0 {
			continue
		}
		count := float64(pairs[k])
		sd2, sabs, sn := work[3*k], work[3*k+1], work[3*k+2]
		noise := sn / count
		var v float64
		if estimator == RootMeanSquare {
			v = sd2/count - noise
		} else {
			a := sabs / count
			v = math.Pi/2*a*a - noise
		}
		squared[k] = fromF64[T](v)
	}
}

// StructureFunction computes the first-order structure function of a series
// with the noise taken out. squared and pairs hold one value for each bin of
// lagEdges; work holds 3 values for each bin. The outputs do not change on an
// error.
func StructureFunction[T Float](t, y, stdDev, lagEdges []T, estimator StructureEstimator,
	squared []T, pairs []uint64, work []float64,
) error {
	if err := lcSameLength("y", len(t), len(y)); err != nil {
		return err
	}
	if len(t) < 2 {
		return lcInvalid("t", "at least 2 samples are needed")
	}
	if err := lcAllFinite("t", t); err != nil {
		return err
	}
	if err := lcAllFinite("y", y); err != nil {
		return err
	}
	if err := lcCheckStdDev("std_dev", stdDev, len(t)); err != nil {
		return err
	}
	if err := lcCheckEdges(lagEdges, false); err != nil {
		return err
	}
	m := len(lagEdges) - 1
	if err := lcSameLength("squared", m, len(squared)); err != nil {
		return err
	}
	if err := lcSameLength("pairs", m, len(pairs)); err != nil {
		return err
	}
	if len(work) < 3*m {
		return &LengthError{Name: "work", Expected: 3 * m, Found: len(work)}
	}
	work = work[:3*m]
	lcZero(work, pairs)
	for i := range t {
		si := lcSigma(stdDev, i)
		for j := i + 1; j < len(t); j++ {
			lag := math.Abs(toF64(t[j]) - toF64(t[i]))
			k := lcBinOf(lagEdges, lag)
			if k < 0 {
				continue
			}
			d := toF64(y[j]) - toF64(y[i])
			sj := lcSigma(stdDev, j)
			pairs[k]++
			work[3*k] += d * d
			work[3*k+1] += math.Abs(d)
			work[3*k+2] += si*si + sj*sj
		}
	}
	lcStructureFinish(squared, pairs, work, estimator)
	return nil
}

func lcCheckSeries[T Float](tn string, t []T, yn string, y []T) error {
	if err := lcSameLength(yn, len(t), len(y)); err != nil {
		return err
	}
	if len(t) < 2 {
		return lcInvalid(tn, "at least 2 samples are needed")
	}
	if err := lcAllFinite(tn, t); err != nil {
		return err
	}
	return lcAllFinite(yn, y)
}

// lcInterpolate gives the linear interpolation of (ts, ys) at x, and false
// when x is outside the series.
func lcInterpolate[T Float](ts, ys []T, x float64) (float64, bool) {
	first, last := toF64(ts[0]), toF64(ts[len(ts)-1])
	if x < first || x > last {
		return 0, false
	}
	p := sort.Search(len(ts), func(i int) bool { return toF64(ts[i]) > x })
	if p >= len(ts) {
		return toF64(ys[len(ys)-1]), true
	}
	i := p - 1
	t0, t1 := toF64(ts[i]), toF64(ts[p])
	y0, y1 := toF64(ys[i]), toF64(ys[p])
	return y0 + (y1-y0)*((x-t0)/(t1-t0)), true
}

func lcPass[T Float](ts, ys, tq, yq []T, shift float64, minPairs int) (float64, int, bool) {
	var us, vs []float64
	for k := range tq {
		if u, ok := lcInterpolate(ts, ys, toF64(tq[k])+shift); ok {
			us = append(us, u)
			vs = append(vs, toF64(yq[k]))
		}
	}
	n := len(us)
	if n < minPairs {
		return 0, 0, false
	}
	var su, sv float64
	for i := range us {
		su += us[i]
		sv += vs[i]
	}
	mu, mv := su/float64(n), sv/float64(n)
	var suu, svv, suv float64
	for i := range us {
		suu += (us[i] - mu) * (us[i] - mu)
		svv += (vs[i] - mv) * (vs[i] - mv)
		suv += (us[i] - mu) * (vs[i] - mv)
	}
	if suu <= 0 || svv <= 0 {
		return 0, 0, false
	}
	return suv / math.Sqrt(suu*svv), n, true
}

// InterpolatedCrossCorrelation computes the Pearson coefficient of two series
// for each lag, after linear interpolation of one or both series. The times of
// each series must increase strictly. A lag with fewer than minPairs pairs
// gives 0 and 0 pairs.
func InterpolatedCrossCorrelation[T Float](tA, a, tB, b, lags []T, mode Interpolate,
	minPairs int, correlation []T, pairs []int,
) error {
	if err := lcCheckSeries("t_a", tA, "a", a); err != nil {
		return err
	}
	if err := lcCheckSeries("t_b", tB, "b", b); err != nil {
		return err
	}
	for _, s := range []struct {
		name string
		t    []T
	}{{"t_a", tA}, {"t_b", tB}} {
		for i := 0; i+1 < len(s.t); i++ {
			if s.t[i] >= s.t[i+1] || math.IsNaN(float64(s.t[i])) || math.IsNaN(float64(s.t[i+1])) {
				return lcInvalid(s.name, "the times must increase strictly")
			}
		}
	}
	if err := lcAllFinite("lags", lags); err != nil {
		return err
	}
	if minPairs < 3 {
		return lcInvalid("min_pairs", "must be 3 or more")
	}
	if err := lcSameLength("correlation", len(lags), len(correlation)); err != nil {
		return err
	}
	if err := lcSameLength("pairs", len(lags), len(pairs)); err != nil {
		return err
	}
	for i, l := range lags {
		lag := toF64(l)
		one := func(first bool) (float64, int, bool) {
			if first {
				return lcPass(tA, a, tB, b, -lag, minPairs)
			}
			return lcPass(tB, b, tA, a, lag, minPairs)
		}
		var r float64
		var n int
		var ok bool
		switch mode {
		case InterpolateFirst:
			r, n, ok = one(true)
		case InterpolateSecond:
			r, n, ok = one(false)
		case InterpolateBoth:
			r1, n1, ok1 := one(true)
			r2, n2, ok2 := one(false)
			if ok1 && ok2 {
				r, n, ok = (r1+r2)/2, min(n1, n2), true
			}
		}
		if !ok {
			r, n = 0, 0
		}
		correlation[i] = fromF64[T](r)
		pairs[i] = n
	}
	return nil
}

func lcMoments[T Float](name string, y, s []T) (float64, float64, error) {
	n := float64(len(y))
	var sum float64
	for _, v := range y {
		sum += toF64(v)
	}
	mean := sum / n
	var vs, ns float64
	for i, v := range y {
		vs += (toF64(v) - mean) * (toF64(v) - mean)
		ns += lcSigma(s, i) * lcSigma(s, i)
	}
	net := vs/n - ns/n
	if net > 0 {
		return mean, math.Sqrt(net), nil
	}
	return 0, 0, lcInvalid(name, "the variance minus the noise variance must be above 0")
}

// lcCheckCorrelationOutputs checks the lengths of the outputs for m bins.
func lcCheckCorrelationOutputs(m, correlation, stdErr, pairs, work int) error {
	if err := lcSameLength("correlation", m, correlation); err != nil {
		return err
	}
	if err := lcSameLength("std_err", m, stdErr); err != nil {
		return err
	}
	if err := lcSameLength("pairs", m, pairs); err != nil {
		return err
	}
	if work < 2*m {
		return &LengthError{Name: "work", Expected: 2 * m, Found: work}
	}
	return nil
}

// lcCorrelationFinish writes the mean and the standard error of each bin.
func lcCorrelationFinish[T Float](correlation, stdErr []T, pairs []uint64, work []float64) {
	m := len(pairs)
	for k := 0; k < m; k++ {
		correlation[k], stdErr[k] = 0, 0
		if pairs[k] < 2 {
			continue
		}
		count := float64(pairs[k])
		correlation[k] = fromF64[T](work[2*k])
		stdErr[k] = fromF64[T](math.Sqrt(work[2*k+1] / (count * (count - 1))))
	}
}

// DiscreteCorrelation computes the discrete correlation function of two
// series with noise, for the lag bins of lagEdges (a lag is t_b - t_a).
// correlation, stdErr and pairs hold one value for each bin; work holds 2
// values for each bin.
func DiscreteCorrelation[T Float](tA, a, stdDevA, tB, b, stdDevB, lagEdges []T,
	correlation, stdErr []T, pairs []uint64, work []float64,
) error {
	if err := lcCheckSeries("t_a", tA, "a", a); err != nil {
		return err
	}
	if err := lcCheckSeries("t_b", tB, "b", b); err != nil {
		return err
	}
	if err := lcCheckStdDev("std_dev_a", stdDevA, len(a)); err != nil {
		return err
	}
	if err := lcCheckStdDev("std_dev_b", stdDevB, len(b)); err != nil {
		return err
	}
	if err := lcCheckEdges(lagEdges, true); err != nil {
		return err
	}
	m := len(lagEdges) - 1
	if err := lcCheckCorrelationOutputs(m, len(correlation), len(stdErr), len(pairs), len(work)); err != nil {
		return err
	}
	abar, da, err := lcMoments("a", a, stdDevA)
	if err != nil {
		return err
	}
	bbar, db, err := lcMoments("b", b, stdDevB)
	if err != nil {
		return err
	}
	scale := da * db
	work = work[:2*m]
	lcZero(work, pairs)
	for i := range tA {
		x := toF64(a[i]) - abar
		for j := range tB {
			lag := toF64(tB[j]) - toF64(tA[i])
			k := lcBinOf(lagEdges, lag)
			if k < 0 {
				continue
			}
			u := x * (toF64(b[j]) - bbar) / scale
			pairs[k]++
			count := float64(pairs[k])
			// Welford update of the mean and of the sum of squares about the mean.
			delta := u - work[2*k]
			work[2*k] += delta / count
			work[2*k+1] += delta * (u - work[2*k])
		}
	}
	lcCorrelationFinish(correlation, stdErr, pairs, work)
	return nil
}

// ExcessVariance is the result of ExcessVarianceOf. The two fractional
// variability fields are valid only when HasFractional is true.
type ExcessVariance[T Float] struct {
	Mean, Variance, NoiseVariance, ExcessVariance, Normalized, NormalizedStdErr T
	FractionalVariability, FractionalVariabilityStdErr                          T
	HasFractional                                                               bool
}

// ExcessVarianceOf computes the excess variance and the fractional
// variability of a series with noise (Vaughan et al. 2003).
func ExcessVarianceOf[T Float](y, stdDev []T) (ExcessVariance[T], error) {
	var zero ExcessVariance[T]
	length := len(y)
	if length < 2 {
		return zero, lcInvalid("y", "at least 2 samples are needed")
	}
	if err := lcAllFinite("y", y); err != nil {
		return zero, err
	}
	if err := lcCheckStdDev("std_dev", stdDev, length); err != nil {
		return zero, err
	}
	n := float64(length)
	var sum float64
	for _, v := range y {
		sum += toF64(v)
	}
	mean := sum / n
	if mean == 0 {
		return zero, lcInvalid("y", "the mean must not be 0")
	}
	var vs, ms float64
	for i, v := range y {
		vs += (toF64(v) - mean) * (toF64(v) - mean)
		ms += lcSigma(stdDev, i) * lcSigma(stdDev, i)
	}
	variance := vs / (n - 1)
	msq := ms / n
	excess := variance - msq
	m2 := mean * mean
	norm := excess / m2
	f2 := math.Max(norm, 0)
	q1 := math.Sqrt(2/n) * msq / m2
	q2 := math.Sqrt(msq/n) * 2 * math.Sqrt(f2) / math.Abs(mean)
	normErr := math.Sqrt(q1*q1 + q2*q2)
	r := ExcessVariance[T]{
		Mean: fromF64[T](mean), Variance: fromF64[T](variance),
		NoiseVariance: fromF64[T](msq), ExcessVariance: fromF64[T](excess),
		Normalized: fromF64[T](norm), NormalizedStdErr: fromF64[T](normErr),
	}
	if excess > 0 {
		f := math.Sqrt(norm)
		a := math.Sqrt(1/(2*n)) * msq / (m2 * f)
		b := math.Sqrt(msq/n) / math.Abs(mean)
		r.FractionalVariability = fromF64[T](f)
		r.FractionalVariabilityStdErr = fromF64[T](math.Sqrt(a*a + b*b))
		r.HasFractional = true
	}
	return r, nil
}

// CorrelationInterval holds the two errors of a correlation coefficient.
type CorrelationInterval[T Float] struct {
	LowerError, UpperError T
}

// CorrelationIntervalOf gives the Fisher z errors of a correlation
// coefficient r found from pairs pairs (Alexander 2013, Eq. 5 to 8).
func CorrelationIntervalOf[T Float](r T, pairs int) (CorrelationInterval[T], error) {
	var zero CorrelationInterval[T]
	rv := toF64(r)
	if math.IsNaN(rv) || math.IsInf(rv, 0) || math.Abs(rv) >= 1 {
		return zero, lcInvalid("r", "|r| must be finite and below 1")
	}
	if pairs < 4 {
		return zero, lcInvalid("pairs", "at least 4 pairs are needed")
	}
	m := float64(pairs) - 1
	r2 := rv * rv
	z := 0.5 * math.Log((1+rv)/(1-rv))
	zbar := z + rv/(2*m)*
		(1+(5+r2)/(4*m)+(11+2*r2+3*r2*r2)/(8*m*m))
	sz2 := 1 / m *
		(1 + (4-r2)/(2*m) + (22-6*r2-3*r2*r2)/(6*m*m))
	sz := math.Sqrt(sz2)
	return CorrelationInterval[T]{
		LowerError: fromF64[T](math.Abs(math.Tanh(zbar-sz) - rv)),
		UpperError: fromF64[T](math.Abs(math.Tanh(zbar+sz) - rv)),
	}, nil
}

package spectralest

// This file ports src/drw.rs: the damped random walk (the CAR(1) process).
// All functions compute in float64 and return T, as in the Rust code.

import "math"

// DampedRandomWalk holds the long-term standard deviation and the damping
// time of a damped random walk. Each function checks both values.
type DampedRandomWalk[T Float] struct {
	StdDev, Tau T
}

// DrwMean is the result of DrwFitMean.
type DrwMean[T Float] struct {
	Mean, StdErr, LogLikelihood T
}

// drwNotNaN gives an overflow error of function when an exact overflow made v NaN.
func drwNotNaN(function string, v float64) (float64, error) {
	if math.IsNaN(v) {
		return 0, &OverflowError{Function: function}
	}
	return v, nil
}

func drwPositive(name string, v float64) (float64, error) {
	if !math.IsNaN(v) && !math.IsInf(v, 0) && v > 0 {
		return v, nil
	}
	return 0, lcInvalid(name, "must be finite and above 0")
}

func drwNonNegative(name string, v float64) (float64, error) {
	if !math.IsNaN(v) && !math.IsInf(v, 0) && v >= 0 {
		return v, nil
	}
	return 0, lcInvalid(name, "must be finite and not negative")
}

// DrwFromDrivingAmplitude converts a driving amplitude sigma_hat to a walk.
func DrwFromDrivingAmplitude[T Float](sigmaHat, tau T) (DampedRandomWalk[T], error) {
	var zero DampedRandomWalk[T]
	s, err := drwPositive("sigma_hat", toF64(sigmaHat))
	if err != nil {
		return zero, err
	}
	tau64, err := drwPositive("tau", toF64(tau))
	if err != nil {
		return zero, err
	}
	return DampedRandomWalk[T]{StdDev: fromF64[T](s * math.Sqrt(tau64/2)), Tau: tau}, nil
}

// DrwFromSfInfinity converts the structure function at infinity to a walk.
func DrwFromSfInfinity[T Float](sfInfinity, tau T) (DampedRandomWalk[T], error) {
	var zero DampedRandomWalk[T]
	s, err := drwPositive("sf_infinity", toF64(sfInfinity))
	if err != nil {
		return zero, err
	}
	if _, err = drwPositive("tau", toF64(tau)); err != nil {
		return zero, err
	}
	return DampedRandomWalk[T]{StdDev: fromF64[T](s / math.Sqrt2), Tau: tau}, nil
}

func drwParts[T Float](w DampedRandomWalk[T]) (float64, float64, error) {
	s, err := drwPositive("walk.std_dev", toF64(w.StdDev))
	if err != nil {
		return 0, 0, err
	}
	tau, err := drwPositive("walk.tau", toF64(w.Tau))
	return s, tau, err
}

// drwSetup checks a lag (isLag) or a frequency, the walk and, when u is set,
// the uncertainties. A lag comes back as its absolute value.
func drwSetup[T Float](x T, isLag bool, w DampedRandomWalk[T], stdDevU, tauU T, u bool) (xv, s, tau, us, ut float64, err error) {
	xv = toF64(x)
	if isLag {
		if math.IsNaN(xv) || math.IsInf(xv, 0) {
			return 0, 0, 0, 0, 0, lcInvalid("lag", "must be finite")
		}
		xv = math.Abs(xv)
	} else if xv, err = drwNonNegative("frequency", xv); err != nil {
		return
	}
	if s, tau, err = drwParts(w); err != nil || !u {
		return
	}
	if us, err = drwNonNegative("std_dev_u", toF64(stdDevU)); err == nil {
		ut, err = drwNonNegative("tau_u", toF64(tauU))
	}
	return
}

// DrwCovariance gives sigma^2 exp(-|lag| / tau).
func DrwCovariance[T Float](lag T, walk DampedRandomWalk[T]) (T, error) {
	l, s, tau, _, _, err := drwSetup(lag, true, walk, 0, 0, false)
	if err != nil {
		return 0, err
	}
	v, err := drwNotNaN("drw_covariance", s * s * math.Exp(-l/tau))
	if err != nil {
		return 0, err
	}
	return fromF64[T](v), nil
}

// DrwCovarianceU gives the covariance and its first-order uncertainty.
func DrwCovarianceU[T Float](lag T, walk DampedRandomWalk[T], stdDevU, tauU T) (T, T, error) {
	l, s, tau, us, ut, err := drwSetup(lag, true, walk, stdDevU, tauU, true)
	if err != nil {
		return 0, 0, err
	}
	e := math.Exp(-l / tau)
	ds := 2 * s * e
	dt := s * s * e * l / (tau * tau)
	return fromF64[T](s * s * e), fromF64[T](math.Hypot(ds*us, dt*ut)), nil
}

// DrwStructureFunction gives sqrt(2) sigma sqrt(1 - exp(-|lag| / tau)).
func DrwStructureFunction[T Float](lag T, walk DampedRandomWalk[T]) (T, error) {
	l, s, tau, _, _, err := drwSetup(lag, true, walk, 0, 0, false)
	if err != nil {
		return 0, err
	}
	v, err := drwNotNaN("drw_structure_function", math.Sqrt2 * s * math.Sqrt(-math.Expm1(-l/tau)))
	if err != nil {
		return 0, err
	}
	return fromF64[T](v), nil
}

// DrwStructureFunctionU gives the structure function and its uncertainty.
func DrwStructureFunctionU[T Float](lag T, walk DampedRandomWalk[T], stdDevU, tauU T) (T, T, error) {
	l, s, tau, us, ut, err := drwSetup(lag, true, walk, stdDevU, tauU, true)
	if err != nil {
		return 0, 0, err
	}
	u := -math.Expm1(-l / tau)
	if u == 0 {
		return 0, 0, nil
	}
	root := math.Sqrt(u)
	r2 := math.Sqrt2
	ds := r2 * root
	dt := -r2 * s * math.Exp(-l/tau) * l / (tau * tau) / (2 * root)
	return fromF64[T](r2 * s * root), fromF64[T](math.Hypot(ds*us, dt*ut)), nil
}

// DrwPower gives the one-sided power density 4 sigma^2 tau / (1 + (2 pi tau f)^2).
func DrwPower[T Float](frequency T, walk DampedRandomWalk[T]) (T, error) {
	f, s, tau, _, _, err := drwSetup(frequency, false, walk, 0, 0, false)
	if err != nil {
		return 0, err
	}
	a := 2 * math.Pi * tau * f
	v, err := drwNotNaN("drw_power", 4 * s * s * tau / (1 + a*a))
	if err != nil {
		return 0, err
	}
	return fromF64[T](v), nil
}

// DrwPowerU gives the power density and its first-order uncertainty.
func DrwPowerU[T Float](frequency T, walk DampedRandomWalk[T], stdDevU, tauU T) (T, T, error) {
	f, s, tau, us, ut, err := drwSetup(frequency, false, walk, stdDevU, tauU, true)
	if err != nil {
		return 0, 0, err
	}
	a := 2 * math.Pi * tau * f
	d := 1 + a*a
	ds := 8 * s * tau / d
	dt := 4 * s * s * (1 - a*a) / (d * d)
	return fromF64[T](4 * s * s * tau / d), fromF64[T](math.Hypot(ds*us, dt*ut)), nil
}

func drwPowerLawArgs(frequency, amplitude, bend, lo, hi float64) (float64, error) {
	for _, c := range []struct {
		name string
		v    float64
	}{{"frequency", frequency}, {"amplitude", amplitude}, {"bend_frequency", bend}} {
		if _, err := drwPositive(c.name, c.v); err != nil {
			return 0, err
		}
	}
	for _, v := range []float64{lo, hi} {
		if math.IsNaN(v) || math.IsInf(v, 0) {
			return 0, lcInvalid("slope", "must be finite")
		}
	}
	return frequency / bend, nil
}

// BendingPowerLaw gives A x^-lo / (1 + x^(hi - lo)) with x = frequency / bend.
func BendingPowerLaw[T Float](frequency, amplitude, bendFrequency, slopeLow, slopeHigh T) (T, error) {
	lo, hi := toF64(slopeLow), toF64(slopeHigh)
	x, err := drwPowerLawArgs(toF64(frequency), toF64(amplitude), toF64(bendFrequency), lo, hi)
	if err != nil {
		return 0, err
	}
	if hi <= lo {
		return 0, lcInvalid("slope_high", "must be above slope_low")
	}
	v, err := drwNotNaN("bending_power_law", toF64(amplitude) * math.Pow(x, -lo) / (1 + math.Pow(x, hi-lo)))
	if err != nil {
		return 0, err
	}
	return fromF64[T](v), nil
}

// BrokenPowerLaw gives A x^-slope, with the low slope up to the break.
func BrokenPowerLaw[T Float](frequency, amplitude, breakFrequency, slopeLow, slopeHigh T) (T, error) {
	lo, hi := toF64(slopeLow), toF64(slopeHigh)
	x, err := drwPowerLawArgs(toF64(frequency), toF64(amplitude), toF64(breakFrequency), lo, hi)
	if err != nil {
		return 0, err
	}
	slope := hi
	if x <= 1 {
		slope = lo
	}
	v, err := drwNotNaN("broken_power_law", toF64(amplitude) * math.Pow(x, -slope))
	if err != nil {
		return 0, err
	}
	return fromF64[T](v), nil
}

type drwSamples[T Float] struct {
	t, y, s []T
}

func newDrwSamples[T Float](t, y, s []T, needY bool) (drwSamples[T], error) {
	d := drwSamples[T]{t, y, s}
	n := len(t)
	if n == 0 {
		return d, lcInvalid("t", "needs at least 1 sample")
	}
	if needY && len(y) != n {
		return d, &LengthError{Name: "y", Expected: n, Found: len(y)}
	}
	if len(s) != 1 && len(s) != n {
		return d, &LengthError{Name: "std_dev", Expected: n, Found: len(s)}
	}
	const increasing = "must be finite and strictly increasing"
	if lcAllFinite("t", t) != nil || lcIncreasing("t", increasing, t) != nil {
		return d, lcInvalid("t", increasing)
	}
	if lcAllFinite("y", y) != nil {
		return d, lcInvalid("y", "must be finite")
	}
	for _, v := range s {
		if !isFinite(v) || v < 0 {
			return d, lcInvalid("std_dev", "each value must be finite and not negative")
		}
	}
	return d, nil
}

func (d drwSamples[T]) sigma(i int) float64 { return lcSigma(d.s, i) }
func (d drwSamples[T]) dt(i int) float64    { return toF64(d.t[i+1]) - toF64(d.t[i]) }

func drwStepState(p, f, s2, sigma2, dt, tau float64) (float64, float64) {
	r := math.Exp(-dt / tau)
	oneMinusR2 := -math.Expm1(-2 * dt / tau)
	return r, sigma2*oneMinusR2 + r*r*p*s2/f
}

func drwCheckF(f float64) (float64, error) {
	if !math.IsNaN(f) && !math.IsInf(f, 0) && f > 0 {
		return f, nil
	}
	return 0, &OverflowError{Function: "drw_log_likelihood"}
}

func drwLikelihood64[T Float](d drwSamples[T], mean, sigma, tau float64) (float64, error) {
	sigma2 := sigma * sigma
	h, p, sum := 0.0, sigma2, 0.0
	for i := range d.t {
		s := d.sigma(i)
		f, err := drwCheckF(p + s*s)
		if err != nil {
			return 0, err
		}
		z := toF64(d.y[i]) - mean
		v := z - h
		sum -= (math.Log(2*math.Pi*f) + v*v/f) / 2
		if i+1 < len(d.t) {
			r, pn := drwStepState(p, f, s*s, sigma2, d.dt(i), tau)
			h = r * (h + p/f*v)
			p = pn
		}
	}
	return sum, nil
}

func drwMeanArg[T Float](mean T) (float64, error) {
	m := toF64(mean)
	if math.IsNaN(m) || math.IsInf(m, 0) {
		return 0, lcInvalid("mean", "must be finite")
	}
	return m, nil
}

// drwMeanWalk checks the mean, then the walk.
func drwMeanWalk[T Float](mean T, walk DampedRandomWalk[T]) (m, sigma, tau float64, err error) {
	if m, err = drwMeanArg(mean); err != nil {
		return
	}
	sigma, tau, err = drwParts(walk)
	return
}

// DrwLogLikelihood gives the exact log likelihood of an uneven light curve
// (Kelly et al. 2009, Eq. 6 to 12).
func DrwLogLikelihood[T Float](t, y, stdDev []T, mean T, walk DampedRandomWalk[T]) (T, error) {
	d, err := newDrwSamples(t, y, stdDev, true)
	if err != nil {
		return 0, err
	}
	m, sigma, tau, err := drwMeanWalk(mean, walk)
	if err != nil {
		return 0, err
	}
	ll, err := drwLikelihood64(d, m, sigma, tau)
	if err != nil {
		return 0, err
	}
	if ll, err = drwNotNaN("drw_log_likelihood", ll); err != nil {
		return 0, err
	}
	return fromF64[T](ll), nil
}

// DrwFitMean gives the best mean, its standard error and the log likelihood.
func DrwFitMean[T Float](t, y, stdDev []T, walk DampedRandomWalk[T]) (DrwMean[T], error) {
	var zero DrwMean[T]
	d, err := newDrwSamples(t, y, stdDev, true)
	if err != nil {
		return zero, err
	}
	sigma, tau, err := drwParts(walk)
	if err != nil {
		return zero, err
	}
	sigma2 := sigma * sigma
	hy, hw, p := 0.0, 0.0, sigma2
	a, b := 0.0, 0.0
	for i := range d.t {
		s := d.sigma(i)
		f, err := drwCheckF(p + s*s)
		if err != nil {
			return zero, err
		}
		v := toF64(d.y[i]) - hy
		w := 1 - hw
		a += w * w / f
		b += w * v / f
		if i+1 < len(d.t) {
			r, pn := drwStepState(p, f, s*s, sigma2, d.dt(i), tau)
			hy = r * (hy + p/f*v)
			hw = r * (hw + p/f*w)
			p = pn
		}
	}
	mean := b / a
	ll, err := drwLikelihood64(d, mean, sigma, tau)
	if err != nil {
		return zero, err
	}
	if _, err := drwNotNaN("drw_fit_mean", mean+1/math.Sqrt(a)+ll); err != nil {
		return zero, err
	}
	return DrwMean[T]{
		Mean: fromF64[T](mean), StdErr: fromF64[T](1 / math.Sqrt(a)), LogLikelihood: fromF64[T](ll),
	}, nil
}

// drwGenerator is SplitMix64 with Box-Muller (the cosine value).
type drwGenerator uint64

func (g *drwGenerator) next() uint64 {
	*g += 0x9E3779B97F4A7C15
	z := uint64(*g)
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
	z = (z ^ (z >> 27)) * 0x94D049BB133111EB
	return z ^ (z >> 31)
}

func (g *drwGenerator) normal() float64 {
	w1, w2 := g.next(), g.next()
	scale := 1.0 / 9007199254740992.0
	u1 := float64((w1>>11)+1) * scale
	u2 := float64(w2>>11) * scale
	return math.Sqrt(-2*math.Log(u1)) * math.Cos(2*math.Pi*u2)
}

// DrwSimulate writes an exact simulation of the walk at the times t, with
// noise of std_dev, into out. The seed fixes the result.
func DrwSimulate[T Float](t, stdDev []T, mean T, walk DampedRandomWalk[T], seed uint64, out []T) error {
	d, err := newDrwSamples(t, nil, stdDev, false)
	if err != nil {
		return err
	}
	if len(out) != len(t) {
		return &LengthError{Name: "out", Expected: len(t), Found: len(out)}
	}
	m, sigma, tau, err := drwMeanWalk(mean, walk)
	if err != nil {
		return err
	}
	rng := drwGenerator(seed)
	q := 0.0
	for i := range out {
		g := rng.normal()
		e := rng.normal()
		if i == 0 {
			q = sigma * g
		} else {
			dt := d.dt(i - 1)
			r := math.Exp(-dt / tau)
			q = r*q + sigma*math.Sqrt(-math.Expm1(-2*dt/tau))*g
		}
		v, err := drwNotNaN("drw_simulate", m+q+d.sigma(i)*e)
		if err != nil {
			return err
		}
		out[i] = fromF64[T](v)
	}
	return nil
}

package spectralest

import (
	"errors"
	"math"
	"slices"
	"testing"
)

// This file replays the welch rows of values.tsv and ports tests/welch.rs.

func welchOpts(overlap int, d Detrend, s Scaling) WelchOptions {
	return WelchOptions{Overlap: overlap, Detrend: d, Scaling: s}
}

// welchWindow makes a periodic window of n points.
func welchWindow[T Float](t *testing.T, kind CosineWindow, n int) []T {
	t.Helper()
	w := make([]T, n)
	must(t, NewCosineWindow(kind, SymmetryPeriodic, w))
	return w
}

func welchReplay[T Float](t *testing.T) {
	call := func(r fixtureRow) ([]T, error) {
		rate := argF[T](t, r, 0)
		n := argInt(t, r, 1)
		detrend, scaling := DetrendConstant, ScalingSpectrum
		if r.Args[4] == "none" {
			detrend = DetrendNone
		}
		if r.Args[5] == "density" {
			scaling = ScalingDensity
		}
		kind := CosineWindowRectangular
		if r.Args[3] == "hann" {
			kind = CosineWindowHann
		}
		window := welchWindow[T](t, kind, n)
		power := make([]T, n/2+1)
		err := ComputeWelch(argList[T](t, r, 6), rate, window, welchOpts(argInt(t, r, 2), detrend, scaling), power, make([]T, 7*n))
		out := make([]T, 0, 2*len(power))
		for k := range power {
			out = append(out, fromF64[T](toF64(rate)*float64(k)/float64(n)))
		}
		return append(out, power...), err
	}
	// The row value lists the frequencies, then the powers.
	rep := replay(t, "welch", 64, call)
	if rep.Rows != 32 {
		t.Fatalf("replayed %d rows, want 32", rep.Rows)
	}
}

func TestWelchFixturesF64(t *testing.T) { welchReplay[float64](t) }

func TestWelchFixturesF32(t *testing.T) { welchReplay[float32](t) }

func TestWelchEnumsHaveNamesAndTheDefaultOptions(t *testing.T) {
	got := []string{
		ScalingDensity.String(), ScalingSpectrum.String(), Scaling(7).String(),
		DetrendNone.String(), DetrendConstant.String(), Detrend(7).String(),
	}
	want := []string{"Density", "Spectrum", "Scaling(7)", "None", "Constant", "Detrend(7)"}
	if !slices.Equal(got, want) {
		t.Fatalf("got %v", got)
	}
	if (WelchOptions{}) != welchOpts(0, DetrendConstant, ScalingDensity) {
		t.Fatal("the zero options are not the Rust default")
	}
}

func welchStream[T Float](t *testing.T) {
	for _, n := range []int{1, 2, 3, 7, 11, 23} {
		x := make([]T, 4*n+3)
		for i := range x {
			x[i] = fromF64[T](math.Sin(float64(i)*0.73) + 0.3)
		}
		w := welchWindow[T](t, CosineWindowHamming, n)
		for _, overlap := range []int{0, n / 2, n - 1} {
			for _, d := range []Detrend{DetrendNone, DetrendConstant} {
				for _, s := range []Scaling{ScalingDensity, ScalingSpectrum} {
					welchStreamCase(t, x, w, welchOpts(overlap, d, s))
				}
			}
		}
	}
}

func welchStreamCase[T Float](t *testing.T, x, w []T, o WelchOptions) {
	t.Helper()
	n := len(w)
	batch := make([]T, n/2+1)
	must(t, ComputeWelch(x, fromF64[T](3), w, o, batch, make([]T, 7*n)))
	for _, block := range []int{1, 2, n + 1, len(x)} {
		out := make([]T, len(batch)+1)
		out[len(batch)] = 42
		state, err := NewWelch(fromF64[T](3), w, o, out, make([]T, 7*n))
		must(t, err)
		must(t, state.Push(nil))
		for i := 0; i < len(x); i += block {
			must(t, state.Push(x[i:min(i+block, len(x))]))
		}
		count, err := state.Finish()
		must(t, err)
		if count != 1+(len(x)-n)/(n-o.Overlap) {
			t.Fatalf("count %d", count)
		}
		if !slices.Equal(out[:len(batch)], batch) || out[len(batch)] != 42 {
			t.Fatalf("n=%d %+v block=%d: %v != %v", n, o, block, out, batch)
		}
	}
}

func TestWelchBlocksHaveTheSameBitsAsBatchAtOtherSizes(t *testing.T) {
	welchStream[float64](t)
	welchStream[float32](t)
}

// welchNamed checks that an error has the type of its kind and the name.
func welchNamed(t *testing.T, err error, name string) {
	t.Helper()
	var invalid *InvalidInputError
	var length *LengthError
	switch {
	case errors.As(err, &invalid):
		if invalid.Name == name {
			return
		}
	case errors.As(err, &length):
		if length.Name == name {
			return
		}
	}
	t.Fatalf("want an error for %q, got %v", name, err)
}

func TestWelchInvalidInputsNameArgumentsAndLeavePowerUnchanged(t *testing.T) {
	out := []float64{42, 42, 42}
	scratch := make([]float64, 12)
	ones := []float64{1, 1, 1, 1}
	o := WelchOptions{}
	nan, inf := math.NaN(), math.Inf(1)
	for _, rate := range []float64{0, -1, nan, inf} {
		welchNamed(t, ComputeWelch(ones, rate, ones, o, out, scratch), "rate")
	}
	for _, w := range [][]float64{{}, {0, 0, 0, 0}, {nan, nan, nan, nan}, {inf, inf, inf, inf}} {
		welchNamed(t, ComputeWelch(ones, 1, w, o, out, scratch), "window")
	}
	welchNamed(t, ComputeWelch(ones[:3], 1, ones, o, out, scratch), "x")
	welchNamed(t, ComputeWelch([]float64{nan, nan, nan, nan}, 1, ones, o, out, scratch), "x")
	welchNamed(t, ComputeWelch(ones, 1, ones, WelchOptions{Overlap: 4}, out, scratch), "overlap")
	welchNamed(t, ComputeWelch(ones, 1, ones, o, nil, scratch), "power")
	welchNamed(t, ComputeWelch(ones, 1, ones, o, out, nil), "scratch")
	if !slices.Equal(out, []float64{42, 42, 42}) {
		t.Fatalf("power changed: %v", out)
	}
}

func TestWelchErrorTypesAreTheRustErrorTypes(t *testing.T) {
	ones := []float64{1, 1, 1, 1}
	out, scratch := make([]float64, 3), make([]float64, 12)
	var invalid *InvalidInputError
	err := ComputeWelch(ones, 0, ones, WelchOptions{}, out, scratch)
	if !errors.As(err, &invalid) || invalid.Name != "rate" || !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("rate: %v", err)
	}
	var length *LengthError
	err = ComputeWelch(ones[:3], 1, ones, WelchOptions{}, out, scratch)
	if !errors.As(err, &length) || length.Name != "x" || length.Expected != 4 || length.Found != 3 {
		t.Fatalf("x: %v", err)
	}
	err = ComputeWelch(ones, 1, ones, WelchOptions{}, out, scratch[:5])
	if !errors.As(err, &length) || length.Name != "scratch" || length.Expected != 12 || length.Found != 5 {
		t.Fatalf("scratch: %v", err)
	}
}

func welchUncertain[T Float](t *testing.T, x, sigma, w []T, o WelchOptions) [4][]T {
	t.Helper()
	bins := len(w)/2 + 1
	p, u, b, d := make([]T, bins), make([]T, bins), make([]T, bins), make([]T, bins)
	err := WelchU(x, sigma, fromF64[T](2), w, o, p,
		WelchUncertainty[T]{StdDev: u, Bias: b, DegreesOfFreedom: d}, make([]T, len(x)+8*len(w)))
	must(t, err)
	return [4][]T{p, u, b, d}
}

func welchValueBits[T Float](t *testing.T) {
	x := make([]T, 19)
	for i := range x {
		x[i] = fromF64[T](math.Cos(float64(i) * 0.43))
	}
	w := []T{1, 1, 1, 1, 1, 1, 1}
	for _, d := range []Detrend{DetrendNone, DetrendConstant} {
		o := welchOpts(5, d, ScalingSpectrum)
		p := make([]T, 4)
		must(t, ComputeWelch(x, fromF64[T](2), w, o, p, make([]T, 80)))
		zero := welchUncertain(t, x, []T{0}, w, o)
		if !slices.Equal(zero[0], p) {
			t.Fatalf("power bits differ: %v %v", zero[0], p)
		}
		for _, v := range append(slices.Clone(zero[1]), zero[2]...) {
			if v != 0 {
				t.Fatalf("zero noise gave %v", v)
			}
		}
		scalar := welchUncertain(t, x, []T{fromF64[T](0.03)}, w, o)
		list := make([]T, len(x))
		for i := range list {
			list[i] = fromF64[T](0.03)
		}
		full := welchUncertain(t, x, list, w, o)
		for i := range scalar {
			if !slices.Equal(scalar[i], full[i]) {
				t.Fatalf("output %d: %v != %v", i, scalar[i], full[i])
			}
		}
		if !slices.Equal(scalar[0], p) {
			t.Fatal("power differs from the batch bits")
		}
	}
}

func TestWelchUncertaintyValuesHaveBatchBitsAndZeroNoiseIsZero(t *testing.T) {
	welchValueBits[float64](t)
	welchValueBits[float32](t)
}

func welchFilled(n int, v float64) []float64 {
	out := make([]float64, n)
	for i := range out {
		out[i] = v
	}
	return out
}

func TestWelchUncertaintyRejectsInvalidStdDevAndShortBuffers(t *testing.T) {
	ones := welchFilled(4, 1)
	for _, sigma := range [][]float64{
		{}, welchFilled(2, 0.1), {-0.1}, {math.NaN()}, {math.Inf(1)}, {0.1, 0.1, -0.1, 0.1},
	} {
		bufs := [4][]float64{welchFilled(3, 42), welchFilled(3, 42), welchFilled(3, 42), welchFilled(3, 42)}
		err := WelchU(ones, sigma, 1, ones, WelchOptions{}, bufs[0],
			WelchUncertainty[float64]{StdDev: bufs[1], Bias: bufs[2], DegreesOfFreedom: bufs[3]}, make([]float64, 12))
		welchNamed(t, err, "std_dev")
		for _, b := range bufs {
			if !slices.Equal(b, welchFilled(3, 42)) {
				t.Fatalf("buffer changed: %v", b)
			}
		}
	}
	names := []string{"power", "uncertainty.std_dev", "uncertainty.bias", "uncertainty.degrees_of_freedom", "scratch"}
	for short, name := range names {
		var bufs [4][]float64
		for i := range bufs {
			bufs[i] = welchFilled(3, 42)
		}
		scratch := welchFilled(20, 0)
		if short < 4 {
			bufs[short] = welchFilled(2, 42)
		} else {
			scratch = welchFilled(19, 0)
		}
		err := WelchU(ones, []float64{0.1}, 1, ones, WelchOptions{}, bufs[0],
			WelchUncertainty[float64]{StdDev: bufs[1], Bias: bufs[2], DegreesOfFreedom: bufs[3]}, scratch)
		welchNamed(t, err, name)
		for i, b := range bufs {
			for _, v := range b {
				if v != 42 {
					t.Fatalf("%s: buffer %d changed: %v", name, i, b)
				}
			}
		}
	}
}

func TestWelchOverlapDerivativesMatchFiniteDifferencesAndBiasIsQuadratic(t *testing.T) {
	x, sigma := make([]float64, 13), make([]float64, 13)
	for i := range x {
		x[i] = math.Sin(float64(i)*0.61) + 0.4
		sigma[i] = 0.01 + float64(i)*0.001
	}
	w := []float64{0.2, 0.7, 1.0, 0.8, 0.3}
	for _, d := range []Detrend{DetrendNone, DetrendConstant} {
		for _, s := range []Scaling{ScalingDensity, ScalingSpectrum} {
			o := welchOpts(4, d, s)
			r := welchUncertain(t, x, sigma, w, o)
			var variance, directBias [3]float64
			for j := range x {
				plus, minus, impulse := slices.Clone(x), slices.Clone(x), make([]float64, len(x))
				plus[j] += 1e-5
				minus[j] -= 1e-5
				impulse[j] = sigma[j]
				var a, b, noise [3]float64
				must(t, ComputeWelch(plus, 2, w, o, a[:], make([]float64, 15)))
				must(t, ComputeWelch(minus, 2, w, o, b[:], make([]float64, 15)))
				must(t, ComputeWelch(impulse, 2, w, o, noise[:], make([]float64, 15)))
				for k := range 3 {
					g := (a[k] - b[k]) / 2e-5 * sigma[j]
					variance[k] += g * g
					directBias[k] += noise[k]
				}
			}
			for k := range 3 {
				if math.Abs(r[1][k]*r[1][k]-variance[k]) >= 1e-12 || math.Abs(r[2][k]-directBias[k]) >= 1e-16 || r[0][k] < 0 {
					t.Fatalf("%v %v bin %d: u2 %v want %v, bias %v want %v", d, s, k, r[1][k]*r[1][k], variance[k], r[2][k], directBias[k])
				}
			}
		}
	}
}

func TestWelchFixedSeedMonteCarloChecksScatterBiasAndDegreesOfFreedom(t *testing.T) {
	x, sigma := make([]float64, 17), make([]float64, 17)
	for i := range x {
		x[i] = math.Sin(float64(i)*0.7) + 0.5
		sigma[i] = 0.002 + float64(i)*0.0001
	}
	w := []float64{0.3, 0.8, 1.0, 0.8, 0.3, 0.1}
	const runs = 6000
	seed := uint64(97)
	for _, d := range []Detrend{DetrendNone, DetrendConstant} {
		o := welchOpts(4, d, ScalingDensity)
		r := welchUncertain(t, x, sigma, w, o)
		var sum, square, noiseSum, whiteSum, whiteSquare [4]float64
		for range runs {
			noise, measured, white := make([]float64, 17), make([]float64, 17), make([]float64, 17)
			for i := range x {
				noise[i] = sigma[i] * normal(&seed)
				measured[i] = x[i] + noise[i]
			}
			for i := range white {
				white[i] = normal(&seed)
			}
			var mp, np, wp [4]float64
			must(t, ComputeWelch(measured, 2, w, o, mp[:], make([]float64, 18)))
			must(t, ComputeWelch(noise, 2, w, o, np[:], make([]float64, 18)))
			must(t, ComputeWelch(white, 2, w, o, wp[:], make([]float64, 18)))
			for k := range 4 {
				diff := mp[k] - r[0][k]
				sum[k] += diff
				square[k] += diff * diff
				noiseSum[k] += np[k]
				whiteSum[k] += wp[k]
				whiteSquare[k] += wp[k] * wp[k]
			}
		}
		for k := range 4 {
			mean := sum[k] / runs
			variance := square[k]/runs - mean*mean
			whiteMean := whiteSum[k] / runs
			whiteVariance := whiteSquare[k]/runs - whiteMean*whiteMean
			dof := 2.0 * whiteMean * whiteMean / whiteVariance
			ok := math.Abs(math.Sqrt(variance)/r[1][k]-1) < 0.06 &&
				math.Abs(mean-r[2][k]) < 5.0*r[1][k]/math.Sqrt(runs) &&
				math.Abs(noiseSum[k]/runs/r[2][k]-1) < 0.06 &&
				math.Abs(dof/r[3][k]-1) < 0.09
			if !ok {
				t.Fatalf("%v bin %d: scatter %v vs %v, mean %v bias %v, dof %v vs %v",
					d, k, math.Sqrt(variance), r[1][k], mean, r[2][k], dof, r[3][k])
			}
		}
	}
}

func TestWelchSingletonAndZeroDetrendedFiltersHaveZeroUncertaintyBiasAndDegrees(t *testing.T) {
	for _, n := range []int{1, 2, 3, 9} {
		x, w := welchFilled(3*n, 2), welchFilled(n, 1)
		r := welchUncertain(t, x, []float64{0.1}, w, WelchOptions{})
		// Subtracting a computed mean can leave roundoff in the value.
		if math.Abs(r[0][0]) > 64*0x1p-104*float64(n) || r[1][0] != 0 || r[2][0] != 0 || r[3][0] != 0 {
			t.Fatalf("n=%d: %v", n, r)
		}
		degrees := welchUncertain(t, x, []float64{0.1}, w, WelchOptions{Detrend: DetrendNone})[3]
		for k, d := range degrees {
			want := 6.0
			if k == 0 || (n%2 == 0 && k == n/2) {
				want = 3.0
			}
			if math.Abs(d-want) >= 1e-12 {
				t.Fatalf("n=%d bin %d: %v want %v", n, k, d, want)
			}
		}
	}
}

func TestWelchDensityObeysParsevalAndSpectrumHasTheWindowGain(t *testing.T) {
	for _, n := range []int{1, 2, 3, 5, 11, 25} {
		w := welchWindow[float64](t, CosineWindowHamming, n)
		x := make([]float64, 3*n+n/2)
		for i := range x {
			x[i] = math.Cos(float64(i) * 0.79)
		}
		var energy, gain float64
		for _, v := range w {
			energy += v * v
			gain += v
		}
		for _, d := range []Detrend{DetrendNone, DetrendConstant} {
			o := welchOpts(n/2, d, ScalingDensity)
			density, spectrum := make([]float64, n/2+1), make([]float64, n/2+1)
			must(t, ComputeWelch(x, 2, w, o, density, make([]float64, 3*n)))
			o.Scaling = ScalingSpectrum
			must(t, ComputeWelch(x, 2, w, o, spectrum, make([]float64, 3*n)))
			total, count := 0.0, 0
			for start := 0; start+n <= len(x); start += n - o.Overlap {
				mean := 0.0
				if d == DetrendConstant {
					for _, v := range x[start : start+n] {
						mean += v
					}
					mean /= float64(n)
				}
				for i, v := range x[start : start+n] {
					total += ((v - mean) * w[i]) * ((v - mean) * w[i]) / energy
				}
				count++
			}
			integrated := 0.0
			for _, v := range density {
				integrated += v
			}
			integrated = integrated * 2.0 / float64(n)
			if math.Abs(integrated-total/float64(count)) >= 1e-12 {
				t.Fatalf("n=%d %v: Parseval %v vs %v", n, d, integrated, total/float64(count))
			}
			for k, s := range spectrum {
				if math.Abs(s-density[k]*2.0*energy/(gain*gain)) >= 1e-12 {
					t.Fatalf("n=%d %v bin %d: gain", n, d, k)
				}
			}
		}
	}
}

func TestWelchInvalidStreamBlocksAreAtomicAndIncompleteStreamsReturnAnError(t *testing.T) {
	p, scratch := welchFilled(3, 42), make([]float64, 12)
	ones := welchFilled(4, 1)
	state, err := NewWelch(1, ones, WelchOptions{}, p, scratch)
	must(t, err)
	must(t, state.Push([]float64{1, 2}))
	welchNamed(t, state.Push([]float64{3, 4, math.NaN()}), "x")
	welchNamed(t, state.Push([]float64{math.Inf(1)}), "x")
	must(t, state.Push([]float64{3, 4}))
	count, err := state.Finish()
	must(t, err)
	if count != 1 {
		t.Fatalf("count %d", count)
	}
	expected := make([]float64, 3)
	must(t, ComputeWelch([]float64{1, 2, 3, 4}, 1, ones, WelchOptions{}, expected, make([]float64, 12)))
	if !slices.Equal(p, expected) {
		t.Fatalf("%v != %v", p, expected)
	}
	for amount := range 4 {
		state, err := NewWelch(1, ones, WelchOptions{}, p, scratch)
		must(t, err)
		must(t, state.Push(ones[:amount]))
		_, err = state.Finish()
		welchNamed(t, err, "x")
	}
}

func TestWelchUncertaintyPreservesBufferTailsAndIgnoresIncompleteSegments(t *testing.T) {
	o := WelchOptions{Overlap: 1, Detrend: DetrendNone}
	x := []float64{1, 2, 3, 4, 5, 6, 7, 100}
	bufs := [4][]float64{welchFilled(4, 42), welchFilled(4, 42), welchFilled(4, 42), welchFilled(4, 42)}
	scratch := welchFilled(25, 42)
	err := WelchU(x, []float64{0.1}, 2, welchFilled(4, 1), o, bufs[0],
		WelchUncertainty[float64]{StdDev: bufs[1], Bias: bufs[2], DegreesOfFreedom: bufs[3]}, scratch)
	must(t, err)
	for i, b := range bufs {
		if b[3] != 42 {
			t.Fatalf("buffer %d tail changed", i)
		}
	}
	if scratch[24] != 42 {
		t.Fatal("scratch tail changed")
	}
	want := welchUncertain(t, x[:7], []float64{0.1}, welchFilled(4, 1), o)
	for i := range want {
		if !slices.Equal(bufs[i][:3], want[i]) {
			t.Fatalf("output %d: %v != %v", i, bufs[i][:3], want[i])
		}
	}
}

func TestWelchExtremeFiniteInputsReturnOverflowWithoutPanics(t *testing.T) {
	o := WelchOptions{Detrend: DetrendNone}
	err := ComputeWelch(welchFilled(2, math.MaxFloat64), 1, welchFilled(2, 1), o, make([]float64, 2), make([]float64, 6))
	if !errors.Is(err, ErrOverflow) {
		t.Fatalf("welch: %v", err)
	}
	two := func() []float64 { return make([]float64, 2) }
	err = WelchU(welchFilled(2, 1), []float64{math.MaxFloat64}, 1, welchFilled(2, 1), o, two(),
		WelchUncertainty[float64]{StdDev: two(), Bias: two(), DegreesOfFreedom: two()}, make([]float64, 16))
	if !errors.Is(err, ErrOverflow) {
		t.Fatalf("welch_u: %v", err)
	}
	spectrum := WelchOptions{Detrend: DetrendNone, Scaling: ScalingSpectrum}
	welchNamed(t, ComputeWelch(welchFilled(2, 1), 1, []float64{1, -1}, spectrum, two(), two()), "window")
	welchNamed(t, ComputeWelch(welchFilled(2, 1), 1, welchFilled(2, 1), WelchOptions{Overlap: math.MaxInt, Detrend: DetrendNone}, two(), two()), "overlap")
}

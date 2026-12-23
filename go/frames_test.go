package spectralest

import (
	"errors"
	"math"
	"strings"
	"testing"
)

// This file ports tests/frames.rs.

// frameHann gives the periodic Hann window of n samples.
func frameHann[T Float](n int) []T {
	w := make([]T, n)
	for j := range w {
		w[j] = T(0.5 - 0.5*math.Cos(2*math.Pi*float64(j)/float64(n)))
	}
	return w
}

// flatten gives the parts of the values as re, im, re, im, ...
func flatten[T Float](v []Complex[T]) []T {
	out := make([]T, 0, 2*len(v))
	for _, c := range v {
		out = append(out, c.Re, c.Im)
	}
	return out
}

func replayFrames[T Float](t *testing.T) {
	t.Helper()
	replay(t, "stft", 128, func(r fixtureRow) ([]T, error) {
		n, hop := argInt(t, r, 0), argInt(t, r, 1)
		x := argList[T](t, r, 2)
		out := make([]Complex[T], len(list(t, r.Value))/2)
		frames, err := Stft(x, frameHann[T](n), hop, out, make([]Complex[T], 2*n))
		if err == nil && frames*(n/2+1) != len(out) {
			t.Errorf("%d frames, %d values", frames, len(out))
		}
		return flatten(out), err
	})
	replay(t, "analytic_signal", 128, func(r fixtureRow) ([]T, error) {
		x := argList[T](t, r, 0)
		out := make([]Complex[T], len(x))
		err := AnalyticSignal(x, out, make([]Complex[T], 2*len(x)))
		return flatten(out), err
	})
}

func TestFramesFixturesF64(t *testing.T) { replayFrames[float64](t) }

func TestFramesFixturesF32(t *testing.T) { replayFrames[float32](t) }

func roundTrip[T Float](t *testing.T) {
	t.Helper()
	eps := toF64(epsilon[T]())
	for _, n := range []int{1, 2, 3, 5, 7, 12, 17, 32} {
		for _, hop := range []int{1, (n + 1) / 2, n} {
			x := make([]T, 3*n+2)
			for i := range x {
				x[i] = T(math.Cos(float64(i) * 0.71))
			}
			w := make([]T, n)
			for j := range w {
				w[j] = T(0.5 + float64(j)/float64(n))
			}
			count := 1 + (len(x)-n)/hop
			spectrum := make([]Complex[T], count*(n/2+1)+1)
			scratch := make([]Complex[T], 2*n)
			if got, err := Stft(x, w, hop, spectrum, scratch); err != nil || got != count {
				t.Fatalf("n %d hop %d: %d, %v", n, hop, got, err)
			}
			if spectrum[len(spectrum)-1] != (Complex[T]{}) {
				t.Errorf("n %d hop %d: Stft wrote past the frames", n, hop)
			}
			spectrum = spectrum[:len(spectrum)-1]
			covered := (count-1)*hop + n
			out := make([]T, len(x)+1)
			for i := range out {
				out[i] = 42
			}
			if got, err := Istft(spectrum, w, hop, out, scratch); err != nil || got != covered {
				t.Fatalf("n %d hop %d: %d, %v", n, hop, got, err)
			}
			for i := range covered {
				if math.Abs(toF64(out[i])-toF64(x[i])) >= 256*eps {
					t.Errorf("n %d hop %d sample %d: %v != %v", n, hop, i, out[i], x[i])
				}
			}
			for _, v := range out[covered:] {
				if v != 42 {
					t.Errorf("n %d hop %d: Istft wrote past the signal", n, hop)
				}
			}
		}
	}
}

func TestInverseRecoversCoveredSamplesAtOtherSizes(t *testing.T) {
	roundTrip[float64](t)
	roundTrip[float32](t)
}

// errNamed checks that err is non-nil and that its text names the input.
func errNamed(t *testing.T, err error, name string) {
	t.Helper()
	if err == nil || !strings.Contains(err.Error(), name) {
		t.Errorf("error %v does not name %q", err, name)
	}
}

func filled(n int, v float64) []Complex[float64] {
	out := make([]Complex[float64], n)
	for i := range out {
		out[i].Re = v
	}
	return out
}

func ones(n int) []float64 {
	out := make([]float64, n)
	for i := range out {
		out[i] = 1
	}
	return out
}

func TestInputErrorsNameArgumentsAndPreserveOutput(t *testing.T) {
	out := filled(12, 42)
	scratch := make([]Complex[float64], 8)
	for _, w := range [][]float64{nil, {math.NaN()}, {math.Inf(1)}} {
		_, err := Stft(ones(4), w, 1, out, scratch)
		errNamed(t, err, "window")
	}
	_, err := Stft(ones(4), ones(4), 0, out, scratch)
	errNamed(t, err, "hop")
	_, err = Stft(ones(1), ones(4), 1, out, scratch)
	errNamed(t, err, "x")
	_, err = Stft([]float64{math.NaN(), 1, 1, 1}, ones(4), 1, out, scratch)
	errNamed(t, err, "x")
	_, err = Stft(ones(4), ones(4), 1, nil, scratch)
	errNamed(t, err, "out")
	_, err = Stft(ones(4), ones(4), 1, out, nil)
	errNamed(t, err, "scratch")
	for _, x := range [][]float64{nil, {math.NaN()}, {math.Inf(1)}} {
		errNamed(t, AnalyticSignal(x, out, scratch), "x")
	}
	errNamed(t, AnalyticSignal(ones(4), nil, scratch), "out")
	errNamed(t, AnalyticSignal(ones(4), out, nil), "scratch")
	for _, v := range out {
		if v.Re != 42 {
			t.Fatal("an input error changed out")
		}
	}
	realOut := []float64{42, 42, 42, 42, 42, 42, 42, 42, 42, 42}
	zeros := func(n int) []Complex[float64] { return make([]Complex[float64], n) }
	_, err = Istft(zeros(6), []float64{0, 1, 1, 1}, 2, realOut, scratch)
	errNamed(t, err, "window")
	_, err = Istft(zeros(6), ones(4), 5, realOut, scratch)
	errNamed(t, err, "hop")
	_, err = Istft(zeros(5), ones(4), 1, realOut, scratch)
	errNamed(t, err, "x")
	_, err = Istft(filled(3, math.NaN()), ones(4), 1, realOut, scratch)
	errNamed(t, err, "x")
	_, err = Istft(zeros(3), ones(4), 1, nil, scratch)
	errNamed(t, err, "out")
	_, err = Istft(zeros(3), ones(4), 1, realOut, nil)
	errNamed(t, err, "scratch")
	for _, v := range realOut {
		if v != 42 {
			t.Fatal("an input error changed the realOut output")
		}
	}
}

// impulseVariance gives the sum of the squared responses to one impulse for
// each sample.
func impulseVariance[T Float](t *testing.T, input []T, stdDev, window []T, hop int, analytic bool, size int) []ComplexVariance[float64] {
	t.Helper()
	direct := make([]ComplexVariance[float64], size)
	out := make([]Complex[T], size)
	scratch := make([]Complex[T], 3*len(input))
	for j := range input {
		impulse := make([]T, len(input))
		impulse[j] = stdDev[0]
		if len(stdDev) != 1 {
			impulse[j] = stdDev[j]
		}
		var err error
		if analytic {
			err = AnalyticSignal(impulse, out, scratch)
		} else {
			_, err = Stft(impulse, window, hop, out, scratch)
		}
		if err != nil {
			t.Fatal(err)
		}
		for i, y := range out {
			re, im := toF64(y.Re), toF64(y.Im)
			direct[i].Re += re * re
			direct[i].Im += im * im
			direct[i].Covariance += re * im
		}
	}
	return direct
}

func uncertaintyCase[T Float](t *testing.T, n int, analytic bool) {
	t.Helper()
	eps := toF64(epsilon[T]())
	x := make([]T, 2*n+1)
	sigma := make([]T, len(x))
	for i := range x {
		x[i] = T(math.Sin(float64(i)))
		sigma[i] = T(0.01 * float64(i+1))
	}
	window := make([]T, n)
	for j := range window {
		window[j] = 0.75
	}
	hop := (n + 1) / 2
	count := 1 + (len(x)-n)/hop
	input := x
	if analytic {
		input = x[:n]
	}
	size := count * (n/2 + 1)
	if analytic {
		size = n
	}
	plain := make([]Complex[T], size)
	out := make([]Complex[T], size)
	variance := make([]ComplexVariance[T], size)
	scratch := make([]Complex[T], 3*len(input))
	var err error
	if analytic {
		err = AnalyticSignal(input, plain, scratch)
	} else {
		_, err = Stft(input, window, hop, plain, scratch)
	}
	if err != nil {
		t.Fatal(err)
	}
	for _, std := range [][]T{sigma[:len(input)], {0}, {0.2}} {
		if analytic {
			err = AnalyticSignalU(input, std, out, variance, scratch)
		} else {
			_, err = StftU(input, std, window, hop, out, variance, scratch)
		}
		if err != nil {
			t.Fatal(err)
		}
		for i := range out {
			if out[i] != plain[i] {
				t.Fatalf("n %d: values differ from the plain function at %d", n, i)
			}
		}
		checkVarianceAgainstImpulses(t, n, analytic, input, std, window, hop, size, variance, eps)
	}
}

func TestExactUncertaintiesMatchImpulseSumsAndValuesHaveIdenticalBits(t *testing.T) {
	for _, n := range []int{1, 2, 3, 5, 8, 11, 16} {
		for _, analytic := range []bool{false, true} {
			uncertaintyCase[float64](t, n, analytic)
			uncertaintyCase[float32](t, n, analytic)
		}
	}
}

func TestUncertaintyErrorsNameStdDevAndShortBuffers(t *testing.T) {
	noises := [][]float64{nil, {0.1, 0.1}, {-0.1}, {math.NaN()}, {math.Inf(1)}, {0.1, 0.1, -0.1, 0.1}}
	for _, noise := range noises {
		out := filled(3, 42)
		variance := make([]ComplexVariance[float64], 4)
		scratch := make([]Complex[float64], 12)
		_, err := StftU(ones(4), noise, ones(4), 1, out, variance, scratch)
		errNamed(t, err, "std_dev")
		errNamed(t, AnalyticSignalU(ones(4), noise, out, variance, scratch), "std_dev")
		for _, v := range out {
			if v.Re != 42 {
				t.Fatal("an input error changed out")
			}
		}
	}
	out := make([]Complex[float64], 4)
	variance := make([]ComplexVariance[float64], 4)
	_, err := StftU(ones(4), []float64{0.1}, ones(4), 1, out, nil, make([]Complex[float64], 8))
	errNamed(t, err, "variance")
	errNamed(t, AnalyticSignalU(ones(4), []float64{0.1}, out, nil, make([]Complex[float64], 12)), "variance")
	_, err = StftU(ones(4), []float64{0.1}, ones(4), 1, out, variance, make([]Complex[float64], 7))
	errNamed(t, err, "scratch")
	errNamed(t, AnalyticSignalU(ones(4), []float64{0.1}, out, variance, make([]Complex[float64], 11)), "scratch")
}

func TestAnalyticHarmonicsAtOtherOddAndEvenLengths(t *testing.T) {
	for _, n := range []int{3, 5, 7, 12, 31, 64} {
		for _, k := range []int{1, (n - 1) / 2} {
			angle := func(j int) float64 { return 2 * math.Pi * float64(k*j) / float64(n) }
			x := make([]float64, n)
			for j := range x {
				x[j] = math.Cos(angle(j))
			}
			out := make([]Complex[float64], n+1)
			out[n] = Complex[float64]{Re: 42, Im: 42}
			if err := AnalyticSignal(x, out, make([]Complex[float64], 2*n)); err != nil {
				t.Fatal(err)
			}
			for j, v := range out[:n] {
				if v.Re != x[j] || math.Abs(v.Im-math.Sin(angle(j))) >= 128*0x1p-52*float64(n) {
					t.Errorf("n %d k %d j %d: %v", n, k, j, v)
				}
			}
			if out[n] != (Complex[float64]{Re: 42, Im: 42}) {
				t.Errorf("n %d: wrote past the output", n)
			}
		}
	}
}

func TestZeroWindowsGapsAndExtremeValuesReturnErrorsWithoutPanics(t *testing.T) {
	realOut := []float64{42, 42, 42, 42, 42, 42, 42, 42}
	scratch := make([]Complex[float64], 16)
	zeros := func(n int) []Complex[float64] { return make([]Complex[float64], n) }
	_, err := Istft(zeros(4), []float64{0, 0, 0}, 1, realOut, scratch)
	errNamed(t, err, "window")
	_, err = Istft(zeros(4), []float64{1, 0, 1}, 2, realOut, scratch)
	errNamed(t, err, "window")
	_, err = Istft(nil, ones(4), 1, realOut, scratch)
	errNamed(t, err, "x")
	_, err = Istft(zeros(3), ones(4), 0, realOut, scratch)
	errNamed(t, err, "hop")
	for _, v := range realOut {
		if v != 42 {
			t.Fatal("an input error changed the output")
		}
	}
	out := make([]Complex[float64], 4)
	variance := make([]ComplexVariance[float64], 4)
	maxF := math.MaxFloat64
	big := []float64{maxF, maxF, maxF, maxF}
	_, err1 := Stft(big, ones(4), 1, out, scratch)
	err2 := AnalyticSignal(big, out, scratch)
	_, err3 := StftU(ones(4), []float64{maxF}, ones(4), 1, out, variance, scratch)
	err4 := AnalyticSignalU(ones(4), []float64{maxF}, out, variance, scratch)
	for i, err := range []error{err1, err2, err3, err4} {
		if !errors.Is(err, ErrOverflow) {
			t.Errorf("case %d: %v", i, err)
		}
	}
	got, err := Stft(ones(4), make([]float64, 4), math.MaxInt, out, scratch)
	if err != nil || got != 1 {
		t.Fatalf("%d, %v", got, err)
	}
	for _, v := range out[:3] {
		if v != (Complex[float64]{}) {
			t.Errorf("zero window gave %v", v)
		}
	}
}

// checkVarianceAgainstImpulses compares variance with the impulse sums.
func checkVarianceAgainstImpulses[T Float](t *testing.T, n int, analytic bool, input, std, window []T, hop, size int, variance []ComplexVariance[T], eps float64) {
	t.Helper()
	direct := impulseVariance(t, input, std, window, hop, analytic, size)
	for i, a := range variance {
		got := [3]float64{toF64(a.Re), toF64(a.Im), toF64(a.Covariance)}
		want := [3]float64{direct[i].Re, direct[i].Im, direct[i].Covariance}
		for k := range got {
			if math.Abs(got[k]-want[k]) >= 256*eps {
				t.Errorf("n %d analytic %v: %+v != %+v", n, analytic, a, direct[i])
			}
		}
		if len(std) == 1 && std[0] == 0 && a != (ComplexVariance[T]{}) {
			t.Errorf("zero noise gave %+v", a)
		}
	}
}

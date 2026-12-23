package spectralest

import (
	"errors"
	"math"
	"testing"
)

// This file ports tests/tone.rs.

func toneSignal[T Float](n int, amplitude, phase, f float64) []Complex[T] {
	x := make([]Complex[T], n)
	for j := range x {
		a := 2 * math.Pi * (f*float64(j) + phase)
		x[j] = Complex[T]{Re: T(amplitude * math.Cos(a)), Im: T(amplitude * math.Sin(a))}
	}
	return x
}

// toneUnit maps the top 32 bits of a state to (0, 1).
func toneUnit(state uint64) float64 {
	return (float64(uint32(state>>32)) + 0.5) / 4294967296.0
}

func toneNext(state uint64) uint64 {
	return state*6364136223846793005 + 1442695040888963407
}

func replayTone[T Float](t *testing.T, limit func(scale float64) float64) {
	t.Helper()
	rows := fixtureRows(t, "tone")
	worst := 0.0
	for _, r := range rows {
		n := argInt(t, r, 0)
		want := list(t, r.Value)[0]
		x := toneSignal[T](n, argF[float64](t, r, 1), argF[float64](t, r, 2), want)
		work := make([]Complex[T], n)
		got, err := ToneFrequency(x, work)
		if err != nil {
			t.Fatalf("%v: %v", r.Args, err)
		}
		scale := list(t, r.Scale)[0]
		diff := math.Abs(toF64(got) - want)
		worst = math.Max(worst, diff)
		if diff > limit(scale) {
			t.Errorf("%v: %v != %v", r.Args, got, want)
		}
		out := make([]T, 1)
		if err := Naff(x, 1, out, work); err != nil {
			t.Fatal(err)
		}
		if out[0] != got {
			t.Errorf("%v: naff %v != tone %v", r.Args, out[0], got)
		}
	}
	t.Logf("tone: %d rows, worst error %.3g cycles per sample", len(rows), worst)
}

func TestToneFixturesF64(t *testing.T) {
	replayTone[float64](t, func(float64) float64 { return 1e-10 })
}

func TestToneFixturesF32(t *testing.T) {
	replayTone[float32](t, func(scale float64) float64 { return 64 * toF64(epsilon[float32]()) * scale })
}

func TestNaffFindsTwoTonesTenBinsApart(t *testing.T) {
	for _, n := range []int{64, 100, 256, 300} {
		for _, a := range []float64{0.0123, -0.2, 0.17, 0.3} {
			b := a + 10/float64(n)
			if b > 0.5 {
				b--
			}
			one := toneSignal[float64](n, 2, 0.1, a)
			two := toneSignal[float64](n, 1, 0.7, b)
			x := make([]Complex[float64], n)
			for j := range x {
				x[j] = one[j].Add(two[j])
			}
			out := make([]float64, 2)
			if err := Naff(x, 2, out, make([]Complex[float64], n)); err != nil {
				t.Fatal(err)
			}
			if math.Abs(out[0]-a) >= 1e-3 || math.Abs(out[1]-b) >= 1e-3 {
				t.Errorf("n %d: %v %v %v", n, out, a, b)
			}
		}
	}
}

func TestTonePropertySizesAndFrequencies(t *testing.T) {
	seed := uint64(7)
	for _, n := range []int{5, 9, 17, 31, 100, 129, 500} {
		for range 4 {
			seed = toneNext(seed)
			f := (toneUnit(seed) - 0.5) * 0.98
			x := toneSignal[float64](n, 1, 0.3, f)
			got, err := ToneFrequency(x, make([]Complex[float64], n))
			if err != nil {
				t.Fatal(err)
			}
			if math.Abs(got-f) >= 1e-9 {
				t.Errorf("n %d: %v != %v", n, got, f)
			}
		}
	}
}

// errName gives the input name of an InvalidInputError or a LengthError.
func errName(err error) string {
	var in *InvalidInputError
	var ln *LengthError
	switch {
	case errors.As(err, &in):
		return in.Name
	case errors.As(err, &ln):
		return ln.Name
	}
	return "other"
}

func TestToneErrorsNameTheArgument(t *testing.T) {
	x := toneSignal[float64](16, 1, 0, 0.1)
	work := make([]Complex[float64], 16)
	_, err := ToneFrequency(x[:3], work)
	if !errors.Is(err, ErrLength) || errName(err) != "x" {
		t.Errorf("short x: %v", err)
	}
	_, err = ToneFrequency(x, work[:8])
	var ln *LengthError
	if !errors.As(err, &ln) || ln.Name != "work" || ln.Expected != 16 || ln.Found != 8 {
		t.Errorf("short work: %v", err)
	}
	bad := append([]Complex[float64](nil), x...)
	bad[3].Re = math.NaN()
	_, err = ToneFrequency(bad, work)
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "x" || !errors.Is(err, ErrInvalidInput) {
		t.Errorf("NaN: %v", err)
	}
	_, err = ToneFrequency(make([]Complex[float64], 16), work)
	if errName(err) != "x" || !errors.Is(err, ErrInvalidInput) {
		t.Errorf("zero: %v", err)
	}
	out := make([]float64, 2)
	if got := errName(Naff(x, 3, out, work)); got != "out" {
		t.Errorf("out: %s", got)
	}
	if got := errName(Naff(x, 0, out, work)); got != "count" {
		t.Errorf("count: %s", got)
	}
	if _, err := ToneFrequency[float64](nil, nil); err == nil {
		t.Error("empty input passed")
	}
}

func TestToneStdDevErrorsNameStdDev(t *testing.T) {
	x := toneSignal[float64](16, 1, 0, 0.1)
	work := make([]Complex[float64], 16)
	bad := [][]Complex[float64]{
		{{Re: -1}},
		{{Im: math.NaN()}},
		{{Re: math.Inf(1)}},
		make([]Complex[float64], 5),
		{},
	}
	for i, s := range bad {
		_, _, err := ToneFrequencyU(x, s, work)
		if err == nil || errName(err) != "std_dev" {
			t.Errorf("case %d: %v", i, err)
		}
	}
}

func TestToneUncertaintyBitsZeroMonteCarloAndBound(t *testing.T) {
	const n, f, s = 64, 0.1234, 0.05
	clean := toneSignal[float64](n, 1, 0.2, f)
	work := make([]Complex[float64], n)
	plain, err := ToneFrequency(clean, work)
	if err != nil {
		t.Fatal(err)
	}
	value, zero, err := ToneFrequencyU(clean, []Complex[float64]{{}}, work)
	if err != nil || math.Float64bits(value) != math.Float64bits(plain) || zero != 0 {
		t.Fatalf("zero noise: %v %v %v", value, zero, err)
	}
	_, u, err := ToneFrequencyU(clean, []Complex[float64]{{Re: s, Im: s}}, work)
	if err != nil {
		t.Fatal(err)
	}
	each := make([]Complex[float64], n)
	for j := range each {
		each[j] = Complex[float64]{Re: s, Im: s}
	}
	_, uEach, err := ToneFrequencyU(clean, each, work)
	if err != nil || math.Abs(u-uEach) > 1e-12*u {
		t.Errorf("one value %v, each %v, %v", u, uEach, err)
	}
	nf := float64(n)
	bound := math.Sqrt(6) * s / (2 * math.Pi * math.Sqrt(nf*(nf*nf-1)))
	if u < bound {
		t.Errorf("%v below the bound %v", u, bound)
	}
	ratio := toneMonteCarloRatio(t, clean, work, s, u)
	if math.Abs(ratio-1) >= 0.08 {
		t.Errorf("ratio %v", ratio)
	}
}

// toneMonteCarloRatio gives the spread of noisy runs divided by the exact value u.
func toneMonteCarloRatio(t *testing.T, clean, work []Complex[float64], s, u float64) float64 {
	t.Helper()
	n := len(clean)
	state := uint64(12345)
	uniform := func() float64 {
		state = toneNext(state)
		return toneUnit(state)
	}
	const trials = 2000
	found := make([]float64, 0, trials)
	x := make([]Complex[float64], n)
	for range trials {
		for j, c := range clean {
			r := math.Sqrt(-2*math.Log(uniform())) * s
			a := 2 * math.Pi * uniform()
			x[j] = Complex[float64]{Re: c.Re + r*math.Cos(a), Im: c.Im + r*math.Sin(a)}
		}
		got, err := ToneFrequency(x, work)
		if err != nil {
			t.Fatal(err)
		}
		found = append(found, got)
	}
	var mean, variance float64
	for _, v := range found {
		mean += v / trials
	}
	for _, v := range found {
		variance += (v - mean) * (v - mean) / (trials - 1)
	}
	return math.Sqrt(variance) / u
}

package spectralest

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func scratchLen(n, count int) int { return count*(n+4) + 5*n }

type mtFunc[T Float] func(x []T, rate T, tapers Tapers[T], out []T, scratch []float64) error

// replayMT replays one multitaper function for the type T.
func replayMT[T Float](t *testing.T, function string, f mtFunc[T]) {
	t.Helper()
	replay(t, function, 64, func(r fixtureRow) ([]T, error) {
		tapers := Tapers[T]{HalfBandwidth: argF[T](t, r, 1), Count: argInt(t, r, 2)}
		x := argList[T](t, r, 3)
		out := make([]T, len(x)/2+1)
		err := f(x, argF[T](t, r, 0), tapers, out, make([]float64, scratchLen(len(x), tapers.Count)))
		return out, err
	})
}

func TestMultitaperFixturesF64(t *testing.T) {
	replayMT(t, "multitaper", Multitaper[float64])
	replayMT(t, "multitaper_adaptive", MultitaperAdaptive[float64])
	replayMT(t, "multitaper_f_test", MultitaperFTest[float64])
}

func TestMultitaperFixturesF32(t *testing.T) {
	replayMT(t, "multitaper", Multitaper[float32])
	replayMT(t, "multitaper_adaptive", MultitaperAdaptive[float32])
	replayMT(t, "multitaper_f_test", MultitaperFTest[float32])
}

// normal gives a normal sample from a linear congruential generator.
func normal(seed *uint64) float64 {
	uniform := func() float64 {
		*seed = *seed*6364136223846793005 + 1
		return (float64(uint32(*seed>>32)) + 0.5) / 4294967296.0
	}
	a := uniform()
	b := uniform()
	return math.Sqrt(-2.0*math.Log(a)) * math.Cos(2*math.Pi*b)
}

func normals(seed *uint64, n int) []float64 {
	x := make([]float64, n)
	for i := range x {
		x[i] = normal(seed)
	}
	return x
}

func TestMultitaperWhiteNoiseHasMeanDensityOfVarianceOverRate(t *testing.T) {
	seed := uint64(7)
	for _, c := range []struct {
		n     int
		half  float64
		count int
	}{{48, 3.0, 5}, {33, 2.5, 4}, {20, 2.0, 3}} {
		rate := 8.0
		tapers := Tapers[float64]{HalfBandwidth: c.half, Count: c.count}
		scratch := make([]float64, scratchLen(c.n, c.count))
		bins := c.n/2 + 1
		power := make([]float64, bins)
		var total, totalAdaptive float64
		const trials = 400
		for range trials {
			x := normals(&seed, c.n)
			must(t, Multitaper(x, rate, tapers, power, scratch))
			total += sumOf(power)
			must(t, MultitaperAdaptive(x, rate, tapers, power, scratch))
			for _, p := range power {
				if p < 0 {
					t.Fatal("negative power")
				}
			}
			totalAdaptive += sumOf(power)
		}
		mean := total / trials / float64(bins)
		adaptive := totalAdaptive / trials / float64(bins)
		// Each bin average has about 2*count degrees of freedom: the error is a few percent.
		if math.Abs(mean*rate-1) >= 0.05 || math.Abs(adaptive*rate-1) >= 0.08 {
			t.Fatalf("n %d: %v, adaptive %v", c.n, mean*rate, adaptive*rate)
		}
	}
}

func must(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}

func TestMultitaperFTestIsLargeAtALineAndScaleFree(t *testing.T) {
	const n = 64
	tapers := Tapers[float64]{HalfBandwidth: 4.0, Count: 7}
	seed := uint64(3)
	x := make([]float64, n)
	scaled := make([]float64, n)
	for j := range x {
		x[j] = 5.0*math.Cos(2*math.Pi*8.0*float64(j)/64.0) + 0.1*normal(&seed)
		scaled[j] = 3.0 * x[j]
	}
	scratch := make([]float64, scratchLen(n, 7))
	f := make([]float64, n/2+1)
	g := make([]float64, n/2+1)
	must(t, MultitaperFTest(x, 1.0, tapers, f, scratch))
	must(t, MultitaperFTest(scaled, 1.0, tapers, g, scratch))
	if !(f[8] > 100.0 && f[8] > 20.0*f[20]) {
		t.Fatalf("f[8] = %v, f[20] = %v", f[8], f[20])
	}
	for i := range f {
		if math.Abs(f[i]-g[i]) > 1e-9*math.Max(f[i], 1.0) {
			t.Fatalf("bin %d: %v != %v", i, f[i], g[i])
		}
	}
}

// namedPrefix checks that an error names the argument at the start.
func namedPrefix(t *testing.T, err error, argument string) {
	t.Helper()
	var invalidErr *InvalidInputError
	var lengthError *LengthError
	switch {
	case errors.As(err, &invalidErr):
		if strings.HasPrefix(invalidErr.Name, argument) {
			return
		}
	case errors.As(err, &lengthError):
		if strings.HasPrefix(lengthError.Name, argument) {
			return
		}
	}
	t.Fatalf("want an error for %q, got %v", argument, err)
}

func TestMultitaperInvalidInputsNameArgumentsAndLeavePowerUnchanged(t *testing.T) {
	x := []float64{1, 2, -1, 0.5, 0.25, 1.5, -0.5, 2}
	ok := Tapers[float64]{HalfBandwidth: 2.0, Count: 2}
	scratch := make([]float64, scratchLen(8, 2))
	p := []float64{7, 7, 7, 7, 7}
	namedPrefix(t, Multitaper(x, 0, ok, p, scratch), "rate")
	namedPrefix(t, Multitaper(x, math.NaN(), ok, p, scratch), "rate")
	namedPrefix(t, Multitaper(nil, 1, ok, p, scratch), "x")
	bad := append([]float64(nil), x...)
	bad[3] = math.Inf(1)
	namedPrefix(t, Multitaper(bad, 1, ok, p, scratch), "x")
	for _, tapers := range []Tapers[float64]{
		{HalfBandwidth: 2, Count: 0},
		{HalfBandwidth: 2, Count: 9},
		{HalfBandwidth: 0, Count: 2},
		{HalfBandwidth: 4, Count: 2},
		{HalfBandwidth: math.NaN(), Count: 2},
	} {
		namedPrefix(t, Multitaper(x, 1, tapers, p, scratch), "tapers")
		namedPrefix(t, MultitaperAdaptive(x, 1, tapers, p, scratch), "tapers")
		namedPrefix(t, MultitaperFTest(x, 1, tapers, p, scratch), "tapers")
	}
	namedPrefix(t, MultitaperFTest(x, 1, Tapers[float64]{HalfBandwidth: 2, Count: 1}, p, scratch), "tapers")
	namedPrefix(t, Multitaper(x, 1, ok, make([]float64, 4), scratch), "power")
	namedPrefix(t, MultitaperFTest(x, 1, ok, make([]float64, 4), scratch), "f")
	namedPrefix(t, Multitaper(x, 1, ok, p, scratch[:10]), "scratch")
	for _, v := range p {
		if v != 7 {
			t.Fatal("an input error changed power")
		}
	}
}

type fourOut struct{ p, u, b, d []float64 }

func runU(x, stdDev []float64, weighting Weighting, tapers Tapers[float64]) (fourOut, error) {
	bins := len(x)/2 + 1
	o := fourOut{make([]float64, bins), make([]float64, bins), make([]float64, bins), make([]float64, bins)}
	scratch := make([]float64, scratchLen(len(x), tapers.Count))
	err := MultitaperU(x, stdDev, 1.5, tapers, weighting, o.p,
		MultitaperUncertainty[float64]{StdDev: o.u, Bias: o.b, DegreesOfFreedom: o.d}, scratch)
	return o, err
}

func TestMultitaperUncertaintyValuesHaveTheBitsOfThePlainFunctionsAndZeroGivesZero(t *testing.T) {
	seed := uint64(11)
	const n = 24
	x := normals(&seed, n)
	tapers := Tapers[float64]{HalfBandwidth: 2.5, Count: 4}
	scratch := make([]float64, scratchLen(n, 4))
	for _, weighting := range []Weighting{WeightingEqual, WeightingAdaptive} {
		plain := make([]float64, n/2+1)
		if weighting == WeightingAdaptive {
			must(t, MultitaperAdaptive(x, 1.5, tapers, plain, scratch))
		} else {
			must(t, Multitaper(x, 1.5, tapers, plain, scratch))
		}
		for _, std := range [][]float64{{0}, make([]float64, n), {0.2}} {
			o, err := runU(x, std, weighting, tapers)
			must(t, err)
			for i := range plain {
				if math.Float64bits(o.p[i]) != math.Float64bits(plain[i]) {
					t.Fatalf("%v: power bin %d differs", weighting, i)
				}
				checkUncertaintyBin(t, std[0] == 0, o, i)
			}
		}
	}
}

func checkUncertaintyBin(t *testing.T, zero bool, o fourOut, i int) {
	t.Helper()
	if zero {
		if o.u[i] != 0 || o.b[i] != 0 {
			t.Fatalf("bin %d: zero deviation gives %v, %v", i, o.u[i], o.b[i])
		}
		return
	}
	if !(o.u[i] > 0) || !(o.d[i] > 0 && o.d[i] <= 8.0+1e-9) {
		t.Fatalf("bin %d: %v, %v", i, o.u[i], o.d[i])
	}
}

func TestMultitaperMonteCarloScatterAndBiasMatchTheUncertainty(t *testing.T) {
	seed := uint64(99)
	const n = 16
	tapers := Tapers[float64]{HalfBandwidth: 2.5, Count: 3}
	x := make([]float64, n)
	sigma := make([]float64, n)
	for j := range x {
		fj := float64(j)
		x[j] = 4.0*math.Cos(0.9*fj) + 3.0*math.Sin(2.1*fj) + 2.0
		sigma[j] = 0.05 + 0.01*fj
	}
	o, err := runU(x, sigma, WeightingEqual, tapers)
	must(t, err)
	bins := n/2 + 1
	sum := make([]float64, bins)
	square := make([]float64, bins)
	scratch := make([]float64, scratchLen(n, 3))
	power := make([]float64, bins)
	base := make([]float64, bins)
	must(t, Multitaper(x, 1.5, tapers, base, scratch))
	const trials = 3000
	noisy := make([]float64, n)
	for range trials {
		for j := range noisy {
			noisy[j] = x[j] + sigma[j]*normal(&seed)
		}
		must(t, Multitaper(noisy, 1.5, tapers, power, scratch))
		for k := range power {
			sum[k] += power[k]
			square[k] += power[k] * power[k]
		}
	}
	for k := range bins {
		mean := sum[k] / trials
		scatter := math.Sqrt(square[k]/trials - mean*mean)
		// Bins with a strong line are linear in the noise; the others are not tested for scatter.
		if base[k] > 100.0*o.b[k] && math.Abs(scatter/o.u[k]-1) >= 0.12 {
			t.Fatalf("bin %d: %v vs %v", k, scatter, o.u[k])
		}
		// The mean excess over the noise-free power is the bias.
		if math.Abs(mean-base[k]-o.b[k]) >= 0.1*math.Max(o.u[k], o.b[k]) {
			t.Fatalf("bin %d bias", k)
		}
	}
}

func TestMultitaperInvalidStdDevNamesStdDev(t *testing.T) {
	x := []float64{1, 2, -1, 0.5, 0.25, 1.5, -0.5, 2}
	tapers := Tapers[float64]{HalfBandwidth: 2.0, Count: 2}
	for _, bad := range [][]float64{
		{-0.1},
		{math.NaN()},
		{math.Inf(1)},
		{0.1, 0.1, 0.1},
		nil,
		{0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, -1},
	} {
		_, err := runU(x, bad, WeightingEqual, tapers)
		namedPrefix(t, err, "std_dev")
	}
	_, err := runU(x, []float64{0.1}, WeightingEqual, Tapers[float64]{HalfBandwidth: 2, Count: 0})
	namedPrefix(t, err, "tapers")
	if WeightingEqual.String() != "Equal" || WeightingAdaptive.String() != "Adaptive" {
		t.Fatal("Weighting.String")
	}
}

func TestMultitaperSizesWithoutFixturesGiveFiniteNonnegativeResultsWithoutPanics(t *testing.T) {
	seed := uint64(5)
	for _, n := range []int{1, 2, 3, 4, 7, 16, 31, 50} {
		x := normals(&seed, n)
		scratch := make([]float64, scratchLen(n, min(n, 3)))
		p := make([]float64, n/2+1)
		for count := 1; count <= min(n, 3); count++ {
			for _, half := range []float64{0.6, 1.0, float64(n)/2 - 0.1} {
				tapers := Tapers[float64]{HalfBandwidth: half, Count: count}
				// Some combinations are refused; none panic.
				if Multitaper(x, 1, tapers, p, scratch) == nil {
					for _, v := range p {
						if !isFinite(v) || v < 0 {
							t.Fatalf("n %d: power %v", n, v)
						}
					}
				}
				_ = MultitaperAdaptive(x, 1, tapers, p, scratch)
				_ = MultitaperFTest(x, 1, tapers, p, scratch)
			}
		}
	}
	zeros := make([]float64, 16)
	p := []float64{1, 1, 1, 1, 1, 1, 1, 1, 1}
	must(t, MultitaperAdaptive(zeros, 1, Tapers[float64]{HalfBandwidth: 2, Count: 3}, p, make([]float64, scratchLen(16, 3))))
	for _, v := range p {
		if v != 0 {
			t.Fatalf("zero input gives %v", p)
		}
	}
}

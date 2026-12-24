package spectralest

import (
	"math"
	"slices"
	"strings"
	"testing"
)

// replayTapers replays kaiser, dpss and dpss_ratios for the type T.
func replayTapers[T Float](t *testing.T) {
	t.Helper()
	replay(t, "kaiser", 128, func(r fixtureRow) ([]T, error) {
		out := make([]T, argInt(t, r, 1))
		err := Kaiser(argF[T](t, r, 0), out)
		return out, err
	})
	for _, function := range []string{"dpss", "dpss_ratios"} {
		replay(t, function, 256, func(r fixtureRow) ([]T, error) {
			n, count := argInt(t, r, 0), argInt(t, r, 2)
			out := make([]T, n*count)
			ratios := make([]T, count)
			work := make([]float64, 3*n)
			if err := Dpss(argF[T](t, r, 1), count, out, ratios, work); err != nil {
				return nil, err
			}
			if function == "dpss" {
				return out, nil
			}
			return ratios, nil
		})
	}
}

func TestKaiserDpssFixturesF64(t *testing.T) { replayTapers[float64](t) }

func TestKaiserDpssFixturesF32(t *testing.T) { replayTapers[float32](t) }

func TestDpssOrthonormalTapersAtOtherSizes(t *testing.T) {
	for _, n := range []int{2, 3, 7, 17, 31, 65, 127} {
		count := min(n, 9)
		out := make([]float64, n*count)
		ratios := make([]float64, count)
		if err := Dpss(0.75, count, out, ratios, make([]float64, 3*n)); err != nil {
			t.Fatal(err)
		}
		for i := range count {
			a := out[i*n : (i+1)*n]
			for j := range count {
				b := out[j*n : (j+1)*n]
				dot := 0.0
				for k := range a {
					dot += a[k] * b[k]
				}
				want := 0.0
				if i == j {
					want = 1.0
				}
				if math.Abs(dot-want) >= 1e-12 {
					t.Fatalf("n=%d, i=%d, j=%d: %v", n, i, j, dot)
				}
			}
			checkParity(t, a, i)
		}
		for i, r := range ratios {
			if r < 0 || r > 1 || (i > 0 && ratios[i-1]+1e-14 < r) {
				t.Fatalf("n=%d: ratios %v", n, ratios)
			}
		}
	}
}

// checkParity checks the symmetry and the sign rule of taper i.
func checkParity(t *testing.T, a []float64, i int) {
	t.Helper()
	sum := 0.0
	for k, x := range a {
		y := a[len(a)-1-k]
		if i%2 == 1 {
			y = -y
		}
		if math.Abs(x-y) >= 1e-12 {
			t.Fatalf("taper %d is not symmetric", i)
		}
		sum += x
	}
	if i%2 == 0 && sum <= 0 || i%2 == 1 && a[0] <= 0 {
		t.Fatalf("taper %d has the wrong sign", i)
	}
}

func TestCoherentGainWindowFiguresAndKaiserProperties(t *testing.T) {
	for _, n := range []int{1, 3, 7, 19, 66} {
		w := make([]float64, n)
		for _, beta := range []float64{0.0, 2.0, 40.0, 700.0, 1e300} {
			if err := Kaiser(beta, w); err != nil {
				t.Fatal(err)
			}
			for _, x := range w {
				if !isFinite(x) || x < 0 || x > 1 {
					t.Fatalf("n=%d beta=%v: value %v", n, beta, x)
				}
			}
			if !slices.Equal(w, reversed(w)) {
				t.Fatalf("n=%d beta=%v: not symmetric", n, beta)
			}
		}
		if err := Kaiser(0.0, w); err != nil {
			t.Fatal(err)
		}
		expectValue(t, CoherentGain[float64], w, 1.0)
		expectValue(t, NoiseBandwidth[float64], w, 1.0)
	}
	expectValue(t, CoherentGain[float64], []float64{0, 1, 0}, 1.0/3.0)
	expectValue(t, NoiseBandwidth[float64], []float64{0, 1, 0}, 3.0)
	expectValue(t, CoherentGain[float64], []float64{1e308, 1e308}, 1e308)
	expectValue(t, NoiseBandwidth[float64], []float64{1e308, 1e308}, 1.0)
}

func reversed(w []float64) []float64 {
	r := slices.Clone(w)
	slices.Reverse(r)
	return r
}

// expectValue checks that f(window) equals want exactly.
func expectValue(t *testing.T, f func([]float64) (float64, error), window []float64, want float64) {
	t.Helper()
	got, err := f(window)
	if err != nil || got != want {
		t.Fatalf("window %v: got %v, %v; want %v", window, got, err, want)
	}
}

// named checks that an error names the argument.
func named(t *testing.T, err error, argument string) {
	t.Helper()
	if err == nil || !strings.Contains(err.Error(), argument) {
		t.Fatalf("want an error that names %q, got %v", argument, err)
	}
}

func TestDpssInvalidInputsNameTheArgumentAndPreserveOutputs(t *testing.T) {
	filled := func(n int) []float64 { return slices.Repeat([]float64{42}, n) }
	out, ratios, work := filled(12), filled(3), make([]float64, 12)
	for _, beta := range []float64{-1, math.NaN(), math.Inf(1)} {
		named(t, Kaiser(beta, out), "beta")
	}
	named(t, Kaiser(1.0, nil), "out")
	for _, half := range []float64{0, -1, 2, math.NaN(), math.Inf(1)} {
		named(t, Dpss(half, 3, out, ratios, work), "half_bandwidth")
	}
	named(t, Dpss(1.0, 0, out, ratios, work), "count")
	named(t, Dpss(0.25, 7, out, ratios, work), "out")
	named(t, Dpss(0.25, 12, out, ratios, work), "count")
	named(t, Dpss(1.0, 3, out, nil, work), "ratios")
	named(t, Dpss(1.0, 3, out, ratios, nil), "work")
	if !slices.Equal(out, filled(12)) || !slices.Equal(ratios, filled(3)) {
		t.Fatal("an input error changed a buffer")
	}
	for _, w := range [][]float64{nil, {math.NaN()}, {math.Inf(1)}} {
		_, err := CoherentGain(w)
		named(t, err, "window")
		_, err = NoiseBandwidth(w)
		named(t, err, "window")
	}
	_, err := NoiseBandwidth([]float64{1, -1})
	named(t, err, "window")
	_, err = NoiseBandwidth([]float64{0})
	named(t, err, "window")
}

// rayleighResidual gives the largest residual of the eigen equation of taper a.
func rayleighResidual(a []float64, half float64) float64 {
	size := float64(len(a))
	cosine := math.Cos(2 * math.Pi * half / size)
	diagonal := func(pos float64) float64 { return ((size-1)/2 - pos) * ((size-1)/2 - pos) * cosine }
	rayleigh := 0.0
	for j, x := range a {
		pos := float64(j)
		rayleigh += diagonal(pos) * x * x
		if j+1 < len(a) {
			rayleigh += (pos + 1) * (size - pos - 1) * x * a[j+1]
		}
	}
	worst := 0.0
	for j, x := range a {
		pos := float64(j)
		residual := (diagonal(pos) - rayleigh) * x
		if j > 0 {
			residual += pos * (size - pos) / 2 * a[j-1]
		}
		if j+1 < len(a) {
			residual += (pos + 1) * (size - pos - 1) / 2 * a[j+1]
		}
		worst = math.Max(worst, math.Abs(residual))
	}
	return worst
}

func TestDpssBandwidthBoundariesAndSingleton(t *testing.T) {
	for _, n := range []int{1, 4, 11, 24} {
		size := float64(n)
		for _, half := range []float64{1e-10, 0.2 * size, (0.5 - 1e-10) * size} {
			out := make([]float64, n*n)
			ratios := make([]float64, n+1)
			ratios[n] = 42
			work := make([]float64, 3*n+1)
			work[3*n] = 42
			if err := Dpss(half, n, out, ratios, work); err != nil {
				t.Fatal(err)
			}
			if ratios[n] != 42 || work[3*n] != 42 {
				t.Fatal("a buffer beyond the used part changed")
			}
			total := 0.0
			for i := range n {
				if r := rayleighResidual(out[i*n:(i+1)*n], half); r >= 1e-11 {
					t.Fatalf("n=%d, half=%v, k=%d: residual %v", n, half, i, r)
				}
				total += ratios[i]
			}
			if math.Abs(total-2*half) >= 1e-12 {
				t.Fatalf("n=%d, half=%v: ratio sum %v", n, half, total)
			}
			if n == 1 && (out[0] != 1 || math.Abs(ratios[0]-2*half) >= 1e-15) {
				t.Fatalf("singleton: %v %v", out, ratios)
			}
		}
	}
}

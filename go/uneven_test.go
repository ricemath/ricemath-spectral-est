package spectralest

import (
	"errors"
	"math"
	"testing"
)

// This file replays the rows of values.tsv for the Lomb-Scargle functions and
// ports the tests of tests/uneven.rs.

func lsOpt(terms int, mean bool) LombScargle { return LombScargle{Terms: terms, FitMean: mean} }

// lsReplay runs the rows of lomb_scargle for one float type. The tolerance is
// 64 ulps of the scale, as in tests/uneven.rs.
func lsReplay[T Float](t *testing.T) {
	call := func(r fixtureRow) ([]T, error) {
		o := lsOpt(argInt(t, r, 0), r.Args[1] == "1")
		tt, y, s, f := argList[T](t, r, 2), argList[T](t, r, 3), argList[T](t, r, 4), argList[T](t, r, 5)
		p := make([]T, len(f))
		if err := NewLombScargle(tt, y, s, f, o, p); err != nil {
			return nil, err
		}
		return p, nil
	}
	rep := replay(t, "lomb_scargle", 64, call)
	if rep.Rows != 8 {
		t.Fatalf("replayed %d rows, want 8", rep.Rows)
	}
}

func TestNewLombScargleFixturesF64(t *testing.T) { lsReplay[float64](t) }

func TestNewLombScargleFixturesF32(t *testing.T) { lsReplay[float32](t) }

// lsChance is a small generator with a fixed seed (Rust Chance).
type lsChance uint64

func (c *lsChance) uniform() float64 {
	*c = *c*6364136223846793005 + 1442695040888963407
	return float64(uint32(uint64(*c)>>40)) / 16777216
}

func (c *lsChance) below(n int) int {
	c.uniform()
	return int((uint64(*c) >> 33) % uint64(n)) //nolint:gosec // the value is below n, which is an int
}

func (c *lsChance) gauss() float64 {
	a, b := math.Max(c.uniform(), 1e-12), c.uniform()
	return math.Sqrt(-2*math.Log(a)) * math.Cos(2*math.Pi*b)
}

func lsSeries(c *lsChance, n int) (t, y []float64) {
	t = make([]float64, n)
	for i := range t {
		t[i] = 50 * c.uniform()
	}
	for i := 1; i < n; i++ { // insertion sort
		for j := i; j > 0 && t[j-1] > t[j]; j-- {
			t[j-1], t[j] = t[j], t[j-1]
		}
	}
	y = make([]float64, n)
	for i, v := range t {
		y[i] = 2 + math.Sin(2*math.Pi*0.21*v) + 0.4*c.gauss()
	}
	return t, y
}

func TestLombScargleFastAgreesWithDirect(t *testing.T) {
	c := lsChance(11)
	cases := []struct {
		n, count, terms int
		mean            bool
	}{{12, 8, 1, true}, {40, 50, 1, false}, {60, 64, 2, true}, {200, 100, 3, true}, {300, 33, 4, false}}
	for _, tc := range cases {
		tt, y := lsSeries(&c, tc.n)
		s := make([]float64, tc.n)
		for i := range s {
			s[i] = 0.2 + c.uniform()
		}
		f := make([]float64, tc.count)
		for k := range f {
			f[k] = 0.02 + 0.013*float64(k)
		}
		o := lsOpt(tc.terms, tc.mean)
		direct, fast := make([]float64, tc.count), make([]float64, tc.count)
		if err := NewLombScargle(tt, y, s, f, o, direct); err != nil {
			t.Fatal(err)
		}
		n, err := FastScratchLen(tc.count, o)
		if err != nil {
			t.Fatal(err)
		}
		if err := LombScargleFast(tt, y, s, f, o, fast, make([]float64, n)); err != nil {
			t.Fatal(err)
		}
		for k := range direct {
			if math.Abs(direct[k]-fast[k]) >= 1e-8 {
				t.Fatalf("n %d terms %d k %d: %v %v", tc.n, tc.terms, k, direct[k], fast[k])
			}
		}
	}
}

func TestLombScargleFastF32Runs(t *testing.T) {
	c := lsChance(3)
	t64, y64 := lsSeries(&c, 30)
	tt, y := make([]float32, 30), make([]float32, 30)
	for i := range tt {
		tt[i], y[i] = float32(t64[i]), float32(y64[i])
	}
	f := make([]float32, 8)
	for k := range f {
		f[k] = 0.05 * float32(k+1)
	}
	o := lsOpt(1, true)
	a, b := make([]float32, 8), make([]float32, 8)
	n, err := FastScratchLen(8, o)
	if err != nil {
		t.Fatal(err)
	}
	if err := NewLombScargle(tt, y, []float32{0.3}, f, o, a); err != nil {
		t.Fatal(err)
	}
	if err := LombScargleFast(tt, y, []float32{0.3}, f, o, b, make([]float64, n)); err != nil {
		t.Fatal(err)
	}
	for k := range a {
		if math.Abs(float64(a[k]-b[k])) >= 1e-3 {
			t.Fatalf("k %d: %v %v", k, a[k], b[k])
		}
	}
}

// lsName gives the input name of an InvalidInputError or a LengthError, and
// fails the test for any other error.
func lsName(t *testing.T, err error) string {
	t.Helper()
	var in *InvalidInputError
	var ln *LengthError
	switch {
	case errors.As(err, &in):
		return in.Name
	case errors.As(err, &ln):
		return ln.Name
	}
	t.Fatalf("unexpected error %v", err)
	return ""
}

func TestNewLombScargleErrorsNameTheArgument(t *testing.T) {
	tt := []float64{0, 1, 2.5, 3, 4.2, 5}
	y := []float64{1, 2, 0.5, 1.5, 2.5, 0.2}
	o := lsOpt(1, true)
	p := []float64{7, 7}
	nan, inf := math.NaN(), math.Inf(1)
	badT := append([]float64(nil), tt...)
	badT[2] = inf
	badY := append([]float64(nil), y...)
	badY[1] = nan
	cases := []struct {
		name string
		t, y []float64
		f    []float64
		o    LombScargle
		want string
	}{
		{"y length", tt, y[:5], []float64{0.1}, o, "y"},
		{"t short", tt[:3], y[:3], []float64{0.1}, o, "t"},
		{"t empty", nil, nil, []float64{0.1}, o, "t"},
		{"terms 0", tt, y, []float64{0.1}, lsOpt(0, true), "options"},
		{"terms 5", tt, y, []float64{0.1}, lsOpt(5, true), "options"},
		{"power short", tt, y, []float64{0.1, 0.2, 0.3}, o, "power"},
		{"negative f", tt, y, []float64{-0.1}, o, "frequencies"},
		{"nan f", tt, y, []float64{nan}, o, "frequencies"},
		{"inf t", badT, y, []float64{0.1}, o, "t"},
		{"nan y", tt, badY, []float64{0.1}, o, "y"},
		{"no variance", tt, []float64{3, 3, 3, 3, 3, 3}, []float64{0.1}, o, "y"},
	}
	for _, tc := range cases {
		err := NewLombScargle(tc.t, tc.y, []float64{1}, tc.f, tc.o, p)
		if err == nil {
			t.Fatalf("%s: no error", tc.name)
		}
		if got := lsName(t, err); got != tc.want {
			t.Errorf("%s: name %q, want %q", tc.name, got, tc.want)
		}
	}
	if p[0] != 7 || p[1] != 7 {
		t.Fatalf("power changed: %v", p)
	}
	scratch := make([]float64, 10)
	fast := func(f []float64) string {
		return lsName(t, LombScargleFast(tt, y, []float64{1}, f, o, make([]float64, 4), scratch))
	}
	for f, want := range map[string]struct {
		f    []float64
		name string
	}{
		"uneven": {[]float64{0.1, 0.2, 0.31}, "frequencies"},
		"one":    {[]float64{0.1}, "frequencies"},
		"short":  {[]float64{0.1, 0.2}, "scratch"},
		"down":   {[]float64{0.2, 0.1}, "frequencies"},
		"flat":   {[]float64{0, 0}, "frequencies"},
	} {
		if got := fast(want.f); got != want.name {
			t.Errorf("fast %s: name %q, want %q", f, got, want.name)
		}
	}
	u := LombScargleUncertainty[float64]{StdDev: make([]float64, 1), Bias: make([]float64, 1)}
	err := LombScargleU(tt, y, []float64{1}, []float64{0.1, 0.2}, o, make([]float64, 1), u)
	if got := lsName(t, err); got != "power" {
		t.Errorf("u: name %q", got)
	}
}

func TestNewLombScargleErrorTypeIsRustErrorType(t *testing.T) {
	tt := []float64{0, 1, 2.5, 3, 4.2, 5}
	y := []float64{1, 2, 0.5, 1.5, 2.5, 0.2}
	var in *InvalidInputError
	err := NewLombScargle(tt, y, []float64{1}, []float64{-1}, lsOpt(1, true), make([]float64, 1))
	if !errors.As(err, &in) || in.Name != "frequencies" || !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("got %v", err)
	}
	var ln *LengthError
	err = NewLombScargle(tt, y[:5], []float64{1}, []float64{1}, lsOpt(1, true), make([]float64, 1))
	if !errors.As(err, &ln) || ln.Name != "y" || ln.Expected != 6 || ln.Found != 5 {
		t.Fatalf("got %v", err)
	}
}

func TestLombScargleStdDevErrorsNameStdDev(t *testing.T) {
	tt := []float64{0, 1, 2.5, 3, 4.2, 5}
	y := []float64{1, 2, 0.5, 1.5, 2.5, 0.2}
	o := lsOpt(1, false)
	nan := math.NaN()
	bads := [][]float64{{-1}, {0}, {nan}, {math.Inf(1)}, {1, 1}, {1, 1, 1, 1, 1, 1, 1}, {}, {1, 1, nan, 1, 1, 1}}
	for _, bad := range bads {
		errs := []error{
			NewLombScargle(tt, y, bad, []float64{0.2}, o, make([]float64, 1)),
			LombScargleFast(tt, y, bad, []float64{0.2, 0.3}, o, make([]float64, 2), make([]float64, 2000)),
			LombScargleU(tt, y, bad, []float64{0.2}, o, make([]float64, 1),
				LombScargleUncertainty[float64]{StdDev: make([]float64, 1), Bias: make([]float64, 1)}),
		}
		for i, err := range errs {
			if err == nil || lsName(t, err) != "std_dev" {
				t.Errorf("%v function %d: %v", bad, i, err)
			}
		}
	}
}

func TestLombScargleNoInputPanics(_ *testing.T) {
	c := lsChance(5)
	for i := 0; i < 200; i++ {
		n := 1 + c.below(12)
		pick := func() float64 {
			switch c.below(8) {
			case 0:
				return math.NaN()
			case 1:
				return math.Inf(1)
			case 2:
				return -1
			case 3:
				return 0
			case 4:
				return 1e300
			}
			return c.uniform() * 10
		}
		gen := func(k int) []float64 {
			v := make([]float64, k)
			for j := range v {
				v[j] = pick()
			}
			return v
		}
		tt, y, s, f := gen(n), gen(n), gen(n%3+1), gen(3)
		o := lsOpt(c.below(6), c.uniform() > 0.5)
		p := make([]float64, 3)
		_ = NewLombScargle(tt, y, s, f, o, p)
		_ = LombScargleFast(tt, y, s, f, o, p, make([]float64, 4000))
		_, _ = FalseAlarmProbability(pick(), n*3, o)
	}
}

func TestLombScargleUncertaintyValueBitsAndScatter(t *testing.T) {
	n := 40
	c := lsChance(21)
	tt, truth, s := make([]float64, n), make([]float64, n), make([]float64, n)
	for i := range tt {
		tt[i] = float64(i)*1.1 + c.uniform()
	}
	for i, v := range tt {
		truth[i] = 2 + 1.5*math.Sin(2*math.Pi*0.13*v) + 0.8*c.gauss()
	}
	for i := range s {
		s[i] = 0.15 + 0.2*c.uniform()
	}
	f := []float64{0.13, 0.2}
	o := lsOpt(1, true)
	p, q, u, b := make([]float64, 2), make([]float64, 2), make([]float64, 2), make([]float64, 2)
	if err := LombScargleU(tt, truth, s, f, o, p, LombScargleUncertainty[float64]{StdDev: u, Bias: b}); err != nil {
		t.Fatal(err)
	}
	if err := NewLombScargle(tt, truth, s, f, o, q); err != nil {
		t.Fatal(err)
	}
	for k := range p {
		if math.Float64bits(p[k]) != math.Float64bits(q[k]) {
			t.Fatalf("power bits differ at %d", k)
		}
	}
	if math.Abs(b[0]-2.0/39.0) >= 1e-12 {
		t.Fatalf("bias %v", b[0])
	}
	runs := 4000
	var sum, sumSq [2]float64
	noisy, r := make([]float64, n), make([]float64, 2)
	for i := 0; i < runs; i++ {
		for j := range noisy {
			noisy[j] = truth[j] + s[j]*c.gauss()
		}
		if err := NewLombScargle(tt, noisy, s, f, o, r); err != nil {
			t.Fatal(err)
		}
		for k := range r {
			sum[k] += r[k]
			sumSq[k] += r[k] * r[k]
		}
	}
	for k := range sum {
		mean := sum[k] / float64(runs)
		scatter := math.Sqrt(sumSq[k]/float64(runs) - mean*mean)
		if ratio := u[k] / scatter; math.Abs(ratio-1) >= 0.06 {
			t.Errorf("frequency %d: %v vs %v", k, u[k], scatter)
		}
	}
}

func TestLombScargleUncertaintyIsExactForSmallErrors(t *testing.T) {
	tt, y := make([]float64, 15), make([]float64, 15)
	for i := range tt {
		tt[i] = float64(i)*0.9 + 0.1*float64(i%4)
		y[i] = 1 + math.Sin(0.9*tt[i]) + 0.1*math.Cos(3.1*tt[i])
	}
	for _, tc := range []struct {
		terms int
		mean  bool
	}{{1, true}, {2, false}, {2, true}} {
		o := lsOpt(tc.terms, tc.mean)
		f, s := []float64{0.15}, []float64{1e-3}
		p, u, b := make([]float64, 1), make([]float64, 1), make([]float64, 1)
		if err := LombScargleU(tt, y, s, f, o, p, LombScargleUncertainty[float64]{StdDev: u, Bias: b}); err != nil {
			t.Fatal(err)
		}
		variance := 0.0
		for j := range y {
			h := 1e-6
			a, c := append([]float64(nil), y...), append([]float64(nil), y...)
			a[j] += h
			c[j] -= h
			pa, pc := make([]float64, 1), make([]float64, 1)
			if err := NewLombScargle(tt, a, s, f, o, pa); err != nil {
				t.Fatal(err)
			}
			if err := NewLombScargle(tt, c, s, f, o, pc); err != nil {
				t.Fatal(err)
			}
			d := (pa[0] - pc[0]) / (2 * h)
			variance += d * d * 1e-6
		}
		if math.Abs(u[0]-math.Sqrt(variance)) >= 1e-6*math.Max(u[0], 1e-3)+1e-9 {
			t.Errorf("%v: %v %v", tc, u[0], math.Sqrt(variance))
		}
	}
}

func TestFalseAlarmProbabilityClosedForms(t *testing.T) {
	o := lsOpt(1, true)
	for _, tc := range []struct {
		power float64
		n     int
	}{{0, 20}, {0.3, 20}, {0.9, 7}, {1, 12}} {
		want := math.Pow(1-tc.power, (float64(tc.n)-3)/2)
		got, err := FalseAlarmProbability(tc.power, tc.n, o)
		if err != nil || math.Abs(got-want) >= 1e-12 {
			t.Errorf("%v %d: %v %v %v", tc.power, tc.n, got, want, err)
		}
	}
	got, err := FalseAlarmProbability(0.4, 6, lsOpt(2, false))
	if err != nil || math.Abs(got-(1-0.16)) >= 1e-12 {
		t.Errorf("two terms: %v %v", got, err)
	}
	g32, err := FalseAlarmProbability(float32(0.5), 7, lsOpt(2, true))
	if err != nil || math.Abs(float64(g32)-0.75) >= 1e-6 {
		t.Errorf("f32: %v %v", g32, err)
	}
	last := 1.0
	for k := 0; k <= 20; k++ {
		v, err := FalseAlarmProbability(float64(k)/20, 30, lsOpt(3, true))
		if err != nil || v < 0 || v > 1 || v > last+1e-15 {
			t.Fatalf("k %d: %v %v", k, v, err)
		}
		last = v
	}
}

func TestFalseAlarmProbabilityErrors(t *testing.T) {
	o := lsOpt(1, true)
	for _, tc := range []struct {
		power float64
		n     int
		name  string
	}{{-0.1, 10, "power"}, {1.1, 10, "power"}, {math.NaN(), 10, "power"}, {0.5, 3, "samples"}, {0.5, 0, "samples"}} {
		_, err := FalseAlarmProbability(tc.power, tc.n, o)
		if err == nil || lsName(t, err) != tc.name {
			t.Errorf("%v %d: %v", tc.power, tc.n, err)
		}
	}
	_, err := FalseAlarmProbability(0.5, 10, lsOpt(9, true))
	if err == nil || lsName(t, err) != "options" {
		t.Errorf("options: %v", err)
	}
}

func TestFastScratchLen(t *testing.T) {
	n, err := FastScratchLen(10, lsOpt(1, true))
	if err != nil || n != 2*512+6*10 {
		t.Fatalf("got %d, %v", n, err)
	}
	if _, err := FastScratchLen(1, lsOpt(1, true)); err == nil || lsName(t, err) != "frequencies" {
		t.Fatalf("count 1: %v", err)
	}
	if _, err := FastScratchLen(10, lsOpt(0, true)); err == nil || lsName(t, err) != "options" {
		t.Fatalf("terms 0: %v", err)
	}
	if _, err := FastScratchLen(math.MaxInt/2, lsOpt(1, true)); !errors.Is(err, ErrOverflow) {
		t.Fatalf("overflow: %v", err)
	}
}

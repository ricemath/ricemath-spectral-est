//go:build cgo

package spectralestcgo

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"sync"
	"testing"

	se "ricemath.com/spectral-est"
	"ricemath.com/spectral-est/internal/fixture"
)

// This file checks that the cgo functions and the pure Go functions agree.
// The row helpers are short copies of the helpers of go/replay_test.go: a test
// package cannot import them. The tolerance of a row is the one of the replay
// test of the function; the cgo and the pure Go result differ by at most twice
// that tolerance.

const valuesPath = "../../tests/fixtures/values.tsv"

type fixtureRow struct {
	Args  []string
	Error string
	Value string
	Scale string
}

func fixtureRows(t testing.TB, function string) []fixtureRow {
	t.Helper()
	table, err := fixture.Read(valuesPath)
	if err != nil {
		t.Fatal(err)
	}
	var found []fixtureRow
	for _, c := range table.Rows {
		if c[0] == function {
			found = append(found, fixtureRow{Args: strings.Split(c[1], ";"), Error: c[2], Value: c[3], Scale: c[4]})
		}
	}
	if len(found) == 0 {
		t.Fatalf("no fixture rows for %s", function)
	}
	return found
}

func list(t testing.TB, text string) []float64 {
	t.Helper()
	var out []float64
	for _, item := range strings.Split(text, ",") {
		if item == "" {
			continue
		}
		v, ok, err := fixture.Float(item)
		if err != nil || !ok {
			t.Fatalf("bad list item %q", item)
		}
		out = append(out, v)
	}
	return out
}

func argF[T se.Float](t testing.TB, r fixtureRow, i int) T {
	t.Helper()
	v, ok, err := fixture.Float(r.Args[i])
	if err != nil || !ok {
		t.Fatalf("bad argument %d: %q", i, r.Args[i])
	}
	return T(v)
}

func argInt(t testing.TB, r fixtureRow, i int) int {
	t.Helper()
	var n int
	if _, err := fmt.Sscanf(r.Args[i], "%d", &n); err != nil {
		t.Fatalf("bad argument %d: %q", i, r.Args[i])
	}
	return n
}

func argList[T se.Float](t testing.TB, r fixtureRow, i int) []T {
	t.Helper()
	values := list(t, r.Args[i])
	out := make([]T, len(values))
	for k, v := range values {
		out[k] = T(v)
	}
	return out
}

// epsilon gives the machine epsilon of T.
func epsilon[T se.Float]() float64 {
	if float64(T(1)/3) != 1.0/3 {
		return 0x1p-23
	}
	return 0x1p-52
}

var windowKinds = map[string]se.CosineWindow{
	"rectangular":     se.CosineWindowRectangular,
	"hann":            se.CosineWindowHann,
	"hamming":         se.CosineWindowHamming,
	"blackman":        se.CosineWindowBlackman,
	"blackman_harris": se.CosineWindowBlackmanHarris,
	"flat_top":        se.CosineWindowFlatTop,
}

// api holds the functions of one implementation: the pure Go package or the cgo package.
type api[T se.Float] struct {
	cosine   func(se.CosineWindow, se.Symmetry, []T) error
	kaiser   func(T, []T) error
	coherent func([]T) (T, error)
	noiseBW  func([]T) (T, error)
	dpss     func(T, int, []T, []T, []float64) error
	welch    func([]T, T, []T, se.WelchOptions, []T, []T) error
	welchU   func([]T, []T, T, []T, se.WelchOptions, []T, se.WelchUncertainty[T], []T) error
	stft     func([]T, []T, int, []se.Complex[T], []se.Complex[T]) (int, error)
	istft    func([]se.Complex[T], []T, int, []T, []se.Complex[T]) (int, error)
	analytic func([]T, []se.Complex[T], []se.Complex[T]) error
	stftU    func([]T, []T, []T, int, []se.Complex[T], []se.ComplexVariance[T], []se.Complex[T]) (int, error)
	analyU   func([]T, []T, []se.Complex[T], []se.ComplexVariance[T], []se.Complex[T]) error
	mt       func([]T, T, se.Tapers[T], []T, []float64) error
	mtAdapt  func([]T, T, se.Tapers[T], []T, []float64) error
	mtF      func([]T, T, se.Tapers[T], []T, []float64) error
	mtU      func([]T, []T, T, se.Tapers[T], se.Weighting, []T, se.MultitaperUncertainty[T], []float64) error
	ls       func(t, y, s, f []T, o se.LombScargle, p []T) error
	scratch  func(int, se.LombScargle) (int, error)
	lsFast   func(t, y, s, f []T, o se.LombScargle, p []T, scratch []float64) error
	lsU      func(t, y, s, f []T, o se.LombScargle, p []T, u se.LombScargleUncertainty[T]) error
	fap      func(T, int, se.LombScargle) (T, error)
	tone     func(x, work []se.Complex[T]) (T, error)
	toneU    func(x, s, work []se.Complex[T]) (T, T, error)
	naff     func([]se.Complex[T], int, []T, []se.Complex[T]) error
	polar    func(se.Complex[T], se.ComplexVariance[T]) (se.Polar[T], error)
	stream   func(T, []T, se.WelchOptions, []T, []T) (streamer[T], error)
}

type streamer[T se.Float] interface {
	Push([]T) error
	Finish() (int, error)
}

func goAPI[T se.Float]() api[T] {
	return api[T]{
		cosine: se.NewCosineWindow[T], kaiser: se.Kaiser[T], coherent: se.CoherentGain[T], noiseBW: se.NoiseBandwidth[T],
		dpss: se.Dpss[T], welch: se.ComputeWelch[T], welchU: se.WelchU[T], stft: se.Stft[T], istft: se.Istft[T],
		analytic: se.AnalyticSignal[T], stftU: se.StftU[T], analyU: se.AnalyticSignalU[T],
		mt: se.Multitaper[T], mtAdapt: se.MultitaperAdaptive[T], mtF: se.MultitaperFTest[T], mtU: se.MultitaperU[T],
		ls: se.NewLombScargle[T], scratch: se.FastScratchLen, lsFast: se.LombScargleFast[T], lsU: se.LombScargleU[T],
		fap: se.FalseAlarmProbability[T], tone: se.ToneFrequency[T], toneU: se.ToneFrequencyU[T], naff: se.Naff[T],
		polar: se.NewPolar[T],
		stream: func(rate T, w []T, o se.WelchOptions, p, s []T) (streamer[T], error) {
			v, err := se.NewWelch(rate, w, o, p, s)
			if err != nil {
				return nil, err
			}
			return v, nil
		},
	}
}

func cgoAPI64() api[float64] {
	return api[float64]{
		cosine: NewCosineWindow, kaiser: Kaiser, coherent: CoherentGain, noiseBW: NoiseBandwidth,
		dpss: Dpss, welch: ComputeWelch, welchU: WelchU, stft: Stft, istft: Istft,
		analytic: AnalyticSignal, stftU: StftU, analyU: AnalyticSignalU,
		mt: Multitaper, mtAdapt: MultitaperAdaptive, mtF: MultitaperFTest, mtU: MultitaperU,
		ls: NewLombScargle, scratch: FastScratchLen, lsFast: LombScargleFast, lsU: LombScargleU,
		fap: FalseAlarmProbability, tone: ToneFrequency, toneU: ToneFrequencyU, naff: Naff,
		polar: NewPolar,
		stream: func(rate float64, w []float64, o se.WelchOptions, p, s []float64) (streamer[float64], error) {
			v, err := NewWelch(rate, w, o, p, s)
			if err != nil {
				return nil, err
			}
			return v, nil
		},
	}
}

func cgoAPI32() api[float32] {
	return api[float32]{
		cosine: NewCosineWindowF32, kaiser: KaiserF32, coherent: CoherentGainF32, noiseBW: NoiseBandwidthF32,
		dpss: DpssF32, welch: ComputeWelchF32, welchU: WelchUF32, stft: StftF32, istft: IstftF32,
		analytic: AnalyticSignalF32, stftU: StftUF32, analyU: AnalyticSignalUF32,
		mt: MultitaperF32, mtAdapt: MultitaperAdaptiveF32, mtF: MultitaperFTestF32, mtU: MultitaperUF32,
		ls: NewLombScargleF32, scratch: FastScratchLenF32, lsFast: LombScargleFastF32, lsU: LombScargleUF32,
		fap: FalseAlarmProbabilityF32, tone: ToneFrequencyF32, toneU: ToneFrequencyUF32, naff: NaffF32,
		polar: NewPolarF32,
		stream: func(rate float32, w []float32, o se.WelchOptions, p, s []float32) (streamer[float32], error) {
			v, err := NewWelchF32(rate, w, o, p, s)
			if err != nil {
				return nil, err
			}
			return v, nil
		},
	}
}

func flatten[T se.Float](v []se.Complex[T]) []T {
	out := make([]T, 0, 2*len(v))
	for _, c := range v {
		out = append(out, c.Re, c.Im)
	}
	return out
}

func hann[T se.Float](n int) []T {
	w := make([]T, n)
	for j := range w {
		w[j] = T(0.5 - 0.5*math.Cos(2*math.Pi*float64(j)/float64(n)))
	}
	return w
}

func toneSignal[T se.Float](n int, amplitude, phase, f float64) []se.Complex[T] {
	x := make([]se.Complex[T], n)
	for j := range x {
		a := 2 * math.Pi * (f*float64(j) + phase)
		x[j] = se.Complex[T]{Re: T(amplitude * math.Cos(a)), Im: T(amplitude * math.Sin(a))}
	}
	return x
}

// welchRow gives the arguments of a welch row.
func welchRow[T se.Float](t testing.TB, a api[T], r fixtureRow) (power []T, err error) {
	t.Helper()
	n := argInt(t, r, 1)
	o := se.WelchOptions{Overlap: argInt(t, r, 2), Detrend: se.DetrendConstant, Scaling: se.ScalingSpectrum}
	if r.Args[4] == "none" {
		o.Detrend = se.DetrendNone
	}
	if r.Args[5] == "density" {
		o.Scaling = se.ScalingDensity
	}
	kind := se.CosineWindowRectangular
	if r.Args[3] == "hann" {
		kind = se.CosineWindowHann
	}
	window := make([]T, n)
	if err := a.cosine(kind, se.SymmetryPeriodic, window); err != nil {
		t.Fatal(err)
	}
	power = make([]T, n/2+1)
	err = a.welch(argList[T](t, r, 6), argF[T](t, r, 0), window, o, power, make([]T, 7*n))
	return power, err
}

// spec is the check of one function of values.tsv.
type spec[T se.Float] struct {
	name string
	tol  func(want, scale float64) float64
	call func(t testing.TB, a api[T], r fixtureRow) ([]T, error)
}

func ulpsTol[T se.Float](ulps float64) func(want, scale float64) float64 {
	return func(_, scale float64) float64 { return ulps * epsilon[T]() * scale }
}

func specs[T se.Float]() []spec[T] { return append(specsA[T](), specsB[T]()...) }

func specsA[T se.Float]() []spec[T] {
	dpssCall := func(ratios bool) func(testing.TB, api[T], fixtureRow) ([]T, error) {
		return func(t testing.TB, a api[T], r fixtureRow) ([]T, error) {
			n, count := argInt(t, r, 0), argInt(t, r, 2)
			out, rat := make([]T, n*count), make([]T, count)
			if err := a.dpss(argF[T](t, r, 1), count, out, rat, make([]float64, 3*n)); err != nil {
				return nil, err
			}
			if ratios {
				return rat, nil
			}
			return out, nil
		}
	}
	return []spec[T]{
		{"cosine_window", ulpsTol[T](8), func(t testing.TB, a api[T], r fixtureRow) ([]T, error) {
			kind, ok := windowKinds[r.Args[0]]
			if !ok {
				t.Fatalf("window %s", r.Args[0])
			}
			symmetry := se.SymmetrySymmetric
			if r.Args[1] == "periodic" {
				symmetry = se.SymmetryPeriodic
			}
			out := make([]T, argInt(t, r, 2))
			err := a.cosine(kind, symmetry, out)
			return out, err
		}},
		{"kaiser", ulpsTol[T](128), func(t testing.TB, a api[T], r fixtureRow) ([]T, error) {
			out := make([]T, argInt(t, r, 1))
			err := a.kaiser(argF[T](t, r, 0), out)
			return out, err
		}},
		{"dpss", ulpsTol[T](256), dpssCall(false)},
		{"dpss_ratios", ulpsTol[T](256), dpssCall(true)},
		{"welch", ulpsTol[T](64), func(t testing.TB, a api[T], r fixtureRow) ([]T, error) {
			power, err := welchRow(t, a, r)
			n, rate := argInt(t, r, 1), argF[T](t, r, 0)
			out := make([]T, 0, 2*len(power))
			for k := range power {
				out = append(out, T(float64(rate)*float64(k)/float64(n)))
			}
			return append(out, power...), err
		}},
		{"stft", ulpsTol[T](128), func(t testing.TB, a api[T], r fixtureRow) ([]T, error) {
			n, hop := argInt(t, r, 0), argInt(t, r, 1)
			out := make([]se.Complex[T], len(list(t, r.Value))/2)
			_, err := a.stft(argList[T](t, r, 2), hann[T](n), hop, out, make([]se.Complex[T], 3*n))
			return flatten(out), err
		}},
		{"analytic_signal", ulpsTol[T](128), func(t testing.TB, a api[T], r fixtureRow) ([]T, error) {
			x := argList[T](t, r, 0)
			out := make([]se.Complex[T], len(x))
			err := a.analytic(x, out, make([]se.Complex[T], 2*len(x)))
			return flatten(out), err
		}},
	}
}

func specsB[T se.Float]() []spec[T] {
	mtCall := func(pick func(a api[T]) func([]T, T, se.Tapers[T], []T, []float64) error) func(testing.TB, api[T], fixtureRow) ([]T, error) {
		return func(t testing.TB, a api[T], r fixtureRow) ([]T, error) {
			tapers := se.Tapers[T]{HalfBandwidth: argF[T](t, r, 1), Count: argInt(t, r, 2)}
			x := argList[T](t, r, 3)
			out := make([]T, len(x)/2+1)
			err := pick(a)(x, argF[T](t, r, 0), tapers, out, make([]float64, tapers.Count*(len(x)+4)+5*len(x)))
			return out, err
		}
	}
	return []spec[T]{
		{"multitaper", ulpsTol[T](64), mtCall(func(a api[T]) func([]T, T, se.Tapers[T], []T, []float64) error { return a.mt })},
		{"multitaper_adaptive", ulpsTol[T](64), mtCall(func(a api[T]) func([]T, T, se.Tapers[T], []T, []float64) error { return a.mtAdapt })},
		{"multitaper_f_test", ulpsTol[T](64), mtCall(func(a api[T]) func([]T, T, se.Tapers[T], []T, []float64) error { return a.mtF })},
		{"lomb_scargle", ulpsTol[T](64), func(t testing.TB, a api[T], r fixtureRow) ([]T, error) {
			o := se.LombScargle{Terms: argInt(t, r, 0), FitMean: r.Args[1] == "1"}
			f := argList[T](t, r, 5)
			p := make([]T, len(f))
			err := a.ls(argList[T](t, r, 2), argList[T](t, r, 3), argList[T](t, r, 4), f, o, p)
			return p, err
		}},
		{"tone", func(_, scale float64) float64 {
			if epsilon[T]() < 1e-10 {
				return 1e-10
			}
			return 64 * epsilon[T]() * scale
		}, func(t testing.TB, a api[T], r fixtureRow) ([]T, error) {
			n := argInt(t, r, 0)
			want := list(t, r.Value)[0]
			x := toneSignal[T](n, argF[float64](t, r, 1), argF[float64](t, r, 2), want)
			f, err := a.tone(x, make([]se.Complex[T], n))
			if err != nil {
				return nil, err
			}
			out := make([]T, 1)
			if err := a.naff(x, 1, out, make([]se.Complex[T], n)); err != nil {
				return nil, err
			}
			return []T{f, out[0]}, nil
		}},
		{"polar", func(want, _ float64) float64 {
			if epsilon[T]() < 1e-10 {
				return 1e-14 * (1 + math.Abs(want))
			}
			return 1e-4 * (1 + math.Abs(want))
		}, func(t testing.TB, a api[T], r fixtureRow) ([]T, error) {
			v := make([]T, len(r.Args))
			for i := range v {
				v[i] = argF[T](t, r, i)
			}
			p, err := a.polar(se.Complex[T]{Re: v[0], Im: v[1]}, se.ComplexVariance[T]{Re: v[2], Im: v[3], Covariance: v[4]})
			return []T{p.Amplitude, p.AmplitudeStdDev, p.Phase, p.PhaseStdDev}, err
		}},
	}
}

// kindOf gives the error kind of a spectralest error and the input name.
func kindOf(err error) (kind, name string) {
	var in *se.InvalidInputError
	var ln *se.LengthError
	var ov *se.OverflowError
	switch {
	case errors.As(err, &in):
		return "invalid_input", in.Name
	case errors.As(err, &ln):
		return "length", ln.Name
	case errors.As(err, &ov):
		return "overflow", ov.Function
	default:
		return "other", err.Error()
	}
}

// pairRows runs the rows of one function with both implementations.
func pairRows[T se.Float](t *testing.T, sp spec[T], goA, cgoA api[T]) (rows, equal int) {
	t.Helper()
	for i, r := range fixtureRows(t, sp.name) {
		rows++
		goOut, goErr := sp.call(t, goA, r)
		cgoOut, cgoErr := sp.call(t, cgoA, r)
		if (goErr == nil) != (cgoErr == nil) {
			t.Errorf("%s row %d: go error %v, cgo error %v", sp.name, i, goErr, cgoErr)
			continue
		}
		if goErr != nil {
			gk, gn := kindOf(goErr)
			ck, cn := kindOf(cgoErr)
			wantKind, _, _ := strings.Cut(r.Error, ":")
			if gk != ck || gn != cn || ck != wantKind {
				t.Errorf("%s row %d: go error %s %q, cgo error %s %q, row %q", sp.name, i, gk, gn, ck, cn, r.Error)
			}
			equal++
			continue
		}
		if r.Error != "" {
			t.Errorf("%s row %d: no error, want %s", sp.name, i, r.Error)
			continue
		}
		scale := 1.0
		if s := list(t, r.Scale); len(s) > 0 {
			scale = s[0]
		}
		want := list(t, r.Value)
		if sp.name == "tone" {
			want = []float64{want[0], want[0]}
		}
		if len(want) != len(goOut) || len(want) != len(cgoOut) {
			t.Errorf("%s row %d: %d values (go), %d (cgo), want %d", sp.name, i, len(goOut), len(cgoOut), len(want))
			continue
		}
		bitsEqual := true
		for k, w := range want {
			tol := sp.tol(w, scale)
			g, c := float64(goOut[k]), float64(cgoOut[k])
			if !(math.Abs(g-w) <= tol) || !(math.Abs(c-w) <= tol) || !(math.Abs(g-c) <= 2*tol) {
				t.Errorf("%s row %d value %d: go %v, cgo %v, want %v, tolerance %v", sp.name, i, k, g, c, w, tol)
			}
			bitsEqual = bitsEqual && goOut[k] == cgoOut[k]
		}
		if bitsEqual {
			equal++
		}
	}
	return rows, equal
}

func agreeFixtures[T se.Float](t *testing.T, cgoA api[T]) {
	t.Helper()
	totalRows, totalEqual := 0, 0
	for _, sp := range specs[T]() {
		rows, equal := pairRows(t, sp, goAPI[T](), cgoA)
		t.Logf("%s: %d rows, %d with equal bits", sp.name, rows, equal)
		totalRows += rows
		totalEqual += equal
	}
	t.Logf("all functions: %d rows, %d rows with equal bits", totalRows, totalEqual)
}

func TestCgoAgreesWithPureGoOnTheFixturesF64(t *testing.T) { agreeFixtures(t, cgoAPI64()) }

func TestCgoAgreesWithPureGoOnTheFixturesF32(t *testing.T) { agreeFixtures(t, cgoAPI32()) }

// signal gives a test signal of n samples.
func signal[T se.Float](n int) []T {
	x := make([]T, n)
	for i := range x {
		a := float64(i)
		x[i] = T(math.Sin(2*math.Pi*0.1*a) + 0.3*math.Cos(2*math.Pi*0.31*a) + 0.1*math.Sin(a*a))
	}
	return x
}

func constant[T se.Float](n int, v T) []T {
	out := make([]T, n)
	for i := range out {
		out[i] = v
	}
	return out
}

// near reports whether two lists agree within rel times the largest value.
func near[T se.Float](a, b []T, rel float64) error {
	if len(a) != len(b) {
		return fmt.Errorf("%d values and %d values", len(a), len(b))
	}
	big := 1e-300
	for _, v := range b {
		big = math.Max(big, math.Abs(float64(v)))
	}
	for i := range a {
		if d := math.Abs(float64(a[i]) - float64(b[i])); !(d <= rel*big) {
			return fmt.Errorf("value %d: %v and %v", i, a[i], b[i])
		}
	}
	return nil
}

// synthetic is a call on inputs that values.tsv does not hold.
type synthetic[T se.Float] struct {
	name string
	run  func(a api[T]) ([]T, error)
}

func syntheticCalls[T se.Float]() []synthetic[T] {
	const n = 64
	x, sd := signal[T](n), constant[T](n, 0.05)
	opts := se.WelchOptions{Overlap: 8, Detrend: se.DetrendConstant, Scaling: se.ScalingDensity}
	win := hann[T](16)
	tapers := se.Tapers[T]{HalfBandwidth: 3, Count: 4}
	mtScratch := make([]float64, tapers.Count*(n+4)+5*n)
	cx := toneSignal[T](n, 1, 0.1, 0.123)
	csd := make([]se.Complex[T], n)
	for i := range csd {
		csd[i] = se.Complex[T]{Re: 0.01, Im: 0.02}
	}
	return append(syntheticLomb[T](), []synthetic[T]{
		{"coherent_gain", func(a api[T]) ([]T, error) { v, err := a.coherent(win); return []T{v}, err }},
		{"noise_bandwidth", func(a api[T]) ([]T, error) { v, err := a.noiseBW(win); return []T{v}, err }},
		{"welch_u", func(a api[T]) ([]T, error) {
			p := make([]T, 9)
			u := se.WelchUncertainty[T]{StdDev: make([]T, 9), Bias: make([]T, 9), DegreesOfFreedom: make([]T, 9)}
			err := a.welchU(x, sd, 2, win, opts, p, u, make([]T, 12*16))
			return join(p, u.StdDev, u.Bias, u.DegreesOfFreedom), err
		}},
		{"stft_istft", func(a api[T]) ([]T, error) {
			lifted := make([]T, len(win))
			for j := range win {
				lifted[j] = win[j] + 0.1
			}
			out := make([]se.Complex[T], 7*9)
			frames, err := a.stft(x, lifted, 8, out, make([]se.Complex[T], 32))
			if err != nil {
				return nil, err
			}
			back := make([]T, n)
			covered, err := a.istft(out[:frames*9], lifted, 8, back, make([]se.Complex[T], 32))
			return join(back, []T{T(covered)}), err
		}},
		{"stft_u", func(a api[T]) ([]T, error) {
			out, v := make([]se.Complex[T], 7*9), make([]se.ComplexVariance[T], 7*9)
			_, err := a.stftU(x, sd, win, 8, out, v, make([]se.Complex[T], 32))
			flat := flatten(out)
			for _, c := range v {
				flat = append(flat, c.Re, c.Im, c.Covariance)
			}
			return flat, err
		}},
		{"analytic_signal_u", func(a api[T]) ([]T, error) {
			out, v := make([]se.Complex[T], n), make([]se.ComplexVariance[T], n)
			err := a.analyU(x, sd, out, v, make([]se.Complex[T], 3*n))
			flat := flatten(out)
			for _, c := range v {
				flat = append(flat, c.Re, c.Im, c.Covariance)
			}
			return flat, err
		}},
		{"multitaper_u", func(a api[T]) ([]T, error) {
			p := make([]T, n/2+1)
			u := se.MultitaperUncertainty[T]{StdDev: make([]T, n/2+1), Bias: make([]T, n/2+1), DegreesOfFreedom: make([]T, n/2+1)}
			err := a.mtU(x, sd, 2, tapers, se.WeightingAdaptive, p, u, mtScratch)
			return join(p, u.StdDev, u.Bias, u.DegreesOfFreedom), err
		}},
		{"tone_frequency_u", func(a api[T]) ([]T, error) {
			f, s, err := a.toneU(cx, csd, make([]se.Complex[T], n))
			return []T{f, s}, err
		}},
		{"welch_stream", func(a api[T]) ([]T, error) {
			p := make([]T, 9)
			w, err := a.stream(2, win, opts, p, make([]T, 12*16))
			if err != nil {
				return nil, err
			}
			for _, block := range [][]T{x[:10], x[10:37], x[37:]} {
				if err := w.Push(block); err != nil {
					return nil, err
				}
			}
			segments, err := w.Finish()
			return join(p, []T{T(segments)}), err
		}},
	}...)
}

// syntheticLomb gives the calls of the Lomb-Scargle functions.
func syntheticLomb[T se.Float]() []synthetic[T] {
	tt := make([]T, 40)
	for i := range tt {
		tt[i] = T(float64(i) + 0.3*math.Sin(float64(i)))
	}
	freqs := []T{0.01, 0.02, 0.03, 0.05, 0.08, 0.13}
	ls := se.LombScargle{Terms: 2, FitMean: true}
	return []synthetic[T]{
		{"fast_scratch_len", func(a api[T]) ([]T, error) { v, err := a.scratch(100, ls); return []T{T(v)}, err }},
		{"lomb_scargle_fast", func(a api[T]) ([]T, error) {
			p := make([]T, 64)
			f := make([]T, 64)
			for i := range f {
				f[i] = T(0.005 * float64(i+1))
			}
			need, err := a.scratch(len(f), ls)
			if err != nil {
				return nil, err
			}
			err = a.lsFast(tt, signal[T](40), constant[T](40, 0.1), f, ls, p, make([]float64, need))
			return p, err
		}},
		{"lomb_scargle_u", func(a api[T]) ([]T, error) {
			p := make([]T, len(freqs))
			u := se.LombScargleUncertainty[T]{StdDev: make([]T, len(freqs)), Bias: make([]T, len(freqs))}
			err := a.lsU(tt, signal[T](40), constant[T](40, 0.1), freqs, ls, p, u)
			return join(p, u.StdDev, u.Bias), err
		}},
		{"false_alarm_probability", func(a api[T]) ([]T, error) { v, err := a.fap(0.3, 40, ls); return []T{v}, err }},
	}
}

func agreeSynthetic[T se.Float](t *testing.T, cgoA api[T], rel float64) {
	t.Helper()
	for _, c := range syntheticCalls[T]() {
		goOut, goErr := c.run(goAPI[T]())
		cgoOut, cgoErr := c.run(cgoA)
		if goErr != nil || cgoErr != nil {
			t.Errorf("%s: go error %v, cgo error %v", c.name, goErr, cgoErr)
			continue
		}
		if err := near(cgoOut, goOut, rel); err != nil {
			t.Errorf("%s: %v", c.name, err)
		}
	}
}

func TestCgoAgreesWithPureGoOnOtherInputsF64(t *testing.T) { agreeSynthetic(t, cgoAPI64(), 1e-9) }

func TestCgoAgreesWithPureGoOnOtherInputsF32(t *testing.T) { agreeSynthetic(t, cgoAPI32(), 2e-3) }

func TestCgoStreamHasTheBitsOfTheBatchFunction(t *testing.T) {
	x, win := signal[float64](100), hann[float64](16)
	opts := se.WelchOptions{Overlap: 4, Detrend: se.DetrendConstant, Scaling: se.ScalingSpectrum}
	batch := make([]float64, 9)
	if err := ComputeWelch(x, 1, win, opts, batch, make([]float64, 7*16)); err != nil {
		t.Fatal(err)
	}
	power := make([]float64, 9)
	w, err := NewWelch(1, win, opts, power, make([]float64, 7*16))
	if err != nil {
		t.Fatal(err)
	}
	for _, block := range [][]float64{x[:7], x[7:50], x[50:]} {
		if err := w.Push(block); err != nil {
			t.Fatal(err)
		}
	}
	if _, err := w.Finish(); err != nil {
		t.Fatal(err)
	}
	for i := range power {
		if power[i] != batch[i] {
			t.Fatalf("bin %d: stream %v, batch %v", i, power[i], batch[i])
		}
	}
}

// invalidCase is a call with an invalid input for both implementations.
type invalidCase struct {
	name string
	goFn func() error
	cgo  func() error
}

func invalidCases() []invalidCase {
	x, win := signal[float64](32), hann[float64](8)
	bad := se.WelchOptions{Overlap: 8}
	return []invalidCase{
		{
			"kaiser beta", func() error { return se.Kaiser(math.NaN(), make([]float64, 8)) },
			func() error { return Kaiser(math.NaN(), make([]float64, 8)) },
		},
		{"kaiser out", func() error { return se.Kaiser[float64](5, nil) }, func() error { return Kaiser(5, nil) }},
		{
			"window", func() error { return se.NewCosineWindow(se.CosineWindowHann, se.SymmetryPeriodic, []float64{}) },
			func() error { return NewCosineWindow(se.CosineWindowHann, se.SymmetryPeriodic, []float64{}) },
		},
		{
			"welch overlap", func() error { return se.ComputeWelch(x, 1, win, bad, make([]float64, 5), make([]float64, 56)) },
			func() error { return ComputeWelch(x, 1, win, bad, make([]float64, 5), make([]float64, 56)) },
		},
		{"welch rate", func() error {
			return se.ComputeWelch(x, -1, win, se.WelchOptions{}, make([]float64, 5), make([]float64, 56))
		}, func() error {
			return ComputeWelch(x, -1, win, se.WelchOptions{}, make([]float64, 5), make([]float64, 56))
		}},
		{
			"welch power", func() error {
				return se.ComputeWelch(x, 1, win, se.WelchOptions{}, make([]float64, 2), make([]float64, 56))
			},
			func() error {
				return ComputeWelch(x, 1, win, se.WelchOptions{}, make([]float64, 2), make([]float64, 56))
			},
		},
		{
			"dpss", func() error { return se.Dpss(0, 2, make([]float64, 16), make([]float64, 2), make([]float64, 24)) },
			func() error { return Dpss(0, 2, make([]float64, 16), make([]float64, 2), make([]float64, 24)) },
		},
		{
			"tone", func() error { _, err := se.ToneFrequency[float64](nil, nil); return err },
			func() error { _, err := ToneFrequency(nil, nil); return err },
		},
		{
			"polar", func() error { _, err := se.NewPolar(se.Complex[float64]{}, se.ComplexVariance[float64]{}); return err },
			func() error { _, err := NewPolar(se.Complex[float64]{}, se.ComplexVariance[float64]{}); return err },
		},
		{"lomb", func() error {
			return se.NewLombScargle([]float64{1}, []float64{1}, []float64{1}, []float64{1}, se.LombScargle{Terms: 9}, make([]float64, 1))
		}, func() error {
			return NewLombScargle([]float64{1}, []float64{1}, []float64{1}, []float64{1}, se.LombScargle{Terms: 9}, make([]float64, 1))
		}},
	}
}

func TestInvalidInputGivesTheSameErrorTypeAndNameAsPureGo(t *testing.T) {
	for _, c := range invalidCases() {
		goErr, cgoErr := c.goFn(), c.cgo()
		if goErr == nil || cgoErr == nil {
			t.Errorf("%s: go error %v, cgo error %v", c.name, goErr, cgoErr)
			continue
		}
		gk, gn := kindOf(goErr)
		ck, cn := kindOf(cgoErr)
		if gk == "other" || gk != ck || gn != cn {
			t.Errorf("%s: go %s %q (%v), cgo %s %q (%v)", c.name, gk, gn, goErr, ck, cn, cgoErr)
		}
		var in *se.InvalidInputError
		if ck == "invalid_input" && (!errors.As(cgoErr, &in) || !errors.Is(cgoErr, se.ErrInvalidInput)) {
			t.Errorf("%s: %v is not an InvalidInputError", c.name, cgoErr)
		}
	}
}

// hammer holds the inputs and the expected results of the goroutine test.
type hammer struct {
	x, win                []float64
	opts                  se.WelchOptions
	wantKaiser, wantWelch [][]float64
	failures              chan string
}

// round runs one valid and one invalid call of worker g and checks the results.
func (h *hammer) round(g int) {
	failures, x, win, opts := h.failures, h.x, h.win, h.opts
	out := make([]float64, 8+g)
	if err := Kaiser(float64(g+1), out); err != nil {
		failures <- fmt.Sprintf("worker %d: kaiser error %v", g, err)
	}
	for i := range out {
		if out[i] != h.wantKaiser[g][i] {
			failures <- fmt.Sprintf("worker %d: kaiser value %d differs", g, i)
			break
		}
	}
	power := make([]float64, 9)
	if err := ComputeWelch(x, float64(g+1), win, opts, power, make([]float64, 7*16)); err != nil {
		failures <- fmt.Sprintf("worker %d: welch error %v", g, err)
	}
	for i := range power {
		if power[i] != h.wantWelch[g][i] {
			failures <- fmt.Sprintf("worker %d: welch value %d differs", g, i)
			break
		}
	}
	// An invalid call of this worker: a NaN beta, a short power or a bad rate.
	var err error
	var wantName string
	switch g % 3 {
	case 0:
		err, wantName = Kaiser(math.NaN(), make([]float64, 4)), "beta"
	case 1:
		err, wantName = ComputeWelch(x, 1, win, opts, make([]float64, 2), make([]float64, 7*16)), "power"
	default:
		err, wantName = ComputeWelch(x, -1, win, opts, make([]float64, 9), make([]float64, 7*16)), "rate"
	}
	if _, name := kindOf(err); err == nil || name != wantName {
		failures <- fmt.Sprintf("worker %d: error %v, want name %s", g, err, wantName)
	}
}

func TestEightGoroutinesGetTheValueOrErrorOfTheirOwnCall(t *testing.T) {
	const workers, rounds = 8, 100
	x, win := signal[float64](64), hann[float64](16)
	opts := se.WelchOptions{Overlap: 4}
	// The expected results come from serial calls.
	wantKaiser := make([][]float64, workers)
	wantWelch := make([][]float64, workers)
	for g := range workers {
		wantKaiser[g] = make([]float64, 8+g)
		if err := Kaiser(float64(g+1), wantKaiser[g]); err != nil {
			t.Fatal(err)
		}
		wantWelch[g] = make([]float64, 9)
		if err := ComputeWelch(x, float64(g+1), win, opts, wantWelch[g], make([]float64, 7*16)); err != nil {
			t.Fatal(err)
		}
	}
	var wg sync.WaitGroup
	failures := make(chan string, workers*rounds*3)
	h := &hammer{x: x, win: win, opts: opts, wantKaiser: wantKaiser, wantWelch: wantWelch, failures: failures}
	for g := range workers {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for range rounds {
				h.round(g)
			}
		}()
	}
	wg.Wait()
	close(failures)
	for f := range failures {
		t.Error(f)
	}
}

// benchRow gives the first row of a function that has no error.
func benchRow(b *testing.B, function string) fixtureRow {
	b.Helper()
	for _, r := range fixtureRows(b, function) {
		if r.Error == "" {
			return r
		}
	}
	b.Fatalf("no good row of %s", function)
	return fixtureRow{}
}

func benchWelch(b *testing.B, a api[float64]) {
	r := benchRow(b, "welch")
	b.ResetTimer()
	for range b.N {
		if _, err := welchRow(b, a, r); err != nil {
			b.Fatal(err)
		}
	}
}

func benchKaiser(b *testing.B, a api[float64]) {
	r := benchRow(b, "kaiser")
	beta, out := argF[float64](b, r, 0), make([]float64, argInt(b, r, 1))
	b.ResetTimer()
	for range b.N {
		if err := a.kaiser(beta, out); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkComputeWelchGo(b *testing.B) { benchWelch(b, goAPI[float64]()) }

func BenchmarkComputeWelchCgo(b *testing.B) { benchWelch(b, cgoAPI64()) }

func BenchmarkKaiserGo(b *testing.B) { benchKaiser(b, goAPI[float64]()) }

func BenchmarkKaiserCgo(b *testing.B) { benchKaiser(b, cgoAPI64()) }

// join gives the lists one after the other in a new list.
func join[T se.Float](parts ...[]T) []T {
	var out []T
	for _, p := range parts {
		out = append(out, p...)
	}
	return out
}

// extendedAPI holds the cross, DRW and light-curve calls for one precision.
type extendedAPI[T se.Float] struct {
	periodogram                     func([]T, T, []T, se.Scaling, se.Detrend, []T, []T) error
	cross, h1, h2                   func([]T, []T, T, []T, se.WelchOptions, []se.Complex[T], []T) (int, error)
	coherence                       func([]T, []T, T, []T, se.WelchOptions, []T, []T) (int, error)
	scratch                         func(int) (int, bool)
	covariance, structure, power    func(T, se.DampedRandomWalk[T]) (T, error)
	covarianceU, structureU, powerU func(T, se.DampedRandomWalk[T], T, T) (T, T, error)
	driving, infinity               func(T, T) (se.DampedRandomWalk[T], error)
	bending, broken                 func(T, T, T, T, T) (T, error)
	likelihood                      func([]T, []T, []T, T, se.DampedRandomWalk[T]) (T, error)
	fit                             func([]T, []T, []T, se.DampedRandomWalk[T]) (se.DrwMean[T], error)
	simulate                        func([]T, []T, T, se.DampedRandomWalk[T], uint64, []T) error
	sf                              func([]T, []T, []T, []T, se.StructureEstimator, []T, []uint64, []float64) error
	iccf                            func([]T, []T, []T, []T, []T, se.Interpolate, int, []T, []int) error
	dcf                             func([]T, []T, []T, []T, []T, []T, []T, []T, []T, []uint64, []float64) error
	excess                          func([]T, []T) (se.ExcessVariance[T], error)
	interval                        func(T, int) (se.CorrelationInterval[T], error)
}

func extendedGo[T se.Float]() extendedAPI[T] {
	return extendedAPI[T]{
		periodogram: se.Periodogram[T],
		cross:       se.CrossSpectrum[T],
		h1:          se.TransferH1[T],
		h2:          se.TransferH2[T],
		coherence:   se.Coherence[T],
		scratch:     se.CrossSpectrumScratchLen[T],
		covariance:  se.DrwCovariance[T],
		structure:   se.DrwStructureFunction[T],
		power:       se.DrwPower[T],
		covarianceU: se.DrwCovarianceU[T],
		structureU:  se.DrwStructureFunctionU[T],
		powerU:      se.DrwPowerU[T],
		driving:     se.DrwFromDrivingAmplitude[T],
		infinity:    se.DrwFromSfInfinity[T],
		bending:     se.BendingPowerLaw[T],
		broken:      se.BrokenPowerLaw[T],
		likelihood:  se.DrwLogLikelihood[T],
		fit:         se.DrwFitMean[T],
		simulate:    se.DrwSimulate[T],
		sf:          se.StructureFunction[T],
		iccf:        se.InterpolatedCrossCorrelation[T],
		dcf:         se.DiscreteCorrelation[T],
		excess:      se.ExcessVarianceOf[T],
		interval:    se.CorrelationIntervalOf[T],
	}
}

func extended64() extendedAPI[float64] {
	return extendedAPI[float64]{
		periodogram: Periodogram,
		cross:       CrossSpectrum,
		h1:          TransferH1,
		h2:          TransferH2,
		coherence:   Coherence,
		scratch:     CrossSpectrumScratchLen,
		covariance:  DrwCovariance,
		structure:   DrwStructureFunction,
		power:       DrwPower,
		covarianceU: DrwCovarianceU,
		structureU:  DrwStructureFunctionU,
		powerU:      DrwPowerU,
		driving:     DrwFromDrivingAmplitude,
		infinity:    DrwFromSfInfinity,
		bending:     BendingPowerLaw,
		broken:      BrokenPowerLaw,
		likelihood:  DrwLogLikelihood,
		fit:         DrwFitMean,
		simulate:    DrwSimulate,
		sf:          StructureFunction,
		iccf:        InterpolatedCrossCorrelation,
		dcf:         DiscreteCorrelation,
		excess:      ExcessVarianceOf,
		interval:    CorrelationIntervalOf,
	}
}

func extended32() extendedAPI[float32] {
	return extendedAPI[float32]{
		periodogram: PeriodogramF32,
		cross:       CrossSpectrumF32,
		h1:          TransferH1F32,
		h2:          TransferH2F32,
		coherence:   CoherenceF32,
		scratch:     CrossSpectrumScratchLenF32,
		covariance:  DrwCovarianceF32,
		structure:   DrwStructureFunctionF32,
		power:       DrwPowerF32,
		covarianceU: DrwCovarianceUF32,
		structureU:  DrwStructureFunctionUF32,
		powerU:      DrwPowerUF32,
		driving:     DrwFromDrivingAmplitudeF32,
		infinity:    DrwFromSfInfinityF32,
		bending:     BendingPowerLawF32,
		broken:      BrokenPowerLawF32,
		likelihood:  DrwLogLikelihoodF32,
		fit:         DrwFitMeanF32,
		simulate:    DrwSimulateF32,
		sf:          StructureFunctionF32,
		iccf:        InterpolatedCrossCorrelationF32,
		dcf:         DiscreteCorrelationF32,
		excess:      ExcessVarianceOfF32,
		interval:    CorrelationIntervalOfF32,
	}
}

func extendedRows(t *testing.T, name string) [][]string {
	t.Helper()
	table, err := fixture.Read("../../tests/fixtures/" + name + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
	if len(table.Rows) == 0 {
		t.Fatal("empty fixture table")
	}
	return table.Rows
}

func crossReplay[T se.Float](t *testing.T, a extendedAPI[T], r fixtureRow, name string) ([]T, error) {
	t.Helper()
	n := argInt(t, r, 1)
	window := make([]T, n)
	if err := se.NewCosineWindow(windowKinds[r.Args[3]], se.SymmetryPeriodic, window); err != nil {
		t.Fatal(err)
	}
	options := se.WelchOptions{Overlap: argInt(t, r, 2), Detrend: se.DetrendConstant, Scaling: se.ScalingSpectrum}
	if r.Args[4] == "none" {
		options.Detrend = se.DetrendNone
	}
	if r.Args[5] == "density" {
		options.Scaling = se.ScalingDensity
	}
	size, ok := a.scratch(n)
	if !ok {
		t.Fatal("scratch size overflow")
	}
	x, y, rate := argList[T](t, r, 6), argList[T](t, r, 7), argF[T](t, r, 0)
	if name == "coherence" {
		out := make([]T, n/2+1, n/2+2)
		count, err := a.coherence(x, y, rate, window, options, out, make([]T, size))
		return append(out, T(count)), err
	}
	out := make([]se.Complex[T], n/2+1)
	call := a.cross
	if name == "h1" {
		call = a.h1
	}
	if name == "h2" {
		call = a.h2
	}
	count, err := call(x, y, rate, window, options, out, make([]T, size))
	return append(flatten(out), T(count)), err
}

func drwReplay[T se.Float](t *testing.T, a extendedAPI[T], r fixtureRow, name string) ([]T, error) {
	t.Helper()
	switch name {
	case "covariance", "structure_function", "power":
		walk := se.DampedRandomWalk[T]{StdDev: argF[T](t, r, 1), Tau: argF[T](t, r, 2)}
		call := a.covariance
		if name == "structure_function" {
			call = a.structure
		}
		if name == "power" {
			call = a.power
		}
		v, err := call(argF[T](t, r, 0), walk)
		return []T{v}, err
	case "log_likelihood":
		walk := se.DampedRandomWalk[T]{StdDev: argF[T](t, r, 4), Tau: argF[T](t, r, 5)}
		v, err := a.likelihood(argList[T](t, r, 0), argList[T](t, r, 1), argList[T](t, r, 2), argF[T](t, r, 3), walk)
		return []T{v}, err
	case "fit_mean":
		walk := se.DampedRandomWalk[T]{StdDev: argF[T](t, r, 3), Tau: argF[T](t, r, 4)}
		v, err := a.fit(argList[T](t, r, 0), argList[T](t, r, 1), argList[T](t, r, 2), walk)
		return []T{v.Mean, v.StdErr, v.LogLikelihood}, err
	case "simulate":
		seed, err := strconv.ParseUint(r.Args[5], 10, 64)
		if err != nil {
			t.Fatal(err)
		}
		walk := se.DampedRandomWalk[T]{StdDev: argF[T](t, r, 3), Tau: argF[T](t, r, 4)}
		tt := argList[T](t, r, 0)
		out := make([]T, len(tt))
		err = a.simulate(tt, argList[T](t, r, 1), argF[T](t, r, 2), walk, seed, out)
		return out, err
	default:
		t.Fatalf("unknown DRW fixture %s", name)
		return nil, nil
	}
}

func extendedFixtures[T se.Float](t *testing.T, a extendedAPI[T]) {
	t.Helper()
	for _, file := range []string{"cross", "drw"} {
		for i, row := range extendedRows(t, file) {
			// splitmix tests the private generator, which has no public binding.
			if file == "drw" && row[0] == "splitmix" {
				continue
			}
			t.Run(fmt.Sprintf("%s/%s/%d", file, row[0], i), func(t *testing.T) {
				r := fixtureRow{Args: strings.Split(row[1], ";"), Error: row[2], Value: row[3], Scale: row[4]}
				call := drwReplay[T]
				if file == "cross" {
					call = crossReplay[T]
				}
				got, err := call(t, a, r, row[0])
				want, goErr := call(t, extendedGo[T](), r, row[0])
				if err != nil || goErr != nil {
					t.Fatalf("cgo %v, pure Go %v", err, goErr)
				}
				// Compare both ports at twice the existing spectral replay bound.
				ulps := 128.0
				if file == "cross" {
					ulps = 64
				}
				if err := near(got, want, 2*ulps*epsilon[T]()); err != nil {
					t.Fatal(err)
				}
			})
		}
	}
}

func TestCgoCrossAndDrwFixturesF64(t *testing.T) { extendedFixtures(t, extended64()) }
func TestCgoCrossAndDrwFixturesF32(t *testing.T) { extendedFixtures(t, extended32()) }

// extendedCall runs the same input with either implementation.
type extendedCall[T se.Float] struct {
	name string
	call func(extendedAPI[T]) ([]T, error)
}

func extendedCrossCalls[T se.Float](bad bool) []extendedCall[T] {
	x, window := signal[T](16), []T{1, 1, 1, 1}
	rate := T(2)
	if bad {
		rate = -1
	}
	opts := se.WelchOptions{Detrend: se.DetrendNone, Scaling: se.ScalingDensity}
	complexCall := func(pick func(extendedAPI[T]) func([]T, []T, T, []T, se.WelchOptions, []se.Complex[T], []T) (int, error)) func(extendedAPI[T]) ([]T, error) {
		return func(a extendedAPI[T]) ([]T, error) {
			n, _ := a.scratch(len(window))
			out := make([]se.Complex[T], 3)
			count, err := pick(a)(x, x, rate, window, opts, out, make([]T, n))
			return append(flatten(out), T(count)), err
		}
	}
	return []extendedCall[T]{
		{"periodogram", func(a extendedAPI[T]) ([]T, error) {
			out := make([]T, 3)
			err := a.periodogram(x[:4], rate, window, opts.Scaling, opts.Detrend, out, make([]T, 7*len(window)))
			return out, err
		}},
		{"cross", complexCall(func(a extendedAPI[T]) func([]T, []T, T, []T, se.WelchOptions, []se.Complex[T], []T) (int, error) {
			return a.cross
		})},
		{"h1", complexCall(func(a extendedAPI[T]) func([]T, []T, T, []T, se.WelchOptions, []se.Complex[T], []T) (int, error) {
			return a.h1
		})},
		{"h2", complexCall(func(a extendedAPI[T]) func([]T, []T, T, []T, se.WelchOptions, []se.Complex[T], []T) (int, error) {
			return a.h2
		})},
		{"coherence", func(a extendedAPI[T]) ([]T, error) {
			n, _ := a.scratch(len(window))
			out := make([]T, 3, 4)
			count, err := a.coherence(x, x, rate, window, opts, out, make([]T, n))
			return append(out, T(count)), err
		}},
	}
}

func extendedModelCalls[T se.Float](bad bool) []extendedCall[T] {
	walk := se.DampedRandomWalk[T]{StdDev: 2, Tau: 3}
	if bad {
		walk.Tau = -1
	}
	calls := make([]extendedCall[T], 0, 6)
	models := []func(extendedAPI[T]) func(T, se.DampedRandomWalk[T]) (T, error){
		func(a extendedAPI[T]) func(T, se.DampedRandomWalk[T]) (T, error) { return a.covariance },
		func(a extendedAPI[T]) func(T, se.DampedRandomWalk[T]) (T, error) { return a.structure },
		func(a extendedAPI[T]) func(T, se.DampedRandomWalk[T]) (T, error) { return a.power },
	}
	uncertainties := []func(extendedAPI[T]) func(T, se.DampedRandomWalk[T], T, T) (T, T, error){
		func(a extendedAPI[T]) func(T, se.DampedRandomWalk[T], T, T) (T, T, error) { return a.covarianceU },
		func(a extendedAPI[T]) func(T, se.DampedRandomWalk[T], T, T) (T, T, error) { return a.structureU },
		func(a extendedAPI[T]) func(T, se.DampedRandomWalk[T], T, T) (T, T, error) { return a.powerU },
	}
	for i, name := range []string{"covariance", "structure", "power"} {
		calls = append(calls, extendedCall[T]{name, func(a extendedAPI[T]) ([]T, error) {
			v, err := models[i](a)(1, walk)
			return []T{v}, err
		}}, extendedCall[T]{name + "_u", func(a extendedAPI[T]) ([]T, error) {
			v, u, err := uncertainties[i](a)(1, walk, T(1)/10, T(1)/5)
			return []T{v, u}, err
		}})
	}
	return calls
}

func extendedDrwCalls[T se.Float](bad bool) []extendedCall[T] {
	tau, knee := T(3), T(1)
	if bad {
		tau, knee = -1, -1
	}
	walk := se.DampedRandomWalk[T]{StdDev: 2, Tau: tau}
	times, y, sd := []T{0, 1, 3}, []T{1, 3, 2}, []T{T(1) / 10}
	return []extendedCall[T]{
		{"driving", func(a extendedAPI[T]) ([]T, error) { v, err := a.driving(2, tau); return []T{v.StdDev, v.Tau}, err }},
		{"infinity", func(a extendedAPI[T]) ([]T, error) { v, err := a.infinity(2, tau); return []T{v.StdDev, v.Tau}, err }},
		{"bending", func(a extendedAPI[T]) ([]T, error) { v, err := a.bending(2, 3, knee, 0, 2); return []T{v}, err }},
		{"broken", func(a extendedAPI[T]) ([]T, error) { v, err := a.broken(2, 3, knee, 0, 2); return []T{v}, err }},
		{"likelihood", func(a extendedAPI[T]) ([]T, error) { v, err := a.likelihood(times, y, sd, 1, walk); return []T{v}, err }},
		{"fit", func(a extendedAPI[T]) ([]T, error) {
			v, err := a.fit(times, y, sd, walk)
			return []T{v.Mean, v.StdErr, v.LogLikelihood}, err
		}},
		{"simulate", func(a extendedAPI[T]) ([]T, error) {
			out := make([]T, len(times))
			err := a.simulate(times, sd, 1, walk, 42, out)
			return out, err
		}},
	}
}

func extendedLightCalls[T se.Float](bad bool) []extendedCall[T] {
	times, y, sd := []T{0, 1, 2, 3, 4}, []T{1, 3, 2, 5, 4}, []T{0}
	r := T(1) / 2
	if bad {
		sd[0], r = -1, 1
	}
	return []extendedCall[T]{
		{"structure_rms", func(a extendedAPI[T]) ([]T, error) { return extendedSF(a, times, y, sd, se.RootMeanSquare) }},
		{"structure_absolute", func(a extendedAPI[T]) ([]T, error) { return extendedSF(a, times, y, sd, se.MeanAbsolute) }},
		{"iccf_first", func(a extendedAPI[T]) ([]T, error) { return extendedICCF(a, times, y, bad, se.InterpolateFirst) }},
		{"iccf_second", func(a extendedAPI[T]) ([]T, error) { return extendedICCF(a, times, y, bad, se.InterpolateSecond) }},
		{"iccf_both", func(a extendedAPI[T]) ([]T, error) { return extendedICCF(a, times, y, bad, se.InterpolateBoth) }},
		{"dcf", func(a extendedAPI[T]) ([]T, error) {
			c, e, p := make([]T, 1), make([]T, 1), make([]uint64, 1)
			err := a.dcf(times, y, sd, times, y, sd, []T{-T(1) / 2, T(1) / 2}, c, e, p, make([]float64, 2))
			return []T{c[0], e[0], T(p[0])}, err
		}},
		{"excess", func(a extendedAPI[T]) ([]T, error) {
			v, err := a.excess(y, sd)
			flag := T(0)
			if v.HasFractional {
				flag = 1
			}
			return []T{v.Mean, v.Variance, v.NoiseVariance, v.ExcessVariance, v.Normalized, v.NormalizedStdErr, v.FractionalVariability, v.FractionalVariabilityStdErr, flag}, err
		}},
		{"interval", func(a extendedAPI[T]) ([]T, error) {
			v, err := a.interval(r, 20)
			return []T{v.LowerError, v.UpperError}, err
		}},
	}
}

func extendedSF[T se.Float](a extendedAPI[T], times, y, sd []T, estimator se.StructureEstimator) ([]T, error) {
	out, pairs := make([]T, 2, 4), make([]uint64, 2)
	err := a.sf(times, y, sd, []T{T(1) / 2, T(3) / 2, T(9) / 2}, estimator, out, pairs, make([]float64, 6))
	return append(out, T(pairs[0]), T(pairs[1])), err
}

func extendedICCF[T se.Float](a extendedAPI[T], times, y []T, bad bool, mode se.Interpolate) ([]T, error) {
	minPairs := 3
	if bad {
		minPairs = -1
	}
	out, pairs := make([]T, 1, 2), make([]int, 1)
	err := a.iccf(times, y, times, y, []T{0}, mode, minPairs, out, pairs)
	return append(out, T(pairs[0])), err
}

func checkExtendedCalls[T se.Float](t *testing.T, a extendedAPI[T], bad bool) {
	t.Helper()
	calls := append(extendedCrossCalls[T](bad), extendedModelCalls[T](bad)...)
	calls = append(calls, extendedDrwCalls[T](bad)...)
	calls = append(calls, extendedLightCalls[T](bad)...)
	for _, c := range calls {
		t.Run(c.name, func(t *testing.T) {
			got, err := c.call(a)
			want, goErr := c.call(extendedGo[T]())
			if bad {
				assertErrorParity(t, err, goErr)
				return
			}
			if err != nil || goErr != nil {
				t.Fatalf("cgo %v, Go %v", err, goErr)
			}
			if err := near(got, want, 256*epsilon[T]()); err != nil {
				t.Fatal(err)
			}
		})
	}
}

func assertErrorParity(t *testing.T, got, want error) {
	t.Helper()
	if got == nil || want == nil {
		t.Fatalf("cgo %v, Go %v", got, want)
	}
	gk, gn := kindOf(got)
	wk, wn := kindOf(want)
	if gk == "other" || gk != wk || gn != wn {
		t.Fatalf("cgo %v (%s %s), Go %v (%s %s)", got, gk, gn, want, wk, wn)
	}
}

func TestCgoCrossDrwLightValuesF64(t *testing.T) { checkExtendedCalls(t, extended64(), false) }
func TestCgoCrossDrwLightValuesF32(t *testing.T) { checkExtendedCalls(t, extended32(), false) }
func TestCgoCrossDrwLightErrorsF64(t *testing.T) { checkExtendedCalls(t, extended64(), true) }
func TestCgoCrossDrwLightErrorsF32(t *testing.T) { checkExtendedCalls(t, extended32(), true) }

func extendedLengthCalls[T se.Float]() []extendedCall[T] {
	x, w := []T{1, 2, 3, 4}, []T{1, 1}
	times, sd := []T{0, 1, 2, 3}, []T{0}
	opts := se.WelchOptions{Detrend: se.DetrendNone}
	walk := se.DampedRandomWalk[T]{StdDev: 1, Tau: 2}
	return []extendedCall[T]{
		{"cross_y", func(a extendedAPI[T]) ([]T, error) {
			_, err := a.cross(x, x[:3], 1, w, opts, make([]se.Complex[T], 2), make([]T, 12))
			return nil, err
		}},
		{"h1_scratch", func(a extendedAPI[T]) ([]T, error) {
			_, err := a.h1(x, x, 1, w, opts, make([]se.Complex[T], 2), nil)
			return nil, err
		}},
		{"h2_out", func(a extendedAPI[T]) ([]T, error) {
			_, err := a.h2(x, x, 1, w, opts, nil, make([]T, 12))
			return nil, err
		}},
		{"coherence_segments", func(a extendedAPI[T]) ([]T, error) {
			_, err := a.coherence(x[:2], x[:2], 1, w, opts, make([]T, 2), make([]T, 12))
			return nil, err
		}},
		{"simulate_out", func(a extendedAPI[T]) ([]T, error) { return nil, a.simulate(times, sd, 0, walk, 0, nil) }},
		{"likelihood_y", func(a extendedAPI[T]) ([]T, error) {
			_, err := a.likelihood(times, x[:3], sd, 0, walk)
			return nil, err
		}},
		{"structure_pairs", func(a extendedAPI[T]) ([]T, error) {
			return nil, a.sf(times, x, sd, []T{0, 2}, se.RootMeanSquare, make([]T, 1), nil, make([]float64, 3))
		}},
		{"iccf_pairs", func(a extendedAPI[T]) ([]T, error) {
			return nil, a.iccf(times, x, times, x, []T{0}, se.InterpolateBoth, 3, make([]T, 1), nil)
		}},
		{"dcf_work", func(a extendedAPI[T]) ([]T, error) {
			return nil, a.dcf(times, x, sd, times, x, sd, []T{-1, 1}, make([]T, 1), make([]T, 1), make([]uint64, 1), nil)
		}},
		{"interval_pairs", func(a extendedAPI[T]) ([]T, error) { _, err := a.interval(T(1)/2, -1); return nil, err }},
	}
}

func extendedEdges[T se.Float](t *testing.T, a extendedAPI[T]) {
	t.Helper()
	for _, c := range extendedLengthCalls[T]() {
		t.Run(c.name, func(t *testing.T) {
			_, err := c.call(a)
			_, goErr := c.call(extendedGo[T]())
			assertErrorParity(t, err, goErr)
		})
	}
	for _, n := range []int{0, 1, 8, math.MaxInt / 6, math.MaxInt / 2, math.MaxInt} {
		got, ok := a.scratch(n)
		want, goOK := se.CrossSpectrumScratchLen[T](n)
		if got != want || ok != goOK {
			t.Fatalf("scratch %d: (%d,%t) != (%d,%t)", n, got, ok, want, goOK)
		}
	}
	// Noise above the sample variance makes fractional variability absent.
	got, err := a.excess([]T{1, 3}, []T{3})
	want, goErr := se.ExcessVarianceOf([]T{1, 3}, []T{3})
	if err != nil || goErr != nil || got.HasFractional || got != want {
		t.Fatalf("excess: %+v %+v %v %v", got, want, err, goErr)
	}
	// A failed ICCF call must preserve both output buffers.
	corr, pairs := []T{7}, []int{9}
	err = a.iccf([]T{0, 1, 2}, []T{1, 3, 2}, []T{0, 1, 2}, []T{1, 3, 2}, []T{0}, se.InterpolateBoth, -1, corr, pairs)
	if err == nil || corr[0] != 7 || pairs[0] != 9 {
		t.Fatalf("ICCF: %v %v %v", corr, pairs, err)
	}
}

func TestCgoCrossDrwLightEdgesF64(t *testing.T) { extendedEdges(t, extended64()) }
func TestCgoCrossDrwLightEdgesF32(t *testing.T) { extendedEdges(t, extended32()) }

func ExampleDrwCovariance() {
	value, err := DrwCovariance(0, se.DampedRandomWalk[float64]{StdDev: 2, Tau: 3})
	fmt.Println(value, err)
	// Output: 4 <nil>
}

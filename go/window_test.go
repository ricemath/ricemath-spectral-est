package spectralest

import (
	"errors"
	"io/fs"
	"os"
	"reflect"
	"regexp"
	"slices"
	"strings"
	"testing"
)

// This file replays the cosine_window rows of values.tsv and ports
// tests/window.rs. The tolerance is 8 ulps of the scale, as in the Rust test.

var windowKinds = map[string]CosineWindow{
	"rectangular":     CosineWindowRectangular,
	"hann":            CosineWindowHann,
	"hamming":         CosineWindowHamming,
	"blackman":        CosineWindowBlackman,
	"blackman_harris": CosineWindowBlackmanHarris,
	"flat_top":        CosineWindowFlatTop,
}

func windowReplay[T Float](t *testing.T) {
	call := func(r fixtureRow) ([]T, error) {
		kind, ok := windowKinds[r.Args[0]]
		if !ok {
			t.Fatalf("window %s", r.Args[0])
		}
		symmetry := SymmetrySymmetric
		if r.Args[1] == "periodic" {
			symmetry = SymmetryPeriodic
		}
		out := make([]T, argInt(t, r, 2))
		if err := NewCosineWindow(kind, symmetry, out); err != nil {
			return nil, err
		}
		return out, nil
	}
	rep := replay(t, "cosine_window", 8, call)
	if rep.Rows != 60 {
		t.Fatalf("replayed %d rows, want 60", rep.Rows)
	}
}

func TestCosineWindowReplaysTheFixturesF64(t *testing.T) { windowReplay[float64](t) }

func TestCosineWindowReplaysTheFixturesF32(t *testing.T) { windowReplay[float32](t) }

func TestCosineWindowAnEmptyWindowIsAnError(t *testing.T) {
	err := NewCosineWindow(CosineWindowHann, SymmetryPeriodic, []float64{})
	var length *LengthError
	if !errors.As(err, &length) || length.Name != "out" || length.Expected != 1 || length.Found != 0 {
		t.Fatalf("got %v", err)
	}
	if !errors.Is(err, ErrLength) {
		t.Fatalf("%v is not ErrLength", err)
	}
}

func TestCosineWindowHannPeriodicExample(t *testing.T) {
	w := make([]float64, 4)
	if err := NewCosineWindow(CosineWindowHann, SymmetryPeriodic, w); err != nil {
		t.Fatal(err)
	}
	if !slices.Equal(w, []float64{0, 0.5, 1, 0.5}) {
		t.Fatalf("got %v", w)
	}
	one := []float64{0}
	if err := NewCosineWindow(CosineWindowBlackman, SymmetrySymmetric, one); err != nil || one[0] != 1 {
		t.Fatalf("one point: %v %v", one, err)
	}
}

func TestCosineWindowHalvesHaveTheSameBits(t *testing.T) {
	for _, kind := range windowKinds {
		w := make([]float64, 9)
		if err := NewCosineWindow(kind, SymmetrySymmetric, w); err != nil {
			t.Fatal(err)
		}
		for i := range w {
			if w[i] != w[len(w)-1-i] {
				t.Fatalf("%v: %v", kind, w)
			}
		}
	}
}

func TestSymmetryAndCosineWindowString(t *testing.T) {
	got := []string{
		CosineWindowRectangular.String(), CosineWindowHann.String(), CosineWindowHamming.String(),
		CosineWindowBlackman.String(), CosineWindowBlackmanHarris.String(), CosineWindowFlatTop.String(),
		CosineWindow(9).String(), SymmetrySymmetric.String(), SymmetryPeriodic.String(), Symmetry(5).String(),
	}
	want := []string{
		"Rectangular", "Hann", "Hamming", "Blackman", "BlackmanHarris", "FlatTop",
		"CosineWindow(9)", "Symmetric", "Periodic", "Symmetry(5)",
	}
	if !slices.Equal(got, want) {
		t.Fatalf("got %v", got)
	}
}

// TestEveryRustFunctionHasAGoFunction reads ../src/lib.rs and checks that the
// functions of its pub use lines are the keys of the map of Go functions.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"analytic_signal":         AnalyticSignal[float64],
		"analytic_signal_u":       AnalyticSignalU[float64],
		"istft":                   Istft[float64],
		"stft":                    Stft[float64],
		"stft_u":                  StftU[float64],
		"multitaper":              Multitaper[float64],
		"multitaper_adaptive":     MultitaperAdaptive[float64],
		"multitaper_f_test":       MultitaperFTest[float64],
		"multitaper_u":            MultitaperU[float64],
		"coherent_gain":           CoherentGain[float64],
		"dpss":                    Dpss[float64],
		"kaiser":                  Kaiser[float64],
		"noise_bandwidth":         NoiseBandwidth[float64],
		"naff":                    Naff[float64],
		"tone_frequency":          ToneFrequency[float64],
		"tone_frequency_u":        ToneFrequencyU[float64],
		"polar":                   NewPolar[float64],
		"false_alarm_probability": FalseAlarmProbability[float64],
		"fast_scratch_len":        FastScratchLen,
		"lomb_scargle":            NewLombScargle[float64],
		"lomb_scargle_fast":       LombScargleFast[float64],
		"lomb_scargle_u":          LombScargleU[float64],
		"welch":                   ComputeWelch[float64],
		"welch_u":                 WelchU[float64],
		"cosine_window":           NewCosineWindow[float64],
	}
	for name, port := range ports {
		if reflect.TypeOf(port).Kind() != reflect.Func {
			t.Errorf("%s: the port is not a function", name)
		}
	}
	source, err := os.ReadFile("../src/lib.rs")
	if err != nil {
		t.Fatal(err)
	}
	// Generated number forms follow their plain function in each language port.
	generated := make(map[string]bool)
	sources := os.DirFS("../src/generated")
	files, err := fs.Glob(sources, "*.rs")
	if err != nil {
		t.Fatal(err)
	}
	for _, file := range files {
		text, err := fs.ReadFile(sources, file)
		if err != nil {
			t.Fatal(err)
		}
		for _, declaration := range regexp.MustCompile(`(?m)^pub (?:const )?fn (\w+)`).FindAllStringSubmatch(string(text), -1) {
			generated[declaration[1]] = true
		}
	}
	var found []string
	for _, use := range regexp.MustCompile(`(?s)pub use ([^;]*);`).FindAllStringSubmatch(string(source), -1) {
		_, names, _ := strings.Cut(use[1], "::")
		for _, name := range regexp.MustCompile(`[A-Za-z_][A-Za-z0-9_]*`).FindAllString(names, -1) {
			if name[0] >= 'a' && name[0] <= 'z' && !generated[name] {
				found = append(found, name)
			}
		}
	}
	slices.Sort(found)
	have := make([]string, 0, len(ports))
	for name := range ports {
		have = append(have, name)
	}
	slices.Sort(have)
	if len(found) != 25 {
		t.Errorf("lib.rs has %d public functions, want 25: %v", len(found), found)
	}
	if !slices.Equal(found, have) {
		t.Fatalf("public functions of lib.rs %v, Go ports %v", found, have)
	}
}

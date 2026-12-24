package spectralest

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

const crossPath = "../tests/fixtures/cross.tsv"

type crossCase struct {
	n       int
	options WelchOptions
	window  []float64
	x, y    []float64
	value   string
	scale   float64
}

func crossList(t *testing.T, text string) []float64 {
	t.Helper()
	parts := strings.Split(text, ",")
	out := make([]float64, 0, len(parts))
	for _, v := range parts {
		f, err := strconv.ParseFloat(v, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, f)
	}
	return out
}

// crossCases reads the rows of one function from the common reference file.
func crossCases(t *testing.T, function string) []crossCase {
	t.Helper()
	data, err := os.ReadFile(crossPath)
	if err != nil {
		t.Fatal(err)
	}
	var found []crossCase
	lines := strings.Split(string(data), "\n")
	for _, line := range lines[2:] {
		c := strings.Split(line, "\t")
		if len(c) < 5 || c[0] != function {
			continue
		}
		a := strings.Split(c[1], ";")
		n, _ := strconv.Atoi(a[1])
		overlap, _ := strconv.Atoi(a[2])
		kind := CosineWindowRectangular
		if a[3] == "hann" {
			kind = CosineWindowHann
		}
		window := make([]float64, n)
		if err := NewCosineWindow(kind, SymmetryPeriodic, window); err != nil {
			t.Fatal(err)
		}
		options := WelchOptions{Overlap: overlap, Detrend: DetrendConstant, Scaling: ScalingSpectrum}
		if a[4] == "none" {
			options.Detrend = DetrendNone
		}
		if a[5] == "density" {
			options.Scaling = ScalingDensity
		}
		scale, err := strconv.ParseFloat(c[4], 64)
		if err != nil {
			t.Fatal(err)
		}
		found = append(found, crossCase{n, options, window, crossList(t, a[6]), crossList(t, a[7]), c[3], scale})
	}
	if len(found) == 0 {
		t.Fatalf("no rows for %s", function)
	}
	return found
}

func crossClose(t *testing.T, got, want, scale float64, what string) {
	t.Helper()
	if math.Abs(got-want) > 1e-10*scale {
		t.Fatalf("%s: %v != %v", what, got, want)
	}
}

func crossParts(t *testing.T, value string) ([]float64, []float64) {
	re, im, _ := strings.Cut(value, "|")
	return crossList(t, re), crossList(t, im)
}

func TestCrossSpectrumMatchesTheReferenceFile(t *testing.T) {
	for _, c := range crossCases(t, "cross") {
		out := make([]Complex[float64], c.n/2+1)
		if _, err := CrossSpectrum(c.x, c.y, 8.0, c.window, c.options, out, make([]float64, 2*c.n)); err != nil {
			t.Fatal(err)
		}
		re, im := crossParts(t, c.value)
		for k, v := range out {
			crossClose(t, v.Re, re[k], c.scale, "re")
			crossClose(t, v.Im, im[k], c.scale, "im")
		}
	}
}

func TestCoherenceMatchesTheReferenceFile(t *testing.T) {
	for _, c := range crossCases(t, "coherence") {
		out := make([]float64, c.n/2+1)
		count, err := Coherence(c.x, c.y, 8.0, c.window, c.options, out, make([]float64, 2*c.n))
		if err != nil || count < 2 {
			t.Fatal(count, err)
		}
		want := crossList(t, c.value)
		for k, v := range out {
			if v < 0 || v > 1 {
				t.Fatalf("coherence %v outside 0..1", v)
			}
			if want[k] != 0 {
				crossClose(t, v, want[k], 1.0, "coherence")
			}
		}
	}
}

func TestTransferFunctionsMatchTheReferenceFile(t *testing.T) {
	type transfer func(x, y []float64, rate float64, window []float64, options WelchOptions, out []Complex[float64], scratch []float64) (int, error)
	for name, f := range map[string]transfer{"h1": TransferH1[float64], "h2": TransferH2[float64]} {
		for _, c := range crossCases(t, name) {
			out := make([]Complex[float64], c.n/2+1)
			if _, err := f(c.x, c.y, 8.0, c.window, c.options, out, make([]float64, 2*c.n)); err != nil {
				t.Fatal(err)
			}
			re, im := crossParts(t, c.value)
			for k, v := range out {
				if re[k] != 0 || im[k] != 0 {
					crossClose(t, v.Re, re[k], c.scale, name+" re")
					crossClose(t, v.Im, im[k], c.scale, name+" im")
				}
			}
		}
	}
}

func TestPeriodogramEqualsWelchOfOneSegment(t *testing.T) {
	x := []float64{1, 2, -1, 0.5, 0.25, -2, 1.5, 1}
	window := make([]float64, 8)
	if err := NewCosineWindow(CosineWindowHann, SymmetryPeriodic, window); err != nil {
		t.Fatal(err)
	}
	got, want := make([]float64, 5), make([]float64, 5)
	if err := Periodogram(x, 2.0, window, ScalingDensity, DetrendConstant, got, make([]float64, 16+8)); err != nil {
		t.Fatal(err)
	}
	options := WelchOptions{Detrend: DetrendConstant, Scaling: ScalingDensity}
	if err := ComputeWelch(x, 2.0, window, options, want, make([]float64, 24)); err != nil {
		t.Fatal(err)
	}
	for k := range got {
		if got[k] != want[k] {
			t.Fatalf("bin %d: %v != %v", k, got[k], want[k])
		}
	}
	var in *InvalidInputError
	if err := Periodogram(x[:4], 2.0, window, ScalingDensity, DetrendNone, got, make([]float64, 24)); !errors.As(err, &in) || in.Name != "x" {
		t.Fatalf("want an error that names x, got %v", err)
	}
}

func TestCrossFunctionsRejectInvalidInput(t *testing.T) {
	ones := []float64{1, 1, 1, 1}
	x := []float64{1, 2, -1, 0.5, 0.25, -2, 1.5, 1}
	options := WelchOptions{Detrend: DetrendNone}
	scratch := make([]float64, 8)
	var length *LengthError
	var invalid *InvalidInputError
	if _, err := CrossSpectrum(x, x[:7], 1.0, ones, options, make([]Complex[float64], 3), scratch); !errors.As(err, &length) || length.Name != "y" {
		t.Fatalf("want a length error that names y, got %v", err)
	}
	bad := append([]float64(nil), x...)
	bad[2] = math.NaN()
	if _, err := TransferH1(x, bad, 1.0, ones, options, make([]Complex[float64], 3), scratch); !errors.As(err, &invalid) || invalid.Name != "y" {
		t.Fatalf("want an error that names y, got %v", err)
	}
	if _, err := Coherence(x[:4], x[:4], 1.0, ones, options, make([]float64, 3), scratch); !errors.As(err, &invalid) || invalid.Name != "x" {
		t.Fatalf("one segment must name x, got %v", err)
	}
	if _, err := TransferH2(x, x, 1.0, ones, options, make([]Complex[float64], 2), scratch); !errors.As(err, &length) || length.Name != "out" {
		t.Fatalf("a short out must name out, got %v", err)
	}
}

func TestCrossSpectrumExample(t *testing.T) {
	options := WelchOptions{Detrend: DetrendNone, Scaling: ScalingDensity}
	out := make([]Complex[float64], 3)
	n, err := CrossSpectrum([]float64{1, 1, 1, 1}, []float64{2, 2, 2, 2}, 2.0, []float64{1, 1, 1, 1}, options, out, make([]float64, 8))
	if err != nil || n != 1 || out[0].Re != 4.0 {
		t.Fatal(n, out, err)
	}
	if size, ok := CrossSpectrumScratchLen[float64](8); !ok || size != 16 {
		t.Fatal(size, ok)
	}
}

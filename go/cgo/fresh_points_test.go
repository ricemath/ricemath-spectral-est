//go:build cgo

package spectralestcgo

import (
	"math"
	"os"
	"strconv"
	"strings"
	"testing"

	se "ricemath.com/spectral-est"
)

// D5.15: pure Go and cgo answer one shared fresh point per function. The points are the
// first rows of tests/sverif/generated/fresh_points.tsv; the oracle value is in the row.
// The tolerance is the larger route tolerance of the four functions, relative to the scale.

const freshPath = "../../tests/sverif/generated/fresh_points.tsv"

func freshPoint(t *testing.T, name string) (inputs, want []float64) {
	t.Helper()
	data, err := os.ReadFile(freshPath)
	if err != nil {
		t.Fatal(err)
	}
	for _, line := range strings.Split(string(data), "\n") {
		c := strings.Split(line, "\t")
		if c[0] != name {
			continue
		}
		inputs, want = nil, nil
		for _, cell := range c[1 : len(c)-2] {
			v, _ := strconv.ParseFloat(cell, 64)
			inputs = append(inputs, v)
		}
		for _, cell := range strings.Split(c[len(c)-2], ",") {
			v, _ := strconv.ParseFloat(cell, 64)
			want = append(want, v)
		}
		return inputs, want
	}
	t.Fatalf("no fresh point for %s", name)
	return nil, nil
}

const freshTolerance = 1e-12

func agreeWith(t *testing.T, label string, got, want []float64) {
	t.Helper()
	if len(got) != len(want) {
		t.Fatalf("%s: length %d, want %d", label, len(got), len(want))
	}
	scale := 1.0
	for _, w := range want {
		scale = math.Max(scale, math.Abs(w))
	}
	for i, w := range want {
		g := got[i] //nolint:gosec // the lengths are equal: checked above
		if math.Abs(g-w) > freshTolerance*scale {
			t.Errorf("%s[%d]: %v != %v", label, i, g, w)
		}
	}
}

func TestSharedFreshPointsPureGoAndCgo(t *testing.T) {
	k, kw := freshPoint(t, "kaiser")
	pure := make([]float64, int(k[1]))
	if err := se.Kaiser(k[0], pure); err != nil {
		t.Fatal(err)
	}
	agreeWith(t, "kaiser pure", pure, kw)
	viaC := make([]float64, int(k[1]))
	if err := Kaiser(k[0], viaC); err != nil {
		t.Fatal(err)
	}
	agreeWith(t, "kaiser cgo", viaC, kw)

	p, pw := freshPoint(t, "polar")
	value := se.Complex[float64]{Re: p[0], Im: p[1]}
	variance := se.ComplexVariance[float64]{Re: p[2], Im: p[3], Covariance: p[4]}
	for label, call := range map[string]func(se.Complex[float64], se.ComplexVariance[float64]) (se.Polar[float64], error){
		"pure": se.NewPolar[float64], "cgo": NewPolar,
	} {
		r, err := call(value, variance)
		if err != nil {
			t.Fatal(err)
		}
		agreeWith(t, "polar "+label, []float64{r.Amplitude, r.AmplitudeStdDev, r.Phase, r.PhaseStdDev}, pw)
	}

	f, fw := freshPoint(t, "false_alarm_probability")
	options := se.LombScargle{Terms: int(f[2]), FitMean: f[3] == 1}
	got, err := se.FalseAlarmProbability(f[0], int(f[1]), options)
	if err != nil {
		t.Fatal(err)
	}
	agreeWith(t, "false alarm pure", []float64{got}, fw)
	got, err = FalseAlarmProbability(f[0], int(f[1]), options)
	if err != nil {
		t.Fatal(err)
	}
	agreeWith(t, "false alarm cgo", []float64{got}, fw)

	d, dw := freshPoint(t, "drw_power")
	walk := se.DampedRandomWalk[float64]{StdDev: d[1], Tau: d[2]}
	got, err = se.DrwPower(d[0], walk)
	if err != nil {
		t.Fatal(err)
	}
	agreeWith(t, "drw power pure", []float64{got}, dw)
	got, err = DrwPower(d[0], walk)
	if err != nil {
		t.Fatal(err)
	}
	agreeWith(t, "drw power cgo", []float64{got}, dw)
}

package spectralest

import (
	"errors"
	"math"
	"testing"
)

// This file ports tests/polar.rs.

func TestPolarReplaysTheFixtures(t *testing.T) {
	rows := fixtureRows(t, "polar")
	if len(rows) != 12 {
		t.Fatalf("%d rows, want 12", len(rows))
	}
	worst := 0.0
	for _, r := range rows {
		v := make([]float64, len(r.Args))
		for i := range v {
			v[i] = argF[float64](t, r, i)
		}
		p, err := NewPolar(Complex[float64]{Re: v[0], Im: v[1]},
			ComplexVariance[float64]{Re: v[2], Im: v[3], Covariance: v[4]})
		if err != nil {
			t.Fatalf("%v: %v", r.Args, err)
		}
		want := list(t, r.Value)
		got := []float64{p.Amplitude, p.AmplitudeStdDev, p.Phase, p.PhaseStdDev}
		for i, e := range want {
			diff := math.Abs(got[i] - e)
			worst = math.Max(worst, diff/(1+math.Abs(e)))
			if diff > 1e-14*(1+math.Abs(e)) {
				t.Errorf("%v: %v != %v", r.Args, got[i], e)
			}
		}
	}
	t.Logf("polar: %d rows, worst relative error %.3g", len(rows), worst)
}

func TestPolarFloat32(t *testing.T) {
	p, err := NewPolar(Complex[float32]{Re: 3, Im: 4}, ComplexVariance[float32]{Re: 0.25, Im: 0.25})
	if err != nil {
		t.Fatal(err)
	}
	if p.Amplitude != 5 || math.Abs(float64(p.AmplitudeStdDev)-0.5) > 1e-6 {
		t.Errorf("%+v", p)
	}
}

func TestAValueThatIsZeroWithinItsUncertaintyIsAnError(t *testing.T) {
	one := ComplexVariance[float64]{Re: 1, Im: 1}
	cases := []struct {
		name  string
		value Complex[float64]
		v     ComplexVariance[float64]
		input string
	}{
		{"small", Complex[float64]{Re: 0.5, Im: 0.5}, one, "value"},
		{"zero", Complex[float64]{}, ComplexVariance[float64]{}, "value"},
		{"NaN", Complex[float64]{Re: math.NaN()}, one, "value"},
		{"negative variance", Complex[float64]{Re: 5}, ComplexVariance[float64]{Re: -1, Im: 1}, "variance"},
		{"infinite covariance", Complex[float64]{Re: 5}, ComplexVariance[float64]{Covariance: math.Inf(1)}, "variance"},
	}
	for _, c := range cases {
		_, err := NewPolar(c.value, c.v)
		var in *InvalidInputError
		if !errors.As(err, &in) || in.Name != c.input {
			t.Errorf("%s: %v", c.name, err)
		}
	}
}

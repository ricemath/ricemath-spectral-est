package spectralest

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

const drwPath = "../tests/fixtures/drw.tsv"

type drwRow struct {
	args  []string
	want  string
	scale float64
}

func drwRows(t *testing.T, function string) []drwRow {
	t.Helper()
	data, err := os.ReadFile(drwPath)
	if err != nil {
		t.Fatal(err)
	}
	var found []drwRow
	for _, line := range strings.Split(string(data), "\n")[2:] {
		c := strings.Split(line, "\t")
		if len(c) < 5 || c[0] != function {
			continue
		}
		scale, err := strconv.ParseFloat(c[4], 64)
		if err != nil {
			t.Fatal(err)
		}
		found = append(found, drwRow{strings.Split(c[1], ";"), c[3], scale})
	}
	if len(found) == 0 {
		t.Fatal("no fixture rows for " + function)
	}
	return found
}

func drwFloat(t *testing.T, s string) float64 {
	t.Helper()
	f, err := strconv.ParseFloat(s, 64)
	if err != nil {
		t.Fatal(err)
	}
	return f
}

func drwList(t *testing.T, s string) []float64 {
	t.Helper()
	out := make([]float64, 0, strings.Count(s, ",")+1)
	for _, v := range strings.Split(s, ",") {
		out = append(out, drwFloat(t, v))
	}
	return out
}

func drwNear(t *testing.T, got, want, scale, tol float64) {
	t.Helper()
	if math.Abs(got-want) > tol*scale {
		t.Fatalf("%v vs %v (scale %v)", got, want, scale)
	}
}

func TestDrwLogLikelihoodAndFitMeanMatchTheReference(t *testing.T) {
	for _, r := range drwRows(t, "log_likelihood") {
		w := DampedRandomWalk[float64]{StdDev: drwFloat(t, r.args[4]), Tau: drwFloat(t, r.args[5])}
		got, err := DrwLogLikelihood(drwList(t, r.args[0]), drwList(t, r.args[1]), drwList(t, r.args[2]),
			drwFloat(t, r.args[3]), w)
		if err != nil {
			t.Fatal(err)
		}
		drwNear(t, got, drwFloat(t, r.want), math.Max(r.scale, 1), 1e-11)
	}
	for _, r := range drwRows(t, "fit_mean") {
		w := DampedRandomWalk[float64]{StdDev: drwFloat(t, r.args[3]), Tau: drwFloat(t, r.args[4])}
		fit, err := DrwFitMean(drwList(t, r.args[0]), drwList(t, r.args[1]), drwList(t, r.args[2]), w)
		if err != nil {
			t.Fatal(err)
		}
		v := drwList(t, r.want)
		s := math.Max(r.scale, 1)
		drwNear(t, fit.Mean, v[0], s, 1e-10)
		drwNear(t, fit.StdErr, v[1], s, 1e-10)
		drwNear(t, fit.LogLikelihood, v[2], s, 1e-10)
	}
}

func TestDrwCovarianceStructureFunctionAndPowerMatchTheReference(t *testing.T) {
	for _, function := range []string{"covariance", "structure_function", "power"} {
		for _, r := range drwRows(t, function) {
			x := drwFloat(t, r.args[0])
			w := DampedRandomWalk[float64]{StdDev: drwFloat(t, r.args[1]), Tau: drwFloat(t, r.args[2])}
			var got float64
			var err error
			switch function {
			case "covariance":
				got, err = DrwCovariance(x, w)
			case "structure_function":
				got, err = DrwStructureFunction(x, w)
			default:
				got, err = DrwPower(x, w)
			}
			if err != nil {
				t.Fatal(err)
			}
			drwNear(t, got, drwFloat(t, r.want), r.scale, 1e-14)
		}
	}
}

func TestDrwSimulateMatchesTheReference(t *testing.T) {
	for _, r := range drwRows(t, "simulate") {
		seed, err := strconv.ParseUint(r.args[5], 10, 64)
		if err != nil {
			t.Fatal(err)
		}
		times := drwList(t, r.args[0])
		out := make([]float64, len(times))
		w := DampedRandomWalk[float64]{StdDev: drwFloat(t, r.args[3]), Tau: drwFloat(t, r.args[4])}
		if err := DrwSimulate(times, drwList(t, r.args[1]), drwFloat(t, r.args[2]), w, seed, out); err != nil {
			t.Fatal(err)
		}
		for i, want := range drwList(t, r.want) {
			drwNear(t, out[i], want, 1, 1e-12)
		}
	}
}

func TestDrwConstructorsPowerLawsAndUncertainties(t *testing.T) {
	w, err := DrwFromDrivingAmplitude(2.0, 8.0)
	if err != nil || w.StdDev != 2*math.Sqrt(8.0/2) {
		t.Fatal(w, err)
	}
	w, err = DrwFromSfInfinity(math.Sqrt2, 3.0)
	if err != nil {
		t.Fatal(err)
	}
	drwNear(t, w.StdDev, 1, 1, 1e-15)
	c, cu, err := DrwCovarianceU(1.0, w, 0.1, 0.2)
	if err != nil || cu <= 0 {
		t.Fatal(c, cu, err)
	}
	if _, u, err := DrwStructureFunctionU(0.0, w, 0.1, 0.2); err != nil || u != 0 {
		t.Fatal(u, err)
	}
	if _, u, err := DrwPowerU(0.1, w, 0.1, 0.2); err != nil || u <= 0 {
		t.Fatal(u, err)
	}
	if _, err := BendingPowerLaw(1.0, 2.0, 1.0, 0.0, 2.0); err != nil {
		t.Fatal(err)
	}
	b, err := BrokenPowerLaw(0.5, 2.0, 1.0, 1.0, 2.0)
	if err != nil {
		t.Fatal(err)
	}
	drwNear(t, b, 2*math.Pow(0.5, -1), 1, 1e-15)
}

func TestDrwInvalidInputGivesAnError(t *testing.T) {
	bad := DampedRandomWalk[float64]{StdDev: 0, Tau: 1}
	if _, err := DrwCovariance(1.0, bad); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	if _, err := DrwFromSfInfinity(-1.0, 1.0); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	if _, err := BendingPowerLaw(1.0, 1.0, 1.0, 2.0, 1.0); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	good := DampedRandomWalk[float64]{StdDev: 1, Tau: 1}
	if _, err := DrwLogLikelihood([]float64{1, 0}, []float64{0, 0}, []float64{0}, 0, good); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	if err := DrwSimulate([]float64{0, 1}, []float64{0}, 0, good, 1, make([]float64, 1)); !errors.Is(err, ErrLength) {
		t.Fatal(err)
	}
}

func TestLightCurveIdentitiesAndInvalidInput(t *testing.T) {
	// A ramp y = t has squared differences lag^2 in each bin; the noise is 0.
	times := []float64{0, 1, 2, 3}
	sq := make([]float64, 2)
	pairs := make([]uint64, 2)
	if err := StructureFunction(times, times, []float64{0}, []float64{0.5, 1.5, 3.5}, RootMeanSquare,
		sq, pairs, make([]float64, 6)); err != nil {
		t.Fatal(err)
	}
	// Bin [0.5,1.5): lag 1 (3 pairs); bin [1.5,3.5): lags 2, 2, 3 (3 pairs).
	if pairs[0] != 3 || pairs[1] != 3 || sq[0] != 1 || math.Abs(sq[1]-17.0/3.0) > 1e-14 {
		t.Fatal(sq, pairs)
	}
	if err := StructureFunction(times, times[:3], []float64{0}, []float64{0, 1}, RootMeanSquare,
		sq[:1], pairs[:1], make([]float64, 3)); !errors.Is(err, ErrLength) {
		t.Fatal(err)
	}
}

func TestLightCurveCrossCorrelationIdentities(t *testing.T) {
	// Self correlation of a series is 1 at lag 0.
	cc := make([]float64, 1)
	cp := make([]int, 1)
	y := []float64{1, 3, 2, 5, 4}
	tt := []float64{0, 1, 2, 3, 4}
	if err := InterpolatedCrossCorrelation(tt, y, tt, y, []float64{0}, InterpolateBoth, 3, cc, cp); err != nil {
		t.Fatal(err)
	}
	drwNear(t, cc[0], 1, 1, 1e-14)
	if err := InterpolatedCrossCorrelation(tt, y, tt, y, []float64{0}, InterpolateBoth, 2, cc, cp); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	// Discrete correlation of a series with itself is 1 in the bin of lag 0.
	dc, de := make([]float64, 1), make([]float64, 1)
	dp := make([]uint64, 1)
	if err := DiscreteCorrelation(tt, y, []float64{0}, tt, y, []float64{0}, []float64{-0.5, 0.5}, dc, de, dp,
		make([]float64, 2)); err != nil {
		t.Fatal(err)
	}
	drwNear(t, dc[0], 1, 1, 1e-14)
	if err := DiscreteCorrelation(tt, y, []float64{0}, tt, y, []float64{0}, []float64{1, 1}, dc, de, dp,
		make([]float64, 2)); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
}

func TestLightCurveExcessVarianceAndInterval(t *testing.T) {
	// Excess variance of 1, 3 with no noise: mean 2, variance 2.
	ev, err := ExcessVarianceOf([]float64{1, 3}, []float64{0})
	if err != nil || ev.Mean != 2 || ev.Variance != 2 || ev.Normalized != 0.5 || !ev.HasFractional {
		t.Fatal(ev, err)
	}
	if _, err := ExcessVarianceOf([]float64{1, -1}, []float64{0}); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	ci, err := CorrelationIntervalOf(0.5, 20)
	if err != nil || ci.LowerError <= 0 || ci.UpperError <= 0 {
		t.Fatal(ci, err)
	}
	if _, err := CorrelationIntervalOf(1.0, 20); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
}

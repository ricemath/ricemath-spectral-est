package spectralest

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-spectral-est/go/internal/fixture"
)

// This file ports tests/common/mod.rs (rows, list) and the closeness checks of
// the Rust tests. The tolerance is |got - want| <= ulps * epsilon * scale, with
// ulps 128 for kaiser, 256 for dpss and 64 for the multitaper functions, as in
// tests/taper.rs and tests/multitaper.rs. No tolerance is widened.

const valuesPath = "../tests/fixtures/values.tsv"

// fixtureRow is one row of tests/fixtures/values.tsv.
type fixtureRow struct {
	Args  []string // the arguments
	Error string   // empty, or the kind of the error
	Value string   // the expected value
	Scale string   // the size for an error limit, or empty
}

// fixtureRows gives the rows of one function. It fails when the function has
// no row, or when a row breaks the rules of the Rust helper: the arguments are
// not empty, and a row has an error or a value, not both; the scale has no ';'.
func fixtureRows(t *testing.T, function string) []fixtureRow {
	t.Helper()
	table, err := fixture.Read(valuesPath)
	if err != nil {
		t.Fatal(err)
	}
	var found []fixtureRow
	for _, c := range table.Rows {
		if c[0] != function {
			continue
		}
		found = append(found, fixtureRow{Args: strings.Split(c[1], ";"), Error: c[2], Value: c[3], Scale: c[4]})
	}
	if len(found) == 0 {
		t.Fatalf("no fixture rows for %s", function)
	}
	for _, r := range found {
		whole := len(r.Args) > 0 && (r.Error == "" || r.Value == "")
		if !whole || strings.Contains(r.Scale, ";") {
			t.Fatalf("%s: row breaks the fixture rules: %+v", function, r)
		}
	}
	return found
}

// list gives the items of a list with commas. Empty items are skipped.
func list(t *testing.T, text string) []float64 {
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

// argF gives argument i of a row as a T.
func argF[T Float](t *testing.T, r fixtureRow, i int) T {
	t.Helper()
	v, ok, err := fixture.Float(r.Args[i])
	if err != nil || !ok {
		t.Fatalf("bad argument %d: %q", i, r.Args[i])
	}
	return fromF64[T](v)
}

// argInt gives argument i of a row as an int.
func argInt(t *testing.T, r fixtureRow, i int) int {
	t.Helper()
	var n int
	if _, err := fmt.Sscanf(r.Args[i], "%d", &n); err != nil {
		t.Fatalf("bad argument %d: %q", i, r.Args[i])
	}
	return n
}

// argList gives argument i of a row as a list of T.
func argList[T Float](t *testing.T, r fixtureRow, i int) []T {
	t.Helper()
	values := list(t, r.Args[i])
	out := make([]T, 0, len(values))
	for _, v := range values {
		out = append(out, fromF64[T](v))
	}
	return out
}

// replayReport is the result of a replay.
type replayReport struct {
	Function  string
	Rows      int
	ErrorRows int
	Worst     float64 // the worst error in units of ulps
}

func (r replayReport) String() string {
	return fmt.Sprintf("%s: %d rows, %d error rows, worst error %.3g ulps", r.Function, r.Rows, r.ErrorRows, r.Worst)
}

// within reports whether |got - want| <= ulps * eps * scale. It gives the
// error in units of eps * scale. A NaN or an infinite got fails.
func within(got, want, scale, ulps, eps float64) (units float64, ok bool) {
	diff := math.Abs(got - want)
	units = diff / (eps * scale)
	return units, diff <= ulps*eps*scale
}

// errorMatches checks an error row: the kind is invalid_input, length or
// overflow; the text after ':' is the input name that the error must carry.
func errorMatches(err error, spec string) error {
	kind, name, _ := strings.Cut(spec, ":")
	var want error
	switch kind {
	case "invalid_input":
		want = ErrInvalidInput
	case "length":
		want = ErrLength
	case "overflow":
		want = ErrOverflow
	default:
		return fmt.Errorf("unknown error kind %q", kind)
	}
	if !errors.Is(err, want) {
		return fmt.Errorf("error %w, want kind %s", err, kind)
	}
	if name != "" && !strings.Contains(err.Error(), name) {
		return fmt.Errorf("error %q does not name %q", err.Error(), name)
	}
	return nil
}

// rowCall runs a function for one row. It gives the outputs and the error.
type rowCall[T Float] func(r fixtureRow) ([]T, error)

// runRows checks every row and collects all failures. It gives the report and
// the failure texts; it never stops at the first failure.
func runRows[T Float](t *testing.T, function string, rows []fixtureRow, ulps float64, call rowCall[T]) (replayReport, []string) {
	t.Helper()
	rep := replayReport{Function: function}
	eps := toF64(epsilon[T]())
	var failures []string
	for i, r := range rows {
		rep.Rows++
		got, err := call(r)
		if r.Error != "" {
			rep.ErrorRows++
			if err == nil {
				failures = append(failures, fmt.Sprintf("row %d: no error, want %s", i, r.Error))
			} else if e := errorMatches(err, r.Error); e != nil {
				failures = append(failures, fmt.Sprintf("row %d: %v", i, e))
			}
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("row %d: unexpected error: %v", i, err))
			continue
		}
		scale, perr := parseScale(r.Scale)
		if perr != nil {
			failures = append(failures, fmt.Sprintf("row %d: %v", i, perr))
			continue
		}
		want := list(t, r.Value)
		if len(want) != len(got) {
			failures = append(failures, fmt.Sprintf("row %d: %d values, want %d", i, len(got), len(want)))
			continue
		}
		for k := range want {
			units, ok := within(toF64(got[k]), want[k], scale, ulps, eps)
			rep.Worst = math.Max(rep.Worst, units)
			if !ok {
				failures = append(failures, fmt.Sprintf("row %d, value %d: got %v, want %v", i, k, got[k], want[k]))
			}
		}
	}
	return rep, failures
}

func parseScale(text string) (float64, error) {
	v, ok, err := fixture.Float(text)
	if err != nil || !ok {
		return 0, fmt.Errorf("bad scale %q", text)
	}
	return v, nil
}

// failedMessage gives the one message of all failures; it starts with
// "failed rows". It gives "" when nothing failed.
func failedMessage(function string, failures []string) string {
	if len(failures) == 0 {
		return ""
	}
	return fmt.Sprintf("failed rows of %s (%d): %s", function, len(failures), strings.Join(failures, "; "))
}

// replay runs the rows of a function, logs the report and reports all
// failures in one t.Errorf. It returns the report.
func replay[T Float](t *testing.T, function string, ulps float64, call rowCall[T]) replayReport {
	t.Helper()
	rep, failures := runRows(t, function, fixtureRows(t, function), ulps, call)
	t.Logf("%s", rep)
	if msg := failedMessage(function, failures); msg != "" {
		t.Errorf("%s", msg)
	}
	return rep
}

// TestReplayFailsOnScaledOutput checks that a function that returns
// o*(1+1e-6) fails its rows and that the message starts with "failed rows".
func TestReplayFailsOnScaledOutput(t *testing.T) {
	call := func(r fixtureRow) ([]float64, error) {
		out := make([]float64, argInt(t, r, 1))
		if err := Kaiser(argF[float64](t, r, 0), out); err != nil {
			return nil, err
		}
		for i := range out {
			out[i] *= 1 + 1e-6
		}
		return out, nil
	}
	rows := fixtureRows(t, "kaiser")
	rep, failures := runRows(t, "kaiser", rows, 128, call)
	if len(failures) == 0 {
		t.Fatal("a scaled output passed")
	}
	if rep.Rows != len(rows) {
		t.Fatalf("report counts %d rows, want %d", rep.Rows, len(rows))
	}
	if msg := failedMessage("kaiser", failures); !strings.HasPrefix(msg, "failed rows") {
		t.Fatalf("message %q", msg)
	}
}

// TestReplayRulesOfTheHelpers checks the rules of fixtureRows, list and within.
func TestReplayRulesOfTheHelpers(t *testing.T) {
	if got := list(t, "1,,2.5,"); len(got) != 2 || got[1] != 2.5 {
		t.Fatalf("list gave %v", got)
	}
	if _, ok := within(1+1e-6, 1, 1, 128, 0x1p-52); ok {
		t.Fatal("a wide error passed")
	}
	if _, ok := within(math.NaN(), 1, 1, 128, 0x1p-52); ok {
		t.Fatal("NaN passed")
	}
	if err := errorMatches(&InvalidInputError{Name: "beta"}, "invalid_input:beta"); err != nil {
		t.Fatal(err)
	}
	if err := errorMatches(&LengthError{Name: "out"}, "invalid_input:beta"); err == nil {
		t.Fatal("wrong kind passed")
	}
}

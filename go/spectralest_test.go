package spectralest

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"regexp"
	"testing"

	"github.com/ricemath/ricemath-spectral-est/go/internal/fixture"
)

func TestVersionMatchesCargo(t *testing.T) {
	b, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	m := regexp.MustCompile(`(?m)^version\s*=\s*"([^"]+)"`).FindSubmatch(b)
	if m == nil {
		t.Fatal("no version line")
	}
	if string(m[1]) != Version {
		t.Fatalf("Version %q, Cargo.toml %q", Version, m[1])
	}
}

func TestErrors(t *testing.T) {
	sentinels := []error{ErrInvalidInput, ErrLength, ErrOverflow, ErrWrite}
	cases := []struct {
		err  error
		own  error
		text string
	}{
		{&InvalidInputError{Name: "n", Reason: "must be positive"}, ErrInvalidInput, "n: must be positive"},
		{&LengthError{Name: "x", Expected: 8, Found: 3}, ErrLength, "x: length 3, expected 8"},
		{&OverflowError{Function: "f"}, ErrOverflow, "f: the value does not fit"},
		{&WriteError{}, ErrWrite, "the writer reported an error"},
	}
	for _, c := range cases {
		wrapped := fmt.Errorf("wrap: %w", c.err)
		for _, s := range sentinels {
			if got := errors.Is(wrapped, s); got != (s == c.own) {
				t.Errorf("%T Is %v = %v", c.err, s, got)
			}
		}
		if c.err.Error() != c.text {
			t.Errorf("text %q, want %q", c.err.Error(), c.text)
		}
	}
	var ii *InvalidInputError
	if !errors.As(fmt.Errorf("w: %w", cases[0].err), &ii) || ii.Name != "n" || ii.Reason != "must be positive" {
		t.Error("As InvalidInputError")
	}
	var le *LengthError
	if !errors.As(fmt.Errorf("w: %w", cases[1].err), &le) || le.Expected != 8 || le.Found != 3 {
		t.Error("As LengthError")
	}
	var oe *OverflowError
	if !errors.As(cases[2].err, &oe) || oe.Function != "f" {
		t.Error("As OverflowError")
	}
	var we *WriteError
	if !errors.As(cases[3].err, &we) {
		t.Error("As WriteError")
	}
}

func TestFixtureReader(t *testing.T) {
	tb, err := fixture.Read("../tests/fixtures/values.tsv")
	if err != nil {
		t.Fatal(err)
	}
	if len(tb.Rows) != 160 {
		t.Fatalf("rows %d, want 160", len(tb.Rows))
	}
	want := []string{"function", "args", "error", "value", "scale"}
	if fmt.Sprint(tb.Columns) != fmt.Sprint(want) {
		t.Fatalf("columns %v", tb.Columns)
	}
	if tb.Col("value") != 3 || tb.Col("nope") != -1 {
		t.Error("Col")
	}
	p := filepath.Join(t.TempDir(), "bad.tsv")
	if err := os.WriteFile(p, []byte("# c\na\tb\n1\t2\n3\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := fixture.Read(p); err == nil {
		t.Error("short row accepted")
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "missing")); err == nil {
		t.Error("missing file accepted")
	}
}

func TestFixtureFloats(t *testing.T) {
	if _, ok, err := fixture.Float("-"); ok || err != nil {
		t.Error("dash")
	}
	v, ok, err := fixture.Float("inf")
	if !ok || err != nil || !math.IsInf(v, 1) {
		t.Error("inf")
	}
	v, _, _ = fixture.Float("-inf")
	if !math.IsInf(v, -1) {
		t.Error("-inf")
	}
	v, _, _ = fixture.Float("nan")
	if !math.IsNaN(v) {
		t.Error("nan")
	}
	if _, _, err := fixture.Float("x"); err == nil {
		t.Error("bad float")
	}
	l, err := fixture.Floats("1.5;2", ";")
	if err != nil || len(l) != 2 || l[0] != 1.5 {
		t.Error("list")
	}
	if l, err := fixture.Floats("-", ";"); err != nil || len(l) != 0 {
		t.Error("empty list")
	}
}

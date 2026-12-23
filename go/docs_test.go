package spectralest

import (
	"os"
	"regexp"
	"strings"
	"testing"
)

const expectedOutputMarker = "<!-- expected output of go/example_test.go -->"

// docsFile reads a text file of the repository.
func docsFile(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(path) //nolint:gosec // the tests pass fixed paths of this repository
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// markedParts gives the code between each "// docs:start" and "// docs:end",
// with the indentation of the first line removed from every line.
func markedParts(t *testing.T, source string) []string {
	t.Helper()
	var parts []string
	var current []string
	inside := false
	for _, line := range strings.Split(source, "\n") {
		switch strings.TrimSpace(line) {
		case "// docs:start":
			inside, current = true, nil
		case "// docs:end":
			if !inside {
				t.Fatal("docs:end without docs:start")
			}
			inside = false
			parts = append(parts, strings.Join(current, "\n"))
		default:
			if inside {
				current = append(current, strings.TrimPrefix(line, "\t"))
			}
		}
	}
	if inside {
		t.Fatal("docs:start without docs:end")
	}
	return parts
}

// outputLines gives the lines of the "// Output:" comment of each marked example.
func outputLines(t *testing.T, source string) []string {
	t.Helper()
	var out []string
	for _, example := range strings.Split(source, "\nfunc ")[1:] {
		if !strings.Contains(example, "// docs:start") {
			continue
		}
		_, after, found := strings.Cut(example, "// Output:\n")
		if !found {
			t.Fatal("a marked example has no Output comment")
		}
		for _, line := range strings.Split(after, "\n") {
			if line == "}" {
				break
			}
			out = append(out, strings.TrimPrefix(strings.TrimSpace(line), "// "))
		}
	}
	return out
}

// fencedBlocks gives the bodies of the code blocks of one language.
func fencedBlocks(document, language string) []string {
	pattern := regexp.MustCompile("(?s)```" + language + "\n(.*?)\n```")
	matches := pattern.FindAllStringSubmatch(document, -1)
	blocks := make([]string, 0, len(matches))
	for _, m := range matches {
		blocks = append(blocks, m[1])
	}
	return blocks
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	document := docsFile(t, "../docs/go.md")
	source := docsFile(t, "example_test.go")
	goBlocks := strings.Join(fencedBlocks(document, "go"), "\n\n")
	parts := markedParts(t, source)
	if len(parts) != 2 {
		t.Fatalf("example_test.go has %d marked parts, want 2", len(parts))
	}
	for i, part := range parts {
		if !strings.Contains(goBlocks, part) {
			t.Errorf("marked part %d of example_test.go is not in a go block of docs/go.md:\n%s", i+1, part)
		}
	}
	_, after, found := strings.Cut(document, expectedOutputMarker)
	if !found {
		t.Fatalf("docs/go.md has no line %q", expectedOutputMarker)
	}
	blocks := fencedBlocks(after, "text")
	if len(blocks) == 0 {
		t.Fatal("no text block after the marker line")
	}
	got := strings.Split(blocks[0], "\n")
	want := outputLines(t, source)
	for i := range max(len(got), len(want)) {
		var g, w string
		if i < len(got) {
			g = got[i]
		}
		if i < len(want) {
			w = want[i]
		}
		if g != w {
			t.Errorf("output line %d: docs/go.md has %q, example_test.go has %q", i+1, g, w)
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	document := docsFile(t, "../docs/go.md")
	names := []string{
		"AnalyticSignal", "AnalyticSignalU", "Istft", "Stft", "StftU",
		"Multitaper", "MultitaperAdaptive", "MultitaperFTest", "MultitaperU",
		"CoherentGain", "Dpss", "Kaiser", "NoiseBandwidth", "Naff",
		"ToneFrequency", "ToneFrequencyU", "NewPolar", "FalseAlarmProbability",
		"FastScratchLen", "NewLombScargle", "LombScargleFast", "LombScargleU",
		"ComputeWelch", "WelchU", "NewCosineWindow",
	}
	if len(names) != 25 {
		t.Fatalf("%d names, want 25", len(names))
	}
	for _, name := range names {
		if !regexp.MustCompile(`\b` + name + `\b`).MatchString(document) {
			t.Errorf("docs/go.md does not name %s", name)
		}
	}
}

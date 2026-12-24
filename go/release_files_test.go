package spectralest

import (
	"os"
	"strings"
	"testing"
)

// TestReleaseFilesAreInTheModule checks that the module has its licence files and its path.
func TestReleaseFilesAreInTheModule(t *testing.T) {
	// Given the go directory, when the licence files are read, then each equals the file of the root.
	for _, name := range []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"} {
		own, err := os.ReadFile(name)
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		root, err := os.ReadFile("../" + name)
		if err != nil {
			t.Fatalf("../%s: %v", name, err)
		}
		if string(own) != string(root) {
			t.Errorf("%s differs from ../%s", name, name)
		}
	}
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.HasPrefix(string(mod), "module ricemath.com/spectral-est\n") {
		t.Errorf("go.mod has the wrong module path: %q", strings.SplitN(string(mod), "\n", 2)[0])
	}
	for _, name := range []string{"CHANGELOG.md", "INSTALL.md"} {
		if _, err := os.Stat(name); err != nil {
			t.Errorf("%s: %v", name, err)
		}
	}
}

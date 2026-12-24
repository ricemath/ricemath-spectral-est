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
		own := docsFile(t, "go/"+name)
		root := docsFile(t, name)
		if own != root {
			t.Errorf("%s differs from ../%s", name, name)
		}
	}
	mod := docsFile(t, "go/go.mod")
	if !strings.HasPrefix(mod, "module ricemath.com/spectral-est\n") {
		t.Errorf("go.mod has the wrong module path: %q", strings.SplitN(mod, "\n", 2)[0])
	}
	for _, name := range []string{"CHANGELOG.md", "INSTALL.md"} {
		if _, err := os.Stat(name); err != nil {
			t.Errorf("%s: %v", name, err)
		}
	}
}

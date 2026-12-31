// Package spectralest estimates the spectrum of a signal. It tells which
// frequencies are in the signal and how much power each one has. It works on
// evenly timed and on unevenly timed samples. It is a pure Go port of the Rust
// library ricemath-spectral-est and uses the Go standard library only.
//
// Example: a Kaiser window of 5 points.
//
//	window := make([]float64, 5)
//	if err := spectralest.Kaiser(5.0, window); err != nil {
//		return err
//	}
//
// The functions are listed in the README of the module and in docs/go.md of
// the repository. The units are those of src/lib.rs.
package spectralest

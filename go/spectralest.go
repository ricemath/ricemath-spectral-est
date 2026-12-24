// Package spectralest is a pure Go port of the Rust crate
// ricemath-spectral-est of this repository. It uses the Go standard library
// only. The units are those of src/lib.rs.
package spectralest

// Version is the version of the port. It equals the version of the crate.
const Version = "0.0.0"

// Float is the set of float types that the functions accept. It is the Go
// form of the Rust Float trait.
type Float interface{ ~float32 | ~float64 }

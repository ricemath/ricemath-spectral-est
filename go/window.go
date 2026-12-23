package spectralest

import (
	"math"
	"strconv"
)

// CosineWindow selects a window that is a sum of at most five cosines. It
// ports CosineWindow of src/window.rs.
type CosineWindow int

// The cosine windows. The zero value is the rectangular window.
const (
	// CosineWindowRectangular has all values 1.
	CosineWindowRectangular CosineWindow = iota
	// CosineWindowHann has the terms 0.5, 0.5.
	CosineWindowHann
	// CosineWindowHamming has the terms 0.54, 0.46.
	CosineWindowHamming
	// CosineWindowBlackman has the terms 0.42, 0.5, 0.08.
	CosineWindowBlackman
	// CosineWindowBlackmanHarris is the four-term window of Harris with side lobes below -92 dB.
	CosineWindowBlackmanHarris
	// CosineWindowFlatTop is the five-term window with a flat top, for the reading of amplitudes.
	CosineWindowFlatTop
)

// String gives the name of the window, or CosineWindow(n) for an unknown value.
func (c CosineWindow) String() string {
	switch c {
	case CosineWindowRectangular:
		return "Rectangular"
	case CosineWindowHann:
		return "Hann"
	case CosineWindowHamming:
		return "Hamming"
	case CosineWindowBlackman:
		return "Blackman"
	case CosineWindowBlackmanHarris:
		return "BlackmanHarris"
	case CosineWindowFlatTop:
		return "FlatTop"
	}
	return "CosineWindow(" + strconv.Itoa(int(c)) + ")"
}

// Symmetry selects the form of a window. It ports Symmetry of src/window.rs.
type Symmetry int

// The two forms of a window. The zero value is the symmetric form.
const (
	// SymmetrySymmetric means the first and the last value are equal: for the design of filters.
	SymmetrySymmetric Symmetry = iota
	// SymmetryPeriodic is the symmetric window of one more point without its last value: for spectra.
	SymmetryPeriodic
)

// String gives the name of the form, or Symmetry(n) for an unknown value.
func (s Symmetry) String() string {
	switch s {
	case SymmetrySymmetric:
		return "Symmetric"
	case SymmetryPeriodic:
		return "Periodic"
	}
	return "Symmetry(" + strconv.Itoa(int(s)) + ")"
}

// cosineTerms gives the size of each cosine term; the signs change from term
// to term. An unknown window has no term.
func cosineTerms(c CosineWindow) []float64 {
	switch c {
	case CosineWindowRectangular:
		return []float64{1.0}
	case CosineWindowHann:
		return []float64{0.5, 0.5}
	case CosineWindowHamming:
		return []float64{0.54, 0.46}
	case CosineWindowBlackman:
		return []float64{0.42, 0.5, 0.08}
	case CosineWindowBlackmanHarris:
		return []float64{0.35875, 0.48829, 0.14128, 0.01168}
	case CosineWindowFlatTop:
		return []float64{0.21557895, 0.41663158, 0.277263158, 0.083578947, 0.006947368}
	}
	return nil
}

// windowReal gives n as a float64 as the Rust code does: n is below 2^32.
func windowReal(n int) float64 {
	if uint64(n) > math.MaxUint32 {
		return math.MaxUint32
	}
	return float64(n)
}

// NewCosineWindow fills out with a window made from a short sum of cosines,
// such as the Hann or the Hamming window (Rust cosine_window). Use it to get
// the window argument of ComputeWelch or Stft.
//
// It writes the window with len(out) points: the sum over j of
// (-1)^j a_j cos(2 pi j i / m), where m is len(out)-1 for the symmetric form
// and len(out) for the periodic form. The window has no unit. A window of one
// point is 1. The two halves have the same bits.
//
// It gives a *LengthError for out when out is empty or has more than 2^32-1
// items.
func NewCosineWindow[T Float](window CosineWindow, symmetry Symmetry, out []T) error {
	n := len(out)
	if n == 0 || uint64(n) > math.MaxUint32 {
		return &LengthError{Name: "out", Expected: 1, Found: n}
	}
	period := n
	if symmetry == SymmetrySymmetric {
		period = n - 1
	}
	terms := cosineTerms(window)
	for i := range out {
		// The distance from the middle keeps both halves equal and the angle small.
		fromMiddle := 2*i - period
		if fromMiddle < 0 {
			fromMiddle = -fromMiddle
		}
		turns := windowReal(fromMiddle) / (2.0 * windowReal(max(period, 1)))
		sum := 0.0
		for j, a := range terms {
			sum += float64(a * math.Cos(float64(2*math.Pi*windowReal(j))*turns))
		}
		if n == 1 {
			sum = 1.0
		}
		out[i] = fromF64[T](sum)
	}
	return nil
}

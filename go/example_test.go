package spectralest_test

import (
	"errors"
	"fmt"
	"math"

	spectralest "github.com/ricemath/ricemath-spectral-est/go"
)

// ExampleKaiser makes a Kaiser window of 5 points (fixture row kaiser 5.0;5).
func ExampleKaiser() {
	// docs:start
	window := make([]float64, 5)
	if err := spectralest.Kaiser(5.0, window); err != nil {
		fmt.Println("error:", err)
		return
	}
	for i, w := range window {
		fmt.Printf("window[%d] = %.10g\n", i, w)
	}
	// docs:end

	// Output:
	// window[0] = 0.03671089227
	// window[1] = 0.5528517697
	// window[2] = 1
	// window[3] = 0.5528517697
	// window[4] = 0.03671089227
}

// ExampleToneFrequency finds the frequency of a tone (fixture row tone 64;1.5;0.15).
func ExampleToneFrequency() {
	const n = 64
	x := make([]spectralest.Complex[float64], n)
	for j := range x {
		a := 2 * math.Pi * (0.1234567*float64(j) + 0.15)
		x[j] = spectralest.NewComplex(1.5*math.Cos(a), 1.5*math.Sin(a))
	}
	f, err := spectralest.ToneFrequency(x, make([]spectralest.Complex[float64], n))
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("frequency = %.10g cycles per sample\n", f)
	// Output:
	// frequency = 0.1234567 cycles per sample
}

// ExampleNewLombScargle computes a periodogram of uneven samples (first lomb_scargle row).
func ExampleNewLombScargle() {
	t := []float64{
		0.828125, 1.84375, 3.3125, 4.59375, 6.515625, 7.234375, 8.875, 10.03125, 10.203125, 11.640625,
		13.859375, 15.765625, 15.9375, 15.953125, 16.34375, 17.875, 22.9375, 23.78125, 24.359375,
		24.921875, 26.109375, 28.46875, 29.796875, 30.015625, 33.921875, 34.796875, 36.71875,
		39.515625, 39.546875, 39.859375,
	}
	y := []float64{
		3.890625, 3.6875, 2.21875, 2.546875, 4.0, 3.859375, 2.3125, 3.28125, 4.0, 3.453125,
		2.171875, 3.8125, 4.390625, 3.78125, 4.296875, 1.921875, 1.921875, 2.796875, 3.328125,
		3.984375, 3.8125, 2.46875, 3.84375, 3.953125, 3.0, 3.703125, 2.21875, 4.40625, 3.65625, 4.03125,
	}
	sigma := make([]float64, len(t))
	for i := range sigma {
		sigma[i] = 0.5
	}
	freqs := []float64{0.0625, 0.125, 0.203125, 0.21875, 0.40625, 0.75}
	power := make([]float64, len(freqs))
	options := spectralest.LombScargle{Terms: 1}
	if err := spectralest.NewLombScargle(t, y, sigma, freqs, options, power); err != nil {
		fmt.Println("error:", err)
		return
	}
	for i, p := range power {
		fmt.Printf("power(%v) = %.10g\n", freqs[i], p)
	}
	// Output:
	// power(0.0625) = 0.005623210636
	// power(0.125) = 0.199987172
	// power(0.203125) = 0.2834869878
	// power(0.21875) = 0.2224738871
	// power(0.40625) = 0.003423437391
	// power(0.75) = 0.163165604
}

// ExampleComputeWelch estimates a density with Welch's method (first welch row).
func ExampleComputeWelch() {
	x := []float64{
		0.71875, 1.15625, -0.4375, -0.609375, -0.703125, -1.0625, -0.953125, 0.875,
		-0.640625, 0.625, 0.84375, -1.015625, 0.0, -0.90625, -0.796875, 0.484375,
	}
	window := make([]float64, 16)
	if err := spectralest.NewCosineWindow(spectralest.CosineWindowHann, spectralest.SymmetryPeriodic, window); err != nil {
		fmt.Println("error:", err)
		return
	}
	options := spectralest.WelchOptions{Detrend: spectralest.DetrendNone, Scaling: spectralest.ScalingDensity}
	power := make([]float64, len(window)/2+1)
	scratch := make([]float64, 64)
	if err := spectralest.ComputeWelch(x, 8.0, window, options, power, scratch); err != nil {
		fmt.Println("error:", err)
		return
	}
	for k, p := range power {
		fmt.Printf("density[%d] = %.10g\n", k, p)
	}
	// Output:
	// density[0] = 0.05778712005
	// density[1] = 0.06872967973
	// density[2] = 0.2841655565
	// density[3] = 0.03096482105
	// density[4] = 0.02627080217
	// density[5] = 0.2234817398
	// density[6] = 0.4173161103
	// density[7] = 0.1924912497
	// density[8] = 0.01566605622
}

// Example_errors shows a refused input, checked with errors.Is and read with errors.As.
func Example_errors() {
	// docs:start
	window := make([]float64, 5)
	err := spectralest.Kaiser(-1.0, window)
	fmt.Println(errors.Is(err, spectralest.ErrInvalidInput))
	var invalid *spectralest.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Println("argument:", invalid.Name)
		fmt.Println("reason:", invalid.Reason)
	}
	// docs:end

	// Output:
	// true
	// argument: beta
	// reason: must be finite and nonnegative
}

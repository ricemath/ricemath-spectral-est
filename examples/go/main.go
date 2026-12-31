// The Go example of docs/guide/numbers-with-an-uncertainty.md. The gate compares its output with the page.
package main

import (
	"fmt"
	"os"

	spectralest "ricemath.com/spectral-est"
)

func main() {
	walk := spectralest.DampedRandomWalk[float64]{StdDev: 2, Tau: 10}
	plain, err := spectralest.DrwCovariance(5.0, walk)
	check(err)
	fmt.Printf("plain: %.6f\n", plain)
	value, u, err := spectralest.DrwCovarianceU(5.0, walk, 0.1, 1.0)
	check(err)
	fmt.Printf("uncertain: %.6f +- %.6f\n", value, u)
	exact, zero, err := spectralest.DrwCovarianceU(5.0, walk, 0.0, 0.0)
	check(err)
	fmt.Printf("exact: %.6f +- %.6f\n", exact, zero)
}

func check(err error) {
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}

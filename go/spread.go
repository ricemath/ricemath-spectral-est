package spectralest

// This file ports the crate-internal code of src/spread.rs: a non-uniform
// transform for the fast Lomb-Scargle method. It spreads weighted samples on a
// periodic grid with 12-point Lagrange weights and then applies a radix-2 FFT.

import "math"

const (
	spreadNodes = 12 // nodes of the Lagrange spreading kernel
	spreadLeft  = 5  // nodes to the left of the sample position
	// spreadOversample is the least number of grid points for each output frequency.
	spreadOversample = 32
)

// spreadGridLen gives the grid length for count output frequencies: a power
// of two, at least spreadOversample*count and at least 64. It gives
// OverflowError (lomb_scargle_fast) when the length does not fit.
func spreadGridLen(count int) (int, error) {
	if count < 0 || count > math.MaxInt/spreadOversample {
		return 0, &OverflowError{Function: "lomb_scargle_fast"}
	}
	need := count * spreadOversample
	m := 1
	for m < need {
		if m > math.MaxInt/2 {
			return 0, &OverflowError{Function: "lomb_scargle_fast"}
		}
		m *= 2
	}
	return max(m, 64), nil
}

// spreadFFT is the in-place FFT with the positive exponent. Both slices have
// the same power-of-two length.
func spreadFFT(re, im []float64) {
	n := min(len(re), len(im))
	if n == 0 || n&(n-1) != 0 {
		return
	}
	j := 0
	for i := 1; i < n; i++ {
		bit := n >> 1
		for j&bit != 0 {
			j ^= bit
			bit >>= 1
		}
		j ^= bit
		if i < j {
			re[i], re[j] = re[j], re[i]
			im[i], im[j] = im[j], im[i]
		}
	}
	for length := 2; length <= n; length *= 2 {
		half := length / 2
		for k := 0; k < half; k++ {
			s, c := math.Sincos(2 * math.Pi * float64(k) / float64(length))
			for start := k; start < n; start += length {
				b := start + half
				xr, xi := re[b], im[b]
				tr := float64(xr*c) - float64(xi*s)
				ti := float64(xr*s) + float64(xi*c)
				ar, ai := re[start], im[start]
				re[b], im[b] = ar-tr, ai-ti
				re[start], im[start] = ar+tr, ai+ti
			}
		}
	}
}

// spreadKernel gives the 12 Lagrange weights for the fraction f (0 <= f < 1)
// after the node floor(x).
func spreadKernel(f float64) [spreadNodes]float64 {
	var w [spreadNodes]float64
	for i := range w {
		v := 1.0
		for q := 0; q < spreadNodes; q++ {
			if q != i {
				v *= (f + float64(spreadLeft) - float64(q)) / (float64(i) - float64(q))
			}
		}
		w[i] = v
	}
	return w
}

// spreadTransform sums Z_k = sum_j c_j exp(2 pi i (g0 + k dg) t_j) for k below
// the length of the out slices. coeff(j) is the real coefficient c_j and t0 is
// the smallest time. The grid slices are workspace of equal power-of-two
// length m with m >= spreadOversample*k.
func spreadTransform[T Float](t []T, t0 float64, coeff func(int) float64, g0, dg float64, gre, gim, ore, oim []float64) {
	length := len(gre)
	m := float64(length)
	clear(gre)
	clear(gim)
	for j, tj := range t {
		tau := float64(tj) - t0
		s, c := math.Sincos(2 * math.Pi * g0 * tau)
		cj := coeff(j)
		v := dg * tau
		x := (v - math.Floor(v)) * m
		base := math.Floor(x)
		w := spreadKernel(x - base)
		n0 := int(base) + length - spreadLeft
		for i, wi := range w {
			node := (n0 + i) % length
			gre[node] += float64(float64(wi*cj) * c)
			gim[node] += float64(float64(wi*cj) * s)
		}
	}
	spreadFFT(gre, gim)
	for k := range ore {
		s, c := math.Sincos(2 * math.Pi * (g0 + float64(k)*dg) * t0)
		zr, zi := gre[k], gim[k]
		ore[k] = float64(zr*c) - float64(zi*s)
		oim[k] = float64(zr*s) + float64(zi*c)
	}
}

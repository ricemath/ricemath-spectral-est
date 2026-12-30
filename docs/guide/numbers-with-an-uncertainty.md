# Numbers with an uncertainty

A plain call gives a number. This guide shows the call that also gives the uncertainty of that number.

## A plain call

A plain call takes the data and gives the result. It does not know how good the data is.

```rust
use ricemath_spectral_est::drw::{DampedRandomWalk, drw_covariance};

let walk = DampedRandomWalk { std_dev: 2.0f64, tau: 10.0 };
let plain = drw_covariance(5.0, walk)?;
```

## Without uncertainty nothing changes

The plain call stays as it is. It has the same name, the same arguments and the same result. You do not need to change old code. A plain call never reads an uncertainty and never returns one.

The uncertain call has the same name with the suffix `_u` (`U` in Go). It gives the same value as the plain call. It adds one more number for each result: the standard uncertainty.

## The form of this library

This library has two forms of the uncertain call:

- A call with one standard deviation for each input. `drw_covariance_u` takes `std_dev_u` and `tau_u`, one for each input of the walk, and gives the pair (value, standard uncertainty).
- An array of standard deviations beside the data. The functions of spectra, such as `lomb_scargle_u`, `welch_u` and `multitaper_u`, take a `std_dev` array with one value for each sample (or one value for all samples), and write the uncertainty of each output into a buffer that you give.

### When to use it

Use the uncertain call when your samples or your model settings come from a measurement, and you need to know how far the result can be wrong because of them. Use the plain call when you do not know the error, or do not need it.

### What std_dev means

`std_dev` is the standard deviation of an input: the size of its error, in the unit of the input. It is one standard uncertainty (one sigma). It is not a range, and it is not a variance. A `std_dev` of 0 is an exact number: it adds nothing to the uncertainty of the result.

### One example

The covariance of a damped random walk with `std_dev` 2 and `tau` 10, at lag 5. The plain call and the uncertain call are side by side. Here `std_dev` is known to 0.1 and `tau` to 1.0.

Rust (`examples/uncertainty_guide.rs`):

```rust
use ricemath_spectral_est::drw::{DampedRandomWalk, drw_covariance, drw_covariance_u};

let walk = DampedRandomWalk { std_dev: 2.0f64, tau: 10.0 };
let plain = drw_covariance(5.0, walk)?;
let (value, u) = drw_covariance_u(5.0, walk, 0.1, 1.0)?;
let (exact, zero) = drw_covariance_u(5.0, walk, 0.0, 0.0)?;
```

Go (`examples/go/main.go`):

```go
walk := spectralest.DampedRandomWalk[float64]{StdDev: 2, Tau: 10}
plain, err := spectralest.DrwCovariance(5.0, walk)
value, u, err := spectralest.DrwCovarianceU(5.0, walk, 0.1, 1.0)
exact, zero, err := spectralest.DrwCovarianceU(5.0, walk, 0.0, 0.0)
```

Python (`python/README.md`) has the same call: `drw_covariance(5.0, 2.0, 10.0)` gives the value, and `drw_covariance(5.0, 2.0, 10.0, 0.1, 1.0)` gives the pair. It gives the same numbers as the Rust example.

The gate runs the Rust and the Go example and compares the output with this text.

Output of the Rust example, and of the Go example for its first three lines:

```output
plain: 2.426123
uncertain: 2.426123 +- 0.271249
exact: 2.426123 +- 0.000000
```

The value is the same in all three lines. The uncertainty is 0.271249 for the measured inputs, and 0 when both inputs are exact.

## A warning and an unavailable result

This library has no warning value. A result is a number, or an error. When an input breaks a rule, for example a negative `std_dev_u` or an input that is not finite, the call returns `Error::InvalidInput` and no number.

An uncertain result can also be unavailable. `polar` turns a complex value and its variances into an amplitude and a phase. When the value is zero within its uncertainty, the phase has no meaning, and `polar` returns an error:

```rust
let variance = ComplexVariance { re: 0.01, im: 0.01, covariance: 0.0 };
let p = polar(Complex::new(3.0, 4.0), variance)?;
let lost = polar(Complex::new(0.01, 0.0), variance);
```

```output
polar: 5.000000 +- 0.100000
unavailable: true
```

## Inputs that depend on each other

The uncertain calls of the walk treat their inputs as independent. `std_dev_u` and `tau_u` are combined as the root of the sum of squares. For a complex result, `ComplexVariance` has a `covariance` field: it holds the link between the real and the imaginary part. Give it when you know it. The `std_dev` array of the spectrum functions has one value for each sample. The samples are independent.

## The method is first order

The uncertainty of a nonlinear result is a first-order value: the derivative of the result times the input uncertainty. It is good for small errors. For a large error the true spread is different. A transform of the samples is linear, so its variance is exact; a power is the square of a transform, so its uncertainty is first order. See `docs/pages/functions.md` for the note of each function.

## Which settings are exact and which are measured

- Exact: the window, the detrending, the scaling, the segment length and the frequencies. They are choices, and they have no error.
- Measured: the samples `y`, and the model settings `std_dev` and `tau` of the walk. Give an uncertainty to the numbers that you measured, and 0 to the others.

The list of functions with an uncertain form is in [docs/pages/functions.md](../pages/functions.md).

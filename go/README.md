# SpectralEst for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-est/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-est/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-est/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-est/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-est/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-est/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-spectral-est/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-est/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-est/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-spectral-est/blob/main/docs/pages/under-construction.md#vb)

SpectralEst tells you which frequencies are in a signal and how much power each one has.
The Go package `spectralest` is a pure Go port of every function of the Rust library. It uses the Go standard library only.
The full guide, with a section for each function, is [docs/go.md](../docs/go.md).

## Install

The module path is `ricemath.com/spectral-est`. You need Go 1.24 or newer.
The module has no release yet. Use it from a clone of the repository. Add a `replace` line to the `go.mod` of your program:

```text
require ricemath.com/spectral-est v0.1.0
replace ricemath.com/spectral-est => ../ricemath-spectral-est/go
```

## Quick start

This program makes a Kaiser window of 5 points.

```go
package main

import (
	"fmt"

	"ricemath.com/spectral-est"
)

func main() {
	window := make([]float64, 5)
	if err := spectralest.Kaiser(5.0, window); err != nil {
		fmt.Println("error:", err)
		return
	}
	for i, w := range window {
		fmt.Printf("window[%d] = %.10g\n", i, w)
	}
}
```

It prints:

```text
window[0] = 0.03671089227
window[1] = 0.5528517697
window[2] = 1
window[3] = 0.5528517697
window[4] = 0.03671089227
```

## Functions

Each function has a section in [docs/go.md](../docs/go.md). The plain-words guide is [docs/pages/functions.md](../docs/pages/functions.md).

## Release notes

Version 0.1.0. The change list is in [CHANGELOG.md](CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-est/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

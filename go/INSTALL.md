# Install the Go module

The module path is `ricemath.com/spectral-est`. You need Go 1.24 or newer. The module uses the Go standard library only.

Nothing is published yet. Until the first release, use a local copy:

```
require ricemath.com/spectral-est v0.1.0
replace ricemath.com/spectral-est => ../ricemath-spectral-est/go
```

After the first release, run `go get ricemath.com/spectral-est@latest`.
See [../docs/go.md](../docs/go.md) for the functions.

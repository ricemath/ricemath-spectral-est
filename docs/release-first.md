# First release: the steps of the owner

The crate `ricemath-spectral-est` has the version 0.1.0 and no `publish = false` guard. `wasm/Cargo.toml` and `capi/Cargo.toml` still say `publish = false`. The Python package goes to PyPI on the tag `py-v<version>` (job `publish` of `wheels.yml`, environment `pypi`, trusted publishing).
The workflows publish only for their own tag. A manual start of a workflow is a dry run.
No workflow stores a registry token. Each uses trusted publishing (OpenID Connect).

## Before any registry

1. Run `tools/gate.sh`. Its last line must be `GATE GREEN`.
2. Choose the version. Put the same version in `Cargo.toml`, `wasm/js/package.json` and `perl/lib/Math/RiceMath/SpectralEst.pm`.
3. Merge the change to the base branch.

## crates.io

2. On crates.io add a trusted publisher: repository `ricemath/ricemath-spectral-est`, workflow `release.yml`, environment `crates-io`. For a new name, make the first release by hand, then add the publisher.
3. In GitHub create the environment `crates-io`.
4. Start `release.yml` by hand once. Only the job `check` runs.
5. Push the tag `v<version>`. The tag must equal `v` plus the version of Cargo.toml.
6. Check: `curl -s https://index.crates.io/ri/ce/ricemath-spectral-est` lists `"vers":"<version>"`. Open https://crates.io/crates/ricemath-spectral-est and https://docs.rs/ricemath-spectral-est.

## npm

1. On npmjs.com add a trusted publisher for `@ricemath/spectral-est`: workflow `npm.yml`, environment `npm`.
2. In GitHub create the environment `npm`.
3. Start `npm.yml` by hand. It builds, tests and runs `npm publish --dry-run`.
4. Push the tag `npm-v<version>`. The tag must equal `npm-v` plus the version of `wasm/js/package.json`.
5. Check: `npm view @ricemath/spectral-est version` prints the version, and `npm view @ricemath/spectral-est dist.attestations` shows the provenance.

## CPAN

1. In GitHub create the environment `cpan`. Add the secrets `PAUSE_USER` and `PAUSE_PASSWORD` to that environment (CPAN has no trusted publishing).
2. Start `cpan.yml` by hand. It builds and tests the dist and does not upload.
3. Push the tag `perl-v<version>`. The tag version must equal the dist version.
4. Check: `curl -s https://fastapi.metacpan.org/v1/release/Math-RiceMath-SpectralEst-<version>` answers 200. Open https://metacpan.org/dist/Math-RiceMath-SpectralEst.

## Go

1. The module path is `ricemath.com/spectral-est`. The module is in the directory `go/`. Serve the import path `ricemath.com/spectral-est` with a `go-import` meta tag that points to this repository and the subdirectory `go`.
2. Push the tag `go/v<version>` (a module in a subdirectory needs the directory name in the tag).
3. Check: `GOPROXY=https://proxy.golang.org go list -m ricemath.com/spectral-est@v<version>` prints the module. Open https://pkg.go.dev/ricemath.com/spectral-est. The page shows the licence MIT OR Apache-2.0 when `go/LICENSE-MIT` and `go/LICENSE-APACHE` exist.

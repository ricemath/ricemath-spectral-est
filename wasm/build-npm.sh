#!/usr/bin/env bash
# Builds wasm/js/ricemath_spectral_est.wasm for the npm package from the wasm crate.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
cargo build --locked --release --target wasm32-unknown-unknown -p ricemath-spectral-est-wasm
cp target/wasm32-unknown-unknown/release/ricemath_spectral_est_wasm.wasm wasm/js/ricemath_spectral_est.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/

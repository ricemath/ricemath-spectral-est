#!/usr/bin/env bash
# Gate of the Visual Basic package: build, tests and the examples of the page.
set -euo pipefail
cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

OUT=target/vb
LIB="$PWD/target/release/libricemath_spectral_est_capi.so"
FENCE='```'
# Restore uses an empty package source: a restore that needs the network is an error.
NOSRC="$PWD/$OUT/nosrc"

cargo build --release --offline --locked -p ricemath-spectral-est-capi
[ -f "$LIB" ] || { echo "FAILED: Visual Basic: $LIB was not built"; exit 1; }

# The replay data is tests/fixtures/*.tsv, the files that the C# tests replay. No earlier step writes them.
mkdir -p "$NOSRC"

build() {
  dotnet build "$1" -c Release -warnaserror --nologo -v quiet -p:RestoreSources="$NOSRC" "${@:2}"
}

build vb/tests/RiceMath.SpectralEst.Vb.Tests.vbproj
RICEMATH_SPECTRAL_EST_LIB="$LIB" dotnet "$OUT/RiceMath.SpectralEst.Vb.Tests/bin/Release/net10.0/RiceMath.SpectralEst.Vb.Tests.dll" vb/README.md

# The examples of the page: build each one, run it, and compare its output with the page.
section() { awk -v s="## $1" '$0 == s { f = 1; next } /^## / { f = 0 } f' vb/README.md; }
fence() { awk -v t="$FENCE$1" '$0 == t { f = 1; next } /^```/ { f = 0 } f'; }
n=0
for name in "Example" "Errors" "Results with a standard deviation"; do
  n=$((n + 1))
  dir="$OUT/page-$n"
  mkdir -p "$dir"
  section "$name" | fence vb > "$dir/Program.vb"
  section "$name" | fence text > "$dir/expected.txt"
  [ -s "$dir/Program.vb" ] || { echo "FAILED: Visual Basic: the section '$name' of the page has no example"; exit 1; }
  build vb/example/Example.vbproj -p:PageProgram="$PWD/$dir/Program.vb"
  RICEMATH_SPECTRAL_EST_LIB="$LIB" dotnet "$OUT/Example/bin/Release/net10.0/Example.dll" > "$dir/actual.txt"
  diff -u "$dir/expected.txt" "$dir/actual.txt"
  if [ "$n" -eq 1 ]; then diff -u "$dir/Program.vb" vb/example/Program.vb; fi
done
echo "Visual Basic: all checks passed"

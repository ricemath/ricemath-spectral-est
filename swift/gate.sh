#!/usr/bin/env bash
# Gate of the Swift package: generator check, build, tests and the example of the page.
set -euo pipefail

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")/.."


OUT="$PWD/target/swift"
LIBDIR="$PWD/target/release"
FENCE='```'

python3 -B tools/gen_swift.py --check

cargo build --release --offline --locked -p ricemath-spectral-est-capi
[ -f "$LIBDIR/libricemath_spectral_est_capi.so" ] || { echo "FAILED: Swift: the C library was not built"; exit 1; }
mkdir -p "$OUT"

# The replay data: the same command as the Java step of tools/gate.sh, with its output here.
gcc -std=c99 -Wall -Wextra -Werror -I capi/include r/tests/oracle.c "$LIBDIR/libricemath_spectral_est_capi.a" -ldl -lpthread -lm -o "$OUT/oracle"
"$OUT/oracle" > "$OUT/oracle.tsv"
[ -s "$OUT/oracle.tsv" ] || { echo "FAILED: Swift: the replay data is empty"; exit 1; }

FLAGS=(--package-path swift --scratch-path "$OUT" -Xswiftc -warnings-as-errors
  -Xlinker -L -Xlinker "$LIBDIR" -Xlinker -rpath -Xlinker "$LIBDIR")

RICEMATH_ORACLE="$OUT/oracle.tsv" swift test "${FLAGS[@]}" 2>&1 | tee "$OUT/test.log"
grep -Eq 'Executed [1-9][0-9]* tests?, with 0 failures' "$OUT/test.log" \
  || { echo "FAILED: Swift: no executed XCTest test, or a test failed"; exit 1; }
if grep -Eq 'with [1-9][0-9]* tests? skipped|XCTSkip' "$OUT/test.log"; then
  echo "FAILED: Swift: a test was skipped"; exit 1
fi

# The example of the page: the program must equal the page, and its output must equal the page.
section() { awk -v s="## $1" '$0 == s { f = 1; next } /^## / { f = 0 } f' swift/README.md; }
fence() { awk -v t="$FENCE$1" '$0 == t { f = 1; next } /^```/ { f = 0 } f'; }
mkdir -p "$OUT/page"
section "Example" | fence swift > "$OUT/page/main.swift"
section "Example" | fence text > "$OUT/page/expected.txt"
[ -s "$OUT/page/main.swift" ] || { echo "FAILED: Swift: the page has no example"; exit 1; }
diff -u "$OUT/page/main.swift" swift/Sources/RiceMathSpectralEstExample/main.swift
swift build "${FLAGS[@]}" --product RiceMathSpectralEstExample
"$OUT/debug/RiceMathSpectralEstExample" > "$OUT/page/actual.txt"
diff -u "$OUT/page/expected.txt" "$OUT/page/actual.txt"
echo "Swift: all checks passed"

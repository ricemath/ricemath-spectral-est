#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, build, tests and the examples of the page.
set -euo pipefail
cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "FAILED: Kotlin: javac is not installed"; exit 1; }
command -v java >/dev/null 2>&1 || { echo "FAILED: Kotlin: java is not installed"; exit 1; }
KOTLINC_REAL=$(readlink -f "$(command -v kotlinc)")
STDLIB="$(dirname "$KOTLINC_REAL")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || { echo "FAILED: Kotlin: kotlin-stdlib.jar is not in ../lib beside $KOTLINC_REAL"; exit 1; }

OUT=target/kotlin
HEADER=capi/include/ricemath_spectral_est.h
LIB="$PWD/target/release/libricemath_spectral_est_capi.so"
KT_MAIN=kotlin/src/main/kotlin/com/ricemath/spectralest/kotlin
FENCE='```'

python3 -B tools/gen_kotlin.py --check

cargo build --release --offline --locked -p ricemath-spectral-est-capi
rm -rf "$OUT"
mkdir -p "$OUT/java" "$OUT/classes"

# The replay data: the same command as the Java step of tools/gate.sh, with its output here.
gcc -std=c99 -Wall -Wextra -Werror -I capi/include r/tests/oracle.c target/release/libricemath_spectral_est_capi.a -ldl -lpthread -lm -o "$OUT/oracle"
"$OUT/oracle" > "$OUT/oracle.tsv"

javac --release 22 -d "$OUT/java" $(find java/src/main -name '*.java')
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/classes" "$KT_MAIN" kotlin/src/test/kotlin
CP="$OUT/classes:$OUT/java:$STDLIB"

run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.spectral-est.lib="$LIB" -cp "$1" "${@:2}"
}

run "$CP" TestMainKt coverage "$HEADER" "$KT_MAIN" kotlin/not-in-this-package.tsv
run "$CP" TestMainKt replay "$OUT/oracle.tsv" "$HEADER"
run "$CP" TestMainKt errors
run "$CP" TestMainKt page kotlin/README.md "$HEADER" kotlin/not-in-this-package.tsv

# The examples of the page: compile each one, run it, and compare its output with the page.
section() { awk -v s="## $1" '$0 == s { f = 1; next } /^## / { f = 0 } f' kotlin/README.md; }
fence() { awk -v t="$FENCE$1" '$0 == t { f = 1; next } /^```/ { f = 0 } f'; }
for name in Example Errors Uncertainty; do
  mkdir -p "$OUT/page-$name"
  section "$name" | fence kotlin > "$OUT/page-$name/$name.kt"
  section "$name" | fence text > "$OUT/page-$name/expected.txt"
  [ -s "$OUT/page-$name/$name.kt" ] || { echo "FAILED: Kotlin: the section $name of the page has no example"; exit 1; }
  kotlinc -Werror -jvm-target 22 -cp "$CP" -d "$OUT/page-$name/classes" "$OUT/page-$name/$name.kt"
  run "$OUT/page-$name/classes:$CP" "${name}Kt" > "$OUT/page-$name/actual.txt"
  diff -u "$OUT/page-$name/expected.txt" "$OUT/page-$name/actual.txt"
done
echo "Kotlin: all checks passed"

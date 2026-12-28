#!/usr/bin/env bash
# The PHP step of the gate: generator check, C library, replay data, lint, tests and the page example.
set -euo pipefail
here="${BASH_SOURCE[0]}"
case "$here" in */*) here="${here%/*}" ;; *) here="." ;; esac
cd "$here/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(version_compare(PHP_VERSION, "8.2.0", ">=") ? 0 : 1);' || {
  echo "PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')" >&2
  exit 1
}
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || {
  echo "the PHP extension ffi is not loaded" >&2
  exit 1
}

python3 -B tools/gen_php.py --check
cargo build --release --offline --locked -p ricemath-spectral-est-capi
LIB="$PWD/target/release/libricemath_spectral_est_capi.so"
case "$(uname -s)" in Darwin) LIB="$PWD/target/release/libricemath_spectral_est_capi.dylib" ;; esac
[ -f "$LIB" ] || { echo "the C library is missing: $LIB" >&2; exit 1; }

# The replay data: the same command as the Java step (it uses r/tests/oracle.c), output in target/php/.
mkdir -p target/php
gcc -std=c99 -Wall -Wextra -Werror -I capi/include r/tests/oracle.c \
  target/release/libricemath_spectral_est_capi.a -ldl -lpthread -lm -o target/php/oracle
target/php/oracle > target/php/oracle.tsv

find php -name '*.php' -print0 | while IFS= read -r -d '' file; do php -l "$file" >/dev/null; done
bash -n php/gate.sh

export RICEMATH_SPECTRAL_EST_LIB="$LIB"
for test in coverage replay errors loader page; do
  echo "== php/tests/$test.php"
  if [ "$test" = replay ]; then
    php -d ffi.enable=1 -d error_reporting=-1 "php/tests/$test.php" target/php/oracle.tsv
  else
    php -d ffi.enable=1 -d error_reporting=-1 "php/tests/$test.php"
  fi
done
echo "PHP step ok"

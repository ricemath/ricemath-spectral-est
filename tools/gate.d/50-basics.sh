step "Basics: self-test and check"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "Basics: parts list and pkg-config file of the C library"
BASICS_TMP=$(mktemp -d "${TMPDIR:-/tmp}/basics.XXXXXX")
python3 -I tools/make_sbom.py ricemath-spectral-est-capi "$BASICS_TMP/capi.cdx.json"
grep -q '"bomFormat": "CycloneDX"' "$BASICS_TMP/capi.cdx.json"
mkdir -p "$BASICS_TMP/pkg/include" "$BASICS_TMP/pkg/lib"
cp capi/include/*.h "$BASICS_TMP/pkg/include/"
cp target/release/libricemath_spectral_est_capi.so "$BASICS_TMP/pkg/lib/"
python3 -I tools/c_pkg_config.py "$BASICS_TMP/pkg" ricemath_spectral_est_capi
export PKG_CONFIG_PATH="$BASICS_TMP/pkg/lib/pkgconfig"
# shellcheck disable=SC2046
gcc -std=c99 -Wall -Wextra -Werror $(pkg-config --cflags ricemath_spectral_est_capi) capi/tests/smoke.c $(pkg-config --libs ricemath_spectral_est_capi) -o "$BASICS_TMP/smoke"
LD_LIBRARY_PATH="$BASICS_TMP/pkg/lib" "$BASICS_TMP/smoke" > /dev/null

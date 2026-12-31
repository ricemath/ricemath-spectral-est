#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then export PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"; fi
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
J="-j 2"

# One check at the start: every program that a step needs. It names all missing tools at one time.
require_tools() {
  local missing="" t
  for t in "$@"; do command -v "$t" >/dev/null 2>&1 || missing="$missing $t"; done
  if [ -n "$missing" ]; then
    for t in $missing; do echo "MISSING TOOL: $t"; done
    return 1
  fi
}
GATE_TOOLS="python3 cargo rustup gcc g++ ruff mypy R Rscript gfortran fpm cobc java javac jar node npm tsc eslint prettier
  perl podchecker perlcritic perltidy prove dotnet octave-cli mkoctfile go gofumpt goimports staticcheck golangci-lint cc
  clang-tidy cppcheck gnat gprbuild gnatformat gnatcheck gnatprove gprls x86_64-w64-mingw32-gcc wine
  x86_64-w64-mingw32-objdump kotlinc php swift"
# shellcheck disable=SC2086
require_tools $GATE_TOOLS || exit 1
if [ "${1:-}" = "--check-tools" ]; then exit 0; fi

step() { printf '\n== %s\n' "$*"; }

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "spec files: every public function has a spec (standard-library check)"
python3 -I tools/check_specs.py

step "exact numbers in the new functions (self-test, then check)"
python3 -I tools/check_exact_numbers.py --self-test
python3 -I tools/check_exact_numbers.py

step "language pages name every function, and each user page has its mark, language line and footer (self-test, then check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "each language has each function of the C header (self-test, then check)"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py

step "bibliography: every public function shows its sources and its method"
python3 -I tools/bibliography.py --check

step "third-party notices: NOTICE has the licence texts of the compiled crates"
python3 -I tools/third_party_notices.py

step "generated C header"
python3 -I tools/gen_capi.py --check

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1"; exit 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "C lint: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "C API smoke and documentation example"
cargo build --offline --locked $J --release -p ricemath-spectral-est-capi
gcc -std=c99 -Wall -Wextra -Werror -I capi/include capi/tests/smoke.c target/release/libricemath_spectral_est_capi.a -ldl -lpthread -lm -o target/release/c-api-smoke
target/release/c-api-smoke
sed -n '/^```c$/,/^```$/p' docs/c-api.md | sed '1d;$d' > target/c-api-example.c
gcc -std=c99 -Wall -Wextra -Werror -I capi/include target/c-api-example.c target/release/libricemath_spectral_est_capi.a -ldl -lpthread -lm -o target/release/c-api-example
diff -u <(sed -n '/^```text$/,/^```$/p' docs/c-api.md | sed '1d;$d') <(target/release/c-api-example)

step "WebAssembly package: build the wasm file, check the JavaScript types"
if rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-spectral-est-wasm
  cp target/wasm32-unknown-unknown/release/ricemath_spectral_est_wasm.wasm wasm/js/ricemath_spectral_est.wasm
else
  echo "MISSING TOOL: rust target wasm32-unknown-unknown"; exit 1
fi

step "Python package: version, lint, types, tests (the C library is built above)"
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
CARGO_VERSION=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
grep -qx "version = \"$CARGO_VERSION\"" python/pyproject.toml
if have ruff; then ruff check --config python/ruff.toml python; fi
have mypy
mypy --config-file python/pyproject.toml python/pyrmathspectralest
python3 -B -m unittest discover -s python/tests -t python

step "R package: required tools, install, fixtures, and direct C replay"
grep -qx "Version: $CARGO_VERSION" r/DESCRIPTION
have R || exit 1
have Rscript || exit 1
Rscript -e 'if (!requireNamespace("testthat", quietly = TRUE)) stop("required R package testthat is not installed")'
python3 -B r/tools/generate_bridge.py --check
python3 -B r/tools/generate_oracle.py --check
gcc -std=c99 -Wall -Wextra -Werror -I capi/include r/tests/oracle.c target/release/libricemath_spectral_est_capi.a -ldl -lpthread -lm -o target/r-oracle
target/r-oracle > target/r-oracle.tsv
export RICEMATH_SPECTRAL_EST_ROOT="$PWD"
mkdir -p target/r-library
# Compile a source copy so that the package folder stays free of build output.
python3 -B -c 'import shutil; shutil.copytree("r", "target/r-package", dirs_exist_ok=True, ignore=shutil.ignore_patterns("*.o", "*.so", "*.dll", "__pycache__"))'
R CMD INSTALL --preclean --clean --no-multiarch --library=target/r-library target/r-package
R_LIBS="$PWD/target/r-library${R_LIBS:+:$R_LIBS}" Rscript -e 'library(rmathspectralest); testthat::test_dir("r/tests/testthat", stop_on_failure = TRUE, reporter = "summary"); tools::Rd2ex("r/man/spectralest.Rd", out = "target/r-examples.R"); source("target/r-examples.R")'

step "Fortran package: required tools, header layouts, C replay, and errors"
have gfortran || exit 1
have fpm || exit 1
grep -qx "version = \"$CARGO_VERSION\"" fortran/fpm.toml
python3 -B fortran/tools/generate.py --check
python3 -B fortran/tools/generate_tests.py --check
# Reuse the independent C cases for every export, in both precisions.
gcc -std=c99 -Wall -Wextra -Werror -I capi/include r/tests/oracle.c target/release/libricemath_spectral_est_capi.a -ldl -lpthread -lm -o target/fortran-oracle
target/fortran-oracle > target/fortran-oracle.tsv
(
  cd fortran
  export LD_LIBRARY_PATH="$PWD/../target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
  # Rebuild shared preprocessor includes with each gate run.
  fpm clean --skip
  fpm test --profile debug --flag '-Wall -Wextra -Werror -Wconversion-extra -fcheck=all -frecursive' --link-flag "-L$PWD/../target/release"
)

step "Fortran documentation example"
mkdir -p target/fortran-mod
sed -n '/^```fortran$/,/^```$/p' fortran/README.md | sed '1d;$d' > target/fortran-example.f90
gfortran -Wall -Wextra -Werror -fcheck=all -frecursive -J target/fortran-mod -I target/fortran-mod fortran/src/ricemath_spectral_est.F90 target/fortran-example.f90 target/release/libricemath_spectral_est_capi.a -ldl -lpthread -lm -o target/fortran-example
diff -u <(sed -n '/^```text$/,/^```$/p' fortran/README.md | sed '1d;$d') <(target/fortran-example)
sed -n '/^```fortran2$/,/^```$/p' fortran/README.md | sed '1d;$d' > target/fortran-example2.f90
gfortran -Wall -Wextra -Werror -fcheck=all -frecursive -J target/fortran-mod -I target/fortran-mod fortran/src/ricemath_spectral_est.F90 target/fortran-example2.f90 target/release/libricemath_spectral_est_capi.a -ldl -lpthread -lm -o target/fortran-example2
diff -u <(sed -n '/^```text2$/,/^```$/p' fortran/README.md | sed '1d;$d') <(target/fortran-example2)

step "COBOL package: required tools, generated files, C replay, errors, and documentation example"
export COB_CC=/usr/bin/gcc
have cobc || exit 1
cobc --version | head -n 1 | grep -Eq 'GnuCOBOL\) ([3-9]|[1-9][0-9])\.' || { echo "FAILED: cobc is not GnuCOBOL 3 or later"; exit 1; }
python3 -B cobol/tools/generate.py --check
cobc -x -free -I cobol/copy -I capi/include -o target/cobol-replay cobol/test/replay.cob cobol/c/rm_cobol.c target/release/libricemath_spectral_est_capi.a -ldl -lpthread -lm
RICEMATH_COBOL_ORACLE=target/r-oracle.tsv target/cobol-replay
sed -n '/^```cobol$/,/^```$/p' cobol/README.md | sed '1d;$d' > target/cobol-example.cob
cobc -x -free -I cobol/copy -I capi/include -o target/cobol-example target/cobol-example.cob cobol/c/rm_cobol.c target/release/libricemath_spectral_est_capi.a -ldl -lpthread -lm
diff -u <(sed -n '/^```text$/,/^```$/p' cobol/README.md | sed -n '/coherent gain/p') <(target/cobol-example)

step "Java package: pom.xml, jar with the C library, replay from the jar"
have java || exit 1
have javac || exit 1
have jar || exit 1
python3 -B - "$CARGO_VERSION" <<'PY'
import sys, xml.etree.ElementTree as ET
ns = {"m": "http://maven.apache.org/POM/4.0.0"}
root = ET.parse("java/pom.xml").getroot()
def text(path):
    node = root.find(path, ns)
    assert node is not None and node.text and node.text.strip(), "pom.xml lacks " + path
    return node.text.strip()
assert text("m:groupId") == "com.ricemath"
assert text("m:artifactId") == "ricemath-spectral-est"
assert text("m:version") == sys.argv[1], "pom.xml version differs from Cargo.toml"
for field in ("m:name", "m:description", "m:url", "m:scm/m:url", "m:scm/m:connection", "m:developers/m:developer/m:name"):
    text(field)
assert len(root.findall("m:licenses/m:license", ns)) == 2
assert not root.findall("m:dependencies/m:dependency", ns), "the jar has no dependency"
PY
JAVA_OS=linux; JAVA_ARCH=$(uname -m)
case "$(uname -s)" in Darwin) JAVA_OS=macos ;; esac
case "$JAVA_ARCH" in arm64) JAVA_ARCH=aarch64 ;; esac
rm -rf target/java
mkdir -p target/java/classes "target/java/native/$JAVA_OS-$JAVA_ARCH"
javac -Xlint:all -Werror --release 22 -d target/java/classes $(find java/src/main -name '*.java')
javadoc -Xdoclint:all -Werror -quiet -d target/java/doc $(find java/src/main -name '*.java')
case "$JAVA_OS" in macos) JAVA_LIB=libricemath_spectral_est_capi.dylib ;; *) JAVA_LIB=libricemath_spectral_est_capi.so ;; esac
cp "target/release/$JAVA_LIB" "target/java/native/$JAVA_OS-$JAVA_ARCH/"
jar --create --file target/java/ricemath-spectral-est.jar -C target/java/classes . -C target/java native
mkdir -p target/java/test
javac -Xlint:all -Werror -cp target/java/ricemath-spectral-est.jar -d target/java/test java/src/test/java/ReplayTest.java java/src/test/java/CoverageTest.java
java --enable-native-access=ALL-UNNAMED -Dricemath.spectral-est.mode=jar-only \
  -cp target/java/ricemath-spectral-est.jar:target/java/test CoverageTest capi/include/ricemath_spectral_est.h
# No library property and no library path: the loader must take the file from the jar.
(
  unset RICEMATH_SPECTRAL_EST_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH
  java --enable-native-access=ALL-UNNAMED -Dricemath.spectral-est.mode=jar-only \
    -cp target/java/ricemath-spectral-est.jar:target/java/test ReplayTest target/r-oracle.tsv
)

step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "JavaScript lint: no JavaScript files"; fi
for f in $JS_FILES; do if have node; then node --check "$f"; fi; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "crate package: unpack the .crate file and run its tests with no python3, node or git"
python3 -I -c 'import shutil; shutil.rmtree("target/package", ignore_errors=True)'
pkg_patch="patch.crates-io.ricemath-core.path='$PWD/vendor/generated/num-core'"
cargo package --no-verify --allow-dirty --offline --config "$pkg_patch"
pkg_crates=(target/package/ricemath-spectral-est-*.crate)
if [ "${#pkg_crates[@]}" -ne 1 ] || [ ! -f "${pkg_crates[0]}" ]; then echo "ERROR: expected exactly one .crate file" >&2; exit 1; fi
pkg_root="$PWD"
pkg_tmp=$(python3 -I -c 'import tempfile; print(tempfile.mkdtemp(prefix="pkg-test-"))')
pkg_clean() { python3 -I -c 'import shutil,sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$pkg_tmp"; }
pkg_bin="$pkg_tmp/bin"
mkdir -p "$pkg_bin"
for tool in cargo rustc cc gcc ld as ar; do
  tool_path=$(command -v "$tool" || true)
  if [ -n "$tool_path" ]; then ln -s "$tool_path" "$pkg_bin/$tool"; fi
done
for tool in python3 node git; do
  printf '#!/bin/sh\necho "%s is not available in the package test" >&2\nexit 127\n' "$tool" > "$pkg_bin/$tool"
  chmod +x "$pkg_bin/$tool"
done
python3 -I -c 'import sys,tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' "${pkg_crates[0]}" "$pkg_tmp/unpacked"
pkg_log="$pkg_tmp/test.log"
if ! (cd "$pkg_tmp"/unpacked/ricemath-spectral-est-* && env PATH="$pkg_bin" CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}" CARGO_TARGET_DIR="$pkg_tmp/target" cargo test --offline --config "$pkg_patch") >"$pkg_log" 2>&1; then
  cat "$pkg_log"
  pkg_clean
  echo "ERROR: the package tests failed" >&2
  exit 1
fi
pkg_total=$(python3 -I -c 'import re,sys; print(sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", open(sys.argv[1]).read())))' "$pkg_log")
pkg_clean
echo "package tests passed: $pkg_total"
if [ "$pkg_total" -eq 0 ]; then echo "ERROR: no package test ran" >&2; exit 1; fi

step "validation report: the example output equals docs/validation-report.json"
mkdir -p target
cargo run --offline --locked $J --quiet --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "Python binding replay"
cargo test --offline --locked $J --features python-replay --test python_replay

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "MISSING TOOL: rust target thumbv7em-none-eabihf"; exit 1
fi

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"; PATH="$JS_TOOLS/node_modules/.bin:$PATH"
need() { command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1"; exit 1; }; }

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then need node; node excel/tools/addin.mjs functions-json --check; else echo "Excel: no excel/tools/addin.mjs"; fi

step "Excel: tsc --strict --noEmit"
need tsc
tsc -p excel/tsconfig.json --noEmit
if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
  tsc --noEmit --strict --erasableSyntaxOnly --allowImportingTsExtensions --noUncheckedIndexedAccess \
    --verbatimModuleSyntax --module es2022 --moduleResolution bundler --target es2022 --skipLibCheck \
    --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
need eslint
need prettier
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || { echo "MISSING TOOL: typescript-eslint"; exit 1; }
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
BAD_DISABLE=$(grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE 'eslint-disable(-next-line|-line)? [A-Za-z@/_-]+.* -- .+' || true)
if [ -n "$BAD_DISABLE" ]; then echo "FAILED: eslint-disable needs a rule and ' -- <reason>':"; echo "$BAD_DISABLE"; exit 1; fi

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then need node; node excel/tools/addin.mjs check-manifest; else echo "Excel: no excel/manifest.xml"; fi

step "Excel: custom functions under Node over the wasm module"
need node
[ -f wasm/js/ricemath_spectral_est.wasm ] || { echo "FAILED: wasm/js/ricemath_spectral_est.wasm is missing"; exit 1; }
RICEMATH_SPECTRAL_EST_WASM="$PWD/wasm/js/ricemath_spectral_est.wasm" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then need tsc; node excel/tools/addin.mjs build target/excel/dist; else echo "Excel: no excel/tools/addin.mjs"; fi

PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
perl_files() { find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort; }
need_tool() { command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1"; exit 1; }; }

step "Perl: perl -c and podchecker (perl/)"
need_tool perl
need_tool podchecker
for f in $(perl_files); do perl -Iperl/lib -c "$f"; done
for f in $(find perl -type f -name '*.pm' | sort); do
  out=$(podchecker -warnings -warnings "$f" 2>&1) && rc=0 || rc=$?
  printf '%s\n' "$out"
  if [ "$rc" -ne 0 ] || printf '%s\n' "$out" | grep -q '^\*\*\* \(ERROR\|WARNING\)'; then
    echo "FAILED: podchecker reports a problem in $f"; exit 1
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
need_tool perlcritic
if grep -rnE '## *no critic' perl | grep -vE '## *no critic *\([A-Za-z:]+\) -- .+'; then
  echo "FAILED: a no critic line needs a named policy and a reason after ' -- '"; exit 1
fi
perlcritic --profile perl/.perlcriticrc $(perl_files)

step "Perl: perltidy -st shows no change"
need_tool perltidy
for f in $(perl_files); do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
for m in FFI::Platypus=2.00 Test2::V0; do
  perl -M"$m" -e1 2>/dev/null || { echo "MISSING TOOL: Perl module ${m%%=*}"; exit 1; }
done
need_tool prove
cargo build --offline --locked $J --release -p ricemath-spectral-est-capi
mkdir -p target/perl
# The native fixture-results producer is not on the base yet; run it only when it exists.
if [ -f wasm/examples/fixture_results.rs ]; then
  cargo run --offline --locked $J --quiet -p ricemath-spectral-est-wasm --example fixture_results > target/perl/fixture_results.tsv
else
  : > target/perl/fixture_results.tsv
fi
RICEMATH_SPECTRAL_EST_LIB="$PWD/target/release/libricemath_spectral_est_capi.so" RICEMATH_SPECTRAL_EST_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "C#: dotnet build (restore uses no package source)"
need_tool dotnet
for p in csharp/src/RiceMath.SpectralEst.csproj csharp/tests/Tests.csproj; do
  dotnet build "$p" --nologo -v quiet -p:RestoreSources= -p:TreatWarningsAsErrors=true
done

step "C#: dotnet format --verify-no-changes --no-restore"
for p in csharp/src/RiceMath.SpectralEst.csproj csharp/tests/Tests.csproj; do
  dotnet format "$p" --verify-no-changes --no-restore
done

step "C#: tests (replay of the fixtures, errors, 4 threads)"
cargo build --offline --locked $J --release -p ricemath-spectral-est-capi
RICEMATH_SPECTRAL_EST_LIB="$PWD/target/release/libricemath_spectral_est_capi.so" dotnet target/csharp/Tests/bin/Debug/net10.0/RiceMath.SpectralEst.Tests.dll

step "C#: dotnet pack, check the package, then replay against the package only"
bash csharp/pack.sh

step "MATLAB and Octave: build the MEX gateway and run every test of matlab/tests in Octave"
need_tool octave-cli
need_tool mkoctfile
cargo build --offline --locked $J --release -p ricemath-spectral-est-capi
mkdir -p target/mexb target/matlab
# -fno-lto: the Octave compiler flags ask for link-time optimisation, which cannot read the Rust archive.
mkoctfile --mex -fno-lto -Icapi/include -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_spectral_est_capi.a -ldl -lpthread -lm -o target/mexb/ricemath_spectralest_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-spectral-est-wasm --example fixture_results > target/matlab/fixture_results.tsv
# Absolute paths: the test runner changes folder. matlab/examples comes before the Octave function "example".
RICEMATH_SPECTRAL_EST_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave-cli --no-gui --norc --eval \
  "addpath('$PWD/target/mexb'); addpath('$PWD/matlab/src'); addpath('$PWD/matlab/generated'); addpath('$PWD/matlab/pkg'); addpath('$PWD/matlab/examples'); addpath('$PWD/matlab/tests'); f = run_tests(); if f ~= 0, error('MATLAB tests failed: %d', f); end"

step "JavaScript: build the wasm package with wasm/build-npm.sh, then run the Node tests of wasm/tests"
need_tool node
need_tool npm
rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown || { echo "MISSING TOOL: rust target wasm32-unknown-unknown"; exit 1; }
bash wasm/build-npm.sh
node --test wasm/tests/package.mjs wasm/tests/lightcurve.mjs wasm/tests/cross.mjs
cargo test --offline --locked $J -p ricemath-spectral-est-wasm

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() {
  if command -v go >/dev/null 2>&1; then return 0; fi
  echo "MISSING TOOL: go ($1)"
  exit 1
}

if have_go "Go build, vet and standard library check"; then
  step "Go: build, vet, standard library only (go/)"
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod
  (cd go && go build ./... && go vet ./...)
fi

if have_go "gofumpt and goimports"; then
  step "Go: gofumpt -l and goimports -l print nothing"
  for tool in gofumpt goimports; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      echo "MISSING TOOL: $tool"; exit 1
    else
      out=$("$tool" -l go)
      if [ -n "$out" ]; then
        echo "FAILED: $tool lists these files:"
        echo "$out"
        exit 1
      fi
    fi
  done
fi

if have_go "staticcheck and golangci-lint"; then
  step "Go: staticcheck and golangci-lint"
  if command -v staticcheck >/dev/null 2>&1; then
    (cd go && staticcheck ./...)
  else
    echo "MISSING TOOL: staticcheck"; exit 1
  fi
  if command -v golangci-lint >/dev/null 2>&1; then
    # The default cache dir (~/.cache/golangci-lint) may be unwritable in a
    # sandbox; fall back to a temp dir so the linter can start.
    if [ -z "${GOLANGCI_LINT_CACHE:-}" ]; then
      lint_cache="${XDG_CACHE_HOME:-$HOME/.cache}/golangci-lint"
      if ! mkdir -p "$lint_cache" 2>/dev/null || [ ! -w "$lint_cache" ]; then
        GOLANGCI_LINT_CACHE="${TMPDIR:-/tmp}/golangci-lint-cache-$(id -u)"
        export GOLANGCI_LINT_CACHE
      fi
    fi
    (cd go && golangci-lint run ./...)
  else
    echo "MISSING TOOL: golangci-lint"; exit 1
  fi
fi

if have_go "Go tests"; then
  step "Go: tests with the race detector, benchmarks once"
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "MISSING TOOL: cc"; exit 1
  fi
fi

if have_go "Go cross builds"; then
  step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    goos=$(dirname "$pair")
    goarch=$(basename "$pair")
    (cd go && CGO_ENABLED=0 GOOS="$goos" GOARCH="$goarch" go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

require_tool() { command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1"; exit 1; }; }
for tool in gnat gprbuild gnatformat gnatcheck gnatprove; do require_tool "$tool"; done
# AUnit is a GNAT project, not a program: gprls finds it on the project path.
printf 'with "aunit"; project Aunit_Probe is end Aunit_Probe;\n' > target/aunit_probe.gpr 2>/dev/null || { mkdir -p target; printf 'with "aunit"; project Aunit_Probe is end Aunit_Probe;\n' > target/aunit_probe.gpr; }
gprls -P target/aunit_probe.gpr >/dev/null 2>&1 || { echo "MISSING TOOL: AUnit"; exit 1; }

export RICEMATH_ADA_BUILD="$PWD/target/ada"
step "Ada: version equals Cargo.toml"
grep -qx "version = \"$CARGO_VERSION\"" ada/alire.toml
grep -q "Version : constant String := \"$CARGO_VERSION\";" ada/src/ricemath_spectral_est.ads

step "Ada: build the library with warnings as errors"
(cd ada && gprbuild -q -P ricemath_spectral_est.gpr)

step "Ada: gnatformat --check"
(cd ada && gnatformat --check -P ricemath_spectral_est.gpr)

step "Ada: gnatcheck"
GNATCHECK_OUT="$RICEMATH_ADA_BUILD/lib/gnatcheck.out"
rm -f "$GNATCHECK_OUT"
if ! GNATCHECK_LOG=$(cd ada && gnatcheck -q -P ricemath_spectral_est.gpr -rules -from=gnatcheck.rules 2>&1); then
  FINDINGS=""
  if [ -f "$GNATCHECK_OUT" ]; then
    FINDINGS=$(grep -E '\.ad[sb]:[0-9]+:[0-9]+:' "$GNATCHECK_OUT" || true)
  fi
  if [ -n "$FINDINGS" ]; then
    printf '%s\n' "$FINDINGS"
  else
    printf '%s\n' "$GNATCHECK_LOG"
    echo "no finding with file, line and column in: $GNATCHECK_OUT"
  fi
  echo "FAILED: gnatcheck found a rule violation (see the findings above)"
  exit 1
fi

step "Ada: gnatprove level 2 (silver) on the SPARK units"
(cd ada && gnatprove -P ricemath_spectral_est.gpr --level=2 -j2 --warnings=error)

step "Ada: AUnit tests for Float and Long_Float"
(cd ada && gprbuild -q -P tests.gpr)
target/ada/test_main | tee target/ada/test.out
grep -q 'Failed Assertions: 0' target/ada/test.out
grep -q 'Unexpected Errors: 0' target/ada/test.out
test -z "$(find ada \( -name '*.ali' -o -name '*.o' -o -name obj -o -name gnatprove -o -name '*.bexch' \) -print)" || { echo "FAILED: the Ada build left files under ada/"; exit 1; }

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

step "XLL: tools and target"
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_require() { command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1"; exit 1; }; }
for tool in "$XLL_CC" clang-tidy cppcheck wine; do xll_require "$tool"; done
rustup target list --installed 2>/dev/null | grep -qx "$XLL_TARGET" || { echo "MISSING TOOL: rust target $XLL_TARGET"; exit 1; }
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src"
XLL_LIB="target/$XLL_TARGET/release/libricemath_spectral_est_capi.a"
mkdir -p target/xll

step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-spectral-est-capi

step "XLL: cross build with -Werror"
XLL_NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-spectral-est-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | tail -1)
if [ -z "$XLL_NATIVE" ]; then XLL_NATIVE="-lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt"; fi
# shellcheck disable=SC2086
$XLL_CC $XLL_FLAGS -shared -static-libgcc excel-xll/src/xll.c "$XLL_LIB" $XLL_NATIVE -o target/xll/ricemath_spectral_est.xll
# shellcheck disable=SC2086
$XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $XLL_NATIVE -o target/xll/harness.exe
if x86_64-w64-mingw32-objdump -p target/xll/ricemath_spectral_est.xll | grep -qi 'libgcc_s'; then echo "FAILED: the XLL imports libgcc_s"; exit 1; fi

step "XLL: clang-tidy and cppcheck"
XLL_INC=$(echo | "$XLL_CC" -E -Wp,-v -xc - 2>&1 >/dev/null | sed -n 's/^ //p' | grep 'mingw32/include$' | sed 's/^/-isystem /' | tr '\n' ' ')
for f in excel-xll/src/xll.c excel-xll/tests/harness.c; do
  # shellcheck disable=SC2086
  clang-tidy --config-file=excel-xll/.clang-tidy --quiet "$f" -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src $XLL_INC
done
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -D_WIN64 -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c

step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-spectral-est-wasm --example fixture_results > target/xll/fixture_results.tsv
mkdir -p target/xll/tmp target/xll/wine
XLL_RUN="/run/user/$(id -u)"
if [ ! -w "$XLL_RUN" ]; then XLL_RUN=$(mktemp -d "${TMPDIR:-/tmp}/xll-run.XXXXXX"); fi
XDG_RUNTIME_DIR="$XLL_RUN" TMPDIR="$PWD/target/xll/tmp" WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_spectral_est.xll target/xll/fixture_results.tsv tests/fixtures

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'

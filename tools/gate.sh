#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public item is in a spec, each spec names a module (standard-library check)"
python3 -I tools/check_specs.py

step "public functions have Usage, Examples, See also and Result Errors sections"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
elif have node; then
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-arch-geom-capi
mkdir -p target/capi
step "C library: header names equal the exported symbols"
if command -v nm >/dev/null 2>&1; then
  nm -D --defined-only target/release/libricemath_arch_geom_capi.so | awk '{print $NF}' | grep '^rm_archgeom_' | sort > target/capi/exported
  sed -n -E '/^(int32_t |const char \*)/s/^[^(]*(rm_archgeom_[a-z0-9_]+)\(.*/\1/p' capi/include/ricemath_archgeom.h | sort > target/capi/declared
  test -s target/capi/exported
  test -s target/capi/declared
  diff -u target/capi/exported target/capi/declared
else
  echo "SKIPPED: nm is not installed; C library symbol check"
fi
step "C library: header is valid C99 and C++11"
if command -v cc >/dev/null 2>&1 && command -v c++ >/dev/null 2>&1; then
  echo '#include "ricemath_archgeom.h"' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -
  echo '#include "ricemath_archgeom.h"' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c++ -
else
  echo "SKIPPED: cc or c++ is not installed; C library header check"
fi
step "C library: C99 smoke test"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm -o target/capi/smoke
  target/capi/smoke
else
  echo "SKIPPED: cc is not installed; C library smoke test"
fi
step "C library: no_std static library for thumbv7em-none-eabihf"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo rustc --offline --locked $J --release -p ricemath-arch-geom-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
  test -s target/thumbv7em-none-eabihf/release/libricemath_arch_geom_capi.a
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host; C library static check"
fi

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm -o target/capi/example
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_arch_geom_capi -lm -o target/capi/example-shared
  awk '/^<!-- expected output of capi\/examples\/example.c -->$/ { marker = 1; next }
       marker && /^```text$/ { block = 1; next }
       block && /^```$/ { exit }
       block { print }' docs/c-api.md > target/capi/example.expected
  test -s target/capi/example.expected
  target/capi/example > target/capi/example.actual
  diff -u target/capi/example.expected target/capi/example.actual
  LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
  diff -u target/capi/example.expected target/capi/example-shared.actual
else
  echo "SKIPPED: cc is not installed; C library example"
fi

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() { command -v go >/dev/null 2>&1 || { echo "SKIPPED: go is not installed; $*"; return 1; }; }

step "Go: build, vet, standard library only (go/)"
if have_go "build, vet, standard library only (go/)"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod || exit 1
  (cd go && go build ./... && go vet ./...)
fi
step "Go: gofumpt -l and goimports -l print nothing"
if have_go "gofumpt and goimports"; then
  for tool in gofumpt goimports; do
    if have "$tool"; then
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
    fi
  done
fi
step "Go: staticcheck and golangci-lint"
if have_go "staticcheck and golangci-lint"; then
  if have staticcheck; then (cd go && staticcheck ./...); fi
  if have golangci-lint; then (cd go && golangci-lint run ./...); fi
fi
step "Go: tests with the race detector, benchmarks once"
if have_go "tests with the race detector, benchmarks once"; then
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (cd go && CGO_ENABLED=0 go test -count=1 ./... && CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; WebAssembly checks"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; WebAssembly checks"
else
  cargo build --offline --locked $J --release -p ricemath-arch-geom-wasm --target wasm32-unknown-unknown
  mkdir -p target/wasm
  cp target/wasm32-unknown-unknown/release/ricemath_arch_geom_wasm.wasm target/wasm/arch-geom.wasm
  node wasm/tests/check-types.mjs
  cargo run --offline --locked $J --quiet -p ricemath-arch-geom-wasm --example fixture_results > target/wasm/fixture_results.tsv
  node wasm/tests/replay.mjs
fi

step "WebAssembly: example of docs/wasm.md, output as in the document"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; WebAssembly example"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; WebAssembly example"
else
  node wasm/js/example.mjs target/wasm/arch-geom.wasm > target/wasm/example.actual
  awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ { marker = 1; next }
       marker && /^```text$/ { block = 1; next }
       block && /^```$/ { exit }
       block { print }' docs/wasm.md > target/wasm/example.expected
  test -s target/wasm/example.expected
  diff -u target/wasm/example.expected target/wasm/example.actual
fi

step "Python: ruff check and ruff format --check (python/)"
if have ruff; then
  ruff check --config tools/lint/ruff.toml python
  ruff format --config tools/lint/ruff.toml --check python
fi
step "Python: package tests under pytest (ctypes over the C library)"
if python3 -c 'import pytest' 2>/dev/null; then
  mkdir -p target/python
  cargo run --offline --locked $J --quiet -p ricemath-arch-geom-wasm --example fixture_results > target/python/fixture_results.tsv
  PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ARCH_GEOM_LIB="$PWD/target/release/libricemath_arch_geom_capi.so" RICEMATH_ARCH_GEOM_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
else
  echo "SKIPPED: pytest is not installed"
fi

PATH="$PATH:$HOME/perl5/bin"
export PATH
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
mapfile -t PERL_FILES < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)

perl_tests_ready=true
for module in 'FFI::Platypus=2.00' 'Test2::V0'; do
  if ! perl -M"$module" -e1 >/dev/null 2>&1; then
    echo "SKIPPED: $module is not installed; Perl compilation and tests"
    perl_tests_ready=false
  fi
done

step "Perl: perl -c and podchecker (perl/)"
for f in "${PERL_FILES[@]}"; do
  if "$perl_tests_ready"; then
    perl -Iperl/lib -c "$f"
  fi
  if [[ "$f" == *.pm ]]; then
    if ! out=$(podchecker -warnings -warnings "$f" 2>&1); then
      printf '%s\n' "$out"
      exit 1
    fi
    if printf '%s\n' "$out" | grep -Eq '^[[:space:]]*\*\*\* (ERROR|WARNING)'; then
      printf '%s\n' "$out"
      exit 1
    fi
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
python3 - "${PERL_FILES[@]}" <<'PY_PERL_CRITIC'
import pathlib
import re
import sys

policy = r"[A-Za-z_]\w*(?:::[A-Za-z_]\w*)+"
exception = re.compile(r"## no critic \(" + policy + r"(?:\s*,\s*" + policy + r")*\) -- \S")
for name in sys.argv[1:]:
    for number, line in enumerate(pathlib.Path(name).read_text().splitlines(), 1):
        if re.search(r"##\s*no\s+critic\b", line) and not exception.search(line):
            sys.exit(f"{name}:{number}: lint exception needs a named policy and -- reason")
PY_PERL_CRITIC
if have perlcritic; then
  perlcritic --profile perl/.perlcriticrc "${PERL_FILES[@]}"
fi

step "Perl: perltidy -st shows no change"
if have perltidy; then
  for f in "${PERL_FILES[@]}"; do
    perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
  done
fi

step "Perl: tests under prove"
if "$perl_tests_ready"; then
  cargo build --offline --locked $J --release -p ricemath-arch-geom-capi
  mkdir -p target/perl
  cargo run --offline --locked $J --quiet -p ricemath-arch-geom-wasm --example fixture_results > target/perl/fixture_results.tsv
  RICEMATH_ARCH_GEOM_LIB="$PWD/target/release/libricemath_arch_geom_capi.so" RICEMATH_ARCH_GEOM_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
fi

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"; PATH="$JS_TOOLS/node_modules/.bin:$PATH"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  if have node; then node excel/tools/addin.mjs functions-json --check; fi
else
  echo "SKIPPED: excel/tools/addin.mjs does not exist yet"
fi

step "Excel: tsc --strict --noEmit"
if have tsc; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --noEmit --target ES2022 --module NodeNext --moduleResolution NodeNext --strict --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --skipLibCheck --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/src/*.ts excel/tests/*.ts wasm/js/arch-geom.d.ts
  else
    echo "SKIPPED: @types/node is not installed; the Excel tests are not type checked"
  fi
fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
if grep -nE 'eslint-disable' excel/src/*.ts excel/tests/*.ts | grep -vE 'eslint-disable-next-line [@A-Za-z0-9/_-]+ -- \S'; then
  echo "eslint-disable needs a rule and ' -- <reason>' (lines above)"
  exit 1
fi
if have eslint; then
  if [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
    eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
  else
    echo "SKIPPED: typescript-eslint is not installed"
  fi
fi
if have prettier; then prettier --config excel/package.json --check excel; fi

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  if have node; then node excel/tools/addin.mjs check-manifest; fi
else
  echo "SKIPPED: excel/manifest.xml does not exist yet"
fi

step "Excel: custom functions under Node over the wasm module"
if ! have node; then :
elif [ ! -f target/wasm/arch-geom.wasm ]; then
  echo "SKIPPED: target/wasm/arch-geom.wasm is missing; Excel custom function tests"
else
  RICEMATH_ARCH_GEOM_WASM="$PWD/target/wasm/arch-geom.wasm" RICEMATH_ARCH_GEOM_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
fi

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ] && have tsc; then node excel/tools/addin.mjs build target/excel/dist; else echo "SKIPPED: add-in build needs excel/tools/addin.mjs and tsc"; fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_ready() {
  if ! command -v "$XLL_CC" >/dev/null 2>&1; then
    echo "SKIPPED: $XLL_CC is not installed; XLL"; return 1
  fi
  if ! rustup target list --installed | grep -qx "$XLL_TARGET"; then
    echo "SKIPPED: Rust target $XLL_TARGET is not installed; XLL"; return 1
  fi
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Werror -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
if xll_ready; then
  xll_start=$SECONDS
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-arch-geom-capi
  echo "XLL static library: $((SECONDS - xll_start)) seconds"
fi
step "XLL: cross build with -Werror"
if xll_ready; then
  xll_start=$SECONDS
  mkdir -p target/xll
  native_output=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-arch-geom-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
  NATIVE=$(printf '%s\n' "$native_output" | sed -n 's/.*native-static-libs: //p' | tail -1)
  NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  XLL_LIB="target/$XLL_TARGET/release/libricemath_arch_geom_capi.a"
  "$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_archgeom.xll
  "$XLL_CC" $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c excel-xll/tests/replay.c \
    excel-xll/tests/docs.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
  echo "XLL cross build: $((SECONDS - xll_start)) seconds"
fi
step "XLL: clang-tidy and cppcheck"
if xll_ready; then
  xll_start=$SECONDS
  XLL_INCLUDE=$(dirname "$("$XLL_CC" -print-file-name=libkernel32.a)")/../include
  if have clang-tidy; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c -- --target=x86_64-w64-mingw32 -isystem "$XLL_INCLUDE" -std=c11 -Icapi/include -Iexcel-xll/src
  fi
  if have cppcheck; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c
  fi
  echo "XLL analyzers: $((SECONDS - xll_start)) seconds"
fi
step "XLL: UDF harness under wine"
if xll_ready && have wine; then
  xll_start=$SECONDS
  cargo run --offline --locked $J --quiet -p ricemath-arch-geom-wasm --example fixture_results > target/xll/fixture_results.tsv
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_archgeom.xll target/xll/fixture_results.tsv tests/fixtures
  echo "XLL harness: $((SECONDS - xll_start)) seconds"
fi

step "MATLAB: generated wrappers and table"
python3 -I tools/matlab/gen_mex.py --check
if have mh_lint; then mh_lint --brief matlab; fi
if have mh_metric; then mh_metric --ci matlab; fi
step "MATLAB: Octave native fixture replay"
if have octave && have mkoctfile; then
  matlab_start=$SECONDS
  mkdir -p target/matlab
  mkoctfile --mex -std=c99 -Wall -Wextra -Werror -Icapi/include -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_archgeom_mex
  cargo run --offline --locked $J --quiet -p ricemath-arch-geom-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_ARCH_GEOM_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --quiet --eval "addpath('matlab/src', 'matlab/generated', 'matlab/tests', 'target/matlab'); run_tests"
  echo "MATLAB Octave step: $((SECONDS - matlab_start)) seconds"
fi

printf '\nGATE GREEN\n'

#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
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

step() { printf '\n== %s\n' "$*"; }

# Keep the native fixture rows of the first LIMIT function numbers; rewrite the END count.
trim_results() {
  python3 -I -c 'import sys
limit = int(sys.argv[1])
resume = int(sys.argv[2]) if len(sys.argv) > 2 else 1 << 60
rows = [l for l in sys.stdin.read().splitlines() if not l.startswith("END ")]
kept = [l for l in rows if int(l.split("\t")[2]) < limit or int(l.split("\t")[2]) >= resume]
sys.stdout.write("\n".join([*kept, "END %d" % len(kept)]) + "\n")' "$@"
}

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  [[ $'\n'"$installed"$'\n' == *$'\n'"$1"$'\n'* ]] ||
    fail "required Rust target $1 is not installed (rustup target add $1)"
}

# Check prerequisites before any build or validation command.
for tool in c++ cargo cc clang-tidy cppcheck dotnet g++ gcc go gofumpt goimports golangci-lint \
  java javac javadoc mh_lint mh_metric mkoctfile nm node octave perl perlcritic perltidy python3 ruff \
  rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
python3 -c 'import setuptools, wheel' >/dev/null 2>&1 || fail "required Python modules setuptools and wheel are missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"
require_tool gfortran
require_tool fpm
require_tool cobc
cobc --version | head -n 1 | grep -Eq "GnuCOBOL\) ([3-9]|[1-9][0-9])\." || fail "required tool cobc must be GnuCOBOL 3 or later"

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
node --input-type=module <<'JS_WORKFLOW'
import { existsSync, readdirSync, readFileSync } from "node:fs";
const folder = ".github/workflows";
const pinned = /^\s*(?:-\s*)?uses:\s+[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)*@[a-fA-F0-9]{40} +# +\S.*$/;
for (const file of existsSync(folder) ? readdirSync(folder).filter((name) => name.endsWith(".yml")) : []) {
  const lines = readFileSync(`${folder}/${file}`, "utf8").split(/\r?\n/);
  for (const [index, line] of lines.entries()) {
    if (/^\s*(?:-\s*)?uses:/.test(line) && !pinned.test(line)) {
      console.error(`gate: ERROR: ${folder}/${file}:${index + 1}: workflow action must use a full commit hash and # TAG`);
      process.exitCode = 1;
    }
  }
}
JS_WORKFLOW

step "workflow files name no retired macOS runner"
python3 -I tools/check_runners.py --self-test
python3 -I tools/check_runners.py

step "wheels.yml publishes on py-v* tags only, with PyPI trusted publishing"
python3 -I tools/check_wheels_publish.py --self-test
python3 -I tools/check_wheels_publish.py

step "source-package workflows use the licence-safe builder"
python3 -I tools/check_sdist_workflow.py --self-test
python3 -I tools/check_sdist_workflow.py

step "npm.yml publishes on npm-v* tags only, from environment npm; a manual run is a dry run"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "every workflow action is pinned to a 40-character sha, no retired publish pin"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "NOTICE lists the licence texts of the compiled crates; the copies match in every package"
python3 -I tools/third_party_notices.py --check
for file in wasm/build-npm.sh .github/workflows/c-release.yml .github/workflows/wheels.yml; do
  grep -q 'NOTICE' "$file" || fail "$file must copy NOTICE into its package"
done
grep -q '"NOTICE"' wasm/js/package.json || fail "wasm/js/package.json must list NOTICE in files"

step "Python package version equals the crate version"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py
python3 -I tools/check_version.py --self-test
python3 -I tools/check_version.py

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY_RELEASE'
import json
import pathlib
import re
import sys


def check_release():
    """Validate the seed's scalar CFF fields without a YAML dependency."""
    citation = pathlib.Path("CITATION.cff").read_text(encoding="utf-8")
    zenodo = json.loads(pathlib.Path(".zenodo.json").read_text(encoding="utf-8"))
    fields = {}
    for line in citation.splitlines():
        match = re.match(r"^(\s*)([\w-]+):\s*(.*?)\s*$", line)
        if not match:
            continue
        indent, key, value = match.groups()
        if key in {"orcid", "doi", "date-released"} and value != '""':
            raise ValueError(f"CITATION.cff {key} must be absent or an empty string")
        if not indent and key in {"cff-version", "title", "license"}:
            if key in fields:
                raise ValueError(f"duplicate CITATION.cff {key}")
            fields[key] = json.loads(value) if value.startswith('"') else value
    if fields.get("cff-version") != "1.2.0":
        raise ValueError("CITATION.cff cff-version must be 1.2.0")
    if not fields.get("title") or zenodo.get("title") != fields["title"]:
        raise ValueError("release titles must be present and equal")
    if any(value != "MIT OR Apache-2.0" for value in
           (fields.get("license"), zenodo.get("license"))):
        raise ValueError("release licenses must be MIT OR Apache-2.0")
    if any(zenodo.get(key) != "" for key in ("doi", "publication_date")):
        raise ValueError("Zenodo doi and publication_date must be empty strings")
    creators = zenodo.get("creators")
    if not isinstance(creators, list) or not creators:
        raise ValueError("Zenodo creators must be a nonempty list")
    if any(not isinstance(creator, dict) or creator.get("orcid") != ""
           for creator in creators):
        raise ValueError("each Zenodo creator orcid must be an empty string")


try:
    check_release()
except (OSError, ValueError, TypeError, AttributeError) as error:
    sys.exit(f"gate: ERROR: release files: {error}")
PY_RELEASE

step "crates.io package: file list and size"
python3 -I - <<'PY_PACKAGE'
import os
import pathlib
import subprocess
import sys
import tarfile
import tempfile

FILES = ("Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
         "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff")
FOLDERS = ("src/", "tests/", "examples/")
# Extra paths of the Cargo.toml include list that tests read; a name ending in / is a folder.
EXTRA = ()
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def allowed(path):
    """Return True when the packed path is a crate or release file."""
    if path in FILES or path in EXTRA or path.startswith(FOLDERS):
        return True
    return any(extra.endswith("/") and path.startswith(extra) for extra in EXTRA)


def check_package():
    """Check the file list of cargo package and the size of its gzip tar archive."""
    run = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                         capture_output=True, text=True, check=False)
    if run.returncode:
        raise ValueError(f"cargo package --list failed with exit {run.returncode}: "
                         f"{run.stderr.strip()}")
    paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
    for path in paths:
        if not allowed(path):
            raise ValueError(f"path {path} is not allowed in the crate")
    for path in REQUIRED:
        if path not in paths:
            raise ValueError(f"required path {path} is not in the crate")
    handle, archive = tempfile.mkstemp(suffix=".tar.gz")
    os.close(handle)
    try:
        with tarfile.open(archive, "w:gz") as tar:
            for path in paths:
                if pathlib.Path(path).is_file():
                    tar.add(path)
        size = os.path.getsize(archive)
    finally:
        os.unlink(archive)
    if size > LIMIT:
        raise ValueError(f"archive is {size} bytes, more than {LIMIT}")
    print(f"crates.io package: {len(paths)} files, archive {size} bytes")


try:
    check_package()
except (OSError, ValueError) as error:
    sys.exit(f"gate: ERROR: crates.io package: {error}")
PY_PACKAGE

step "crates.io package: tests run from the unpacked package with no python3, node or git"
python3 -I - <<'PY_UNPACKED'
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

ROOT = pathlib.Path.cwd()
TOOLS = ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar")
STUBS = ("python3", "node", "git")


def package_crate():
    """Run cargo package and return the one .crate file; build it from the file list when cargo cannot resolve."""
    for old in (ROOT / "target" / "package").glob("ricemath-arch-geom-*.crate"):
        old.unlink()
    run = subprocess.run(["cargo", "package", "--no-verify", "--allow-dirty", "--offline"],
                         capture_output=True, text=True, check=False)
    crates = sorted((ROOT / "target" / "package").glob("ricemath-arch-geom-*.crate"))
    if run.returncode == 0:
        if len(crates) != 1:
            raise ValueError(f"expected exactly one .crate file, found {len(crates)}")
        return crates[0], False
    # The shared number crate is not on the registry yet: pack the file list of cargo package --list.
    listing = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                             capture_output=True, text=True, check=False)
    if listing.returncode:
        raise ValueError(f"cargo package failed: {run.stderr.strip()}")
    version = re.search(r'^version\s*=\s*"([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.M).group(1)
    crate = pathlib.Path(tempfile.mkdtemp(prefix="pkgcrate.", dir=work)) / f"ricemath-arch-geom-{version}.crate"
    with tarfile.open(crate, "w:gz") as tar:
        for line in listing.stdout.split():
            if (ROOT / line).is_file() and not line.endswith(".orig"):
                tar.add(ROOT / line, f"ricemath-arch-geom-{version}/{line}")
    return crate, True


def make_path(folder):
    """Make a bin folder with links to the build tools and stubs that end with 127."""
    folder.mkdir()
    for name in TOOLS:
        found = shutil.which(name)
        if found:
            (folder / name).symlink_to(found)
    for name in STUBS:
        stub = folder / name
        stub.write_text(f"#!/bin/sh\necho '{name}: not available in the package test' >&2\nexit 127\n")
        stub.chmod(0o755)


work = pathlib.Path(tempfile.mkdtemp(prefix="pkgtest."))
try:
    crate, _built = package_crate()
    unpacked = work / "unpacked"
    unpacked.mkdir()
    with tarfile.open(crate) as tar:
        tar.extractall(unpacked, filter="data")
    for item in unpacked.rglob("*"):
        os.utime(item)  # new mtimes: cargo must not reuse a test program of an earlier folder
    (package_dir,) = [p for p in unpacked.iterdir() if p.name.startswith("ricemath-arch-geom-")]
    manifest = package_dir / "Cargo.toml"
    text = manifest.read_text()
    if _built:
        # Cargo writes the manifest of a real package without the members of the workspace.
        manifest.write_text(re.sub(r'^members = .*$', 'members = []', text, flags=re.M))
    text = manifest.read_text()
    vendored = str(ROOT / "vendor/generated/num-core")
    if "[patch.crates-io]" in text:
        manifest.write_text(text.replace('path = "vendor/generated/num-core"', f'path = "{vendored}"'))
    else:
        # Offline: use the checked copy of the number crate until it is published.
        with manifest.open("a") as handle:
            handle.write(f'\n[patch.crates-io]\nricemath-core = {{ path = "{vendored}" }}\n')
    make_path(work / "bin")
    env = dict(os.environ, PATH=str(work / "bin"), CARGO_TARGET_DIR=str(ROOT / "target" / "package-test"))
    for name in ("HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN"):
        if name in os.environ:
            env[name] = os.environ[name]
    run = subprocess.run([shutil.which("cargo", path=os.environ["PATH"]), "test", "--offline"],
                         cwd=package_dir, env=env, capture_output=True, text=True, check=False)
    if run.returncode:
        sys.stdout.write(run.stdout[-20000:])
        sys.stderr.write(run.stderr[-20000:])
        raise ValueError(f"cargo test in the unpacked package ended with exit {run.returncode}")
    counts = [int(n) for n in re.findall(r"test result: ok\. (\d+) passed", run.stdout)]
    print(f"unpacked package: {sum(counts)} tests passed in {len(counts)} test programs")
    if sum(counts) == 0:
        raise ValueError("no test ran in the unpacked package")
except (OSError, ValueError, tarfile.TarError) as error:
    sys.exit(f"gate: ERROR: unpacked package: {error}")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY_UNPACKED

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public item is in a spec, each spec names a module (standard-library check)"
python3 -I tools/check_specs.py

step "sources and methods of the public functions (standard-library check)"
python3 -I tools/bibliography.py --check

step "public functions have Usage, Examples, See also and Result Errors sections"
python3 -I tools/lint/check_fn_docs.py

step "checked copy of ricemath-core"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo check with the minimum Rust version (rust-version in Cargo.toml)"
MSRV="$(sed -n 's/^rust-version *= *"\([0-9.]*\)".*/\1/p' Cargo.toml | head -1)"
case "$MSRV" in
  *.*.*) MSRV_TC="$MSRV" ;;
  *) MSRV_TC="$MSRV.0" ;;
esac
if [ -z "$MSRV" ]; then
  fail "rust-version is not stated in Cargo.toml"
elif RUSTUP_TOOLCHAIN="$MSRV_TC" rustc --version >/dev/null 2>&1; then
  RUSTUP_TOOLCHAIN="$MSRV_TC" CARGO_TARGET_DIR=target/msrv cargo check --offline --locked --release --workspace --lib
elif [ "${CI:-}" = true ]; then
  fail "Rust $MSRV_TC is not installed and CI=true: the minimum-version check cannot be skipped"
else
  echo "NOT RUN: Rust $MSRV_TC is not installed; the minimum-version check was skipped"
fi

step "cargo test"
cargo test --offline --locked $J --workspace

step "cargo clippy and cargo test with --features simd"
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --features simd

step "batch benchmark document and README checks"
cargo test --offline --locked $J --bench batch
cargo test --offline --locked $J --bench batch --features simd

step "ARM64 NEON: clippy and batch tests"
if command -v qemu-aarch64 >/dev/null 2>&1 &&
   command -v aarch64-linux-gnu-gcc >/dev/null 2>&1 &&
   [[ $'\n'"$(rustup target list --installed)"$'\n' == *$'\n'aarch64-unknown-linux-gnu$'\n'* ]]; then
  cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --all-targets --features simd -- -D warnings
  cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --all-targets --no-default-features --features simd -- -D warnings
  ARM64_LIBC=$(aarch64-linux-gnu-gcc -print-file-name=libc.so.6)
  ARM64_PREFIX=$(dirname "$(dirname "$ARM64_LIBC")")
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L $ARM64_PREFIX" \
    cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch -- --test-threads=1
else
  echo "SKIPPED: ARM64 NEON (requires aarch64 Rust target, qemu-aarch64 and aarch64-linux-gnu-gcc)"
fi

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
python3 -I tools/gen_keep.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-arch-geom-capi
mkdir -p target/capi
step "C library: header names equal the exported symbols"
nm -D --defined-only target/release/libricemath_arch_geom_capi.so | awk '{print $NF}' | grep '^rm_archgeom_' | sort > target/capi/exported
sed -n -E '/^(int32_t |const char \*)/s/^[^(]*(rm_archgeom_[a-z0-9_]+)\(.*/\1/p' capi/include/ricemath_archgeom.h | sort > target/capi/declared
test -s target/capi/exported
test -s target/capi/declared
diff -u target/capi/exported target/capi/declared
step "C library: header is valid C99 and C++11"
echo '#include "ricemath_archgeom.h"' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -
echo '#include "ricemath_archgeom.h"' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c++ -
step "C library: uncertainty header, exports and C99 test"
python3 -I tools/gen_capi_uncertain.py --check
python3 -I tools/check_uncertain_scope.py
python3 -I tools/check_ada_uncertain_coverage.py
python3 -I tools/gen_xll_uncertain.py --check
nm -D --defined-only target/release/libricemath_arch_geom_capi.so | awk '{print $NF}' | grep '^rm_arch_geom_' | sort > target/capi/exported-uncertain
sed -n -E '/^(int32_t |const char \*)/s/^[^(]*(rm_arch_geom_[a-z0-9_]+)\(.*/\1/p' capi/include/ricemath_arch_geom_uncertain.h | sort > target/capi/declared-uncertain
test -s target/capi/exported-uncertain
diff -u target/capi/exported-uncertain target/capi/declared-uncertain
printf '#include "ricemath_arch_geom_uncertain.h"\n#include "other_measured.h"\n' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -I capi/tests -x c -
printf '#include "other_measured.h"\n#include "ricemath_arch_geom_uncertain.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -I capi/tests -x c++ -
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -I capi/tests capi/tests/uncertain.c target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm -o target/capi/uncertain
target/capi/uncertain tests/data/uncertain_reference.tsv
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -I capi/tests capi/tests/uncertain_measured.c target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm -o target/capi/uncertain_measured
target/capi/uncertain_measured tests/data/uncertain_reference.tsv
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
step "C library: C99 smoke test against the shared library"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c -L target/release -lricemath_arch_geom_capi -lm -o target/capi/smoke-shared
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" target/capi/smoke-shared
step "Basics: the parts list and the pkg-config file of the C library"
SBOM_DIR=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-arch-geom-capi "$SBOM_DIR/capi.cdx.json"
test -s "$SBOM_DIR/capi.cdx.json"
mkdir -p "$SBOM_DIR/pkg/include" "$SBOM_DIR/pkg/lib"
cp capi/include/*.h "$SBOM_DIR/pkg/include/"
cp target/release/libricemath_arch_geom_capi.so target/release/libricemath_arch_geom_capi.a "$SBOM_DIR/pkg/lib/"
python3 -I tools/c_pkg_config.py "$SBOM_DIR/pkg" ricemath_arch_geom_capi
PKG_CONFIG_PATH="$SBOM_DIR/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_arch_geom_capi
# shellcheck disable=SC2046
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c $(PKG_CONFIG_PATH="$SBOM_DIR/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_arch_geom_capi) -Wl,-rpath,"$SBOM_DIR/pkg/lib" -o "$SBOM_DIR/example"
"$SBOM_DIR/example" > /dev/null
step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-arch-geom-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_arch_geom_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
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

step "C library: measured example of docs/c-api.md, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example_measured.c target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm -o target/capi/example_measured
awk '/^<!-- expected output of capi\/examples\/example_measured.c -->$/ { marker = 1; next }
     marker && /^```text$/ { block = 1; next }
     block && /^```$/ { exit }
     block { print }' docs/c-api.md > target/capi/example_measured.expected
test -s target/capi/example_measured.expected
target/capi/example_measured > target/capi/example_measured.actual
diff -u target/capi/example_measured.expected target/capi/example_measured.actual

step "Fortran: the binding is generated from the C header (fortran/)"
python3 -I fortran/gen_fortran.py --check
python3 -I fortran/gen_measured.py --check
step "Fortran: fpm tests with warnings as errors, fixture replay"
mkdir -p target/fortran
cp -R fortran/. target/fortran/
cargo run --offline --locked $J --quiet -p ricemath-arch-geom-wasm --example fixture_results > target/fortran/fixture_results.tsv
FORTRAN_FLAGS="-std=f2018 -Wall -Wextra -Werror"
(
  root="$PWD"
  cd target/fortran
  LD_LIBRARY_PATH="$root/target/release" RICEMATH_ARCH_GEOM_RESULTS="$PWD/fixture_results.tsv" \
    RICEMATH_ARCH_GEOM_REFERENCE="$root/tests/data/uncertain_reference.tsv" fpm test --flag "$FORTRAN_FLAGS" --link-flag "-L$root/target/release"
)
step "Fortran: example of fortran/README.md, output as in the document"
gfortran $FORTRAN_FLAGS -J target/fortran fortran/src/ricemath_archgeom.f90 fortran/example/rafter.f90 -L target/release -lricemath_arch_geom_capi -o target/fortran/rafter
awk '/^<!-- expected output of fortran\/example\/rafter.f90 -->$/ { marker = 1; next }
     marker && /^```text$/ { block = 1; next }
     block && /^```$/ { exit }
     block { print }' fortran/README.md > target/fortran/rafter.expected
test -s target/fortran/rafter.expected
LD_LIBRARY_PATH="$PWD/target/release" target/fortran/rafter > target/fortran/rafter.actual
diff -u target/fortran/rafter.expected target/fortran/rafter.actual

step "COBOL: the copybooks and the replay test are generated from the C header (cobol/)"
python3 -I cobol/gen_cobol.py --check
python3 -I cobol/gen_measured.py --check
step "COBOL: build every test with warnings on, run it against the C library"
mkdir -p target/cobol
cc -std=c99 -Icapi/include -c cobol/generated/float_calls.c -o target/cobol/float_calls.o
cobc -x -free -Wall -I cobol/copy cobol/test/replay.cob target/cobol/float_calls.o target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm -o target/cobol/replay
cobc -x -free -Wall -I cobol/copy cobol/test/measured.cob target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm -o target/cobol/measured_test
cobc -x -free -Wall -I cobol/copy cobol/test/measured_reference.cob target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm -o target/cobol/measured_reference
mkdir -p target/wasm
cargo run --offline --locked $J --quiet -p ricemath-arch-geom-wasm --example fixture_results > target/wasm/fixture_results.tsv
target/cobol/replay target/wasm/fixture_results.tsv
target/cobol/measured_test
target/cobol/measured_reference | grep -q "reference rows ok: 11"
target/cobol/measured_test | grep -q "measured checks ok"
step "COBOL: example of cobol/README.md, output as in the document"
cobc -x -free -Wall -I cobol/copy cobol/examples/rafter.cob target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm -o target/cobol/rafter
awk '/^<!-- expected output of cobol\/examples\/rafter.cob -->$/ { marker = 1; next }
     marker && /^```text$/ { block = 1; next }
     block && /^```$/ { exit }
     block { print }' cobol/README.md > target/cobol/rafter.expected
test -s target/cobol/rafter.expected
target/cobol/rafter > target/cobol/rafter.actual
diff -u target/cobol/rafter.expected target/cobol/rafter.actual

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath RICEMATH_REPO_TESTS=1

# A sandboxed runner can have a home cache that golangci-lint cannot create; keep its cache in target/.
export GOLANGCI_LINT_CACHE="${GOLANGCI_LINT_CACHE:-$PWD/target/golangci-lint}"

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || exit 1
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for f in go/testdata/fixtures/*; do
  cmp "$f" "tests/fixtures/$(basename "$f")" || { echo "fixture copy differs: $f and tests/fixtures/$(basename "$f")"; exit 1; }
done
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi --allow-serial-runners ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
# Validate the current checkout, including changes that are not committed yet.
tar -cf - go | tar -xf - -C "$tmp"
(
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/arch-geom
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$tmp"

export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr:/usr/local/share/gpr:$HOME/.local/share/gpr"
ADA_OBJ="$PWD/target/ada"
export RICEMATH_ADA_OBJ="$ADA_OBJ"
ada_before=$(git status --porcelain --ignored=no -- ada)
step "Ada: build with warnings as errors (ada/)"
command -v gprbuild >/dev/null 2>&1 || fail "Ada AUnit tests need gprbuild, which is missing"
(cd ada && gprbuild -q -P ricemath_arch_geom.gpr -p)
gprbuild -q -j2 -P ada/ricemath_arch_geom_tests.gpr -p run_expansion_tests.adb
"$ADA_OBJ/tests/run_expansion_tests"
step "Ada: gnatformat --check"
if command -v gnatformat >/dev/null 2>&1; then
  (cd ada && gnatformat --check -P ricemath_arch_geom.gpr)
else
  echo "SKIPPED: gnatformat"
fi
step "Ada: gnatcheck"
[ -d "$HOME/.local/opt/gnatcheck/gate-bin" ] && PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
if command -v gnatcheck >/dev/null 2>&1; then
  # gnatcheck -q prints nothing on a finding; its report is gnatcheck.out in the object folder.
  gnat_out="$ADA_OBJ/gnatcheck.out"
  rm -f "$gnat_out"
  if ! (cd ada && gnatcheck -q -P ricemath_arch_geom.gpr -rules -from=gnatcheck.rules); then
    echo "gnatcheck found rule violations; report: $gnat_out"
    if [ -f "$gnat_out" ] && grep -E '^[^[:space:]]+:[0-9]+:[0-9]+:' "$gnat_out"; then
      grep -E '^[^[:space:]]+:[0-9]+:[0-9]+:' "$gnat_out"
    else
      echo "no finding with file, line and column in $gnat_out; gnatcheck output follows:"
      if [ -f "$gnat_out" ]; then cat "$gnat_out"; else echo "(no file at $gnat_out)"; fi
    fi
    exit 1
  fi
else
  echo "SKIPPED: gnatcheck"
fi
step "Ada: gnatprove level 2, silver, on the SPARK units"
if command -v gnatprove >/dev/null 2>&1; then
  (cd ada && gnatprove -P ricemath_arch_geom.gpr --level=2 --mode=silver --warnings=continue -j2)
else
  echo "SKIPPED: gnatprove"
fi
step "Ada: AUnit tests, Float and Long_Float"
command -v gprbuild >/dev/null 2>&1 || fail "Ada AUnit tests need gprbuild, which is missing"
gprls -q -P aunit >/dev/null 2>&1 || fail "Ada AUnit tests need AUnit (aunit.gpr), which is missing"
rm -rf "$ADA_OBJ/tests"
gprbuild -q -P ada/ricemath_arch_geom_tests.gpr -p -f run_tests.adb
ada_test_out="$ADA_OBJ/aunit.out"
ada_test_status=0
"$ADA_OBJ/tests/run_tests" > "$ada_test_out" 2>&1 || ada_test_status=$?
cat "$ada_test_out"
test "$ada_test_status" -eq 0 || fail "the Ada AUnit tests failed (exit $ada_test_status)"
grep -Eq 'Total Tests Run: *[1-9]' "$ada_test_out" || fail "the Ada AUnit output has no count of tests run"
step "Ada: the build left no file under ada/"
test "$(git status --porcelain --ignored=no -- ada)" = "$ada_before" || fail "the Ada steps changed files under ada/"

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release -p ricemath-arch-geom-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_arch_geom_wasm.wasm target/wasm/arch-geom.wasm
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-arch-geom-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs
node wasm/tests/polygon.mjs
node --test wasm/tests/readme.mjs
node --test wasm/tests/uncertain.mjs target/wasm/arch-geom.wasm

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/arch-geom.wasm > target/wasm/example.actual
awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ { marker = 1; next }
     marker && /^```text$/ { block = 1; next }
     block && /^```$/ { exit }
     block { print }' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
step "Python: pyo3 module pyrmatharchgeom._native_pyo3 (python/pyo3, outside the root workspace)"
cargo metadata --offline --locked --no-deps --format-version 1 |
  python3 -I -c 'import json, sys; m = json.load(sys.stdin)["workspace_members"]; sys.exit("python/pyo3 is a workspace member" if any("python/pyo3" in x for x in m) else 0)'
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
cargo build --offline --locked $J --manifest-path python/pyo3/Cargo.toml
export RICEMATH_ARCH_GEOM_PYO3="$PWD/python/pyo3/target/debug/lib_native_pyo3.so"
test -s "$RICEMATH_ARCH_GEOM_PYO3"
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-arch-geom-wasm --example fixture_results | trim_results 41 45 > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ARCH_GEOM_LIB="$PWD/target/release/libricemath_arch_geom_capi.so" RICEMATH_ARCH_GEOM_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: maturin wheel (pyo3 module and ctypes layer), install and replay"
command -v maturin >/dev/null 2>&1 || fail "required tool maturin is missing (pip install --user maturin)"
WHEEL_DIR="$PWD/target/wheels"
mkdir -p "$WHEEL_DIR" python/pyrmatharchgeom/_lib
find "$WHEEL_DIR" -maxdepth 1 -name 'pyrmatharchgeom-*.whl' -delete
cp target/release/libricemath_arch_geom_capi.so python/pyrmatharchgeom/_lib/
(cd python && CARGO_BUILD_JOBS=2 nice -n 10 maturin build --quiet --release --locked --offline --out "$WHEEL_DIR")
mapfile -t WHEELS < <(find "$WHEEL_DIR" -maxdepth 1 -name 'pyrmatharchgeom-0.1.2-cp311-abi3-*.whl')
test "${#WHEELS[@]}" -eq 1 || fail "expected exactly one abi3 wheel pyrmatharchgeom-0.1.2-cp311-abi3-<platform>.whl"
test "$(find "$WHEEL_DIR" -maxdepth 1 -name 'pyrmatharchgeom-*.whl' | wc -l)" -eq 1 || fail "unexpected extra pyrmatharchgeom wheel"
python3 -m venv --clear --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install -q --no-deps --no-index --force-reinstall "${WHEELS[0]}"
(
  unset RICEMATH_ARCH_GEOM_LIB RICEMATH_ARCH_GEOM_PYO3 PYTHONPATH
  cd target/wheel-venv
  PKG=$(bin/python -I -c 'import pyrmatharchgeom; print(pyrmatharchgeom.__file__)')
  case "$PKG" in "$PWD"/*) ;; *) fail "pyrmatharchgeom was not imported from the wheel: $PKG" ;; esac
  NATIVE=$(bin/python -I -c 'import pyrmatharchgeom; print(pyrmatharchgeom.NATIVE_PYO3.__name__)')
  test "$NATIVE" = "pyrmatharchgeom._native_pyo3" || fail "the wheel does not use pyrmatharchgeom._native_pyo3"
  PYTHONDONTWRITEBYTECODE=1 RICEMATH_ARCH_GEOM_WHEEL="${WHEELS[0]}" \
    RICEMATH_ARCH_GEOM_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
    bin/python -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir=. \
    "$OLDPWD/python/tests/test_replay.py" "$OLDPWD/python/tests/test_pyo3_wheel.py"
)

step "Python: source package holds the Rust sources, no built library, installs and replays"
SDIST_DIR="$PWD/target/sdist"
mkdir -p "$SDIST_DIR"
find "$SDIST_DIR" -maxdepth 1 -name 'pyrmatharchgeom-*.tar.gz' -delete
cp LICENSE-APACHE LICENSE-MIT NOTICE python/
CARGO_BUILD_JOBS=2 nice -n 10 bash tools/python/build_sdist.sh "$SDIST_DIR" >/dev/null
for file in LICENSE-APACHE LICENSE-MIT NOTICE; do
  cmp -s "$file" "python/$file" || fail "source-package builder did not restore python/$file"
done
python3 -I - "$SDIST_DIR" <<'PY_SDIST'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("pyrmatharchgeom-*.tar.gz"))
assert len(archives) == 1, f"expected one source package, found {archives}"
with tarfile.open(archives[0]) as archive:
    names = [name.partition("/")[2] for name in archive.getnames()]
required = [
    "Cargo.toml", "Cargo.lock", "src/lib.rs", "capi/Cargo.toml", "capi/src/lib.rs",
    "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "python/pyo3/src/lib.rs",
    "python/pyo3/src/keep.rs", "LICENSE-APACHE", "LICENSE-MIT", "NOTICE",
]
missing = [name for name in required if name not in names]
assert not missing, f"the source package lacks {missing}"
for name in ("LICENSE-APACHE", "LICENSE-MIT", "NOTICE"):
    count = names.count(name)
    assert count == 1, f"the source package contains {name} {count} times at its root"
built = [name for name in names if name.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
assert not built, f"the source package holds built files {built}"
assert not any(name.startswith("pyrmatharchgeom/_lib") for name in names), "the source package holds _lib/"
print(f"source package {archives[0].name}: {len(names)} files, no built library")
PY_SDIST
bash tools/python/sdist_install_check.sh "$SDIST_DIR" "$PWD/target/python/fixture_results.tsv"
cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --no-default-features --features free-threaded

mapfile -t PERL_FILES < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)


step "Perl: perl -c and podchecker (perl/)"
for f in "${PERL_FILES[@]}"; do
  perl -Iperl/lib -c "$f"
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
perlcritic --profile perl/.perlcriticrc "${PERL_FILES[@]}"

step "Perl: perltidy -st shows no change"
for f in "${PERL_FILES[@]}"; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-arch-geom-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-arch-geom-wasm --example fixture_results | trim_results 41 > target/perl/fixture_results.tsv
RICEMATH_ARCH_GEOM_LIB="$PWD/target/release/libricemath_arch_geom_capi.so" RICEMATH_ARCH_GEOM_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t


step "Perl: standalone CPAN tarball outside the repository"
python3 - <<'PY_PERL_STANDALONE'
import os
import pathlib
import shutil
import subprocess
import tarfile
import tempfile

root = pathlib.Path.cwd()
release = root / "target" / "release"
names = ("libricemath_arch_geom_capi.so", "libricemath_arch_geom_capi.dylib",
         "ricemath_arch_geom_capi.dll", "libricemath_arch_geom_capi.dll")
library = next((release / name for name in names if (release / name).is_file()), None)
if library is None:
    raise SystemExit("standalone Perl check requires the native C library")
env = {key: value for key, value in os.environ.items()
       if not (key.startswith("RICEMATH_") and key.endswith("_RESULTS"))}
env["RICEMATH_ARCH_GEOM_LIB"] = str(library)
with tempfile.TemporaryDirectory(prefix="archgeom-cpan-build-") as build_dir, \
     tempfile.TemporaryDirectory(prefix="archgeom-cpan-test-") as test_dir:
    source = pathlib.Path(build_dir) / "perl"
    shutil.copytree(root / "perl", source)
    for command in (["perl", "Makefile.PL"], ["make", "-j", "2", "distcheck"],
                    ["make", "-j", "2", "dist"]):
        subprocess.run(command, cwd=source, env=env, check=True, timeout=60)
    archive = source / "Math-RiceMath-ArchGeom-v0.1.2.tar.gz"
    with tarfile.open(archive) as distribution:
        distribution.extractall(test_dir, filter="data")
    unpacked = pathlib.Path(test_dir) / "Math-RiceMath-ArchGeom-v0.1.2"
    for command in (["perl", "Makefile.PL"], ["make", "-j", "2", "test"]):
        subprocess.run(command, cwd=unpacked, env=env, check=True, timeout=60)
PY_PERL_STANDALONE


step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: excel/tools/addin.mjs does not exist yet"
fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
  tsc --noEmit --target ES2022 --module NodeNext --moduleResolution NodeNext --strict --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --skipLibCheck --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/src/*.ts excel/tests/*.ts wasm/js/arch-geom.d.ts
else
  fail "required JavaScript package @types/node is not installed"
fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
require_tool eslint
require_tool prettier
if grep -nE 'eslint-disable' excel/src/*.ts excel/tests/*.ts | grep -vE 'eslint-disable-next-line [@A-Za-z0-9/_-]+ -- \S'; then
  echo "eslint-disable needs a rule and ' -- <reason>' (lines above)"
  exit 1
fi
if [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
else
  fail "required JavaScript package typescript-eslint is not installed"
fi
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: excel/manifest.xml does not exist yet"
fi

step "Excel: custom functions under Node over the wasm module"
RICEMATH_ARCH_GEOM_WASM="$PWD/target/wasm/arch-geom.wasm" RICEMATH_ARCH_GEOM_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test tests/stair_fixture_isolation.mjs
RICEMATH_ARCH_GEOM_WASM="$PWD/target/wasm/arch-geom.wasm" RICEMATH_ARCH_GEOM_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then node excel/tools/addin.mjs build target/excel/dist; else echo "SKIPPED: excel/tools/addin.mjs does not exist yet"; fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Werror -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
xll_start=$SECONDS
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-arch-geom-capi
echo "XLL static library: $((SECONDS - xll_start)) seconds"
step "XLL: cross build with -Werror"
xll_start=$SECONDS
mkdir -p target/xll
native_output=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-arch-geom-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
NATIVE=$(printf '%s\n' "$native_output" | sed -n 's/.*native-static-libs: //p' | tail -1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_arch_geom_capi.a"
"$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_archgeom.xll
"$XLL_CC" $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c excel-xll/tests/replay.c \
  excel-xll/tests/docs.c excel-xll/tests/uncertain.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
echo "XLL cross build: $((SECONDS - xll_start)) seconds"
step "XLL: clang-tidy and cppcheck"
xll_start=$SECONDS
XLL_INCLUDE=$(dirname "$("$XLL_CC" -print-file-name=libkernel32.a)")/../include
# Keep Clang's standard headers ahead of the target's system headers.
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/uncertain.c -- --target=x86_64-w64-mingw32 -idirafter "$XLL_INCLUDE" -std=c11 -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/uncertain.c
echo "XLL analyzers: $((SECONDS - xll_start)) seconds"
step "XLL: UDF harness under wine"
xll_start=$SECONDS
cargo run --offline --locked $J --quiet -p ricemath-arch-geom-wasm --example fixture_results | trim_results 41 > target/xll/fixture_results.tsv
# The XLL returns all_ok after the individual stair/ramp flags; the native
# numbered-call interface returns only the individual flags. Retain every row
# and append their conjunction for successful f64 check results.
node --input-type=module - target/xll/fixture_results.tsv <<'JS_XLL_RESULTS'
import { readFileSync, writeFileSync } from "node:fs";
const path = process.argv[2];
const zero = "0000000000000000";
const one = "3ff0000000000000";
const result = readFileSync(path, "utf8").split("\n").map((line) => {
  const fields = line.split("\t");
  if (fields[0] !== "R" || fields[1] !== "f64" || fields[6] !== "0" ||
      (fields[2] !== "15" && fields[2] !== "17")) return line;
  const flags = fields[5].split(",");
  if (flags.length !== (fields[2] === "15" ? 3 : 2) ||
      flags.some((flag) => flag !== zero && flag !== one)) {
    throw new Error("unexpected native stair/ramp check result shape");
  }
  fields[5] += `,${flags.every((flag) => flag === one) ? one : zero}`;
  return fields.join("\t");
}).join("\n");
writeFileSync(path, result);
JS_XLL_RESULTS
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_archgeom.xll target/xll/fixture_results.tsv tests/fixtures
echo "XLL harness: $((SECONDS - xll_start)) seconds"

step "Java: release 22, all compiler warnings are errors"
mkdir -p target/java/classes target/java/javadoc
javac --release 22 -Xlint:all -Werror -d target/java/classes \
  java/src/main/java/com/ricemath/archgeom/*.java \
  java/src/test/java/com/ricemath/archgeom/*.java
step "Java: header coverage, fixture replay, errors and four threads"
for test in CoverageTest ReplayTest ErrorTest ThreadTest LoaderTest PolygonToolsTest UncertainTest PropagateTest PlainCompatTest; do
  java --enable-native-access=ALL-UNNAMED \
    -Dricemath.arch-geom.lib="$PWD/target/release/libricemath_arch_geom_capi.so" \
    -cp target/java/classes "com.ricemath.archgeom.$test"
done
step "Java: jar for this platform, replay from the jar with no library property and no library path"
java_arch=$(uname -m)
case "$java_arch" in aarch64|arm64) java_arch=aarch64 ;; *) java_arch=x86_64 ;; esac
java_platform="linux-$java_arch"
mkdir -p "target/java/jar/native/$java_platform" target/java/jar-tests
cp target/release/libricemath_arch_geom_capi.so "target/java/jar/native/$java_platform/"
jar --create --file target/java/ricemath-arch-geom.jar -C target/java/classes . -C target/java/jar native
javac --release 22 -Xlint:all -Werror -cp target/java/ricemath-arch-geom.jar -d target/java/jar-tests \
  java/src/test/java/com/ricemath/archgeom/*.java
for test in CoverageTest ReplayTest ErrorTest ThreadTest LoaderTest PolygonToolsTest UncertainTest PropagateTest PlainCompatTest; do
  env -u RICEMATH_ARCH_GEOM_LIB -u LD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED \
    -cp "target/java/ricemath-arch-geom.jar:target/java/jar-tests" "com.ricemath.archgeom.$test"
done
step "Java: pom.xml and maven.yml"
python3 -I java/check_release.py
step "Java: documentation with no warnings"
javadoc --release 22 -Xdoclint:all -Werror -quiet -d target/java/javadoc \
  java/src/main/java/com/ricemath/archgeom/*.java

step "C#: build with no package source, warnings are errors"
mkdir -p target/csharp/nosource
dotnet build csharp/tests/RiceMath.ArchGeom.Tests.csproj -c Release --nologo -p:RestoreSources="$PWD/target/csharp/nosource"
step "C#: the generated uncertainty wrappers are up to date"
python3 -I tools/gen_csharp_uncertain.py --check
step "C#: format"
dotnet format csharp/src/RiceMath.ArchGeom.csproj --verify-no-changes --no-restore
dotnet format csharp/tests/RiceMath.ArchGeom.Tests.csproj --verify-no-changes --no-restore
step "C#: header coverage, fixture replay, errors and four threads"
RICEMATH_ARCH_GEOM_LIB="$PWD/target/release/libricemath_arch_geom_capi.so" \
  dotnet target/csharp/bin/RiceMath.ArchGeom.Tests/Release/net10.0/RiceMath.ArchGeom.Tests.dll "$PWD"

step "C#: NuGet package for this platform, replay against the local package"
case "$(uname -m)" in
  x86_64) csharp_rid=linux-x64 ;;
  aarch64) csharp_rid=linux-arm64 ;;
  *) fail "no C# runtime id for $(uname -m)" ;;
esac
cargo_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
rm -rf target/csharp/native target/csharp/nupkg target/csharp/packages
mkdir -p "target/csharp/native/runtimes/$csharp_rid/native" target/csharp/nupkg
cp target/release/libricemath_arch_geom_capi.so "target/csharp/native/runtimes/$csharp_rid/native/"
dotnet pack csharp/src/RiceMath.ArchGeom.csproj -c Release --nologo -o target/csharp/nupkg \
  -p:NativeRuntimes="$PWD/target/csharp/native" -p:RestoreSources="$PWD/target/csharp/nosource"
package=target/csharp/nupkg/RiceMath.ArchGeom.$cargo_version.nupkg
test -f "$package" || fail "the package version is not the version of Cargo.toml ($cargo_version)"
python3 -I - "$package" "$cargo_version" "$csharp_rid" <<'PY_NUGET'
import sys, zipfile, re
package, version, rid = sys.argv[1:4]
z = zipfile.ZipFile(package)
names = z.namelist()
spec = z.read(next(n for n in names if n.endswith(".nuspec"))).decode()
for want in ("<id>RiceMath.ArchGeom</id>", f"<version>{version}</version>", "<license type=\"expression\">MIT OR Apache-2.0</license>",
             "<readme>README.md</readme>", "<projectUrl>https://ricemath.com/</projectUrl>", "<repository "):
    assert want in spec, f"nuspec lacks {want}"
assert "<dependency " not in spec, "the package must have no dependency"
for want in ("README.md", f"runtimes/{rid}/native/libricemath_arch_geom_capi.so", "lib/net10.0/RiceMath.ArchGeom.dll", "lib/net10.0/RiceMath.ArchGeom.xml"):
    assert want in names, f"package lacks {want}"
PY_NUGET
dotnet build csharp/package-tests/RiceMath.ArchGeom.PackageTests.csproj -c Release --nologo \
  -p:PackageVersion="$cargo_version" -p:RestoreSources="$PWD/target/csharp/nupkg" -p:RestorePackagesPath="$PWD/target/csharp/packages"
env -u RICEMATH_ARCH_GEOM_LIB -u LD_LIBRARY_PATH \
  dotnet target/csharp/bin/RiceMath.ArchGeom.PackageTests/Release/net10.0/RiceMath.ArchGeom.PackageTests.dll "$PWD"

step "C#: csharp/pack.sh builds the NuGet package, checks it and replays the fixtures from it"
bash csharp/pack.sh || fail "csharp/pack.sh failed"

step "MATLAB: generated wrappers and table"
python3 -I tools/matlab/gen_mex.py --check
mh_lint --brief matlab
mh_metric --ci matlab
step "MATLAB: Octave native fixture replay"
matlab_start=$SECONDS
mkdir -p target/matlab
mkoctfile --mex -std=c99 -Wall -Wextra -Werror -Icapi/include -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_archgeom_mex
cargo run --offline --locked $J --quiet -p ricemath-arch-geom-wasm --example fixture_results | trim_results 41 > target/matlab/fixture_results.tsv
RICEMATH_ARCH_GEOM_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --quiet --eval "addpath('matlab/src', 'matlab/generated', 'matlab/tests', 'target/matlab'); run_tests"
echo "MATLAB Octave step: $((SECONDS - matlab_start)) seconds"

step "R: install r/ into a temporary library, run testthat (r/tests)"
require_tool Rscript
require_tool R
Rscript -e 'if (!requireNamespace("testthat", quietly = TRUE)) quit(status = 1)' >/dev/null 2>&1 ||
  fail "required R package testthat is not installed"
mkdir -p target/r
cargo run --offline --locked $J --quiet -p ricemath-arch-geom-wasm --example fixture_results | trim_results 41 > target/r/fixture_results.tsv
r_lib=$(mktemp -d)
RICEMATH_CAPI_INCLUDE="$PWD/capi/include" RICEMATH_CAPI_LIB="$PWD/target/release" R CMD INSTALL --no-docs --library="$r_lib" r
R_LIBS="$r_lib" RICEMATH_ARCH_GEOM_RESULTS="$PWD/target/r/fixture_results.tsv" Rscript -e 'library(testthat); library(archgeom); res <- as.data.frame(test_dir("r/tests/testthat", package = "archgeom", stop_on_failure = FALSE)); if (nrow(res) == 0L || any(res$failed > 0L) || any(res$error) || any(res$skipped > 0L)) quit(status = 1)'
rm -rf "$r_lib"

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
step "user pages and shared plain-language text"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

printf '\nGATE GREEN\n'

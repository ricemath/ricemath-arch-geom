#!/usr/bin/env bash
# Install the pyrmatharchgeom source package in a new environment with NO built C library, check
# that the ctypes layer loads the C functions from the pyo3 module file, and run the replay test.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail

fail() { echo "sdist_install_check: ERROR: $*" >&2; exit 1; }

[ "$#" -eq 2 ] || fail "usage: $0 <folder with the .tar.gz> <results file>"
repo=$(cd "$(dirname "$0")/../.." && pwd)
sdist_dir=$(cd "$1" && pwd)
results=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
[ -f "$results" ] || fail "results file $results is missing"
archives=("$sdist_dir"/pyrmatharchgeom-*.tar.gz)
[ "${#archives[@]}" -eq 1 ] && [ -f "${archives[0]}" ] || fail "expected one pyrmatharchgeom-*.tar.gz in $sdist_dir"

# A temporary folder outside the repository.
work=$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")
trap 'rm -rf "$work"' EXIT
unset RICEMATH_ARCH_GEOM_LIB PYTHONPATH
export PYTHONDONTWRITEBYTECODE=1

python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python"

if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install -q --no-deps --no-build-isolation "${archives[0]}"
else
  # maturin is only a program: unpack the archive, build the wheel offline and install it.
  mkdir "$work/unpacked"
  tar -xzf "${archives[0]}" -C "$work/unpacked"
  roots=("$work"/unpacked/pyrmatharchgeom-*)
  (cd "${roots[0]}" && CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}" maturin build --quiet --release --offline --out "$work/wheelhouse")
  "$py" -m pip install -q --no-deps --no-index --find-links "$work/wheelhouse" pyrmatharchgeom
fi

mkdir "$work/outside"
cd "$work/outside"
site=$("$py" -c 'import sysconfig; print(sysconfig.get_paths()["platlib"])')
[ -d "$site/pyrmatharchgeom" ] || fail "pyrmatharchgeom is not installed in $site"
[ ! -e "$site/pyrmatharchgeom/_lib" ] || fail "the install holds a _lib/ folder"
"$py" - "$site" <<'PY'
import sys
from pathlib import Path

site = Path(sys.argv[1])
from pyrmatharchgeom import _native, _native_pyo3

assert Path(_native_pyo3.__file__).resolve().parent == (site / "pyrmatharchgeom").resolve()
module_file = Path(_native_pyo3.__file__).resolve()
loaded = Path(_native.LIB._name).resolve()
if loaded != module_file:
    sys.exit(f"the ctypes layer loaded {loaded}, not the module file {module_file}")
print(f"ctypes layer loaded the module file {module_file.name}")
PY
RICEMATH_ARCH_GEOM_RESULTS="$results" "$py" -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir=. \
  "$repo/python/tests/test_replay.py"
echo "sdist_install_check: OK"

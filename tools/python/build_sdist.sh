#!/usr/bin/env bash
# Build a source package without duplicate root licence files from python/.
# Usage: tools/python/build_sdist.sh <output folder>
set -euo pipefail

fail() { echo "build_sdist: ERROR: $*" >&2; exit 1; }
[ "$#" -eq 1 ] || fail "usage: $0 <output folder>"

repo=$(cd "$(dirname "$0")/../.." && pwd)
out=$1
mkdir -p "$out"
out=$(cd "$out" && pwd)
backup=$(mktemp -d "${TMPDIR:-/tmp}/archgeom-sdist-licences.XXXXXX")
names=(LICENSE-MIT LICENSE-APACHE NOTICE)
restore() {
  local name
  for name in "${names[@]}"; do
    if [ -f "$backup/$name" ]; then
      mv -f "$backup/$name" "$repo/python/$name"
    fi
  done
  rmdir "$backup"
}
trap restore EXIT

for name in "${names[@]}"; do
  if [ -e "$repo/python/$name" ]; then
    [ -f "$repo/python/$name" ] || fail "python/$name is not a regular file"
    mv "$repo/python/$name" "$backup/$name"
  fi
done

cd "$repo/python"
"${MATURIN:-maturin}" sdist --out "$out"

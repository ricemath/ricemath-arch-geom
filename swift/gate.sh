#!/usr/bin/env bash
# Gate of the Swift package: build with warnings as errors, run the tests and the page example.
set -euo pipefail
here="${BASH_SOURCE[0]}"
case "$here" in */*) here="${here%/*}" ;; *) here="." ;; esac
cd "$here/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

echo "== Swift: wrappers match the generator"
python3 -I tools/gen_swift.py --check

echo "== Swift: C library"
cargo build --release --offline --locked -p ricemath-arch-geom-capi
test -f target/release/libricemath_arch_geom_capi.so

LIB="$PWD/target/release"
SCRATCH="$PWD/target/swift"
FLAGS=(--package-path swift --scratch-path "$SCRATCH" -Xlinker -L -Xlinker "$LIB" -Xlinker -rpath -Xlinker "$LIB")
mkdir -p "$SCRATCH"

echo "== Swift: build with warnings as errors"
swift build "${FLAGS[@]}" -Xswiftc -warnings-as-errors

echo "== Swift: XCTest (the case files are read from tests/fixtures and tests/data)"
swift test "${FLAGS[@]}" -Xswiftc -warnings-as-errors 2>&1 | tee "$SCRATCH/test.log"
if grep -qi "skipped" "$SCRATCH/test.log"; then echo "a test was skipped"; exit 1; fi
count="$(sed -n 's/.*Executed \([0-9][0-9]*\) tests\{0,1\}, with 0 failures.*/\1/p' "$SCRATCH/test.log" | tail -1)"
if [ -z "$count" ] || [ "$count" -lt 1 ]; then echo "no XCTest test was executed"; exit 1; fi
echo "Swift: $count XCTest tests ran"

echo "== Swift: example of the page"
python3 -I - "$SCRATCH" <<'PY'
import re
import sys
from pathlib import Path

scratch = Path(sys.argv[1])
page = Path("swift/README.md").read_text()
code = re.search(r"```swift\n(.*?)```", page, re.DOTALL)
output = re.search(r"```text\n(.*?)```", page[code.end():] if code else "", re.DOTALL)
if not code or not output:
    sys.exit("the page has no Swift example or no output block")
if code[1] != Path("swift/Sources/RiceMathArchGeomExample/main.swift").read_text():
    sys.exit("the example of the page differs from swift/Sources/RiceMathArchGeomExample/main.swift")
(scratch / "expected.txt").write_text(output[1])
PY
"$SCRATCH/debug/RiceMathArchGeomExample" > "$SCRATCH/actual.txt"
diff "$SCRATCH/expected.txt" "$SCRATCH/actual.txt" || { echo "the output of the example differs from the page"; exit 1; }
echo "Swift: gate passed"

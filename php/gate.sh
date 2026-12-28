#!/usr/bin/env bash
# Gate of the PHP package: generated files, the C library, the tests and the example of the page.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
fail() { echo "PHP gate error: $*" >&2; exit 1; }

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || fail "PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')"
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || fail "the PHP extension ffi is not loaded"

echo "PHP: generated files are current"
python3 -I tools/gen_php.py --check

echo "PHP: build the C library"
cargo build --release --offline --locked -p ricemath-arch-geom-capi
lib="$PWD/target/release/libricemath_arch_geom_capi.so"
[ -f "$lib" ] || fail "the C library was not built: $lib"
mkdir -p target/php

# The replay reads the case files of tests/fixtures and tests/data, in the repository,
# which are the files that the Java replay reads. No earlier gate step writes them.
echo "PHP: syntax of each file"
for file in php/src/*.php php/tests/*.php; do
  php -l "$file" >/dev/null
done

echo "PHP: tests and the example of the page"
for test in coverage replay errors loader page; do
  RICEMATH_ARCH_GEOM_LIB="$lib" php -d ffi.enable=1 "php/tests/$test.php"
done
echo "PHP: OK"

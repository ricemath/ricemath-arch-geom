#!/usr/bin/env bash
# Kotlin package gate: generator check, compile, coverage, replay, errors, page and the page examples.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
fail() { echo "Kotlin gate error: $*" >&2; exit 1; }
command -v javac >/dev/null 2>&1 || fail "javac is not installed"
command -v java >/dev/null 2>&1 || fail "java is not installed"
kotlin_home=$(dirname "$(readlink -f "$(command -v kotlinc)")")
stdlib="$kotlin_home/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || fail "kotlin-stdlib.jar is not in $kotlin_home/../lib"
stdlib=$(readlink -f "$stdlib")

echo "Kotlin: generated files are up to date"
python3 -I tools/gen_kotlin.py --check

echo "Kotlin: C library"
cargo build --release --offline --locked -p ricemath-arch-geom-capi
lib="$PWD/target/release/libricemath_arch_geom_capi.so"
[ -f "$lib" ] || fail "$lib was not built"

out=target/kotlin
mkdir -p "$out"
find "$out" -mindepth 1 -delete
mkdir -p "$out/java" "$out/classes" "$out/example"
echo "Kotlin: compile Java main sources and Kotlin sources"
javac --release 22 -Xlint:all -Werror -d "$out/java" java/src/main/java/com/ricemath/archgeom/*.java
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" \
  kotlin/src/main/kotlin kotlin/src/test/kotlin

run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.arch-geom.lib="$lib" \
    -cp "$out/classes:$out/java:$stdlib" "$@"
}
for test in coverage replay errors page; do
  echo "Kotlin: test $test"
  run com.ricemath.archgeom.kotlin.TestMainKt "$test"
done

echo "Kotlin: examples of the page"
python3 -I tools/gen_kotlin.py --examples "$out/example"
count=0
for source in "$out"/example/Example*.kt; do
  [ -e "$source" ] || fail "the page has no example"
  name=$(basename "$source" .kt)
  kotlinc -Werror -jvm-target 22 -cp "$out/classes:$out/java" -d "$out/example/$name" "$source"
  java --enable-native-access=ALL-UNNAMED -Dricemath.arch-geom.lib="$lib" \
    -cp "$out/example/$name:$out/classes:$out/java:$stdlib" "${name}Kt" > "$out/example/$name.got"
  diff -u "$out/example/$name.out" "$out/example/$name.got" || fail "the output of $name differs from the page"
  count=$((count + 1))
done
echo "Kotlin: $count examples agree with the page"
echo "Kotlin: ok"

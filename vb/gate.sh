#!/usr/bin/env bash
# Visual Basic gate: build the C library, build the tests and the page examples, run them.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
fail() { echo "Visual Basic gate error: $*" >&2; exit 1; }

echo "Visual Basic: C library"
cargo build --release --offline --locked -p ricemath-arch-geom-capi
lib="$PWD/target/release/libricemath_arch_geom_capi.so"
[ -f "$lib" ] || fail "$lib was not built"

out=target/vb
mkdir -p "$out"
nosrc="$PWD/$out/nosrc"
rm -rf "$nosrc"
mkdir -p "$nosrc"
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SYSTEM_GLOBALIZATION_INVARIANT=1

echo "Visual Basic: examples of the page"
rm -rf "$out/pages"
mkdir -p "$out/pages"
count=$(python3 -I vb/page_examples.py vb/README.md "$out/pages" csharp/src/RiceMath.ArchGeom.csproj)
cmp vb/example/Program.vb "$out/pages/Example1/Program.vb" || fail "vb/example/Program.vb is not the first example of the page"

echo "Visual Basic: build the tests and the example"
for project in vb/tests/RiceMath.ArchGeom.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet build "$project" -c Release -warnaserror -p:RestoreSources="$nosrc" >/dev/null || \
    dotnet build "$project" -c Release -warnaserror -p:RestoreSources="$nosrc"
done

echo "Visual Basic: tests"
RICEMATH_ARCH_GEOM_LIB="$lib" \
  dotnet "$out/bin/RiceMath.ArchGeom.Vb.Tests/Release/net10.0/RiceMath.ArchGeom.Vb.Tests.dll" "$PWD"

echo "Visual Basic: example project"
got=$(RICEMATH_ARCH_GEOM_LIB="$lib" dotnet "$out/bin/Example/Release/net10.0/Example.dll")
[ "$got" = "$(cat "$out/pages/Example1.out")" ] || fail "the output of the example project differs from the page"

for number in $(seq 1 "$count"); do
  name="Example$number"
  dotnet build "$out/pages/$name/$name.vbproj" -c Release -warnaserror -p:RestoreSources="$nosrc" >/dev/null || \
    dotnet build "$out/pages/$name/$name.vbproj" -c Release -warnaserror -p:RestoreSources="$nosrc"
  RICEMATH_ARCH_GEOM_LIB="$lib" dotnet "$out/pages/$name/bin/Release/net10.0/$name.dll" > "$out/pages/$name.got"
  diff -u "$out/pages/$name.out" "$out/pages/$name.got" || fail "the output of $name differs from the page"
done
echo "Visual Basic: $count examples agree with the page"
echo "Visual Basic: ok"

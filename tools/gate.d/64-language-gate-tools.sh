#!/usr/bin/env bash
set -euo pipefail

bin="$PWD/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done

red=0
for spec in 'kotlin kotlinc' 'php php' 'swift swift' 'vb dotnet'; do
  set -- $spec
  script="$1"
  tool="$2"
  output="$PWD/target/language-gate-tools/$script.out"
  status=0
  PATH="$bin" bash "$script/gate.sh" >"$output" 2>&1 || status=$?
  if [ "$status" -ne 1 ] || ! grep -Fxq "MISSING TOOL: $tool" "$output"; then
    echo "language gate check failed: $script (status $status, expected MISSING TOOL: $tool)" >&2
    red=1
  fi
  if grep -n 'S[K]IPPED' "$script/gate.sh"; then
    echo "language gate check failed: skipped check in $script/gate.sh" >&2
    red=1
  fi
done

if [ "$red" -ne 0 ]; then
  exit 1
fi
echo "Language gate missing-tool checks: ok"

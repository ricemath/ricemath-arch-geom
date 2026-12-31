#!/bin/sh
# Test of tools/lint.sh in a temporary git repository with two language folders and a false linter.
# Run from the repository root: sh tools/lint/lint_self_test.sh
set -eu
SCRIPT=$(cd "$(dirname "$0")/.." && pwd)/lint.sh
[ -f "$SCRIPT" ] || { echo "lint self-test: tools/lint.sh is absent, nothing to test"; exit 0; }
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
mkdir -p "$T/bin" "$T/origin.git" "$T/repo/tools" "$T/repo/capi" "$T/repo/go"
# The false linters: each fails when the file text has the word FINDING.
for tool in cc c++ gofmt go golangci-lint; do
    cat >"$T/bin/$tool" <<'FALSE'
#!/bin/sh
for a in "$@"; do
    if [ -f "$a" ] && grep -q FINDING "$a"; then echo "finding in $a" >&2; exit 1; fi
done
exit 0
FALSE
    chmod +x "$T/bin/$tool"
done
SAFE_PATH="$T/bin:/usr/bin:/bin"
cp "$SCRIPT" "$T/repo/tools/lint.sh"
echo 'int a;' >"$T/repo/capi/a.c"
echo 'package x' >"$T/repo/go/a.go"
git init -q --bare "$T/origin.git"
cd "$T/repo"
git init -q
git config user.email t@example.invalid
git config user.name t
git add -A
git commit -qm base
git remote add origin "$T/origin.git"
git push -q origin HEAD:refs/heads/main
git fetch -q origin
run() { env -i HOME="$T/home" PATH="$SAFE_PATH" RICEMATH_JS_TOOLS="$T/js" sh tools/lint.sh "$@"; }

# 1. A clean branch names no language.
out=$(run 2>&1) || { echo "FAIL: clean branch exited non-zero: $out"; exit 1; }
case $out in *is\ done*) echo "FAIL: clean branch named a language: $out"; exit 1 ;; esac

# 2. A new file that is not in git: only its language is linted.
echo 'int b;' >capi/b.c
out=$(run 2>&1) || { echo "FAIL: new file exited non-zero: $out"; exit 1; }
case $out in *"capi is done"*) ;; *) echo "FAIL: capi not linted: $out"; exit 1 ;; esac
case $out in *"go is done"*) echo "FAIL: go linted: $out"; exit 1 ;; esac

# 3. A finding exits 1 and names the language.
echo 'FINDING' >>capi/b.c
git add capi/b.c
if out=$(run 2>&1); then echo "FAIL: finding exited 0: $out"; exit 1; fi
case $out in *"lint: capi has findings"*) ;; *) echo "FAIL: language not named: $out"; exit 1 ;; esac

# 4. A missing tool is an error.
rm "$T/bin/golangci-lint"
if out=$(run go 2>&1); then echo "FAIL: missing tool passed: $out"; exit 1; fi
case $out in *"required tool golangci-lint is not installed"*) ;; *) echo "FAIL: missing tool not named: $out"; exit 1 ;; esac
echo "lint self-test: ok"

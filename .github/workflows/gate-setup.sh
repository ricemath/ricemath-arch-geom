#!/usr/bin/env bash
# Provision the runner before the offline gate.
set -euo pipefail
cd "$(dirname "$0")/../.."
export PATH="$HOME/.local/bin:$HOME/go/bin:$PATH"
export CARGO_BUILD_JOBS=2 GOMAXPROCS=2 GOFLAGS='-p=2'
sudo apt-get update
sudo apt-get install -y binutils build-essential clang-tidy cppcheck \
  gcc-mingw-w64-x86-64 libffi-platypus-perl octave-dev libperl-critic-perl \
  libtest2-suite-perl octave perltidy wine wine64 python3-venv python3-setuptools python3-wheel
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44 maturin==1.16.0
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
# The Excel lint configuration loads its packages from the gate's shared tools directory.
npm install --prefix "${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}" \
  typescript@5.9.3 eslint@9.39.1 typescript-eslint@8.48.1 prettier@3.6.2 @types/node@22.19.1
# Fetch every Cargo.lock of the repository: the gate builds offline.
for lock in $(git ls-files '*Cargo.lock'); do
  cargo fetch --locked --manifest-path "$(dirname "$lock")/Cargo.toml"
done

#!/usr/bin/env bash
# Build the npm package contents in wasm/js/: the wasm32-unknown-unknown module as
# arch-geom.wasm, and the licence files of the repository root. The copies are git-ignored.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --locked --manifest-path wasm/Cargo.toml --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/ricemath_arch_geom_wasm.wasm wasm/js/arch-geom.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "build-npm: wasm/js/arch-geom.wasm and the licence files are ready"

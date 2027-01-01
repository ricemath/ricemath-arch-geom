step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_forms.py --check
python3 -I tools/gen_python_forms.py --check
python3 -I tools/gen_wasm_forms.py --check
step "WebAssembly number forms"
cargo build --offline --locked $J --release -p ricemath-arch-geom-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cargo run --offline --locked $J --quiet -p ricemath-arch-geom-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/number-forms.mjs target/wasm32-unknown-unknown/release/ricemath_arch_geom_wasm.wasm

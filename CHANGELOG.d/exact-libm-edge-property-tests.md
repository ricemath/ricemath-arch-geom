## Exact libm and edge tests (unreleased)

- The version of `libm` is exact (`=0.2.16`) in `Cargo.toml`, and a test of the plain calls reads it. Result bits are unchanged.
- New tests: `tests/edge_inputs.rs` (NaN, infinity, -0.0, subnormal and largest inputs in each argument of each plain function: an error or a value without NaN, never a panic), `tests/properties.rs` (laws with a fixed seed) and `tests/api_names.rs` (each plain function is in the pins and in the edge test). The edge test found no function that panics or gives NaN with no error, so no behaviour changed.

KEY_TAIL: SVERIF-FIX-R4-1-D3-BOUNDARY-MATRIX
TITLE: Test every D3 boundary value in both types
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 part D3 (D3.1-D3.22). No ignored test turns on. The test `d3_every_argument_rejects_non_finite_in_order_both_types` covers NaN and both infinities only. Add tests that replace each float argument of each of the 32 functions with zero, signed zero, a negative finite value, the smallest subnormal, the largest finite value and the adjacent representable neighbours of each documented endpoint, in f32 and f64, and assert InvalidInput in argument order or the specified result or NotFinite. If a test shows wrong code, mark it `#[ignore]` with the finding id and record it in docs/sverif/report.md; do not fix src/.
Files it may change: tests/sverif.rs, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each float argument of each of the 32 functions, when zero, signed zero, a negative finite value, the smallest subnormal and the largest finite value replace it, then the result is InvalidInput naming that argument, NotFinite, or a finite result inside the documented range, in f32 and f64.
2. Given each documented range endpoint of D3.1-D3.14, when the endpoint and its adjacent representable neighbours run, then acceptance and rejection switch at the documented endpoint in both types.
3. Given two bad arguments, when the function runs, then the error names the first bad argument.
4. Given the new tests, when `cargo test --offline --test sverif` runs, then each new test finishes in under 5 seconds.

KEY_TAIL: SVERIF-FIX-R4-2-D4-TRANSFORM-PROPERTIES
TITLE: Test the D4 transformation properties in both types
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 part D4 (D4.1-D4.15). No ignored test turns on. The test `d4_vertex_slices_reject_short_and_zero_area_both_types` covers short slices only. Add one test per statement D4.1-D4.15 that checks each conjunct (round-trips, translation, reversal, scaling, symmetry, reduction cases and inclusive limit switches) in f32 and f64, with the bound of each comparison stated in the test. If a test shows wrong code, mark it `#[ignore]` with the finding id and record it in docs/sverif/report.md; do not fix src/.
Files it may change: tests/sverif.rs, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each statement D4.1-D4.15, when its test runs, then every conjunct of the statement is asserted in f32 and in f64.
2. Given a stair or ramp limit varied across the measured value, when the check runs, then only the matching flag switches, at the inclusive boundary.
3. Given an output changed by more than the stated bound, when the property assertion runs, then it fails.
4. Given the new tests, when `cargo test --offline --test sverif` runs, then each new test finishes in under 5 seconds.

KEY_TAIL: SVERIF-FIX-R4-3-BINDING-EXTENSION-REPLAY
TITLE: Replay the eight extension functions in every binding
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 part D5 (D5.1-D5.39). No ignored test turns on. The C, Go, Python and WebAssembly replays cover the original 24 functions only. Add binding replay tests for the eight extension functions (the functions of spec/curved_ramp.yaml, finite_overhang.yaml, grid_volume.yaml, polygon_holes.yaml, roof_corner.yaml and spiral_stair.yaml) that compare every result field and both error kinds with the Rust result, in f64 and f32 where the binding has f32. If a replay shows wrong binding code, record it in docs/sverif/report.md; do not fix it in this row.
Files it may change: capi/tests/, go/*_test.go, python/tests/, wasm/tests/, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each extension function, when the C, Go, Python and WebAssembly replays run, then every result field equals the Rust result within the O and X bounds, with exact counts and flags.
2. Given an invalid input and an overflow input, when each binding runs them, then InvalidInput and NotFinite are reported with the argument name.
3. Given a C hole count above 64 or a wrong WebAssembly or Python array shape, when the call runs, then it is rejected as documented.

KEY_TAIL: SVERIF-FIX-R4-4-COVERAGE-MATRIX
TITLE: Assert an every-item O, X and P coverage matrix
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 part D7.4. No ignored test turns on. Add a test that reads the items and types of spec/*.yaml and fails when a public item or type has no O replay, no X replay where valid, no P property test, or a result component that no replay asserts. Record skipped X points with their numerical reason.
Files it may change: tests/sverif.rs, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every item of spec/*.yaml, when the coverage test runs, then each item has O, X and P coverage in f32 and f64.
2. Given every result field of every item, when the coverage test runs, then each field is asserted by at least one replay.
3. Given one coverage entry removed in memory, when the check runs, then it fails.

STATUS (closing run):
- SVERIF-FIX-R4-1-D3-BOUNDARY-MATRIX: partly repaired. Criterion 1 (zero, signed zero, negative, smallest subnormal, largest finite, both types) is shown by `cargo test --offline --test sverif d3_extreme_values_give_error_or_finite_result_both_types`. Still open: the adjacent-neighbour switch at each documented endpoint (criterion 2) and the two-bad-argument order for all 32 functions beyond the existing non-finite test.
- SVERIF-FIX-R4-2-D4-TRANSFORM-PROPERTIES: open. Needs one test per D4.1-D4.15 with stated bounds; not written in this run.
- SVERIF-FIX-R4-3-BINDING-EXTENSION-REPLAY: open. Needs C, Go, Python and WebAssembly toolchains that this offline run cannot use.
- SVERIF-FIX-R4-4-COVERAGE-MATRIX: open. Needs a test that reads spec/*.yaml at run time (CARGO_MANIFEST_DIR, ending early when the folder is absent); not written in this run.

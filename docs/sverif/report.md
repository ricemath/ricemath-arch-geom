# Release verification report

Base: `21db4ac9046b00e27065c2d3ff5749ac4af4de16`. Date: 2026-12-06. Grade **B**, provisional within the explicitly skipped checks. No numerical C/D/F counterexample was established; passing samples do not establish universal correctness. Identifiers sharing evidence are grouped in one table row; every identifier has the displayed verdict.

| Statement id | Result | Evidence |
|---|---|---|
| D1.1 | yes | `spec/arc.yaml`; `tools/check_specs.py`: 14 implemented specs, 44 items; compiled Rust replay and public fields. |
| D1.2 | yes | `spec/curved_ramp.yaml`; `tools/check_specs.py`: 14 implemented specs, 44 items; compiled Rust replay and public fields. |
| D1.3 | yes | `spec/finite_overhang.yaml`; `tools/check_specs.py`: 14 implemented specs, 44 items; compiled Rust replay and public fields. |
| D1.4 | yes | `spec/grid_volume.yaml`; `tools/check_specs.py`: 14 implemented specs, 44 items; compiled Rust replay and public fields. |
| D1.5 | yes | `spec/pitch.yaml`; `tools/check_specs.py`: 14 implemented specs, 44 items; compiled Rust replay and public fields. |
| D1.6 | yes | `spec/polygon.yaml`; `tools/check_specs.py`: 14 implemented specs, 44 items; compiled Rust replay and public fields. |
| D1.7 | yes | `spec/polygon_holes.yaml`; `tools/check_specs.py`: 14 implemented specs, 44 items; compiled Rust replay and public fields. |
| D1.8 | yes | `spec/ramp.yaml`; `tools/check_specs.py`: 14 implemented specs, 44 items; compiled Rust replay and public fields. |
| D1.9 | yes | `spec/roof.yaml`; `tools/check_specs.py`: 14 implemented specs, 44 items; compiled Rust replay and public fields. |
| D1.10 | yes | `spec/roof_corner.yaml`; `tools/check_specs.py`: 14 implemented specs, 44 items; compiled Rust replay and public fields. |
| D1.11 | yes | `spec/shade.yaml`; `tools/check_specs.py`: 14 implemented specs, 44 items; compiled Rust replay and public fields. |
| D1.12 | yes | `spec/spiral_stair.yaml`; `tools/check_specs.py`: 14 implemented specs, 44 items; compiled Rust replay and public fields. |
| D1.13 | yes | `spec/stair.yaml`; `tools/check_specs.py`: 14 implemented specs, 44 items; compiled Rust replay and public fields. |
| D1.14 | yes | `spec/volume.yaml`; `tools/check_specs.py`: 14 implemented specs, 44 items; compiled Rust replay and public fields. |
| D1.15 | yes | `src/float.rs` sealed supertrait; `src/error.rs` non-exhaustive variants; compiled std/no_std tests. |
| D1.16 | yes | `rg -n "todo!|unimplemented!|panic!" src/`: no matches (exit 1); spec checker passes. |
| D1.17 | yes | PLAN scope/later list reconciled with public modules; no solar position, prescribed limits, offsets or clipping API. |
| D1.18 | SKIPPED | F1: no authorized upstream function inventory or source text supplied. |
| D1.19 | yes | Cargo.toml: libm only, publish=false; src/lib.rs: no_std/forbid unsafe; std/no_std and thumb builds passed in gate. |
| D2.1, D2.2, D2.3, D2.4, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D2.11, D2.12, D2.13, D2.14 | SKIPPED | F1: fresh O unavailable (mpmath); existing O fixtures pass. Fresh X covers 30 functions, except finite overhang and holes; no fresh high-precision claim. |
| D3.1, D3.2, D3.3, D3.4, D3.5, D3.6, D3.7, D3.8, D3.9, D3.10, D3.11, D3.12, D3.13, D3.14, D3.15, D3.16, D3.17, D3.18, D3.19, D3.20, D3.21, D3.22 | SKIPPED | F1: fixture error/overflow cases and properties pass, but full adjacent-representable/all-input replacement matrix was not established. New signed-zero/error tests pass. |
| D4.1, D4.2, D4.3, D4.4, D4.5, D4.6, D4.7, D4.8, D4.9, D4.10, D4.11, D4.12, D4.13, D4.14, D4.15 | SKIPPED | F1: existing module property tests pass; exhaustive both-type transformation coverage for every conjunct has not been established. |
| D5.1, D5.2, D5.3, D5.4, D5.5, D5.6, D5.7, D5.8, D5.9, D5.10, D5.11, D5.12, D5.13, D5.14, D5.15, D5.16, D5.17, D5.18, D5.19, D5.20, D5.21, D5.22, D5.23, D5.24, D5.25, D5.26, D5.27, D5.28, D5.29, D5.30, D5.31, D5.32, D5.33, D5.34, D5.35, D5.36, D5.37, D5.38, D5.39 | SKIPPED | F1: base binding replays pass where run; C primary replay and cgo table contain the original 24 functions, not the eight extension functions. Missing API work excluded per owner; extension/error-path audit incomplete. |
| D6.1 | no | F2: public documentation audit below; structural check_fn_docs passes but does not prove this stronger statement. |
| D6.2 | no | F2: public documentation audit below; structural check_fn_docs passes but does not prove this stronger statement. |
| D6.3 | no | F2: public documentation audit below; structural check_fn_docs passes but does not prove this stronger statement. |
| D6.4 | no | F2: public documentation audit below; structural check_fn_docs passes but does not prove this stronger statement. |
| D6.5 | no | F2: public documentation audit below; structural check_fn_docs passes but does not prove this stronger statement. |
| D7.1 | yes | `tools/check_fixtures.py`: 5 files match MANIFEST; generators import math/numpy/mpmath, never Rust or a binding. |
| D7.2 | no | F2: gen_grid_volume.py imports scipy.integrate.trapezoid for values; PROVENANCE says scipy is version-only. Original metadata inspected; fresh O is F1. |
| D7.3 | no | F3: tests/polygon_holes.rs uses bound + 1e-6*scale for X instead of bound + abs(x-o); common::replay applies a relative bound to counts/flags. |
| D7.4 | SKIPPED | F1: no complete every-item O/X/P and every-field matrix; spiral_stair.rs also has no common::replay call. |
| D7.5 | yes | Existing checked tests pass and no ignored marker found in inspected core tests; four new tests all enabled. Ignored run: 0 tests. |
| D7.6 | yes | Generator rejects matching target-rounded tuples across fixtures/data; 474 fresh X component checks, no Rust imported. Missing O and two functions explicitly F1. |
| D7.7 | SKIPPED | F1: initial gate exit 1 at Wine runtime mkdir (read-only runtime path); local-runtime rerun pending. New Rust tests 0.02 s. |

F1 — B — all SKIPPED checks. Local mpmath/scipy unavailable; local package search found no copy. Network is forbidden in this session, so no package download was attempted. Fresh points use numpy/math float64 at inputs rounded separately to f32/f64, three deterministic main-range perturbations of committed valid geometries per covered function. O is `-`, not a fabricated oracle value; finite_overhang_shade and polygon_with_holes_props are omitted. Endpoints, range extremes and both sides of every regime change remain unverified by fresh O. `--upstream-src` rejects source because PROVENANCE authorizes package documentation only. No upstream code was read. Public-api is not installed: root re-exports/spec checker used instead. llvm-cov is installed but failed because llvm-tools-preview is absent and toolchain installation is read-only; coverage is SKIPPED and would not be correctness proof. No fresh oracle package/version claim is made.

F2 — B — D6.1–D6.5, D7.2 documentation/provenance gaps. `src/float.rs` constants/conversions have brief descriptions, not per-item units/ranges/examples/citations. `src/arc.rs` ArcSegment fields have geometric meanings but no individual examples/citations. `src/pitch.rs` pitch_angle and pitch_from_angle do not state caller-type f32 evaluation; the same explicit D45 policy is absent across the original function docs. Spec citations honestly say read:none/missing, but those citations are not attached to every public item. PLAN calls holes/curved ramps/finite overhangs later although implemented specs and module APIs exist. PROVENANCE calls scipy version-only, while gen_grid_volume.py calls scipy.integrate.trapezoid. Evidence commands: check_fn_docs passes; check_specs reports all 14 implemented. These checks do not enforce the stronger documentation requirements.

F3 — B — D7.3 test-strength gap. In `tests/polygon_holes.rs::replay`, the X assertion explicitly adds `1e-6 * scale`; common::replay instead adds `abs(x-o)`. In `tests/common/mod.rs::replay`, a count/flag gets the same relative row bound as other results, without an exact-equality branch. This is evidence of incomplete exactness enforcement, not evidence of a wrong geometry result. No protected helper or tolerance changed.

Binding evidence: capi/tests/replay.rs compares original 24 f64/f32 functions, every struct field and both core error kinds, caller detail and untouched failure outputs; capi/tests/smoke.c exercised 346 checks. Go core replay tests use O/X bounds and named InvalidInput/NotFinite matching; Go/cgo uses its 24-entry functions table and reflection over result fields. Python ctypes FUNCTIONS names all 32 computing functions and its native R replay compares bits and status/field; wasm/tests/replay.mjs likewise checks both views, all named ids and native bits (2034 rows). These are marshaling evidence, not independent numerical oracles. Absent binding surfaces and pending extension APIs are not findings. Detailed extension error-variant reachability remains F1.

Validation: four new Rust tests pass (0.02 s); `cargo test --offline --test sverif -- --ignored`: exit 0, running 0 tests, 4 filtered out. No ignored test is needed without a C/D/F finding. The missing-file test failed before generation, then passed after the generator wrote the TSV. Fresh X uses the common row bound `16*eps*scale`; arc-area cancellation also has an explicitly recorded float64 subtraction-roundoff allowance `4*eps64*radius^2*abs(angle)`, not a widened O tolerance. This cannot substitute for unavailable O. Protected paths remain unchanged.

SVERIF: B 2026-12-06 21db4ac9046b00e27065c2d3ff5749ac4af4de16

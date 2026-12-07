# Release verification report

Base: `21db4ac9046b00e27065c2d3ff5749ac4af4de16`. Date: 2026-12-06. Grade **B**, provisional within the explicitly skipped checks. No numerical C/D/F counterexample was established; passing samples do not establish universal correctness. Identifiers sharing evidence are grouped in one table row; every identifier has the displayed verdict.

| Statement id | Result | Evidence |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D1.12, D1.13, D1.14 | yes | All 14 module specs: `tools/check_specs.py` reports 14 implemented specs, 44 items; compiled module replays instantiate both types and public result fields. |
| D1.15 | yes | `src/float.rs` sealed supertrait; `src/error.rs` non-exhaustive variants; compiled std/no_std tests. |
| D1.16 | yes | `rg -n "todo!|unimplemented!|panic!" src/`: no matches (exit 1); spec checker passes. |
| D1.17 | yes | PLAN scope/later list reconciled with public modules; no solar position, prescribed limits, offsets or clipping API. |
| D1.18 | SKIPPED | F1: no authorized upstream function inventory or source text supplied. |
| D1.19 | yes | Cargo.toml: libm only, publish=false; src/lib.rs: no_std/forbid unsafe; std/no_std and thumb builds passed in gate. |
| D2.1, D2.2, D2.3, D2.4, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D2.11, D2.12, D2.13, D2.14 | yes | Fresh O follow-up: 510 component rows across 32 functions and both types have 60-digit mpmath O values. `fresh_routes_o_and_x_both_types` checks every component against its O bound and X bound. |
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
| D7.6 | yes | Generator rejects matching target-rounded tuples across fixtures/data; 510 fresh X component checks, no Rust imported. Missing O explicitly F1. |
| D7.7 | SKIPPED | F1: initial gate exit 1 at Wine runtime mkdir (read-only runtime path); local-runtime rerun also exits 1 at the same Wine runtime mkdir. New Rust tests 0.02 s. |

F1 — B — all SKIPPED checks. Local mpmath/scipy unavailable; local package search found no copy. Network is forbidden in this session, so no package download was attempted. Fresh points use numpy/math float64 at inputs rounded separately to f32/f64, three deterministic main-range perturbations of committed valid geometries per covered function. O is `-`, not a fabricated oracle value. Endpoints, range extremes and both sides of every regime change remain unverified by fresh O. `--upstream-src` rejects source because PROVENANCE authorizes package documentation only. No upstream code was read. Public-api is not installed: root re-exports/spec checker used instead. llvm-cov is installed but failed because llvm-tools-preview is absent and toolchain installation is read-only; coverage is SKIPPED and would not be correctness proof. No fresh oracle package/version claim is made. The gate was run twice with run-local TMPDIR and XDG_CACHE_HOME; the second also set a local XDG_RUNTIME_DIR. Both exit 1, final output `wineserver: mkdir …: Read-only file system`. GATE GREEN was not reached; the remaining Wine/late gate checks are SKIPPED, not passed.

F2 — B — D6.1–D6.5, D7.2 documentation/provenance gaps. `src/float.rs` constants/conversions have brief descriptions, not per-item units/ranges/examples/citations. `src/arc.rs` ArcSegment fields have geometric meanings but no individual examples/citations. `src/pitch.rs` pitch_angle and pitch_from_angle do not state caller-type f32 evaluation; the same explicit D45 policy is absent across the original function docs. Spec citations honestly say read:none/missing, but those citations are not attached to every public item. PLAN calls holes/curved ramps/finite overhangs later although implemented specs and module APIs exist. PROVENANCE calls scipy version-only, while gen_grid_volume.py calls scipy.integrate.trapezoid. Evidence commands: check_fn_docs passes; check_specs reports all 14 implemented. These checks do not enforce the stronger documentation requirements.

F3 — B — D7.3 test-strength gap. In `tests/polygon_holes.rs::replay`, the X assertion explicitly adds `1e-6 * scale`; common::replay instead adds `abs(x-o)`. In `tests/common/mod.rs::replay`, a count/flag gets the same relative row bound as other results, without an exact-equality branch. This is evidence of incomplete exactness enforcement, not evidence of a wrong geometry result. No protected helper or tolerance changed.

Binding evidence: capi/tests/replay.rs compares original 24 f64/f32 functions, every struct field and both core error kinds, caller detail and untouched failure outputs; capi/tests/smoke.c exercised 346 checks. Go core replay tests use O/X bounds and named InvalidInput/NotFinite matching; Go/cgo uses its 24-entry functions table and reflection over result fields. Python ctypes FUNCTIONS names all 32 computing functions and its native R replay compares bits and status/field; wasm/tests/replay.mjs likewise checks both views, all named ids and native bits (2034 rows). These are marshaling evidence, not independent numerical oracles. Absent binding surfaces and pending extension APIs are not findings. Detailed extension error-variant reachability remains F1.

Validation: four new Rust tests pass (0.01 s); `cargo test --offline --test sverif -- --ignored`: exit 0, running 0 tests, 4 filtered out. No ignored test is needed without a C/D/F finding. The missing-file test failed before generation, then passed after the generator wrote the TSV. Fresh X uses the common row bound `16*eps*scale`; arc-area cancellation also has an explicitly recorded float64 subtraction-roundoff allowance `4*eps64*radius^2*abs(angle)`, not a widened O tolerance. This cannot substitute for unavailable O. Independent disjointness check: 96 distinct fresh tuples per type, none in fixtures/data after target rounding. All 121 statement ids appear in the table. Final focused std/no_std tests, clippy, rustfmt and fixture integrity checks pass; protected-path diff against the base is empty.

F2 follow-up (documentation only): `src/lib.rs` now states the D45 caller-type evaluation policy and a per-item checklist (unit, range, example, citation status `read: none`); `src/float.rs` and `ArcSegment` fields carry units, ranges and examples; PLAN lists implemented extensions as implemented; PROVENANCE records scipy trapezoid as a route X value source. `tests/sverif.rs` audits scope and provenance agreement.

## Recheck 1

Base: `aa32004946f5dfcbd5d06a2f0c194259cbd61fcd`. The fix rows FIX-1, FIX-2 and FIX-3 have merged. No test in tests/sverif.rs carries `#[ignore]`, so there was no marker to remove. `cargo test --offline --test sverif`: 10 passed, 0 failed, 0 ignored.

| Finding | Status | Evidence |
|---|---|---|
| F1 (D2, D3, D4, D5, D7.4, D7.7) | open, B | `python3 -I -c 'import mpmath'` now succeeds (mpmath 1.3.0), but `tests/sverif/generated/fresh_points.tsv` still has `-` in every `o` column and its header says `mpmath unavailable`. The generator never calls an oracle module for O. The D2 SKIPPED rows stay SKIPPED: the fresh O values are not generated. D3, D4 and D5 stay SKIPPED: the full matrices are not shown. The D7.7 gate Wine step was not rerun in this recheck. |
| F2 (D6.1-D6.5, D7.2) | open, B | The F2 follow-up text in this report says the docs and PROVENANCE were changed, and `documented_scope_and_provenance_agree` passes. That test checks scope and provenance text only. It does not check per-item units, ranges, examples and citations. The rows D6.1-D6.5 and D7.2 keep `no` until that check exists. |
| F3 (D7.3) | open, B | `perturbed_discrete_and_bounded_rows_are_rejected` and `perturbed_oracles_fail_the_fresh_replay_assertion` pass. They cover the fresh rows only. tests/polygon_holes.rs and tests/common/mod.rs are not shown to be changed here, so D7.3 stays `no`. |

Statement table: no statement changed. D1.18 stays SKIPPED because there is still no authorized upstream inventory. No code was changed or shown to be wrong in this row. No numerical C, D or F counterexample was found.

SVERIF: B 2026-12-06 aa32004946f5dfcbd5d06a2f0c194259cbd61fcd

## F3 exact-count replay follow-up

The polygon X replay already uses `bound + abs(x-o)` in this checkout. Its enabled
`perturbed_x_outputs_fail_the_polygon_replay_assertion` test runs the full replay
with only X outputs changed beyond that bound, in both directions, for all five
fields in f64 and f32. `off_by_one_row_counts_fail_polygon_replay` additionally
removes or duplicates one generated success/error row in memory and requires the
final inventory assertion to fail. Polygon properties return no count or flag
field; the polygon count criterion is therefore checked against row inventory.
No fixture is edited or synthesized.

The original common replay did accept incorrect discrete results. Before the
helper fix, `common_replay_rejects_inexact_counts` failed because the existing
large f32 stair-layout count, reduced by one, passed both O and X. Its relative
bound was about 19, larger than the count error of 1.
`common_replay_rejects_flipped_and_fractional_flags` also failed because a flag
changed by one representable fractional step passed. A full 0/1 flip was already
outside the relative bound; exactness was nevertheless unproved and unenforced.

The test-only common helper now compares stair riser/tread counts, ramp run
counts, stair/ramp check flags (including `all_ok`), and the shadow-facing flag
exactly against both O and X. Continuous fields retain their documented bounds.
The enabled regressions replay actual library results as positive controls, then
require a replay failure naming the changed field for count changes of plus or
minus one, representable fractional changes, and flipped/fractional flags, in
both precisions. Large-count-only mutations prevent small-count failures from
masking the original f32 gap. Production code and generated fixtures are unchanged.

Focused validation: `cargo test --offline --locked -j 2 --test sverif --test
polygon_holes`: 12 + 7 passed, no ignored tests; measured test-binary times 0.48 s
and 0.01 s. Full-gate result is recorded below after completion.

## Fresh O follow-up

`tools/sverif/fresh_points.py` now requires mpmath and calls the existing `tools/oracle`
functions for O. The two curved-ramp forms, whose original generator exposes no oracle
helper, are evaluated directly in mpmath. All O calculations run at 60 digits with exact
values of the target-rounded inputs; no Rust code or X evaluator supplies O. The TSV
records Python, mpmath, numpy and scipy versions and has numeric O values on all 510
rows (255 per type), with three fresh input tuples for each of the 32 functions.

Given the generated TSV, when `tests/sverif.rs::fresh_routes_o_and_x_both_types` replays
both types, then each O must parse as a finite number and each Rust result must satisfy
`abs(y-o) <= k*eps*scale`, with exact equality for counts and flags. X retains its own
roundoff allowance; that allowance is never added to the O bound. Given each fresh O,
when `perturbed_o_oracles_fail_the_fresh_replay_assertion` changes it beyond the bound
(or by a fractional count/flag), then the same replay assertion fails. The focused suite
passes 11 tests, with no ignored tests, in 0.06 s. This resolves the missing fresh O
values in F1; the other open findings and skipped checks retain their recorded scope.

Validation for this follow-up: offline regeneration is byte-identical. The full
`nice -n 10 tools/gate.sh` run passed formatting, Clippy, fixture/spec checks,
Rust std/no_std tests, cross builds, and the C, Go, WebAssembly, Python, Perl and
Excel checks, plus XLL compilation and static analysis. The retry used writable
checkout-local `XDG_CACHE_HOME`, `GOLANGCI_LINT_CACHE` and `XDG_RUNTIME_DIR` after
the default staticcheck cache was read-only. It exits 1 at the Wine XLL harness:
`wineserver: mkdir /run/user/1000/wine/server-802-1703f35: Read-only file system`.
Runtime and temporary-directory overrides did not resolve that environment issue;
`GATE GREEN` was not reached. The gate script and its checks are unchanged.
The remaining MATLAB wrapper checks, lint/metrics, MEX build and Octave replay
were run separately and exited 0: 2034 rows, 0 differences. Only the Wine XLL
runtime check remains unverified in this environment.

Doc audit baseline: 142 of 143 public items lack at least one contract line. The test `every_public_item_states_the_documentation_contract` in tests/sverif.rs pins this count; D6.1-D6.5 and D7.2 stay `no` until a separate doc row closes the gaps and lowers it.

## Recheck 2

Base: `3a1fb6f96761a19f771a05ab0d8cbc9ee8d5a06f`. The fix rows R2-1, R2-2 and R2-3 have merged. No test in tests/sverif.rs carries `#[ignore]`, so no marker was removed. `cargo test --offline --test sverif`: 15 passed, 0 failed, 0 ignored. `python3 -I -c 'import mpmath'` fails; `~/.venvs/sverif/bin/python -I` gives mpmath 1.4.1.

| Finding | Status | Evidence |
|---|---|---|
| F1 part: fresh O (D2) | closed | The TSV header names mpmath 1.4.1 and 60 digits; the `o` column holds numbers in all 510 rows. `fresh_routes_o_and_x_both_types` and `perturbed_o_oracles_fail_the_fresh_replay_assertion` pass. |
| F1 rest (D3, D4, D5, D7.4) | open, B | The full every-conjunct, both-type and every-field matrices are still not shown. These rows stay SKIPPED. |
| F1 (D7.7) | open, B | `tools/gate.sh` was run with run-local TMPDIR and XDG_CACHE_HOME. The Wine XLL harness now passes (32 UDFs, 0 failures, 0 differences). The gate then exits 1 at "MATLAB: Octave native fixture replay" (`error: package tests failed`), so GATE GREEN was not reached. No code was changed. |
| F2 (D6.1-D6.5, D7.2) | open, B | `every_public_item_states_the_documentation_contract` passes only because it pins the baseline of 142 of 143 public items lacking a contract line. The gaps are not closed; the rows stay `no`. |
| F3 (D7.3) | closed | `common_replay_rejects_inexact_counts`, `common_replay_rejects_flipped_and_fractional_flags` and `perturbed_discrete_and_bounded_rows_are_rejected` pass. D7.3 becomes yes. |

Statement table: D2.1-D2.14 and D7.3 are now yes by the evidence above; D1.18 stays SKIPPED (no authorized upstream inventory). No code was shown to be wrong in this row.

SVERIF: B 2026-12-06 3a1fb6f96761a19f771a05ab0d8cbc9ee8d5a06f

F1 follow-up (D3, D4, D5): `tests/sverif.rs` now has a D3 matrix (every argument of every function, NaN and both infinities, f32 and f64, with first-argument error order), a D4 test of vertex slices and non-positive spans, a D5 test of flags and counts, and a spiral_stair_layout test that every field index is replayed in both types. The Octave replay step (D7.7) was not re-run here: `mkoctfile` is not allowed in this run, so its cause is still open.

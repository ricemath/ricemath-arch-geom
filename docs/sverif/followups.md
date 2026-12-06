KEY_TAIL: SVERIF-FIX-1-FRESH-ORACLES
TITLE: Complete fresh oracle and boundary verification
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F1 for D2/D3/D4/D7 with the approved local oracle environment. Extend tools/sverif/fresh_points.py, tests/sverif.rs and tests/sverif/generated/fresh_points.tsv; keep tools/oracle/, tests/fixtures/ and tests/common/ unchanged. Add the two omitted functions, independent O values, distinct main/end/regime draws, exact counts/flags and both-type properties. No ignored tests to turn on. Preserve existing passing tests and record remaining unavailable sources honestly.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given all 32 functions, when the generator runs with approved local packages, then every function has 3 to 6 distinct target-rounded inputs and independent O values, proved by tests/sverif.rs::fresh_route_x_both_types and a completeness test.
2. Given domain endpoints and regime boundaries, when new tests in tests/sverif.rs run for both types, then adjacent inputs, argument-specific errors and exact discrete results match the specs, with each case under 5 seconds.
3. Given generated inputs, when tests/sverif.rs checks them against every committed fixture, then no target-rounded tuple is reused and generation is reproducible.

KEY_TAIL: SVERIF-FIX-2-DOC-CONTRACTS
TITLE: Complete public documentation and reconcile provenance
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F2 in public docs under src/, spec/, PLAN.md, PROVENANCE.md and docs/sverif/report.md; change documentation only. Add per-item units/ranges/examples/honest citations and explicit D45 evaluation policy; reconcile stale later-work statements and scipy value use without inventing read locators. No ignored tests to turn on.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every public item, when Rust documentation tests and tests/fn_docs.rs run, then the examples compile and an item checklist records units, range, citation and f32 evaluation policy.
2. Given implemented extensions and generator imports, when tests/sverif.rs audits documented scope/provenance, then implemented APIs are distinguished from later work and scipy use agrees with PROVENANCE.md.

KEY_TAIL: SVERIF-FIX-3-REPLAY-EVIDENCE
TITLE: Close binding and replay assertion gaps
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F1 binding coverage and F3 in tests/polygon_holes.rs, tests/sverif.rs, capi/tests/replay.rs, capi/tests/smoke.c, go/*_test.go, go/cgo/*_test.go and python/tests/. Limits: tests only. Audit functions already present on the assigned base; exclude absent APIs and pending binding rows. Assert every output field and reachable error variant, use the row X bound and exact counts/flags without editing common helpers. No ignored tests to turn on.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given existing binding functions, when their replay tests run, then both types and every result field have valid cases and each reachable error kind has named evidence.
2. Given perturbed oracle counts, flags and X outputs, when rejection tests in tests/sverif.rs and tests/polygon_holes.rs run, then nonexact discrete results and values outside the documented row bounds fail.

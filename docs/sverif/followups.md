KEY_TAIL: SVERIF-FIX-R2-1-FRESH-ORACLE-DIGITS
TITLE: Generate independent mpmath O values for fresh points
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (D2.1-D2.14). No ignored test turns on; this row adds the first test that needs O. mpmath imports, but the generator writes `-` in the `o` column. Make tools/sverif/fresh_points.py compute O with mpmath and the modules of tools/oracle, then regenerate the TSV and make tests/sverif.rs check the O column.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the generated TSV, when tests/sverif.rs reads it, then no `o` field is `-` for a function that has an oracle in tools/oracle.
2. Given each fresh row of both types, when the Rust result is compared with O, then it is inside the row bound.
3. Given a perturbed O value, when the check runs, then it fails.

KEY_TAIL: SVERIF-FIX-R2-2-DOC-ITEM-AUDIT
TITLE: Test per-item documentation contracts
SIZE: m
DEPENDS_ON: none
TEXT:
Findings F2 (D6.1-D6.5, D7.2). No ignored test turns on. Add a test in tests/sverif.rs that reads the public items and checks that each one states units, range, example and citation status, and the f32 evaluation policy. Change a doc comment only if the test shows a gap, and then in a separate row.
Files it may change: tests/sverif.rs, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every public item of src/, when the new test runs, then each item has a units, range, example and citation-status line.
2. Given a doc text with one such line removed, when the check runs, then it fails.

KEY_TAIL: SVERIF-FIX-R2-3-EXACT-COUNT-REPLAY
TITLE: Prove exact counts and flags in the replay helpers
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F3 (D7.3). No ignored test turns on. In tests/polygon_holes.rs the X bound adds `1e-6*scale` where the common helper adds `abs(x-o)`; counts and flags have no exact branch in tests/common/mod.rs. Add tests that show whether this lets a wrong count or flag pass, and record the result.
Files it may change: tests/polygon_holes.rs, tests/sverif.rs, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a polygon_holes row with a count off by one, when the replay runs, then it fails.
2. Given a row with a flag flipped, when the replay runs, then it fails.
3. Given an X value outside `bound + abs(x-o)`, when the replay runs, then it fails.

KEY_TAIL: SVERIF-FIX-R3-1-DOC-CONTRACT-GAPS
TITLE: Close the per-item documentation gaps
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2 (D6.1-D6.5, D7.2). No ignored test turns on; the test `every_public_item_states_the_documentation_contract` pins 142 of 143 items lacking a contract line. Add the units, range, example and citation-status lines to the doc comments and lower the pinned count to 0.
Files it may change: src/, tests/sverif.rs, docs/sverif/report.md
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every public item of src/, when the audit test runs, then no item lacks a units, range, example or citation-status line.
2. Given a doc text with one line removed, when the check runs, then it fails.

KEY_TAIL: SVERIF-FIX-R3-2-MATRIX-AND-GATE
TITLE: Show the D3-D5 matrices and clear the Octave gate step
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (D3, D4, D5, D7.4, D7.7). No ignored test turns on. Add tests that cover every conjunct of D3-D5 in both types and every field of every item, add a spiral_stair replay call, and find why the Octave package test fails in the gate.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each statement D3.1-D5.n, when the new tests run, then each is checked in f32 and f64.
2. Given spiral_stair, when its replay runs, then it compares every field.
3. Given the gate, when it runs, then the Octave replay step passes.

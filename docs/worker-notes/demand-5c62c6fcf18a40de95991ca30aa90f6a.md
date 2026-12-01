I will read the existing guide structure and README task groups, then add the remaining pages and guide index.
Examples will use the public Rust API and have matching tests in tests/doc_examples.rs.
I will verify local README and guide links and run the declared project gate.
The task plan, numerical implementation, fixtures, and deployment controls remain unchanged.
Four README task groups lack pages: volumes, roof intersections, sun shading, and circular arcs. Added navigation tests before writing those pages; the checkout index contains no code.
- 2026-12-01T18:00:25Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-5c62c6fcf18a40de95991ca30aa90f6a.md, tests/doc_examples.rs.
Navigation tests failed on the missing index and volume page as expected. Wrote four remaining pages and the complete index; copied eight Rust blocks into individual example tests.
All 20 documentation tests pass, including local-link resolution and README-to-index coverage. Running the complete declared gate next.
Full gate ended GATE GREEN, including no_std and microcontroller builds. A textual example check found rustfmt-added commas; synchronized new guide blocks with their formatted test bodies and verified all 18 blocks match.
Complete: four new guides cover all remaining README groups; index maps questions and synonyms to all 24 functions. All 20 documentation tests pass after final formatting, all 18 Rust blocks match tests, local links resolve, and the full gate is green.

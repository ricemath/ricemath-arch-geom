Implement the assistant function catalog and plain-language search questions from repository documentation.
Keep the supplied checker behavior, add packaged-resource validation, and integrate focused gate steps.
Use existing examples and provenance; do not edit core Rust or generated fixtures.
Run focused Python, packaging, and lint checks; the factory will run the full gate.

Read the API tables, page sections, packaging configuration, and gate environment; next extract documented argument metadata and establish the failing resource test.

The resource test fails as expected before assistant.json exists. The native C library builds; found 42 public geometry calls plus imported helpers that must be excluded using __all__.
- 2026-12-31T11:16:34Z launcher: no commit for 60 s; 319 s elapsed. Files changed so far: docs/assistant/functions.json, docs/worker-notes/demand-c0a95b4b83ed4ce7ac39cf55324b3a89.md, python/tests/test_assistant.py, tools/check_assistant.py.

Catalog draft covers 43 public functions across eight groups. Completing grouped input units, named result fields, real spreadsheet names, and natural-language search questions.

All 43 generated examples and all 43 search questions pass; checker self-test also passes. Added the wheel package-data entry and a gate part; next validate the installed wheel and focused lint checks.

The first mw-test invocation treated a Python path as a Rust filter and collected zero tests; retrying with an explicit Python pytest command. Direct catalog checks and lint remain green.

Built the offline abi3 wheel with assistant.json included. Direct tests passed; mw-test is Rust-specific here, so using explicit focused pytest commands for Python. Running the new gate part against the installed wheel now.

The new gate part passed: both checker modes report 43 functions and 43 questions, and all three installed-wheel tests pass. Source tests also pass; validating existing wheel packaging tests and final diff next.

Completed the 43-function catalog, 43 questions, executable checker, package data, resource tests, gate part and documentation. New gate part and source/installed tests pass; full gate intentionally deferred to the factory as required.

Final lint-standard check passed. The basics check initially lacked the generated bibliography page; ran the gate bibliography generation prerequisite and repeated the check. Existing installed-wheel packaging tests passed (7 tests).

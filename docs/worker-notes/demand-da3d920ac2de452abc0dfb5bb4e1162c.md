This attempt reviews the existing Python part 2 implementation and post-check findings.
I will reduce the change to the 400-line budget by reusing existing helpers.
I will run Python lint, focused tests, and the declared project gate.
The previous implementation is present; I preserved base exports and compacted added stub signatures to reduce patch churn.
Focused Python tests passed: 1,915 cases in 3.43 seconds; refurb produced no findings. Further compaction reuses native argument declarations.
Lint is clean after reusing native declarations and compacting stubs; the remaining work is reducing patch size and running the full gate.
The focused suite passed 1,940 tests. Refurb found one list iteration style issue; corrected it to tuple iteration. The full gate is running.
Focused part 2 tests pass (38 parameterized groups, 0.14 seconds); ruff and refurb pass. The C pointer conversion now preserves scalar type inference.
Stopped at the protected wasm export-count assertion (36 != 32); NEEDS_OWNER.json requests the scoped test exception. Python: 1,052 pass; C smoke: 322 checks; no_std tests, ruff, refurb, and generated-header check pass.

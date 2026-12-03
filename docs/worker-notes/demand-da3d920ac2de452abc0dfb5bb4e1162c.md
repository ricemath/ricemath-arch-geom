I will extend the existing ctypes factory for shade, stair, and volume.
I will check the C exports and add missing exports through the existing generator if needed.
I will add bit-level regression tests and error-detail checks, then run lint and the project gate.
The index is empty; direct reads show four missing C exports and a fixed part-1 function table.
Added initial missing-function tests before implementation; now extending the factory and C ABI.
- 2026-12-03T12:25:43Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: capi/include/ricemath_archgeom.h, capi/src/lib.rs, capi/tests/smoke.c, docs/worker-notes/demand-da3d920ac2de452abc0dfb5bb4e1162c.md, python/tests/test_part2.py.
Added all 15 bindings, their precision twins, structured inputs/results, and four missing C exports with smoke checks.
The C additions expose a stale assertion in forbidden wasm/src/lib.rs: it assumes four functions have no C export. I will finish authorized checks and report this scope blocker.
Python suite passed: 1915 tests in 3.33 s. C smoke passed: 322 checks. Resolving strict ruff details while the full gate runs.
Strict Python lint and formatting now pass. The initial gate found two C lint issues, both fixed; rerunning gate.
C clippy and lint checks now pass. Native replay covers every requested function and precision, including at least two distinct valid inputs each.
Final: all requested bindings and tests are written; Python strict lint/format pass, 1915 Python tests pass in 3.07 s, and C smoke passes 322 checks. The full gate stops at the protected WebAssembly export-count assertion (35 tests pass, 1 fails). NEEDS_OWNER.json requests the minimal scope exception and a larger line budget; no forbidden file was changed and GATE GREEN was not reached.

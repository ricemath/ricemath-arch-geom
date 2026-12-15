The current attempt fixes the reported 405-line stair port budget overrun. Read the repository plan and rules, then inspect the existing Ada stair changes.
Reduce added lines without changing behavior or removing test coverage.
Run the focused Ada checks and the declared project gate.
Removed the redundant Range_Error declaration and compacted expressions; focused Ada build and replay are running.
The port now adds 389 Ada lines versus the shade dependency; all tests remain, and the full gate is running.
The gate hit a read-only Staticcheck cache; retry with XDG_CACHE_HOME in target. Restore formatter-approved layout before the retry.
GNAT requires Range_Error's forward spec; retained it and removed duplicate assertions covered by Properties, Errors and Limit_Errors.
- 2026-12-15T09:59:13Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: ada/src/ricemath_arch_geom-stair.adb, ada/src/ricemath_arch_geom-stair.ads, ada/tests/stair_tests.adb, docs/worker-notes/demand-178be98ea32c497caafa1022f0b6f5cf.md.
Ada rebuild and formatter pass. The gate passed Go checks but stopped at git archive | tar with an invalid archive; run Ada replay directly.
Finished: 390 Ada lines plus 10 note lines meets 400; all 11 AUnit tests pass in 0.33 s, both builds pass; full gate remains blocked by the archive step.

Will reduce the existing Go volume implementation and tests to the 400-line budget.
Will preserve all seven ports, fixture replays, properties, and API coverage checks.
Will run focused Go tests and the declared gate; no git writes.
Consolidated nonnegative checks and reused positiveInputs; removed supplemental grid/prism tests beyond the requested Rust ports. All requested tests remain.
Focused race tests pass. Consolidating solid input validation and replay setup further to include the required work note within 400 lines.
Gate reached Go lint, then staticcheck could not write its default cache; rerunning with cache directories under /tmp.
Focused race tests pass after consolidation. Restored filepath.Clean required by gosec; rerunning the gate with writable caches.
Complete: 392 Go lines plus 8 work-note lines; all requested Rust test ports retained, focused race tests pass, and the full gate ends GATE GREEN.

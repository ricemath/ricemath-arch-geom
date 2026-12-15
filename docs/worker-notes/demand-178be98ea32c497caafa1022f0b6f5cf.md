The current attempt fixes the reported 405-line stair port budget overrun.
Read the repository plan and rules, then inspect the existing Ada stair changes.
Reduce added lines without changing behavior or removing test coverage.
Run the focused Ada checks and the declared project gate.
Removed the redundant Range_Error declaration and compacted expressions; focused Ada build and replay are running.
The port now adds 389 Ada lines versus the shade dependency; all tests remain, and the full gate is running.
The gate hit a read-only Staticcheck cache; retry with XDG_CACHE_HOME in target. Restore formatter-approved layout before the retry.
GNAT requires Range_Error's forward spec; retained it and removed duplicate assertions covered by Properties, Errors and Limit_Errors.

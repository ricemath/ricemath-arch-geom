Investigate the retained Perl example failure and current task implementation.
Keep changes within the named task files, plus this required work record.
Reproduce the failure, correct its cause, and run Perl checks and tools/gate.sh.
Verify documentation stays synchronized and distribution tests leave no artifacts.
Reproduced the review's compile-time FFI failure; runtime loading fixes it without changing output. Focused documentation and distribution tests pass (83 assertions); added a child syntax-check regression that blocks FFI loading. Running the full gate next.

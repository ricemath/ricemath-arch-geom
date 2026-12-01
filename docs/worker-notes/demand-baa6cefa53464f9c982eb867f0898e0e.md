Implement the first C ABI crate for the 14 pitch, roof, volume and arc functions.
Read the plan and repository rules, preserve core implementations, and use stateless error codes.
Start with failing crate tests, then implement wrappers and verify bit equality, layout and errors.
Run focused tests, the no_std build, lint checks and the project gate before finishing.
Confirmed core signatures and behavior unchanged from the named base; first test failed without wrappers, then passed with the ABI implementation. Adding complete precision, layout and error coverage next.
Added tests for bit parity of all 14 functions in both precisions, failure outputs, error aliases and null ordering, panic containment, and C sizes/offsets. Running focused tests and workspace clippy.
Focused tests (17) and Clippy pass without lint exceptions. The host no_std rustc invocation still requested static/shared artifacts and failed for lack of a host panic handler; checking the rlib-only invocation and firmware target next.
Both no_std checks pass with warnings denied: host rlib and thumbv7em-none-eabihf staticlib (panic=abort). Full gate has passed fixture/spec, formatting, Clippy and lint checks and is running all existing Rust tests.
Finished: all 17 ABI unit tests, workspace Clippy, host no_std rlib, firmware no_std staticlib and the full project gate pass; the gate ends GATE GREEN. Exact base comparisons confirm only the requested root edits and unchanged core functions; no lint exceptions added.

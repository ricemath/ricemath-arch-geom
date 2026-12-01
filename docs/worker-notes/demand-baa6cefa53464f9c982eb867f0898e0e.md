Implement the first C ABI crate for the 14 pitch, roof, volume and arc functions.
Read the plan and repository rules, preserve core implementations, and use stateless error codes.
Start with failing crate tests, then implement wrappers and verify bit equality, layout and errors.
Run focused tests, the no_std build, lint checks and the project gate before finishing.
Confirmed core signatures and behavior unchanged from the named base; first test failed without wrappers, then passed with the ABI implementation. Adding complete precision, layout and error coverage next.
Added tests for bit parity of all 14 functions in both precisions, failure outputs, error aliases and null ordering, panic containment, and C sizes/offsets. Running focused tests and workspace clippy.
Focused tests (17) and Clippy pass without lint exceptions. The host no_std rustc invocation still requested static/shared artifacts and failed for lack of a host panic handler; checking the rlib-only invocation and firmware target next.

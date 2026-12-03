Fix post-check type errors and reduce the existing part 2 change to 400 added lines.
Reuse binding helpers and existing test support; retain all function and error coverage.
Run focused Python checks and the project gate; leave git writes to the launcher.
Focused Python suite passes: 1915 tests in 3.33 seconds. Type fixes are in place; checking lint and final line budget before the gate.
Gate reaches Rust tests but fails wasm c_exports_and_appended_names: the test assumes four functions have no C export. Checking scope-safe resolution; wasm edits are forbidden.
Final: both reported type errors fixed, duplicated code reduced, Python tests and lint pass. Gate blocked by forbidden Wasm assertion change; NEEDS_OWNER.json records the exact proposed fix.

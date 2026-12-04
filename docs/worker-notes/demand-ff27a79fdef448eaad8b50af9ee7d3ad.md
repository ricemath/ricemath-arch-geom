Wrote excel/ (package.json, tsconfig.json, eslint.config.mjs, src/engine.ts, src/functions.ts, tests/dispatch.test.ts), the Excel steps of tools/gate.sh, and AGENTS.md item 9.
The existing gate copies the wasm module to target/wasm/arch-geom.wasm, so step (e) uses that path, not the one named in the task.
Built the wasm module with cargo. The sandbox refused every `node` and gate run (approval needed), so the tests, tsc, eslint and prettier are NOT run.
Wrapper error codes are the strings `invalid_input` and `not_finite`; both map to #NUM!, anything else to #VALUE!.

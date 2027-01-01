I will inspect the existing wasm generator and number-form contract before changing code.
I will preserve existing function behavior and generate forms from the shared table.
I will add focused coverage and boundary checks and run the relevant gate steps.
The full gate is reserved for the factory under the session instructions.
The table and C ratio header exist; wasm has no form generator. Added the coverage and boundary test first; it cannot run yet because the wasm artifact is absent. Next: generate methods and bridge exact inputs through the existing owned ABI buffer.
Generated F32/Ratio metadata and declarations. Added the exact-input ABI bridge and exact core dispatch; rounded integer inputs retain the core refusal policy. The first wasm build is running; Excel's coverage list now explicitly excludes the JS-only form endings.
The first build found unreachable public exports in the private module; moved the ABI export to the existing root macro. TypeScript passed. Ruff found formatting issues in the generator; corrected them. Corrected exact dispatch to use published IDs rather than JavaScript member order.
The wasm build passes. Fixed Node's test-runner argument handling in the gate step. Expanded example coverage to include packed and structured F32 inputs and existing fixture examples where the shared table has none; running forms, declaration parity and unchanged plain replay.
Plain replay passed all 4,532 rows with equal bits and declarations match all 126 members. Integer/exact/overflow boundary tests passed. Corrected the test reference to round packed arrays element by element; added fixture record generation to the standalone form gate step.
Rust clippy, rustfmt, TypeScript, lint-standard and Ruff checks now pass. Form coverage reached helper-only rows; excluded rows that have neither form in the shared table. Existing polygon, README and uncertainty tests are running, followed by Excel consumer tests.

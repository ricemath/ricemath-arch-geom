Review the MATLAB slice-wrapper implementation and the reported generator type errors.
Keep the existing task scope and generated wrapper behavior intact.
Fix typing at the generator data model, then run focused checks and tools/gate.sh.
Confirmed the five slice wrappers and Octave tests are already present; the shared MATLAB helper and runner were deleted upstream, so their deletions stay intact.
Reproducing the generator typing failures before replacing its untyped function metadata with an explicit typed record.
Typed function metadata resolves the reported object/string errors; checking the additional nullable output-type issue found by local Pyright.
The project gate is running; Octave, mkoctfile, miss_hit, clang-tidy and cppcheck are available for direct MATLAB validation.
Pyright metadata fix is complete, including rejecting signatures without an output parameter; generated files remain unchanged.
Built the Octave MEX gateway directly and started test_shapes; the gate has passed Rust and shared lint checks so far.
Focused checks passed: Pyright zero errors, generator --check, empty --list-skipped, Ruff, miss_hit, and all 3 Octave test blocks.
The gate has passed default/no_std Rust tests, docs, C ABI checks and examples; Go checks are in progress.
Direct MATLAB C checks passed: strict GCC, clang-tidy with repository configuration, and cppcheck; no actionable diagnostics.
No generated output changed from the typing fix; preserving the prior gateway implementation and deleted MATLAB helper/runner paths.

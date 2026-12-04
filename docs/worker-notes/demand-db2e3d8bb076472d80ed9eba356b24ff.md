I will inspect the plan and MATLAB gateway, then write the five shape-wrapper tests first.
I will finish the slice and buffer bindings within the named MATLAB and generator paths.
I will run the focused MATLAB checks and the project gate, recording results here.
The initial Octave tests fail because the shape wrappers are absent; the merged base also deleted the dispatcher and runner, so generated wrappers will call MEX directly.
The generator now describes all header functions and emits slice-aware thunk signatures; holes use a cell vector and struct inputs expand to their named scalar fields.
The first MEX build and both Octave test blocks pass; generator check passes and skipped output is empty. Next I will extend edge cases and run C lint plus the unchanged project gate.

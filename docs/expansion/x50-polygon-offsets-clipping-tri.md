# X50: polygon offsets, clipping, triangulation

Status on the head of this branch. Nothing was built. Source and test files are unchanged.

## Search result

A search of `src/` for offset, clip and triangulation finds no polygon function for them.
`src/polygon.rs` has area, centroid and hole functions. `src/volume.rs` takes a triangle as input
but does not split a polygon. `src/shade.rs` has a local `clip` closure that limits a number to a
range; it is not polygon clipping.

## Already present

- None of the three functions.

## Left out, with the reason

- Polygon offset (wall thickness, inward and outward): not built.
- Polygon clipping (polygon against polygon or half-plane): not built.
- Polygon triangulation (ear clipping or a similar published method): not built.

Reasons:

1. AGENTS.md section 2: fixtures come only from `tools/oracle/gen_fixtures.py`, and a row may not change
   `tools/` or `tests/fixtures/`. New functions need independent reference values, so the generator
   needs new definitions. This row may not add them, and this run is offline (no mpmath).
2. AGENTS.md section 3.1: a function row edits only its own module file, test file and spec file and adds
   nothing to `src/lib.rs`. A new module cannot be wired in by this row, and a new function needs its own
   row with a stub module doc that gives the signatures.
3. AGENTS.md section 3.4: no allocation in `src/`. Offset, clipping and triangulation give a result
   polygon or triangle list of variable length. A signature with caller-supplied output buffers
   is a design choice for the owner. It is not agreed.
4. PLAN.md (line 52 and "Later (not 0.1)") lists these as later work, with no decision to drop them.
   No licence blocks them.

Next step: an owner-approved row that adds oracle definitions in `tools/oracle/formulas.py`, then a stub in
`spec/` and a module in `src/` with output-buffer signatures. No signature is proposed here.

C and wasm/TypeScript (row X50-C): the Rust part lists nothing built, so no C ABI or wasm export was added for this part.

Go (row X50-GO): the Rust part lists nothing built, so no Go function or test was added for this part.

Python (row X50-PY): the Rust part lists nothing built, so no ctypes or pyo3 binding was added for this part.

Ada and Perl (row X50-ADAPL): the Rust part lists nothing built, so no Ada port, Perl binding or test was added for this part.

MATLAB/Octave and Excel (row X50-MLXL): the Rust part lists nothing built, so no MATLAB, Octave, Office.js or XLL function was added for this part.

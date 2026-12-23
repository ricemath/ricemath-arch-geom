# X51: rafter backing/side cuts, framing lists, combined overhang+fin, window-grid shaded area

Status on the head of this branch. Nothing was built. The repository has no such part.
Source and test files are unchanged.

## Search result

A search of `src/` for rafter, backing, side cut, framing, fin and shaded finds only:
`rafter_length` (`src/pitch.rs`, seed), the hip/valley and corner functions in `src/roof.rs`, and the
infinite overhang, infinite fin and finite overhang functions in `src/shade.rs`.
There is no rafter backing or side cut, no framing list and no combined overhang+fin function
(`src/shade.rs` has no window-grid area for them).

## Already present

- None of the four functions.

## Left out, with the reason

- Rafter backing (bevel) and side cut angles: not built.
- Roof framing lists (rafter count, lengths, cut list): not built.
- Combined overhang + fin shading: not built.
- Shaded area of a window grid: not built.

Reasons:

1. AGENTS.md section 2: fixtures come only from `tools/oracle/gen_fixtures.py`; a row may not change
   `tools/` or `tests/fixtures/`. New functions need independent reference values, so the generator needs
   new definitions. This row may not add them, and this run is offline (no mpmath).
2. AGENTS.md section 3.1: a function row adds nothing to `src/lib.rs`, so a new public item cannot be
   exported, and each function needs its own row with a stub module doc that gives the signatures.
3. AGENTS.md section 3.4: no allocation in `src/`. Framing lists and window-grid results have variable
   length; output-buffer signatures are an owner design choice, not agreed.
4. PLAN.md (rows 5 and 6) lists these as later work. No decision or licence drops them.

Next step: an owner-approved row that adds oracle definitions in `tools/oracle/formulas.py`, then stubs in
`spec/` and signatures. No signature is proposed here.

C and wasm/TypeScript (row X51-C): the Rust part lists nothing built, so no C ABI or wasm export was added for this part.

Go (go/, row X51-GO): the Rust part lists nothing built, so no Go function was added for this part.

Python (row X51-PY): the Rust part lists nothing built, so no ctypes or pyo3 support was added for this part.

Ada and Perl (row X51-ADAPL): the Rust part lists nothing built, so no Ada function (ada/) or Perl binding (perl/) was added for this part.

MATLAB/Octave and Excel (Office.js and XLL) (row X51-MLXL): the Rust part lists nothing built, so no MATLAB, Octave or Excel function was added for this part.

## Native ports update

Go now provides the Rust stair winders, headroom and landings functions and the rafter cuts,
hip roof framing, overhang with fins and window grid shading functions. Tests read the
reference tables in place for both float types. Ada has the same nine native functions in
`Ricemath_Arch_Geom.Expansion`, with reference replay and checked examples. WebAssembly
and Excel ports remain for the continuation.

## C bindings update

C, Java, Python and Fortran expose the nine functions. Perl now exposes both precisions
with exact reference replay. The named WebAssembly methods and Excel Office add-in
provide all nine functions, including framing lists and window-grid areas.

Java, MATLAB/Octave, R and COBOL now include the nine C binding functions and reference replay.
The XLL also provides all nine functions with strict header coverage.

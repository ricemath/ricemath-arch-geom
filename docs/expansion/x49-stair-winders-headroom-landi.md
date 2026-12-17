# X49: stair winders, headroom, landings; ramp cross slopes

Status on the head of this branch. Nothing was built. Source and test files are unchanged.

## Already present

- Ramp cross slope: `resultant_slope<T: Float>(running: T, cross: T) -> Result<T, Error>` in `src/ramp.rs`
  combines perpendicular running and cross slopes. `curved_ramp_slopes` in `src/ramp.rs` also gives slopes
  of a curved ramp. (PLAN.md line 49 says "cross slopes are later"; the code has this resultant.)
- Ramp landings: `ramp_layout` and `ramp_check` in `src/ramp.rs` lay out and check level landings.
- Spiral stair headroom: `spiral_stair_layout` in `src/stair.rs` gives `rise_per_turn`. The doc of that
  function says the clear headroom is `rise_per_turn` minus the tread thickness, which the function does not know.

## Left out, with the reason

- Stair winders (winder tread geometry): not built.
- Stair headroom of a straight or winder flight (clear height along the flight): not built.
- Stair landings (landing between flights of a stair): not built.

Reasons:

1. AGENTS.md section 2: fixtures come only from `tools/oracle/gen_fixtures.py`, and a row may not change
   `tools/` or `tests/fixtures/`. A new function needs independent reference values, and the generator
   would need new definitions. This row may not add them, and this run is offline (no mpmath).
2. AGENTS.md section 3.1: a function row edits only its own module file, test file and spec file. A new
   stair function needs its own row with a stub module doc that gives the signatures.
3. PLAN.md ("Later (not 0.1)") lists winders and stair headroom as later work, with no decision to drop them.
   AGENTS.md section 1.4 (owner decision D13) bars code limits, so any check must take limits from the caller.

Next step: an owner-approved row that adds oracle definitions in `tools/oracle/formulas.py`, then
a stub in `spec/` and `src/stair.rs`. No signature is proposed here, because none is agreed.

C and wasm/TypeScript part: the Rust row built no new public function, so nothing was added to `capi/` or `wasm/` for X49.

Go part: the Rust row built no new public function, so nothing was added to `go/` for X49.
Python part: the Rust row built no new public function, so nothing was added to `python/` (ctypes or pyo3) for X49.
Ada and Perl part: the Rust row built no new public function, so nothing was added to the Ada port or the Perl binding for X49.
MATLAB/Octave and Excel (Office.js and XLL) part: the Rust row built no new public function, so nothing was added to `matlab/`, `excel/` or `excel-xll/` for X49.

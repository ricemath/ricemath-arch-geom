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

## Update: built in Rust (ARCHGEOM-STAIRS-RS)

The Rust crate now has these items (modules `stair_winder` and `stair_headroom`; specs `spec/stair_winder.yaml`
and `spec/stair_headroom.yaml`; reference values from `tools/oracle/gen_stair_winder.py` and
`tools/oracle/gen_stair_headroom.py`). The "Left out" list above is out of date. Signatures for later language tasks:

- `pub struct WinderTread<T> { narrow_width, walkline_width, wide_width, area }` (all `T`)
- `pub fn winder_tread<T: Float>(angle: T, inner_distance: T, stair_width: T, walkline_distance: T) -> Result<WinderTread<T>, Error>`
- `pub struct FlightClearance<T> { vertical, normal }` (both `T`)
- `pub fn flight_clear_height<T: Float>(total_rise: T, total_run: T, opening_start: T, opening_height: T) -> Result<FlightClearance<T>, Error>`
- `pub fn winder_clear_height<T: Float>(turn: T, winder_rise: T, opening_angle: T, opening_height: T) -> Result<T, Error>`
- `pub fn headroom_opening_start<T: Float>(total_rise: T, total_run: T, opening_height: T, min_clear: T) -> Result<T, Error>`
- `pub struct LandingLayout<T> { risers: u32, flights: u32, landings: u32, risers_longest: u32, risers_shortest: u32, riser: T, landing_height: T, total_run: T }`
- `pub fn stair_landings<T: Float>(total_rise: T, max_riser: T, max_flight_rise: T, tread_depth: T, landing_depth: T) -> Result<LandingLayout<T>, Error>`

Left out, with the reason: a winder layout that divides a turn into several treads with a kite or dancing
shape (needs a shape rule that the caller must choose, not a derived constant); a landing with a turn
(quarter or half landing) in plan, which needs a plan layout, not a count. No building-code value is used.
Other languages (`capi/`, `wasm/`, `go/`, `python/` and the rest) are not changed by this task.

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

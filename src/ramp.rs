//! Ramps: the layout of a ramp with equal runs and landings, and a check of a ramp run against
//! a slope and a rise that the caller gives.
//!
//! Status: planned. Row `RAMP-LAYOUT-AND-CHECK` writes this module and its test file
//! `tests/ramp.rs`, and sets `status: implemented` in `spec/ramp.yaml`. Nothing else is in this
//! file yet.
//!
//! Items to write (keep each signature, each field and each field order exactly; the spec file
//! holds the formulas, the input rules, the citations and the routes). Each struct has
//! `#[derive(Clone, Copy, Debug, PartialEq)]` (`RampCheck` also `Eq`) and a doc line on each
//! field:
//!
//! ```text
//! pub struct RampLayout<T> { pub runs: u32, pub run_rise: T, pub run_length: T,
//!                            pub slope_length: T, pub total_length: T, pub angle: T }
//! pub struct RampCheck { pub slope_ok: bool, pub rise_ok: bool }
//! impl RampCheck { #[must_use] pub fn all_ok(&self) -> bool }   (both flags together)
//! pub fn ramp_layout<T: Float>(total_rise: T, max_slope: T, max_run_rise: T, landing: T) -> Result<RampLayout<T>, Error>
//! pub fn ramp_check<T: Float>(rise: T, run: T, max_slope: T, max_run_rise: T) -> Result<RampCheck, Error>
//! ```
//!
//! A ramp climbs `total_rise` in `runs` equal runs at the slope `max_slope` (rise / horizontal
//! run), each run at most `max_run_rise` high, with a level landing of horizontal length
//! `landing` between two runs (no landing at the ends). `run_length` is the horizontal length
//! of one run, `slope_length` its length along the slope, `total_length` the horizontal length
//! of the runs and the landings between them, `angle` the angle of the slope. The slope and
//! rise limits are inputs of the caller; the crate holds no recommended value. Method (the
//! fixtures were measured with this operation order):
//!
//! ```text
//! ramp_layout:
//!     q = total_rise / max_run_rise;  n = ceil(q).max(1)
//!     runs = n.to_count()   (None: InvalidInput "max_run_rise", "gives more than 16 777 216 runs")
//!     run_rise = total_rise / n;  run_length = run_rise / max_slope
//!     slope_length = run_length.hypot(run_rise)
//!     total_length = n * run_length + (n - 1) * landing
//!     angle = max_slope.atan()
//!     NotFinite when one of the T fields is not finite
//! ramp_check:
//!     slope_ok = rise / run <= max_slope;  rise_ok = rise <= max_run_rise
//! ```
//!
//! Inputs, in this order. `ramp_layout`: `total_rise`, `max_slope`, `max_run_rise` finite
//! and greater than 0, `landing` finite and >= 0. `ramp_check`: `rise`, `run`, `max_slope`, `max_run_rise`
//! finite and > 0. `InvalidInput` with the argument name.
//!
//! Fixture rows: `ramp_layout` (`args` = `total_rise,max_slope,max_run_rise,landing`; `index` 0
//! to 5 in the field order; the count is a whole number), `ramp_check` (`args` =
//! `rise,run,max_slope,max_run_rise`; `index` 0 `slope_ok`, 1 `rise_ok`, 2 `all_ok()`, 1 for
//! true and 0 for false).
//!
//! Use the crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative, finite}` for the input checks and the result checks, and
//! `Float::to_count` for the count. No slice indexing in `src/` (the lint `indexing_slicing`
//! is an error).

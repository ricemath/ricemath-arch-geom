//! Straight stairs: the layout of a flight from the total rise, and a check of a riser and a
//! tread against limits that the caller gives.
//!
//! Status: planned. Row `STAIR-LAYOUT-AND-CHECK` writes this module and its test file
//! `tests/stair.rs`, and sets `status: implemented` in `spec/stair.yaml`. Nothing else is in
//! this file yet.
//!
//! Items to write (keep each signature, each field and each field order exactly; the spec file
//! holds the formulas, the input rules, the citations and the routes). Each struct has
//! `#[derive(Clone, Copy, Debug, PartialEq)]` (`StairCheck` also `Eq`) and a doc line on each
//! field:
//!
//! ```text
//! pub struct StairLayout<T> { pub risers: u32, pub riser: T, pub treads: u32, pub total_run: T,
//!                             pub angle: T, pub nosing_line: T, pub step_sum: T }
//! pub struct StairLimits<T> { pub riser_min: T, pub riser_max: T, pub tread_min: T,
//!                             pub tread_max: T, pub step_sum_min: T, pub step_sum_max: T }
//! pub struct StairCheck { pub riser_ok: bool, pub tread_ok: bool, pub step_sum_ok: bool }
//! impl StairCheck { #[must_use] pub fn all_ok(&self) -> bool }   (the three flags together)
//! pub fn stair_layout<T: Float>(total_rise: T, max_riser: T, tread: T) -> Result<StairLayout<T>, Error>
//! pub fn stair_check<T: Float>(riser: T, tread: T, limits: &StairLimits<T>) -> Result<StairCheck, Error>
//! ```
//!
//! A straight flight from floor to floor has `risers` equal risers and `treads = risers - 1`
//! treads (the upper floor is the last step). `riser` is the height of one riser, `total_run`
//! the horizontal length of the treads, `angle` the angle of the pitch line, `nosing_line` the
//! length of the line through the nosings over the treads, `step_sum` the value `2 R + T` that
//! many stair rules compare (the caller gives its range; the crate holds no recommended value).
//! Method (the fixtures were measured with this operation order):
//!
//! ```text
//! stair_layout:
//!     q = total_rise / max_riser;  n = ceil(q).max(1)
//!     risers = n.to_count()   (None: InvalidInput "max_riser", "gives more than 16 777 216 risers")
//!     riser = total_rise / n;  t = n - 1;  treads = t.to_count()
//!     total_run = t * tread;  angle = riser.atan2(tread);  nosing_line = t * riser.hypot(tread)
//!     step_sum = TWO * riser + tread
//!     NotFinite when one of the T fields is not finite
//! stair_check:
//!     s = TWO * riser + tread
//!     riser_ok = riser_min <= riser && riser <= riser_max    (limits are inclusive)
//!     tread_ok = tread_min <= tread && tread <= tread_max
//!     step_sum_ok = step_sum_min <= s && s <= step_sum_max
//! ```
//!
//! Inputs, in this order. `stair_layout`: `total_rise`, `max_riser`, `tread` finite and > 0
//! (`InvalidInput` with the argument name). `stair_check`: `riser`, `tread` finite and > 0;
//! then `riser_min`, `riser_max`, `tread_min`, `tread_max`, `step_sum_min`, `step_sum_max`
//! each finite and >= 0 (`InvalidInput` with the field name), and a max less than its min gives
//! `InvalidInput` with the name of the max (`"must not be less than the min"`).
//!
//! Fixture rows: `stair_layout` (`args` = `total_rise,max_riser,tread`; `index` 0 to 6 in the
//! field order; the counts are whole numbers), `stair_check` (`args` = `riser,tread,` then the
//! six limits in the field order; `index` 0 `riser_ok`, 1 `tread_ok`, 2 `step_sum_ok`, 3
//! `all_ok()`, 1 for true and 0 for false).
//!
//! Use the crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative, finite}` for the input checks and the result checks, and
//! `Float::to_count` for the counts. No slice indexing in `src/` (the lint `indexing_slicing`
//! is an error).

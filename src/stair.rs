//! Straight stair layouts and checks against limits supplied by the caller.
//!
//! A flight has equal risers and one fewer tread than risers: the upper floor is the last
//! step. Lengths use one caller-selected unit; angles are in radians. No limit is built in.
//! Counts use `ceil(total_rise / max_riser).max(1)` and are at most 2^24.

use crate::error::{Error, check_nonnegative, check_positive, finite, invalid};
use crate::float::Float;

/// The geometry of a straight flight with equal risers.
///
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Range: finite values; the checks of the function reject any other input.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StairLayout<T> {
    /// Number of equal risers, including the rise to the upper floor.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub risers: u32,
    /// Height of each riser.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub riser: T,
    /// Number of treads, one fewer than the number of risers.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub treads: u32,
    /// Horizontal length of all treads.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub total_run: T,
    /// Angle of the pitch line, in radians.
    ///
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub angle: T,
    /// Length along the nosings over the treads.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub nosing_line: T,
    /// The value `2 * riser + tread`.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub step_sum: T,
}

/// Inclusive ranges supplied by the caller for a riser, tread and their step sum.
///
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StairLimits<T> {
    /// Smallest permitted riser height.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub riser_min: T,
    /// Largest permitted riser height.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub riser_max: T,
    /// Smallest permitted tread length.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub tread_min: T,
    /// Largest permitted tread length.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub tread_max: T,
    /// Smallest permitted value of `2 * riser + tread`.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub step_sum_min: T,
    /// Largest permitted value of `2 * riser + tread`.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub step_sum_max: T,
}

/// Results of the three inclusive comparisons against caller limits.
///
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Range: finite values; the checks of the function reject any other input.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StairCheck {
    /// Whether the riser lies in its supplied range.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub riser_ok: bool,
    /// Whether the tread lies in its supplied range.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub tread_ok: bool,
    /// Whether `2 * riser + tread` lies in its supplied range.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub step_sum_ok: bool,
}

impl StairCheck {
    /// Returns `riser_ok && tread_ok && step_sum_ok`.
    ///
    /// # Usage
    ///
    /// Use this to require all three flags from [`stair_check`] to pass together.
    /// Read the individual flags instead when you need to identify a failed comparison.
    /// The flags have no units or numeric ranges; this method does not validate geometry.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_arch_geom::StairCheck;
    /// let check = StairCheck { riser_ok: true, tread_ok: true, step_sum_ok: false };
    /// assert!(!check.all_ok());
    /// ```
    ///
    /// # See also
    ///
    /// [`stair_check`] computes the flags from geometry and caller limits.
    ///
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    #[must_use]
    pub fn all_ok(&self) -> bool {
        self.riser_ok && self.tread_ok && self.step_sum_ok
    }
}

/// Lays out a flight with `n = ceil(total_rise / max_riser).max(1)` equal risers.
///
/// The riser is `total_rise / n`; with `t = n - 1` treads, the run is `t * tread`, the
/// angle is `atan2(riser, tread)`, the nosing line is `t * hypot(riser, tread)`, and the
/// step sum is `2 * riser + tread`.
///
/// # Usage
///
/// Use this to choose equal risers from a total rise; use [`stair_check`] to check a
/// chosen riser and tread against your limits. `total_rise`, `max_riser` and `tread`
/// must be finite and positive lengths in the same unit. Returned lengths use that unit;
/// `angle` is in radians. Counts are limited to 2^24, including for `f64`.
/// A flight with one riser has zero treads and zero run; do not count the upper floor
/// as another tread or mix length units.
///
/// # Errors
///
/// [`Error::InvalidInput`] names a nonfinite or nonpositive input, checked in argument
/// order. A count above 16 777 216 gives `InvalidInput` naming `"max_riser"`.
/// [`Error::NotFinite`] means a result field is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::stair_layout;
/// let flight = stair_layout(2800.0_f64, 175.0, 280.0).unwrap();
/// assert_eq!(flight.risers, 16);
/// assert_eq!(flight.treads, 15);
/// ```
///
/// # See also
///
/// [`stair_check`] checks the resulting riser and a tread against caller limits.
/// [`crate::ramp_layout`] lays out sloped runs with landings instead of steps.
///
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub fn stair_layout<T: Float>(
    total_rise: T,
    max_riser: T,
    tread: T,
) -> Result<StairLayout<T>, Error> {
    check_positive("total_rise", total_rise)?;
    check_positive("max_riser", max_riser)?;
    check_positive("tread", tread)?;
    let q = total_rise / max_riser;
    let n = q.ceil().max(T::ONE);
    let count_error = || invalid("max_riser", "gives more than 16 777 216 risers");
    let risers = n.to_count().ok_or_else(count_error)?;
    let riser = total_rise / n;
    let t = n - T::ONE;
    let treads = t.to_count().ok_or_else(count_error)?;
    let total_run = t * tread;
    let angle = riser.atan2(tread);
    let nosing_line = t * riser.hypot(tread);
    let step_sum = T::TWO * riser + tread;
    Ok(StairLayout {
        risers,
        riser: finite(riser)?,
        treads,
        total_run: finite(total_run)?,
        angle: finite(angle)?,
        nosing_line: finite(nosing_line)?,
        step_sum: finite(step_sum)?,
    })
}

/// Checks a riser, tread and `s = 2 * riser + tread` against inclusive caller limits.
///
/// Each flag is `min <= value && value <= max`.
///
/// # Usage
///
/// Use this to check chosen dimensions; use [`stair_layout`] to compute equal risers.
/// `riser` and `tread` must be finite and positive lengths in the same unit.
/// All fields of `limits` use that unit and must be finite and nonnegative, with each
/// minimum at most its maximum. Boundaries pass; an out-of-range dimension returns
/// a false flag, not an error. Supply your own limits and keep their units consistent.
///
/// # Errors
///
/// [`Error::InvalidInput`] names a nonfinite or nonpositive riser or tread, or a
/// nonfinite or negative limit, checked in that order and then in field order.
/// A maximum below its minimum names that maximum with reason
/// `"must not be less than the min"`.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::{StairLimits, stair_check};
/// let limits = StairLimits {
///     riser_min: 1.0, riser_max: 2.0, tread_min: 2.0, tread_max: 4.0,
///     step_sum_min: 4.0, step_sum_max: 8.0,
/// };
/// assert!(stair_check(2.0_f64, 3.0, &limits).unwrap().all_ok());
/// ```
///
/// # See also
///
/// [`stair_layout`] computes a flight from total rise, maximum riser and tread.
/// [`StairCheck::all_ok`] combines the three comparison flags.
///
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub fn stair_check<T: Float>(
    riser: T,
    tread: T,
    limits: &StairLimits<T>,
) -> Result<StairCheck, Error> {
    check_positive("riser", riser)?;
    check_positive("tread", tread)?;
    for (min_name, min, max_name, max) in [
        ("riser_min", limits.riser_min, "riser_max", limits.riser_max),
        ("tread_min", limits.tread_min, "tread_max", limits.tread_max),
        (
            "step_sum_min",
            limits.step_sum_min,
            "step_sum_max",
            limits.step_sum_max,
        ),
    ] {
        check_nonnegative(min_name, min)?;
        check_nonnegative(max_name, max)?;
        if max < min {
            return Err(invalid(max_name, "must not be less than the min"));
        }
    }
    let s = T::TWO * riser + tread;
    Ok(StairCheck {
        riser_ok: limits.riser_min <= riser && riser <= limits.riser_max,
        tread_ok: limits.tread_min <= tread && tread <= limits.tread_max,
        step_sum_ok: limits.step_sum_min <= s && s <= limits.step_sum_max,
    })
}

/// The geometry of a spiral flight with equal risers around one turn.
///
/// Angles are in radians; lengths use the caller's unit. The walkline is the path at
/// `walkline_radius` from the spiral's centre.
///
/// Range: finite values; the checks of the function reject any other input.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpiralStairLayout<T> {
    /// Number of equal risers, including the rise to the upper floor.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub risers: u32,
    /// Height of each riser.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub riser: T,
    /// Number of treads, one fewer than the number of risers.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub treads: u32,
    /// Angle turned by each tread, in radians.
    ///
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub tread_angle: T,
    /// Arc length of one tread along the walkline.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub walkline_tread: T,
    /// Angle of the walkline chord over one tread, in radians.
    ///
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub walkline_angle: T,
    /// Height rise of one full turn, `riser * (TAU / tread_angle)`.
    ///
    /// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
    /// Range: finite values; the checks of the function reject any other input.
    /// Example: a worked call is in the tests of this crate (`tests/`).
    /// Citation status: none cited; no source text was read (read: none).
    /// Evaluation policy: computed in the caller's type, `f32` or `f64`.
    pub rise_per_turn: T,
}

/// Lays out a spiral flight with `n = ceil(total_rise / max_riser).max(1)` equal risers.
///
/// Module order: `riser = total_rise / n`, `treads = n - 1`, `tread_angle = turn / treads`,
/// `walkline_tread = walkline_radius * tread_angle` (arc length),
/// `walkline_angle = atan2(riser, walkline_tread)`, and
/// `rise_per_turn = riser * (TAU / tread_angle)`. The headroom is `rise_per_turn` minus
/// the tread thickness, which this function does not know.
///
/// # Usage
///
/// Use this to lay out a spiral flight from total rise, maximum riser, the total turn and
/// the walkline radius. Check the riser and walkline tread with [`stair_check`] against your
/// limits. All inputs must be finite and positive, in one length unit; `turn` is in radians.
/// Counts are limited to 2^24, including for `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names a nonfinite or nonpositive input, checked in argument
/// order. A count above 16 777 216 gives `InvalidInput` naming `"max_riser"`, and so does a
/// single riser, which has no tread. [`Error::NotFinite`] means a result field is not finite
/// in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::stair::spiral_stair_layout;
/// let flight = spiral_stair_layout(3.0_f64, 1.0, 4.0, 1.0).unwrap();
/// assert_eq!(flight.risers, 3);
/// assert_eq!(flight.treads, 2);
/// ```
///
/// # See also
///
/// [`stair_check`] checks the riser and the walkline tread against caller limits.
/// [`stair_layout`] lays out straight flights.
///
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub fn spiral_stair_layout<T: Float>(
    total_rise: T,
    max_riser: T,
    turn: T,
    walkline_radius: T,
) -> Result<SpiralStairLayout<T>, Error> {
    check_positive("total_rise", total_rise)?;
    check_positive("max_riser", max_riser)?;
    check_positive("turn", turn)?;
    check_positive("walkline_radius", walkline_radius)?;
    let n = (total_rise / max_riser).ceil().max(T::ONE);
    let count_error = || invalid("max_riser", "gives more than 16 777 216 risers");
    let risers = n.to_count().ok_or_else(count_error)?;
    let t = n - T::ONE;
    if t < T::ONE {
        return Err(invalid("max_riser", "gives one riser with no tread"));
    }
    let treads = t.to_count().ok_or_else(count_error)?;
    let riser = total_rise / n;
    let tread_angle = turn / t;
    let walkline_tread = walkline_radius * tread_angle;
    let walkline_angle = riser.atan2(walkline_tread);
    let rise_per_turn = riser * (T::TAU / tread_angle);
    Ok(SpiralStairLayout {
        risers,
        riser: finite(riser)?,
        treads,
        tread_angle: finite(tread_angle)?,
        walkline_tread: finite(walkline_tread)?,
        walkline_angle: finite(walkline_angle)?,
        rise_per_turn: finite(rise_per_turn)?,
    })
}

//! Straight stair layouts and checks against limits supplied by the caller.
//!
//! A flight has equal risers and one fewer tread than risers: the upper floor is the last
//! step. Lengths use one caller-selected unit; angles are in radians. No limit is built in.
//! Counts use `ceil(total_rise / max_riser).max(1)` and are at most 2^24.

use crate::error::{Error, check_nonnegative, check_positive, finite, invalid};
use crate::float::Float;

/// The geometry of a straight flight with equal risers.
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StairLayout<T> {
    /// Number of equal risers, including the rise to the upper floor.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub risers: u32,
    /// Height of each riser.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub riser: T,
    /// Number of treads, one fewer than the number of risers.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub treads: u32,
    /// Horizontal length of all treads.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub total_run: T,
    /// Angle of the pitch line, in radians.
    /// Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub angle: T,
    /// Length along the nosings over the treads.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub nosing_line: T,
    /// The value `2 * riser + tread`.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub step_sum: T,
}

/// Inclusive ranges supplied by the caller for a riser, tread and their step sum.
/// Units: caller's units; radians for angles. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StairLimits<T> {
    /// Smallest permitted riser height.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub riser_min: T,
    /// Largest permitted riser height.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub riser_max: T,
    /// Smallest permitted tread length.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub tread_min: T,
    /// Largest permitted tread length.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub tread_max: T,
    /// Smallest permitted value of `2 * riser + tread`.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub step_sum_min: T,
    /// Largest permitted value of `2 * riser + tread`.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub step_sum_max: T,
}

/// Results of the three inclusive comparisons against caller limits.
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StairCheck {
    /// Whether the riser lies in its supplied range.
    /// Units: caller's units; radians for angles. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub riser_ok: bool,
    /// Whether the tread lies in its supplied range.
    /// Units: caller's units; radians for angles. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub tread_ok: bool,
    /// Whether `2 * riser + tread` lies in its supplied range.
    /// Units: caller's units; radians for angles. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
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
    /// # How it fits
    ///
    /// Call it on the result of [`stair_check`]. Read the three flags
    /// yourself when you need to know which check failed. For the method, see [logical
    /// AND](https://en.wikipedia.org/wiki/Logical_conjunction).
    ///
    /// # See also
    ///
    /// [`stair_check`] computes the flags from geometry and caller limits.
    /// Citation: none cited. Evaluated in `f32` or `f64`.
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
/// # How it fits
///
/// Check the riser and tread with [`stair_check`]. For a tall stair with
/// landings use [`stair_landings`](crate::stair_headroom::stair_landings). For a stair that turns use
/// [`spiral_stair_layout`]. For the method, see [rounds
/// up](https://en.wikipedia.org/wiki/Floor_and_ceiling_functions).
///
/// # See also
///
/// [`stair_check`] checks the resulting riser and a tread against caller limits.
/// [`crate::ramp_layout`] lays out sloped runs with landings instead of steps.
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/stair.md#stair_layout`.
///
/// - stair-geometry-riser-and, missing (nobody read it).
///
/// Gap: textbook source not read (`read: none`, locator missing).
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
/// # How it fits
///
/// Take the riser and the tread from [`stair_layout`]. Use
/// [`StairCheck::all_ok`](crate::StairCheck::all_ok) to join the three flags into one answer.
/// For the method, see [comparison](https://en.wikipedia.org/wiki/Inequality_(mathematics)).
///
/// # See also
///
/// [`stair_layout`] computes a flight from total rise, maximum riser and tread.
/// [`StairCheck::all_ok`] combines the three comparison flags.
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/stair.md#stair_check`.
///
/// - stair-geometry-riser-and, missing (nobody read it).
///
/// Gap: textbook source not read (`read: none`, locator missing).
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
/// Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpiralStairLayout<T> {
    /// Number of equal risers, including the rise to the upper floor.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub risers: u32,
    /// Height of each riser.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub riser: T,
    /// Number of treads, one fewer than the number of risers.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub treads: u32,
    /// Angle turned by each tread, in radians.
    /// Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub tread_angle: T,
    /// Arc length of one tread along the walkline.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub walkline_tread: T,
    /// Angle of the walkline chord over one tread, in radians.
    /// Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub walkline_angle: T,
    /// Height rise of one full turn, `riser * (TAU / tread_angle)`.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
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
/// # How it fits
///
/// [`stair_layout`] is the straight-flight version.
/// [`winder_tread`](crate::stair_winder::winder_tread) gives the width of a wedge-shaped tread where a
/// straight stair turns a corner. For the method, see [rounds
/// up](https://en.wikipedia.org/wiki/Floor_and_ceiling_functions).
///
/// # See also
///
/// [`stair_check`] checks the riser and the walkline tread against caller limits.
/// [`stair_layout`] lays out straight flights.
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/stair.md#spiral_stair_layout`.
///
/// - No source text was read; the method is derived in this repository.
///
/// Gap: derivation not yet written in the method section.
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

/// The layout of [`stair_layout`] with one uncertain field for each real output.
/// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StairLayoutU<F> {
    /// Number of risers (an integer, never uncertain).
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub risers: u32,
    /// Height of one riser.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub riser: F,
    /// Number of treads (an integer, never uncertain).
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub treads: u32,
    /// Horizontal length of all treads.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub total_run: F,
    /// Angle of the pitch line in radians.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub angle: F,
    /// Length along the nosings over the treads.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub nosing_line: F,
    /// The value `2 * riser + tread`.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub step_sum: F,
}

/// The layout of [`spiral_stair_layout`] with one uncertain field for each real output.
/// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpiralStairLayoutU<F> {
    /// Number of risers (an integer, never uncertain).
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub risers: u32,
    /// Height of one riser.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub riser: F,
    /// Number of treads (an integer, never uncertain).
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub treads: u32,
    /// Angle turned by one tread in radians.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub tread_angle: F,
    /// Arc length of one tread along the walkline.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub walkline_tread: F,
    /// Angle of the walkline chord over one tread in radians.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub walkline_angle: F,
    /// Height rise of one full turn.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub rise_per_turn: F,
}

pub use uncertain_forms::*;
/// The uncertain forms of this module, in a module so that the plain functions stay together.
mod uncertain_forms {
    use super::{Float, SpiralStairLayoutU, StairLayoutU, spiral_stair_layout, stair_layout};
    use crate::uncertain::dual::D;
    use crate::uncertain::{
        Context, Field, Measured, Propagated, Unavailable, UncertainError, field,
    };

    type Out<T, const N: usize> = Result<Propagated<T, N>, Unavailable>;

    const SEAM: &str =
        "riser count changes within two standard deviations of total_rise / max_riser";

    /// Full gradient and covariance propagation for [`stair_layout`].
    /// # Usage
    /// The riser count jumps when `total_rise / max_riser` passes an integer. Within two standard
    /// deviations of that point every real output depends on the count and is unavailable, so the
    /// call gives an error that names the reason.
    /// # Errors
    /// Returns the plain error, invalid standard deviations or correlations, or unavailable.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::stair::stair_layout_propagate;
    /// assert!(stair_layout_propagate([2800.0_f64, 175.0, 280.0], [0.0; 3], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`stair_layout`], [`stair_layout_u`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`stair_layout`].
    ///
    /// Gap: same-as `stair_layout`, which is incomplete.
    pub fn stair_layout_propagate<T: Float>(
        values: [T; 3],
        std_dev: [T; 3],
        correlation: Option<[[T; 3]; 3]>,
    ) -> Result<StairLayoutU<Out<T, 3>>, UncertainError> {
        let [total_rise, max_riser, tread] = values;
        let nominal = stair_layout(total_rise, max_riser, tread)?;
        let context = Context::new(
            values,
            std_dev,
            correlation,
            ["total_rise", "max_riser", "tread"],
            [(0.0, f64::INFINITY); 3],
        )?;
        let [rise, limit, run] = D::inputs(values.map(Float::to_f64));
        let q = rise.over(limit);
        let spread = 2.0 * context.sigma(q.gradient);
        let count = |x: f64| libm::ceil(x).max(1.0);
        if count(q.value - spread).to_bits() != count(q.value + spread).to_bits() {
            return Err(UncertainError::Unavailable(Unavailable { reason: SEAM }));
        }
        let n = D::c(f64::from(nominal.risers));
        let t = n.minus(D::c(1.0));
        let riser = rise.over(n);
        let pick = |value: T, d: D<3>| field(context.finish(value, d.gradient));
        Ok(StairLayoutU {
            risers: nominal.risers,
            riser: pick(nominal.riser, riser),
            treads: nominal.treads,
            total_run: pick(nominal.total_run, t.times(run)),
            angle: pick(nominal.angle, riser.atan2(run)),
            nosing_line: pick(nominal.nosing_line, t.times(riser.hypot(run))),
            step_sum: pick(nominal.step_sum, D::c(2.0).times(riser).plus(run)),
        })
    }

    /// Measured inputs for [`stair_layout`], in the order of the plain call.
    /// # Usage
    /// Same units and ranges as the plain call; see [`stair_layout_propagate`] for the jump.
    /// # Errors
    /// Returns the plain error, an invalid standard deviation, or unavailable at the jump.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{stair::stair_layout_u, uncertain::Measured};
    /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
    /// assert!(stair_layout_u(m(2790.0), m(175.0), m(280.0)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`stair_layout`], [`stair_layout_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`stair_layout`].
    ///
    /// Gap: same-as `stair_layout`, which is incomplete.
    pub fn stair_layout_u<T: Float>(
        total_rise: Measured<T>,
        max_riser: Measured<T>,
        tread: Measured<T>,
    ) -> Result<StairLayoutU<Field<T>>, UncertainError> {
        let r = stair_layout_propagate(
            [total_rise.value(), max_riser.value(), tread.value()],
            [total_rise.std_dev(), max_riser.std_dev(), tread.std_dev()],
            None,
        )?;
        Ok(StairLayoutU {
            risers: r.risers,
            riser: r.riser.map(|p| p.output),
            treads: r.treads,
            total_run: r.total_run.map(|p| p.output),
            angle: r.angle.map(|p| p.output),
            nosing_line: r.nosing_line.map(|p| p.output),
            step_sum: r.step_sum.map(|p| p.output),
        })
    }

    /// Full gradient and covariance propagation for [`spiral_stair_layout`].
    /// # Usage
    /// The riser count jumps when `total_rise / max_riser` passes an integer. Within two standard
    /// deviations of that point every real output depends on the count and is unavailable, so the
    /// call gives an error that names the reason.
    /// # Errors
    /// Returns the plain error, invalid standard deviations or correlations, or unavailable.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::stair::spiral_stair_layout_propagate;
    /// assert!(spiral_stair_layout_propagate([2800.0_f64, 175.0, 6.0, 500.0], [0.0; 4], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`spiral_stair_layout`], [`spiral_stair_layout_u`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`spiral_stair_layout`].
    ///
    /// Gap: same-as `spiral_stair_layout`, which is incomplete.
    pub fn spiral_stair_layout_propagate<T: Float>(
        values: [T; 4],
        std_dev: [T; 4],
        correlation: Option<[[T; 4]; 4]>,
    ) -> Result<SpiralStairLayoutU<Out<T, 4>>, UncertainError> {
        let [total_rise, max_riser, turn, walkline_radius] = values;
        let nominal = spiral_stair_layout(total_rise, max_riser, turn, walkline_radius)?;
        let context = Context::new(
            values,
            std_dev,
            correlation,
            ["total_rise", "max_riser", "turn", "walkline_radius"],
            [(0.0, f64::INFINITY); 4],
        )?;
        let [rise, limit, turn_d, radius] = D::inputs(values.map(Float::to_f64));
        let q = rise.over(limit);
        let spread = 2.0 * context.sigma(q.gradient);
        let count = |x: f64| libm::ceil(x).max(1.0);
        if count(q.value - spread).to_bits() != count(q.value + spread).to_bits() {
            return Err(UncertainError::Unavailable(Unavailable { reason: SEAM }));
        }
        let n = D::c(f64::from(nominal.risers));
        let t = n.minus(D::c(1.0));
        let riser = rise.over(n);
        let tread_angle = turn_d.over(t);
        let walkline_tread = radius.times(tread_angle);
        let rise_per_turn = riser.times(D::c(core::f64::consts::TAU).over(tread_angle));
        let pick = |value: T, d: D<4>| field(context.finish(value, d.gradient));
        Ok(SpiralStairLayoutU {
            risers: nominal.risers,
            riser: pick(nominal.riser, riser),
            treads: nominal.treads,
            tread_angle: pick(nominal.tread_angle, tread_angle),
            walkline_tread: pick(nominal.walkline_tread, walkline_tread),
            walkline_angle: pick(nominal.walkline_angle, riser.atan2(walkline_tread)),
            rise_per_turn: pick(nominal.rise_per_turn, rise_per_turn),
        })
    }

    /// Measured inputs for [`spiral_stair_layout`], in the order of the plain call.
    /// # Usage
    /// Same units and ranges as the plain call; see [`spiral_stair_layout_propagate`] for the jump.
    /// # Errors
    /// Returns the plain error, an invalid standard deviation, or unavailable at the jump.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{stair::spiral_stair_layout_u, uncertain::Measured};
    /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
    /// assert!(spiral_stair_layout_u(m(2790.0), m(175.0), m(6.0), m(500.0)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`spiral_stair_layout`], [`spiral_stair_layout_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`spiral_stair_layout`].
    ///
    /// Gap: same-as `spiral_stair_layout`, which is incomplete.
    pub fn spiral_stair_layout_u<T: Float>(
        total_rise: Measured<T>,
        max_riser: Measured<T>,
        turn: Measured<T>,
        walkline_radius: Measured<T>,
    ) -> Result<SpiralStairLayoutU<Field<T>>, UncertainError> {
        let r = spiral_stair_layout_propagate(
            [
                total_rise.value(),
                max_riser.value(),
                turn.value(),
                walkline_radius.value(),
            ],
            [
                total_rise.std_dev(),
                max_riser.std_dev(),
                turn.std_dev(),
                walkline_radius.std_dev(),
            ],
            None,
        )?;
        Ok(SpiralStairLayoutU {
            risers: r.risers,
            riser: r.riser.map(|p| p.output),
            treads: r.treads,
            tread_angle: r.tread_angle.map(|p| p.output),
            walkline_tread: r.walkline_tread.map(|p| p.output),
            walkline_angle: r.walkline_angle.map(|p| p.output),
            rise_per_turn: r.rise_per_turn.map(|p| p.output),
        })
    }
}

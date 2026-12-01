//! Ramps: the layout of a ramp in equal runs with level landings, and a check of one run
//! against a slope and a rise that the caller gives.
//!
//! A ramp climbs `total_rise` in `runs` equal runs at the slope `max_slope` (rise over the
//! horizontal run). Each run is at most `max_run_rise` high. A level landing of horizontal
//! length `landing` lies between two runs, and there is no landing at the ends. The count is
//! `max(ceil(total_rise / max_run_rise), 1)`, and at most 2^24. The slope and the rise limit
//! are inputs of the caller; the crate holds no recommended value.
//!
//! Operation order (the fixtures were measured with it): `n = max(ceil(total_rise /
//! max_run_rise), 1)`, `run_rise = total_rise / n`, `run_length = run_rise / max_slope`,
//! `slope_length = hypot(run_length, run_rise)`, `total_length = n * run_length + (n - 1) *
//! landing`, `angle = atan(max_slope)`. The check is `rise / run <= max_slope` and
//! `rise <= max_run_rise`.

use crate::error::{Error, check_nonnegative, check_positive, finite, invalid};
use crate::float::Float;

/// The layout of a ramp that climbs in equal runs, with a level landing between two runs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RampLayout<T> {
    /// The number of equal runs, `max(ceil(total_rise / max_run_rise), 1)`.
    pub runs: u32,
    /// The rise of one run, `total_rise / runs`.
    pub run_rise: T,
    /// The horizontal length of one run, `run_rise / max_slope`.
    pub run_length: T,
    /// The length of one run along the slope, `hypot(run_length, run_rise)`.
    pub slope_length: T,
    /// The horizontal length of the runs and of the landings between them.
    ///
    /// `runs * run_length + (runs - 1) * landing`. There is no landing at the ends.
    pub total_length: T,
    /// The angle of the slope, in radians, `atan(max_slope)`.
    pub angle: T,
}

/// Whether one run is within a slope and a rise that the caller gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RampCheck {
    /// `rise / run <= max_slope`.
    pub slope_ok: bool,
    /// `rise <= max_run_rise`.
    pub rise_ok: bool,
}

impl RampCheck {
    /// Both flags together: the slope and the rise are within the limits.
    #[must_use]
    pub const fn all_ok(&self) -> bool {
        self.slope_ok && self.rise_ok
    }
}

/// The layout of a ramp of rise `total_rise` at the slope `max_slope`.
///
/// The ramp is split into equal runs, each of rise at most `max_run_rise`. The count is
/// `n = max(ceil(total_rise / max_run_rise), 1)`. The rise of one run is `total_rise / n`
/// and its horizontal length is that rise divided by `max_slope`. The length along the slope
/// is `hypot(run_length, run_rise)`. The horizontal length of the whole ramp is
/// `n * run_length + (n - 1) * landing`: a level landing of length `landing` lies between two
/// runs, and there is no landing at the ends. The angle, in radians, is `atan(max_slope)`.
///
/// `total_rise`, `max_slope` and `max_run_rise` must be finite and greater than 0. `landing`
/// must be finite and not negative. The count must be at most 2^24.
///
/// # Errors
///
/// `InvalidInput` with the argument name when an input is outside its rule, and
/// `"max_run_rise"` when the count would be more than 2^24 runs. `NotFinite` when a length or
/// the angle is not finite in the type.
///
/// # Example
///
/// ```
/// use ricemath_arch_geom::ramp::ramp_layout;
/// // Rise 3 over a horizontal run of 4: the slope length is 5.
/// let layout = ramp_layout(3.0_f64, 0.75, 3.0, 0.0).unwrap();
/// assert_eq!(layout.runs, 1);
/// assert!((layout.run_length - 4.0).abs() <= f64::EPSILON);
/// assert!((layout.slope_length - 5.0).abs() <= 4.0 * f64::EPSILON);
/// assert!((layout.total_length - 4.0).abs() <= f64::EPSILON);
/// ```
pub fn ramp_layout<T: Float>(
    total_rise: T,
    max_slope: T,
    max_run_rise: T,
    landing: T,
) -> Result<RampLayout<T>, Error> {
    check_positive("total_rise", total_rise)?;
    check_positive("max_slope", max_slope)?;
    check_positive("max_run_rise", max_run_rise)?;
    check_nonnegative("landing", landing)?;
    let n = (total_rise / max_run_rise).ceil().max(T::ONE);
    let Some(runs) = n.to_count() else {
        return Err(invalid(
            "max_run_rise",
            "gives more than 16 777 216 runs",
        ));
    };
    let run_rise = finite(total_rise / n)?;
    let run_length = finite(run_rise / max_slope)?;
    let slope_length = finite(run_length.hypot(run_rise))?;
    let total_length = finite(n * run_length + (n - T::ONE) * landing)?;
    let angle = finite(max_slope.atan())?;
    Ok(RampLayout {
        runs,
        run_rise,
        run_length,
        slope_length,
        total_length,
        angle,
    })
}

/// Whether the run of rise `rise` and horizontal length `run` is within the limits.
///
/// The slope flag is `rise / run <= max_slope`. The rise flag is `rise <= max_run_rise`.
/// A limit met exactly passes. [`RampCheck::all_ok`] is both flags.
///
/// `rise`, `run`, `max_slope` and `max_run_rise` must be finite and greater than 0.
///
/// # Errors
///
/// `InvalidInput` with the argument name when an input is not finite and greater than 0.
///
/// # Example
///
/// ```
/// use ricemath_arch_geom::ramp::ramp_check;
/// let check = ramp_check(3.0_f64, 4.0, 0.75, 3.0).unwrap();
/// assert!(check.all_ok());
/// let steep = ramp_check(3.0_f64, 4.0, 0.5, 3.0).unwrap();
/// assert!(!steep.slope_ok);
/// assert!(steep.rise_ok);
/// ```
pub fn ramp_check<T: Float>(rise: T, run: T, max_slope: T, max_run_rise: T) -> Result<RampCheck, Error> {
    check_positive("rise", rise)?;
    check_positive("run", run)?;
    check_positive("max_slope", max_slope)?;
    check_positive("max_run_rise", max_run_rise)?;
    Ok(RampCheck {
        slope_ok: rise / run <= max_slope,
        rise_ok: rise <= max_run_rise,
    })
}

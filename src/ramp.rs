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
//! `rise <= max_run_rise`. Curved ramps use slope `rise / (radius * turn)` at
//! each radius, and their centreline length is `hypot(centre_radius * turn, rise)`.

use crate::error::{Error, check_finite, check_nonnegative, check_positive, finite, invalid};
use crate::float::Float;

/// The layout of a ramp that climbs in equal runs, with a level landing between two runs.
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RampLayout<T> {
    /// The number of equal runs, `max(ceil(total_rise / max_run_rise), 1)`.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub runs: u32,
    /// The rise of one run, `total_rise / runs`.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub run_rise: T,
    /// The horizontal length of one run, `run_rise / max_slope`.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub run_length: T,
    /// The length of one run along the slope, `hypot(run_length, run_rise)`.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub slope_length: T,
    /// The horizontal length of the runs and of the landings between them.
    ///
    /// `runs * run_length + (runs - 1) * landing`. There is no landing at the ends.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub total_length: T,
    /// The angle of the slope, in radians, `atan(max_slope)`.
    /// Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub angle: T,
}

/// Whether one run is within a slope and a rise that the caller gives.
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RampCheck {
    /// `rise / run <= max_slope`.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub slope_ok: bool,
    /// `rise <= max_run_rise`.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub rise_ok: bool,
}

/// Running slopes at the inner, centre and outer edges of a curved ramp.
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurvedRampSlopes<T> {
    /// Running slope at the inner edge.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub inner: T,
    /// Running slope at the centreline.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub centre: T,
    /// Running slope at the outer edge.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub outer: T,
    /// Helix length along the centreline.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub centre_length: T,
}

/// Returns the running slopes and centreline length of a curved ramp.
///
/// # Usage
///
/// `rise`, `turn`, `centre_radius` and `width` are finite and positive. `turn` is in radians,
/// and `width` must be less than twice `centre_radius`. The caller chooses all slope limits.
///
/// # Errors
///
/// Returns `InvalidInput` with the invalid argument name, or `NotFinite` if a result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::ramp::curved_ramp_slopes;
/// let slopes = curved_ramp_slopes(2.0_f64, 1.0, 3.0, 2.0).unwrap();
/// assert!(slopes.inner > slopes.centre && slopes.centre > slopes.outer);
/// ```
///
/// # How it fits
///
/// Compare each slope with your limit. [`resultant_slope`] joins a
/// slope along a path with a slope across it. For the method, see [arc
/// length](https://en.wikipedia.org/wiki/Arc_length).
///
/// # See also
///
/// [`resultant_slope`] combines perpendicular running and cross slopes.
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/ramp.md#curved_ramp_slopes`.
///
/// - No source text was read; the method is derived in this repository.
///
/// Gap: derivation not yet written in the method section.
pub fn curved_ramp_slopes<T: Float>(
    rise: T,
    turn: T,
    centre_radius: T,
    width: T,
) -> Result<CurvedRampSlopes<T>, Error> {
    check_positive("rise", rise)?;
    check_positive("turn", turn)?;
    check_positive("centre_radius", centre_radius)?;
    check_positive("width", width)?;
    if width >= T::TWO * centre_radius {
        return Err(invalid("width", "must be less than twice centre_radius"));
    }
    let inner_radius = centre_radius - width * T::HALF;
    let outer_radius = centre_radius + width * T::HALF;
    let rise_per_turn = rise / turn;
    Ok(CurvedRampSlopes {
        inner: finite(rise_per_turn / inner_radius)?,
        centre: finite(rise_per_turn / centre_radius)?,
        outer: finite(rise_per_turn / outer_radius)?,
        centre_length: finite((centre_radius * turn).hypot(rise))?,
    })
}

/// Returns the resultant of perpendicular running and cross slopes.
///
/// # Usage
///
/// Use for the steepest slope of `z = running * x + cross * y`. Both slopes may be signed,
/// but must be finite. No limit is built in.
///
/// # Errors
///
/// Returns `InvalidInput` for a nonfinite input and `NotFinite` if the result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::ramp::resultant_slope;
/// assert_eq!(resultant_slope(3.0_f64, 4.0).unwrap(), 5.0);
/// ```
///
/// # How it fits
///
/// Use it with the slopes from [`curved_ramp_slopes`] or from a
/// plan, and compare the answer with your own limit. [`ramp_check`] compares
/// a rise and a run with limits. For the method, see [Pythagorean
/// theorem](https://en.wikipedia.org/wiki/Pythagorean_theorem).
///
/// # See also
///
/// [`curved_ramp_slopes`] computes running slopes at radii along a curved ramp.
/// Units: caller's units; radians for angles. Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/ramp.md#resultant_slope`.
///
/// - No source text was read; the method is derived in this repository.
///
/// Gap: derivation not yet written in the method section.
pub fn resultant_slope<T: Float>(running: T, cross: T) -> Result<T, Error> {
    check_finite("running", running)?;
    check_finite("cross", cross)?;
    finite(running.hypot(cross))
}

impl RampCheck {
    /// Both flags together: the slope and the rise are within the limits.
    ///
    /// # Usage
    ///
    /// Call this after [`ramp_check`] to require both comparisons to pass. Read the
    /// individual flags to identify which comparison failed. The flags have no units;
    /// this method combines them without validating geometry or choosing limits.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_arch_geom::RampCheck;
    /// let check = RampCheck { slope_ok: true, rise_ok: false };
    /// assert!(!check.all_ok());
    /// ```
    ///
    /// # How it fits
    ///
    /// Call it on the result of [`ramp_check`]. Read the two flags yourself
    /// when you need to know which limit failed. For the method, see [logical
    /// AND](https://en.wikipedia.org/wiki/Logical_conjunction).
    ///
    /// # See also
    ///
    /// [`ramp_check`] compares one run with caller limits; [`ramp_layout`] lays out runs.
    /// Range: finite. Citation: none cited. Evaluated in `f32` or `f64`.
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
/// # Usage
///
/// Use this to split a ramp of a given total rise into equal runs with landings. Use
/// [`ramp_check`] to test one run you already have against limits.
/// `total_rise`, `max_slope` (rise per run) and `max_run_rise` are finite and greater than
/// 0, in one unit. `landing` is finite and not negative. The limits are yours; the crate
/// gives none. Common mistake: `max_slope` as a percent or an angle; it is a ratio `rise /
/// run`.
///
/// # Errors
///
/// `InvalidInput` with the argument name when an input is outside its rule, and
/// `"max_run_rise"` when the count would be more than 2^24 runs. `NotFinite` when a length or
/// the angle is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::ramp_layout;
/// // Rise 3 over a horizontal run of 4: the slope length is 5.
/// let layout = ramp_layout(3.0_f64, 0.75, 3.0, 0.0).unwrap();
/// assert_eq!(layout.runs, 1);
/// assert!((layout.run_length - 4.0).abs() <= f64::EPSILON);
/// assert!((layout.slope_length - 5.0).abs() <= 4.0 * f64::EPSILON);
/// assert!((layout.total_length - 4.0).abs() <= f64::EPSILON);
/// ```
///
/// # How it fits
///
/// Check a run that you already have with [`ramp_check`]. Use
/// [`curved_ramp_slopes`] for a ramp that turns, and
/// [`resultant_slope`] to combine a running slope with a cross slope.
/// For the method, see [rounds up](https://en.wikipedia.org/wiki/Floor_and_ceiling_functions).
///
/// # See also
///
/// - [`ramp_check`]: check one run against limits.
///
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/ramp.md#ramp_layout`.
///
/// - ramp-geometry-slope-runs, missing (nobody read it).
///
/// Gap: textbook source not read (`read: none`, locator missing).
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
        return Err(invalid("max_run_rise", "gives more than 16 777 216 runs"));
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
/// # Usage
///
/// Use this to check one run of a ramp against the slope and rise limits that you give. Use
/// [`ramp_layout`] to plan a whole ramp from a total rise. `rise`,
/// `run`, `max_slope` and `max_run_rise` are finite and greater than 0, in one unit. A
/// value equal to its limit passes. Common mistake: `run` is the horizontal length, not the
/// length along the slope.
///
/// # Errors
///
/// `InvalidInput` with the argument name when an input is not finite and greater than 0.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::ramp_check;
/// let check = ramp_check(3.0_f64, 4.0, 0.75, 3.0).unwrap();
/// assert!(check.all_ok());
/// let steep = ramp_check(3.0_f64, 4.0, 0.5, 3.0).unwrap();
/// assert!(!steep.slope_ok);
/// assert!(steep.rise_ok);
/// ```
///
/// # How it fits
///
/// Join the two flags with [`RampCheck::all_ok`](crate::RampCheck::all_ok).
/// [`ramp_layout`] plans the runs of a whole ramp. For the method, see
/// [comparisons](https://en.wikipedia.org/wiki/Inequality_(mathematics)).
///
/// # See also
///
/// - [`ramp_layout`]: lay out a ramp from a total rise.
///
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/ramp.md#ramp_check`.
///
/// - ramp-geometry-slope-runs, missing (nobody read it).
///
/// Gap: textbook source not read (`read: none`, locator missing).
pub fn ramp_check<T: Float>(
    rise: T,
    run: T,
    max_slope: T,
    max_run_rise: T,
) -> Result<RampCheck, Error> {
    check_positive("rise", rise)?;
    check_positive("run", run)?;
    check_positive("max_slope", max_slope)?;
    check_positive("max_run_rise", max_run_rise)?;
    Ok(RampCheck {
        slope_ok: rise / run <= max_slope,
        rise_ok: rise <= max_run_rise,
    })
}

pub use crate::uncertain::RampLayoutU;
/// The uncertain forms of this module, in a module so that the plain functions stay together.
mod uncertain_forms {
    use super::{
        CurvedRampSlopes, Float, RampLayoutU, curved_ramp_slopes, ramp_layout, resultant_slope,
    };
    use crate::uncertain::dual::D;
    use crate::uncertain::{
        Context, Field, Measured, Propagated, Uncertain, UncertainError, field,
    };

    /// Full gradient and covariance propagation for [`curved_ramp_slopes`].
    /// # Usage
    /// Input and output units and nominal ranges match the plain call. Derivatives and
    /// covariance use f64; the nominal value retains the plain result bits. Near limits
    /// return a warning; individual unavailable outputs carry a reason.
    /// # Errors
    /// Plain input errors, invalid standard deviations or correlations, or no available output.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{ramp::curved_ramp_slopes_propagate, uncertain::Measured};
    /// assert!(curved_ramp_slopes_propagate([1.0_f64, 1.0_f64, 1.0_f64, 1.0_f64], [0.01; 4], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`curved_ramp_slopes`], [`curved_ramp_slopes_u`], [`curved_ramp_slopes_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`curved_ramp_slopes`].
    ///
    /// Gap: same-as `curved_ramp_slopes`, which is incomplete.
    pub fn curved_ramp_slopes_propagate<T: Float>(
        values: [T; 4],
        std_dev: [T; 4],
        correlation: Option<[[T; 4]; 4]>,
    ) -> Result<
        CurvedRampSlopes<Result<Propagated<T, 4>, crate::uncertain::Unavailable>>,
        UncertainError,
    > {
        let [rise, turn, centre_radius, width] = values;
        let nominal = curved_ramp_slopes(rise, turn, centre_radius, width)?;
        let mut context = Context::new(
            values,
            std_dev,
            correlation,
            ["rise", "turn", "centre_radius", "width"],
            [
                (0.0, f64::INFINITY),
                (0.0, f64::INFINITY),
                (0.0, f64::INFINITY),
                (0.0, f64::INFINITY),
            ],
        )?;
        let [rise, turn, centre_radius, width] = D::inputs(values.map(Float::to_f64));
        let clearance = centre_radius.minus(width.over(D::c(2.0)));
        if clearance.value <= 2.0 * context.sigma(clearance.gradient) {
            context.warning = context.warning.or(Some(crate::uncertain::warning("width")));
        }
        let rate = (rise).over(turn);
        let result = CurvedRampSlopes {
            inner: field(context.finish(
                nominal.inner,
                ((rate).over((centre_radius).minus((width).over(D::c(2.0))))).gradient,
            )),
            centre: field(context.finish(nominal.centre, ((rate).over(centre_radius)).gradient)),
            outer: field(context.finish(
                nominal.outer,
                ((rate).over((centre_radius).plus((width).over(D::c(2.0))))).gradient,
            )),
            centre_length: field(context.finish(
                nominal.centre_length,
                (((centre_radius).times(turn)).hypot(rise)).gradient,
            )),
        };
        if result.inner.is_err()
            && result.centre.is_err()
            && result.outer.is_err()
            && result.centre_length.is_err()
        {
            return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
                reason: "no output has a representable uncertainty",
            }));
        }
        Ok(result)
    }

    /// Independent measured inputs for [`curved_ramp_slopes`].
    /// # Usage
    /// Input and output units and nominal ranges match the plain call. Derivatives and
    /// covariance use f64; the nominal value retains the plain result bits. Near limits
    /// return a warning; individual unavailable outputs carry a reason.
    /// # Errors
    /// Plain input errors, invalid standard deviations or correlations, or no available output.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{ramp::curved_ramp_slopes_u, uncertain::Measured};
    /// assert!(curved_ramp_slopes_u(Measured::exact(1.0_f64), Measured::exact(1.0_f64), Measured::exact(1.0_f64), Measured::exact(1.0_f64)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`curved_ramp_slopes`], [`curved_ramp_slopes_u`], [`curved_ramp_slopes_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`curved_ramp_slopes`].
    ///
    /// Gap: same-as `curved_ramp_slopes`, which is incomplete.
    pub fn curved_ramp_slopes_u<T: Float>(
        rise: Measured<T>,
        turn: Measured<T>,
        centre_radius: Measured<T>,
        width: Measured<T>,
    ) -> Result<CurvedRampSlopes<Field<T>>, UncertainError> {
        let result = curved_ramp_slopes_propagate(
            [
                rise.value(),
                turn.value(),
                centre_radius.value(),
                width.value(),
            ],
            [
                rise.std_dev(),
                turn.std_dev(),
                centre_radius.std_dev(),
                width.std_dev(),
            ],
            None,
        )?;
        Ok(CurvedRampSlopes {
            inner: result.inner.map(|p| p.output),
            centre: result.centre.map(|p| p.output),
            outer: result.outer.map(|p| p.output),
            centre_length: result.centre_length.map(|p| p.output),
        })
    }

    /// Full gradient and covariance propagation for [`resultant_slope`].
    /// # Usage
    /// Standard deviations use input units. At the origin the slope depends on the
    /// direction, so the output is unavailable there and within two standard deviations of it.
    /// # Errors
    /// Returns the plain error, invalid standard deviations or correlations, or unavailable at the origin.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::ramp::resultant_slope_propagate;
    /// assert!(resultant_slope_propagate([0.1_f64, 0.2_f64], [0.01; 2], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`resultant_slope`], [`resultant_slope_u`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`resultant_slope`].
    ///
    /// Gap: same-as `resultant_slope`, which is incomplete.
    pub fn resultant_slope_propagate<T: Float>(
        values: [T; 2],
        std_dev: [T; 2],
        correlation: Option<[[T; 2]; 2]>,
    ) -> Result<Propagated<T, 2>, UncertainError> {
        let [running, cross] = values;
        let nominal = resultant_slope(running, cross)?;
        let context = Context::new(
            values,
            std_dev,
            correlation,
            ["running", "cross"],
            [(f64::NEG_INFINITY, f64::INFINITY); 2],
        )?;
        let [r, c] = D::inputs(values.map(Float::to_f64));
        let h = r.hypot(c);
        let spread = libm::hypot(context.std[0], context.std[1]);
        if h.value == 0.0 || (spread > 0.0 && h.value <= 2.0 * spread) {
            return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
                reason: "slope of `running` and `cross` depends on direction at the origin",
            }));
        }
        context.finish(nominal, h.gradient)
    }

    /// Independent measured inputs for [`resultant_slope`].
    /// # Usage
    /// Same units and ranges as the plain call; exact inputs at the origin give `std_dev` 0.
    /// # Errors
    /// Returns the plain error, an invalid standard deviation, or unavailable near the origin.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{ramp::resultant_slope_u, uncertain::Measured};
    /// assert!(resultant_slope_u(Measured::exact(0.1_f64), Measured::exact(0.2_f64)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`resultant_slope`], [`resultant_slope_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`resultant_slope`].
    ///
    /// Gap: same-as `resultant_slope`, which is incomplete.
    pub fn resultant_slope_u<T: Float>(
        running: Measured<T>,
        cross: Measured<T>,
    ) -> Result<Uncertain<T>, UncertainError> {
        if running.std_dev() == T::ZERO && cross.std_dev() == T::ZERO {
            let value = resultant_slope(running.value(), cross.value())?;
            return Ok(Uncertain {
                value,
                std_dev: T::ZERO,
                warning: None,
            });
        }
        Ok(resultant_slope_propagate(
            [running.value(), cross.value()],
            [running.std_dev(), cross.std_dev()],
            None,
        )?
        .output)
    }

    /// Full gradient and covariance propagation for [`ramp_layout`].
    /// # Usage
    /// The run count jumps when `total_rise / max_run_rise` passes an integer. Within two
    /// standard deviations of that point the four outputs that depend on the count are
    /// unavailable with a reason; `angle` stays available.
    /// # Errors
    /// Returns the plain error or invalid standard deviations or correlations.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::ramp::ramp_layout_propagate;
    /// assert!(ramp_layout_propagate([1.0_f64, 0.0833, 0.75, 1.5], [0.001; 4], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`ramp_layout`], [`ramp_layout_u`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`ramp_layout`].
    ///
    /// Gap: same-as `ramp_layout`, which is incomplete.
    pub fn ramp_layout_propagate<T: Float>(
        values: [T; 4],
        std_dev: [T; 4],
        correlation: Option<[[T; 4]; 4]>,
    ) -> Result<RampLayoutU<Result<Propagated<T, 4>, crate::uncertain::Unavailable>>, UncertainError>
    {
        let [total_rise, max_slope, max_run_rise, landing] = values;
        let nominal = ramp_layout(total_rise, max_slope, max_run_rise, landing)?;
        let context = Context::new(
            values,
            std_dev,
            correlation,
            ["total_rise", "max_slope", "max_run_rise", "landing"],
            [(0.0, f64::INFINITY); 4],
        )?;
        let [rise, slope, limit, land] = D::inputs(values.map(Float::to_f64));
        let q = rise.over(limit);
        let spread = 2.0 * context.sigma(q.gradient);
        let count = |x: f64| libm::ceil(x).max(1.0);
        let seam = count(q.value - spread).to_bits() != count(q.value + spread).to_bits();
        let n = D::c(f64::from(nominal.runs));
        let run_rise = rise.over(n);
        let run_length = run_rise.over(slope);
        let slope_length = run_length.hypot(run_rise);
        let total_length = n.times(run_length).plus(n.minus(D::c(1.0)).times(land));
        let gone = crate::uncertain::Unavailable {
            reason: "run count changes within two standard deviations of total_rise / max_run_rise",
        };
        let pick = |value: T, d: D<4>| {
            if seam {
                Err(gone)
            } else {
                field(context.finish(value, d.gradient))
            }
        };
        Ok(RampLayoutU {
            runs: nominal.runs,
            run_rise: pick(nominal.run_rise, run_rise),
            run_length: pick(nominal.run_length, run_length),
            slope_length: pick(nominal.slope_length, slope_length),
            total_length: pick(nominal.total_length, total_length),
            angle: field(context.finish(nominal.angle, slope.atan().gradient)),
        })
    }

    /// Independent measured inputs for [`ramp_layout`].
    /// # Usage
    /// Same units and ranges as the plain call; see [`ramp_layout_propagate`] for the jump.
    /// # Errors
    /// Returns the plain error or an invalid standard deviation.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{ramp::ramp_layout_u, uncertain::Measured};
    /// assert!(ramp_layout_u(Measured::exact(1.0_f64), Measured::exact(0.0833), Measured::exact(0.75), Measured::exact(1.5)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`ramp_layout`], [`ramp_layout_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`ramp_layout`].
    ///
    /// Gap: same-as `ramp_layout`, which is incomplete.
    pub fn ramp_layout_u<T: Float>(
        total_rise: Measured<T>,
        max_slope: Measured<T>,
        max_run_rise: Measured<T>,
        landing: Measured<T>,
    ) -> Result<RampLayoutU<Field<T>>, UncertainError> {
        let r = ramp_layout_propagate(
            [
                total_rise.value(),
                max_slope.value(),
                max_run_rise.value(),
                landing.value(),
            ],
            [
                total_rise.std_dev(),
                max_slope.std_dev(),
                max_run_rise.std_dev(),
                landing.std_dev(),
            ],
            None,
        )?;
        Ok(RampLayoutU {
            runs: r.runs,
            run_rise: r.run_rise.map(|p| p.output),
            run_length: r.run_length.map(|p| p.output),
            slope_length: r.slope_length.map(|p| p.output),
            total_length: r.total_length.map(|p| p.output),
            angle: r.angle.map(|p| p.output),
        })
    }
}

pub use uncertain_forms::*;

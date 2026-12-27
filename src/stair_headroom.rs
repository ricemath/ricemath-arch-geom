//! Clear height under an opening or a flight above, and the layout of flights with landings.
//!
//! Derivation (no source text read). The nosing line of a straight flight is the straight line
//! from the lower floor to the upper floor. At the horizontal distance `x` from the first riser
//! its height is `total_rise * x / total_run`. An opening edge or a flight above has the
//! height `opening_height` above the lower floor at `opening_start`. The clear height straight
//! up is the difference; square to the nosing line it is that difference times
//! `total_run / hypot(total_rise, total_run)`. A winder flight rises in equal steps with the turn
//! angle, so its nosing height at the turn angle `p` is `winder_rise * p / turn`. A stair with
//! `n` equal risers and `f` flights has `n - f` treads (each landing takes the place of the last
//! tread of a flight) and `f - 1` landings; the longer flights come first. Lengths use one caller
//! unit; angles are in radians. No limit is built in.

use crate::error::{Error, check_nonnegative, check_positive, finite, invalid};
use crate::float::Float;

/// The clear height under an opening above a straight flight.
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlightClearance<T> {
    /// Clear height straight up from the nosing line. Negative when the opening is below it.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub vertical: T,
    /// Clear height square to the nosing line.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub normal: T,
}

/// The layout of a stair with landings between flights.
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LandingLayout<T> {
    /// Number of equal risers of the whole stair.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub risers: u32,
    /// Number of flights.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub flights: u32,
    /// Number of landings between flights, one fewer than the flights.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub landings: u32,
    /// Risers of the longest flight, `ceil(risers / flights)`.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub risers_longest: u32,
    /// Risers of the shortest flight, `floor(risers / flights)`.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub risers_shortest: u32,
    /// Height of each riser.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub riser: T,
    /// Height of the first landing above the lower floor, `risers_longest * riser`.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub landing_height: T,
    /// Horizontal length, `(risers - flights) * tread_depth + landings * landing_depth`.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub total_run: T,
}

/// Gives the clear height under an opening above a straight flight.
///
/// Module order: `vertical = opening_height - total_rise * opening_start / total_run` and
/// `normal = vertical * total_run / hypot(total_rise, total_run)`.
///
/// # Usage
///
/// Give the rise and run of the flight, the horizontal distance from the first riser to the
/// opening edge, and the height of that edge above the lower floor. Compare the result with
/// your own limit. All lengths use one unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first bad input in argument order: `total_rise` or
/// `total_run` not positive and finite; `opening_start` outside `[0, total_run]`;
/// `opening_height` not positive and finite. [`Error::NotFinite`] means a result is not
/// finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::stair_headroom::flight_clear_height;
/// let c = flight_clear_height(3.0_f64, 4.0, 2.0, 5.0).unwrap();
/// assert!((c.vertical - 3.5).abs() < 1e-12);
/// assert!((c.normal - 2.8).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// Use [`headroom_opening_start`] to find where an opening may
/// start for a clear height that you need. For a turning flight use
/// [`winder_clear_height`]. Take the total rise and run from
/// [`stair_layout`](crate::stair_layout). For the method, see [straight
/// line](https://en.wikipedia.org/wiki/Linear_function).
///
/// # See also
///
/// [`winder_clear_height`] for a winder. [`headroom_opening_start`] asks the opposite question.
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/stair_headroom.md#flight_clear_height`.
///
/// - No source text was read; the method is derived here.
///
/// Gap: derivation not yet written in the method section.
pub fn flight_clear_height<T: Float>(
    total_rise: T,
    total_run: T,
    opening_start: T,
    opening_height: T,
) -> Result<FlightClearance<T>, Error> {
    check_positive("total_rise", total_rise)?;
    check_positive("total_run", total_run)?;
    check_nonnegative("opening_start", opening_start)?;
    if opening_start > total_run {
        return Err(invalid("opening_start", "must not exceed total_run"));
    }
    check_positive("opening_height", opening_height)?;
    let vertical = opening_height - total_rise * opening_start / total_run;
    let normal = vertical * total_run / total_rise.hypot(total_run);
    Ok(FlightClearance {
        vertical: finite(vertical)?,
        normal: finite(normal)?,
    })
}

/// Gives the clear height straight up under an opening above a winder flight.
///
/// Module order: `opening_height - winder_rise * opening_angle / turn`.
///
/// # Usage
///
/// Give the total turn of the winder flight in radians, its total rise, the turn angle from
/// its start to the opening edge, and the height of the edge above the lower floor. The
/// nosing height is taken as proportional to the turn angle. Compare with your own limit.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first bad input in argument order: `turn` or
/// `winder_rise` not positive and finite; `opening_angle` outside `[0, turn]`;
/// `opening_height` not positive and finite. [`Error::NotFinite`] means the result is not
/// finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::stair_headroom::winder_clear_height;
/// let h = winder_clear_height(1.5_f64, 1.0, 0.75, 4.0).unwrap();
/// assert!((h - 3.5).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// [`flight_clear_height`] does the same for a straight flight.
/// [`winder_tread`](crate::stair_winder::winder_tread) gives the tread widths of a winder turn. For the
/// method, see [proportional](https://en.wikipedia.org/wiki/Proportionality_(mathematics)).
///
/// # See also
///
/// [`flight_clear_height`] for a straight flight.
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/stair_headroom.md#winder_clear_height`.
///
/// - No source text was read; the method is derived here.
///
/// Gap: derivation not yet written in the method section.
pub fn winder_clear_height<T: Float>(
    turn: T,
    winder_rise: T,
    opening_angle: T,
    opening_height: T,
) -> Result<T, Error> {
    check_positive("turn", turn)?;
    check_positive("winder_rise", winder_rise)?;
    check_nonnegative("opening_angle", opening_angle)?;
    if opening_angle > turn {
        return Err(invalid("opening_angle", "must not exceed turn"));
    }
    check_positive("opening_height", opening_height)?;
    finite(opening_height - winder_rise * opening_angle / turn)
}

/// Gives the smallest horizontal distance of an opening edge that keeps a clear height.
///
/// Module order: `(opening_height - min_clear) * total_run / total_rise`.
///
/// # Usage
///
/// Give the rise and run of the flight, the height of the opening edge above the lower floor
/// and the vertical clear height that you need. The result may be larger than `total_run`:
/// then no opening edge on the flight is low enough to fail.
/// Units: caller's units for all lengths.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first bad input in argument order: `total_rise`,
/// `total_run`, `opening_height` or `min_clear` not positive and finite; `min_clear` above
/// `opening_height`. [`Error::NotFinite`] means the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::stair_headroom::headroom_opening_start;
/// let x = headroom_opening_start(3.0_f64, 4.0, 5.0, 3.5).unwrap();
/// assert!((x - 2.0).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// It is the reverse of [`flight_clear_height`]. That function
/// gives the clear height at a known distance. This one gives the distance for a known clear
/// height. For the method, see [linear
/// equation](https://en.wikipedia.org/wiki/Linear_equation).
///
/// # See also
///
/// [`flight_clear_height`] gives the clear height for a given position.
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/stair_headroom.md#headroom_opening_start`.
///
/// - No source text was read; the method is derived here.
///
/// Gap: derivation not yet written in the method section.
pub fn headroom_opening_start<T: Float>(
    total_rise: T,
    total_run: T,
    opening_height: T,
    min_clear: T,
) -> Result<T, Error> {
    check_positive("total_rise", total_rise)?;
    check_positive("total_run", total_run)?;
    check_positive("opening_height", opening_height)?;
    check_positive("min_clear", min_clear)?;
    if min_clear > opening_height {
        return Err(invalid("min_clear", "must not exceed opening_height"));
    }
    finite((opening_height - min_clear) * total_run / total_rise)
}

/// Lays out a stair of equal risers in flights with landings between them.
///
/// Module order: `risers = ceil(total_rise / max_riser).max(1)`,
/// `flights = ceil(total_rise / max_flight_rise).max(1)`, `riser = total_rise / risers`, the
/// longest flight has `ceil(risers / flights)` risers, the shortest `floor(risers / flights)`,
/// `landing_height = risers_longest * riser` and
/// `total_run = (risers - flights) * tread_depth + (flights - 1) * landing_depth`.
///
/// # Usage
///
/// Give the total rise, the largest riser, the largest rise of one flight, the depth of one
/// tread and the depth of a landing, all in one unit. Counts are limited to 2^24.
///
/// # Errors
///
/// [`Error::InvalidInput`] names a nonpositive or nonfinite input in argument order
/// (`landing_depth` may be 0). A riser count above 16 777 216 names `max_riser`. A flight
/// count above that limit, or more flights than risers, names `max_flight_rise`.
/// [`Error::NotFinite`] means a result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::stair_headroom::stair_landings;
/// let s = stair_landings(3.0_f64, 0.25, 1.5, 0.25, 1.0).unwrap();
/// assert_eq!((s.risers, s.flights, s.landings), (12, 2, 1));
/// ```
///
/// # How it fits
///
/// [`stair_layout`](crate::stair_layout) gives one flight with no landing. Use
/// [`flight_clear_height`] on each flight when you check headroom.
/// For the method, see [rounds up](https://en.wikipedia.org/wiki/Floor_and_ceiling_functions).
///
/// # See also
///
/// [`crate::stair::stair_layout`] lays out one straight flight.
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/stair_headroom.md#stair_landings`.
///
/// - No source text was read; the method is derived here.
///
/// Gap: derivation not yet written in the method section.
pub fn stair_landings<T: Float>(
    total_rise: T,
    max_riser: T,
    max_flight_rise: T,
    tread_depth: T,
    landing_depth: T,
) -> Result<LandingLayout<T>, Error> {
    check_positive("total_rise", total_rise)?;
    check_positive("max_riser", max_riser)?;
    check_positive("max_flight_rise", max_flight_rise)?;
    check_positive("tread_depth", tread_depth)?;
    check_nonnegative("landing_depth", landing_depth)?;
    let n = (total_rise / max_riser).ceil().max(T::ONE);
    let g = (total_rise / max_flight_rise).ceil().max(T::ONE);
    let risers = n
        .to_count()
        .ok_or_else(|| invalid("max_riser", "gives more than 16 777 216 risers"))?;
    let flights = g
        .to_count()
        .ok_or_else(|| invalid("max_flight_rise", "gives more than 16 777 216 flights"))?;
    if flights > risers {
        return Err(invalid("max_flight_rise", "gives a flight with no riser"));
    }
    let risers_shortest = risers / flights;
    let risers_longest = risers.div_ceil(flights);
    let riser = total_rise / n;
    let treads = n - g;
    let landings = g - T::ONE;
    Ok(LandingLayout {
        risers,
        flights,
        landings: flights - 1,
        risers_longest,
        risers_shortest,
        riser: finite(riser)?,
        landing_height: finite(T::from_u32(risers_longest) * riser)?,
        total_run: finite(treads * tread_depth + landings * landing_depth)?,
    })
}

/// The result of [`flight_clear_height`] with one uncertain field for each clearance.
/// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlightClearanceU<F> {
    /// Vertical clear height at the opening start.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub vertical: F,
    /// Clear height normal to the pitch line.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub normal: F,
}

pub use uncertain_forms::*;
/// The uncertain forms of this module, in a module so that the plain functions stay together.
mod uncertain_forms {
    use super::{
        FlightClearanceU, Float, flight_clear_height, headroom_opening_start, winder_clear_height,
    };
    use crate::uncertain::dual::D;
    use crate::uncertain::{
        Context, Field, Measured, Plan, Propagated, Unavailable, Uncertain, UncertainError, field,
    };

    const POS: (f64, f64) = (0.0, f64::INFINITY);
    const NO_SLOPE: &str = "input has no finite single slope here";
    type Fields<T> = FlightClearanceU<Result<Propagated<T, 4>, Unavailable>>;

    /// Near-limit name for a dependent limit `left <= right`, from the spread of `left - right`.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    fn dependent<T: Float>(
        context: &Context<4>,
        values: [T; 4],
        gradient: [f64; 4],
        name: &'static str,
        left: usize,
        right: usize,
    ) -> Option<&'static str> {
        let v = values.map(Float::to_f64);
        let spread = 2.0 * context.sigma(gradient);
        let (a, b) = (v.get(left).copied()?, v.get(right).copied()?);
        (spread > 0.0 && a - b + spread >= 0.0).then_some(name)
    }

    fn flight_run<T: Float>(
        values: [T; 4],
        std_dev: [T; 4],
        correlation: Option<[[T; 4]; 4]>,
        strict: bool,
    ) -> Result<Fields<T>, UncertainError> {
        let [total_rise, total_run, opening_start, opening_height] = values;
        let nominal = flight_clear_height(total_rise, total_run, opening_start, opening_height)?;
        let names = ["total_rise", "total_run", "opening_start", "opening_height"];
        let bounds = [POS; 4];
        let context = Context::new(values, std_dev, correlation, names, bounds)?;
        let extra = dependent(
            &context,
            values,
            [0.0, -1.0, 1.0, 0.0],
            "opening_start",
            2,
            1,
        );
        let [r, l, s, h] = D::inputs(values.map(Float::to_f64));
        let vertical = h.minus(r.times(s).over(l));
        let normal = vertical.times(l).over(r.hypot(l));
        let make = |value: T, gradient: [f64; 4]| {
            field(
                Plan {
                    nominal: value,
                    values,
                    std_dev,
                    correlation,
                    names,
                    bounds,
                    gradient,
                    extra_warning: extra,
                    reasons: [NO_SLOPE; 4],
                    strict,
                }
                .run(),
            )
        };
        Ok(FlightClearanceU {
            vertical: make(nominal.vertical, vertical.gradient),
            normal: make(nominal.normal, normal.gradient),
        })
    }

    /// Full gradient and covariance propagation for [`flight_clear_height`].
    /// # Usage
    /// Lengths share one unit. Within two standard deviations of a limit of an input, or of
    /// `opening_start` reaching `total_run`, the result carries the `near_limit` warning.
    /// # Errors
    /// Returns the plain error or invalid standard deviations or correlations.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::stair_headroom::flight_clear_height_propagate;
    /// assert!(flight_clear_height_propagate([2.8_f64, 3.6, 1.0, 2.1], [0.01; 4], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`flight_clear_height`], [`flight_clear_height_u`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as `flight_clear_height`.
    ///
    /// Gap: same-as `flight_clear_height`, which is incomplete.
    pub fn flight_clear_height_propagate<T: Float>(
        values: [T; 4],
        std_dev: [T; 4],
        correlation: Option<[[T; 4]; 4]>,
    ) -> Result<Fields<T>, UncertainError> {
        flight_run(values, std_dev, correlation, true)
    }

    /// Measured inputs for [`flight_clear_height`], in the order of the plain call.
    /// # Usage
    /// Same units and ranges as the plain call; exact inputs give `std_dev` 0.
    /// # Errors
    /// Returns the plain error or an invalid standard deviation.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{stair_headroom::flight_clear_height_u, uncertain::Measured};
    /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
    /// assert!(flight_clear_height_u(m(2.8), m(3.6), m(1.0), m(2.1)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`flight_clear_height`], [`flight_clear_height_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as `flight_clear_height`.
    ///
    /// Gap: same-as `flight_clear_height`, which is incomplete.
    pub fn flight_clear_height_u<T: Float>(
        total_rise: Measured<T>,
        total_run: Measured<T>,
        opening_start: Measured<T>,
        opening_height: Measured<T>,
    ) -> Result<FlightClearanceU<Field<T>>, UncertainError> {
        let r = flight_run(
            [
                total_rise.value(),
                total_run.value(),
                opening_start.value(),
                opening_height.value(),
            ],
            [
                total_rise.std_dev(),
                total_run.std_dev(),
                opening_start.std_dev(),
                opening_height.std_dev(),
            ],
            None,
            false,
        )?;
        Ok(FlightClearanceU {
            vertical: r.vertical.map(|p| p.output),
            normal: r.normal.map(|p| p.output),
        })
    }

    fn winder_run<T: Float>(
        values: [T; 4],
        std_dev: [T; 4],
        correlation: Option<[[T; 4]; 4]>,
        strict: bool,
    ) -> Result<Propagated<T, 4>, UncertainError> {
        let [turn, winder_rise, opening_angle, opening_height] = values;
        let nominal = winder_clear_height(turn, winder_rise, opening_angle, opening_height)?;
        let names = ["turn", "winder_rise", "opening_angle", "opening_height"];
        let context = Context::new(values, std_dev, correlation, names, [POS; 4])?;
        let extra = dependent(
            &context,
            values,
            [-1.0, 0.0, 1.0, 0.0],
            "opening_angle",
            2,
            0,
        );
        let [t, r, a, h] = D::inputs(values.map(Float::to_f64));
        Plan {
            nominal,
            values,
            std_dev,
            correlation,
            names,
            bounds: [POS; 4],
            gradient: h.minus(r.times(a).over(t)).gradient,
            extra_warning: extra,
            reasons: [NO_SLOPE; 4],
            strict,
        }
        .run()
    }

    /// Full gradient and covariance propagation for [`winder_clear_height`].
    /// # Usage
    /// Lengths share one unit; angles share one unit. Within two standard deviations of a limit the
    /// result carries the `near_limit` warning.
    /// # Errors
    /// Returns the plain error or invalid standard deviations or correlations.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::stair_headroom::winder_clear_height_propagate;
    /// assert!(winder_clear_height_propagate([1.5_f64, 0.5, 0.5, 2.1], [0.01; 4], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`winder_clear_height`], [`winder_clear_height_u`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as `winder_clear_height`.
    ///
    /// Gap: same-as `winder_clear_height`, which is incomplete.
    pub fn winder_clear_height_propagate<T: Float>(
        values: [T; 4],
        std_dev: [T; 4],
        correlation: Option<[[T; 4]; 4]>,
    ) -> Result<Propagated<T, 4>, UncertainError> {
        winder_run(values, std_dev, correlation, true)
    }

    /// Measured inputs for [`winder_clear_height`], in the order of the plain call.
    /// # Usage
    /// Same units and ranges as the plain call; exact inputs give `std_dev` 0.
    /// # Errors
    /// Returns the plain error or an invalid standard deviation.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{stair_headroom::winder_clear_height_u, uncertain::Measured};
    /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
    /// assert!(winder_clear_height_u(m(1.5), m(0.5), m(0.5), m(2.1)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`winder_clear_height`], [`winder_clear_height_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as `winder_clear_height`.
    ///
    /// Gap: same-as `winder_clear_height`, which is incomplete.
    pub fn winder_clear_height_u<T: Float>(
        turn: Measured<T>,
        winder_rise: Measured<T>,
        opening_angle: Measured<T>,
        opening_height: Measured<T>,
    ) -> Result<Uncertain<T>, UncertainError> {
        Ok(winder_run(
            [
                turn.value(),
                winder_rise.value(),
                opening_angle.value(),
                opening_height.value(),
            ],
            [
                turn.std_dev(),
                winder_rise.std_dev(),
                opening_angle.std_dev(),
                opening_height.std_dev(),
            ],
            None,
            false,
        )?
        .output)
    }

    fn start_run<T: Float>(
        values: [T; 4],
        std_dev: [T; 4],
        correlation: Option<[[T; 4]; 4]>,
        strict: bool,
    ) -> Result<Propagated<T, 4>, UncertainError> {
        let [total_rise, total_run, opening_height, min_clear] = values;
        let nominal = headroom_opening_start(total_rise, total_run, opening_height, min_clear)?;
        let names = ["total_rise", "total_run", "opening_height", "min_clear"];
        let context = Context::new(values, std_dev, correlation, names, [POS; 4])?;
        let extra = dependent(&context, values, [0.0, 0.0, -1.0, 1.0], "min_clear", 3, 2);
        let [r, l, h, c] = D::inputs(values.map(Float::to_f64));
        Plan {
            nominal,
            values,
            std_dev,
            correlation,
            names,
            bounds: [POS; 4],
            gradient: h.minus(c).times(l).over(r).gradient,
            extra_warning: extra,
            reasons: [NO_SLOPE; 4],
            strict,
        }
        .run()
    }

    /// Full gradient and covariance propagation for [`headroom_opening_start`].
    /// # Usage
    /// Lengths share one unit. Within two standard deviations of a limit, or of `min_clear`
    /// reaching `opening_height`, the result carries the `near_limit` warning.
    /// # Errors
    /// Returns the plain error or invalid standard deviations or correlations.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::stair_headroom::headroom_opening_start_propagate;
    /// assert!(headroom_opening_start_propagate([2.8_f64, 3.6, 2.5, 2.0], [0.01; 4], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`headroom_opening_start`], [`headroom_opening_start_u`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as `headroom_opening_start`.
    ///
    /// Gap: same-as `headroom_opening_start`, which is incomplete.
    pub fn headroom_opening_start_propagate<T: Float>(
        values: [T; 4],
        std_dev: [T; 4],
        correlation: Option<[[T; 4]; 4]>,
    ) -> Result<Propagated<T, 4>, UncertainError> {
        start_run(values, std_dev, correlation, true)
    }

    /// Measured inputs for [`headroom_opening_start`], in the order of the plain call.
    /// # Usage
    /// Same units and ranges as the plain call; exact inputs give `std_dev` 0.
    /// # Errors
    /// Returns the plain error or an invalid standard deviation.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{stair_headroom::headroom_opening_start_u, uncertain::Measured};
    /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
    /// assert!(headroom_opening_start_u(m(2.8), m(3.6), m(2.5), m(2.0)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`headroom_opening_start`], [`headroom_opening_start_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as `headroom_opening_start`.
    ///
    /// Gap: same-as `headroom_opening_start`, which is incomplete.
    pub fn headroom_opening_start_u<T: Float>(
        total_rise: Measured<T>,
        total_run: Measured<T>,
        opening_height: Measured<T>,
        min_clear: Measured<T>,
    ) -> Result<Uncertain<T>, UncertainError> {
        Ok(start_run(
            [
                total_rise.value(),
                total_run.value(),
                opening_height.value(),
                min_clear.value(),
            ],
            [
                total_rise.std_dev(),
                total_run.std_dev(),
                opening_height.std_dev(),
                min_clear.std_dev(),
            ],
            None,
            false,
        )?
        .output)
    }
}

/// The result of [`stair_landings`]: the counts are plain integers, the lengths carry an uncertainty.
/// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LandingLayoutU<F> {
    /// Number of equal risers of the whole stair.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub risers: u32,
    /// Number of flights.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub flights: u32,
    /// Height of each riser.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub riser: F,
    /// Height of the first landing above the lower floor.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub landing_height: F,
    /// Horizontal length of the stair.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub total_run: F,
}

pub use landings_forms::*;
/// The uncertain forms of `stair_landings`, in a module so that the plain functions stay together.
mod landings_forms {
    use super::{Float, LandingLayoutU, stair_landings};
    use crate::uncertain::dual::D;
    use crate::uncertain::{
        Context, Measured, Plan, Propagated, Unavailable, Uncertain, UncertainError, field,
    };

    type Fields<T> = LandingLayoutU<Result<Propagated<T, 5>, Unavailable>>;
    const POS: (f64, f64) = (0.0, f64::INFINITY);
    const JUMP: &str = "a riser or flight count changes within two standard deviations";

    // The three lengths for `n` risers and `g` flights.
    fn lengths(raw: [f64; 5], n: f64, g: f64) -> [D<5>; 3] {
        let [rise, _riser_max, _flight_max, tread, landing] = D::inputs(raw);
        let riser = rise.over(D::c(n));
        let height = riser.times(D::c((n / g).ceil()));
        let run = D::c(n - g).times(tread).plus(D::c(g - 1.0).times(landing));
        [riser, height, run]
    }

    // The counts of the plain call at a point, or `None` when they are not valid there.
    fn counts(raw: [f64; 5]) -> Option<(f64, f64)> {
        if !(raw[0] > 0.0 && raw[1] > 0.0 && raw[2] > 0.0) {
            return None;
        }
        let n = (raw[0] / raw[1]).ceil().max(1.0);
        let g = (raw[0] / raw[2]).ceil().max(1.0);
        (g <= n && n.is_finite() && g.is_finite()).then_some((n, g))
    }

    // The other count pairs that a point within two standard deviations gives.
    fn other_counts(raw: [f64; 5], sd: [f64; 5], pair: (f64, f64)) -> ([(f64, f64); 32], usize) {
        // At most 2^5 corner points, so a fixed array holds every distinct pair.
        let mut moving = [0_usize; 5];
        let mut count = 0;
        for i in 0..5 {
            if sd.get(i).copied().unwrap_or(0.0) > 0.0 {
                if let Some(cell) = moving.get_mut(count) {
                    *cell = i;
                }
                count += 1;
            }
        }
        let moving = moving.get(..count).unwrap_or(&[]);
        let mut sides = [(0.0_f64, 0.0_f64); 32];
        let mut len = 0;
        for c in 0..(1_u32 << moving.len()) {
            let mut x = raw;
            for (k, &i) in moving.iter().enumerate() {
                let step = 2.0 * sd.get(i).copied().unwrap_or(0.0);
                if let Some(cell) = x.get_mut(i) {
                    *cell += if (c >> k) & 1 == 1 { step } else { -step };
                }
            }
            // Rust 1.85 has no let chains (stable only from 1.88), so the test is a filter.
            if let Some(other) = counts(x)
                .filter(|o| *o != pair && !sides.get(..len).unwrap_or(&[]).contains(o))
            {
                if let Some(cell) = sides.get_mut(len) {
                    *cell = other;
                    len += 1;
                }
            }
        }
        (sides, len)
    }

    // Gradient of one length after the seam rule: the side with the largest standard deviation,
    // scaled by `(u + s) / u` at a corner, or `None` at a jump.
    fn seam_gradient(
        context: &Context<5>,
        raw: [f64; 5],
        k: usize,
        nominal: D<5>,
        sides: &[(f64, f64)],
    ) -> Option<[f64; 5]> {
        let mut gradient = nominal.gradient;
        let mut u = context.sigma(gradient);
        let mut step = 0.0_f64;
        for &(sn, sg) in sides {
            let side = lengths(raw, sn, sg).get(k).copied()?;
            let side_u = context.sigma(side.gradient);
            step = step.max((side.value - nominal.value).abs());
            if side_u > u {
                u = side_u;
                gradient = side.gradient;
            }
        }
        if sides.is_empty() {
            return Some(gradient);
        }
        if step > 0.01 * u {
            return None;
        }
        let scale = if u > 0.0 { (u + step) / u } else { 1.0 };
        Some(gradient.map(|x| x * scale))
    }

    fn landings_run<T: Float>(
        values: [T; 5],
        std_dev: [T; 5],
        correlation: Option<[[T; 5]; 5]>,
        strict: bool,
    ) -> Result<Fields<T>, UncertainError> {
        let [rise, max_riser, max_flight, tread, landing] = values;
        let plain = stair_landings(rise, max_riser, max_flight, tread, landing)?;
        let names = [
            "total_rise",
            "max_riser",
            "max_flight_rise",
            "tread_depth",
            "landing_depth",
        ];
        let context = Context::new(values, std_dev, correlation, names, [POS; 5])?;
        let raw = values.map(Float::to_f64);
        let sd = std_dev.map(Float::to_f64);
        let pair = (f64::from(plain.risers), f64::from(plain.flights));
        let nominal = lengths(raw, pair.0, pair.1);
        let (side_array, side_len) = other_counts(raw, sd, pair);
        let sides = side_array.get(..side_len).unwrap_or(&[]);
        let near = (0..5)
            .find(|&i| sd.get(i).copied().unwrap_or(0.0) > 0.0)
            .and_then(|i| names.get(i).copied());
        let make = |k: usize, value: T| -> Result<Propagated<T, 5>, Unavailable> {
            let unit = nominal
                .get(k)
                .copied()
                .ok_or(Unavailable { reason: JUMP })?;
            let gradient =
                seam_gradient(&context, raw, k, unit, sides).ok_or(Unavailable { reason: JUMP })?;
            field(
                Plan {
                    nominal: value,
                    values,
                    std_dev,
                    correlation,
                    names,
                    bounds: [POS; 5],
                    gradient,
                    extra_warning: if sides.is_empty() { None } else { near },
                    reasons: [JUMP; 5],
                    strict,
                }
                .run(),
            )
        };
        let fields = LandingLayoutU {
            risers: plain.risers,
            flights: plain.flights,
            riser: make(0, plain.riser),
            landing_height: make(1, plain.landing_height),
            total_run: make(2, plain.total_run),
        };
        if fields.riser.is_err() && fields.landing_height.is_err() && fields.total_run.is_err() {
            return Err(UncertainError::Unavailable(Unavailable { reason: JUMP }));
        }
        Ok(fields)
    }

    /// Full gradient and covariance propagation for [`stair_landings`].
    /// # Usage
    /// Lengths share one unit. The gradient is the partial derivative of each length with respect to
    /// the five inputs. Where a riser or flight count can change within two standard deviations, a
    /// length whose step is at most 1 percent of its standard deviation gives the `near_limit`
    /// warning; any other length is unavailable.
    /// # Errors
    /// Returns the plain error, invalid standard deviations or correlations, or unavailable.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::stair_headroom::stair_landings_propagate;
    /// let r = stair_landings_propagate([3.0_f64, 0.18, 1.5, 0.28, 1.0], [0.0; 5], None);
    /// assert!(r.is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`stair_landings`], [`stair_landings_u`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as `stair_landings`.
    ///
    /// Gap: same-as `stair_landings`, which is incomplete.
    pub fn stair_landings_propagate<T: Float>(
        values: [T; 5],
        std_dev: [T; 5],
        correlation: Option<[[T; 5]; 5]>,
    ) -> Result<Fields<T>, UncertainError> {
        landings_run(values, std_dev, correlation, true)
    }

    /// Measured inputs for [`stair_landings`], in the order of the plain call.
    /// # Usage
    /// Same units and ranges as the plain call; exact inputs give `std_dev` 0.
    /// # Errors
    /// Returns the plain error or an invalid standard deviation, or unavailable when all lengths jump.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{stair_headroom::stair_landings_u, uncertain::Measured};
    /// let m = |v: f64| Measured::new(v, 0.0).unwrap();
    /// assert!(stair_landings_u(m(3.0), m(0.18), m(1.5), m(0.28), m(1.0)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`stair_landings`], [`stair_landings_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as `stair_landings`.
    ///
    /// Gap: same-as `stair_landings`, which is incomplete.
    pub fn stair_landings_u<T: Float>(
        total_rise: Measured<T>,
        max_riser: Measured<T>,
        max_flight_rise: Measured<T>,
        tread_depth: Measured<T>,
        landing_depth: Measured<T>,
    ) -> Result<LandingLayoutU<Result<Uncertain<T>, Unavailable>>, UncertainError> {
        let all = [
            total_rise,
            max_riser,
            max_flight_rise,
            tread_depth,
            landing_depth,
        ];
        let f = landings_run(
            all.map(|m| m.value()),
            all.map(|m| m.std_dev()),
            None,
            false,
        )?;
        Ok(LandingLayoutU {
            risers: f.risers,
            flights: f.flights,
            riser: f.riser.map(|p| p.output),
            landing_height: f.landing_height.map(|p| p.output),
            total_run: f.total_run.map(|p| p.output),
        })
    }
}

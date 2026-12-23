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
/// Use [`headroom_opening_start`](crate::headroom_opening_start) to find where an opening may
/// start for a clear height that you need. For a turning flight use
/// [`winder_clear_height`](crate::winder_clear_height). Take the total rise and run from
/// [`stair_layout`](crate::stair_layout). For the method, see [straight
/// line](https://en.wikipedia.org/wiki/Linear_function).
///
/// # See also
///
/// [`winder_clear_height`] for a winder. [`headroom_opening_start`] asks the opposite question.
/// Citation: none cited. Evaluated in `f32` or `f64`.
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
/// [`flight_clear_height`](crate::flight_clear_height) does the same for a straight flight.
/// [`winder_tread`](crate::winder_tread) gives the tread widths of a winder turn. For the
/// method, see [proportional](https://en.wikipedia.org/wiki/Proportionality_(mathematics).
///
/// # See also
///
/// [`flight_clear_height`] for a straight flight.
/// Citation: none cited. Evaluated in `f32` or `f64`.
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
/// It is the reverse of [`flight_clear_height`](crate::flight_clear_height). That function
/// gives the clear height at a known distance. This one gives the distance for a known clear
/// height. For the method, see [linear
/// equation](https://en.wikipedia.org/wiki/Linear_equation).
///
/// # See also
///
/// [`flight_clear_height`] gives the clear height for a given position.
/// Citation: none cited. Evaluated in `f32` or `f64`.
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
/// [`flight_clear_height`](crate::flight_clear_height) on each flight when you check headroom.
/// For the method, see [rounds up](https://en.wikipedia.org/wiki/Floor_and_ceiling_functions).
///
/// # See also
///
/// [`crate::stair::stair_layout`] lays out one straight flight.
/// Citation: none cited. Evaluated in `f32` or `f64`.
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

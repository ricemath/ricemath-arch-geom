//! Winder tread geometry: the width of a wedge-shaped tread at three distances from the pivot.
//!
//! Derivation (no source text read). A winder tread is bounded by two straight edges that
//! meet at the pivot with the angle `a`. At the distance `d` from the pivot, measured along the
//! bisector of the two edges, the tread is crossed by a line square to the bisector. By the
//! right triangle with half angle `a / 2`, the width there is `2 d tan(a / 2)`. The narrow end
//! is at `d = inner_distance`, the wide end at `inner_distance + stair_width`, and the walking
//! line at `inner_distance + walkline_distance`. The area between the narrow end and the wide
//! end is the difference of two triangles: `tan(a / 2) (far^2 - near^2)` with the two
//! distances. Lengths use one caller unit; the angle is in radians. No limit is built in: the
//! caller compares the widths.

use crate::error::{Error, check_nonnegative, check_positive, finite, invalid};
use crate::float::Float;

/// The widths and area of one winder tread.
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WinderTread<T> {
    /// Width of the tread at the narrow end, `2 * inner_distance * tan(angle / 2)`.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub narrow_width: T,
    /// Width of the tread at the walking line.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub walkline_width: T,
    /// Width of the tread at the wide end.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub wide_width: T,
    /// Area of the tread between the narrow end and the wide end.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub area: T,
}

/// Gives the tread widths of a winder for a walking line at a distance that the caller gives.
///
/// Module order: `t = tan(angle / 2)`, `narrow_width = 2 * inner_distance * t`,
/// `walkline_width = 2 * (inner_distance + walkline_distance) * t`,
/// `wide_width = 2 * (inner_distance + stair_width) * t` and
/// `area = t * stair_width * (2 * inner_distance + stair_width)`.
///
/// # Usage
///
/// Call it with the angle that one tread turns, the distance from the pivot to the narrow end,
/// the stair width and the distance of the walking line from the narrow end. All lengths use
/// one unit and the angle is in radians. Compare the three widths with your own limits.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first bad input in argument order: `angle` not in
/// `(0, PI)`, `inner_distance` negative or not finite, `stair_width` not positive and finite,
/// `walkline_distance` outside `[0, stair_width]`. [`Error::NotFinite`] means a result is not
/// finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::stair_winder::winder_tread;
/// let t = winder_tread(core::f64::consts::FRAC_PI_2, 1.0, 3.0, 1.5).unwrap();
/// assert!((t.narrow_width - 2.0).abs() < 1e-12);
/// assert!((t.wide_width - 8.0).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// Compare the three widths with limits that you choose.
/// [`winder_clear_height`](crate::stair_headroom::winder_clear_height) gives the clear height above a winder
/// flight. [`spiral_stair_layout`](crate::stair::spiral_stair_layout) covers a stair that turns all
/// the way. For the method, see [right triangle](https://en.wikipedia.org/wiki/Right_triangle).
///
/// # See also
///
/// [`crate::stair::stair_check`] checks a width against a limit. `flight_clear_height` is in
/// [`crate::stair_headroom`].
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/stair_winder.md#winder_tread`.
///
/// - No source text was read; the method is derived in this repository.
///
/// Gap: derivation not yet written in the method section.
pub fn winder_tread<T: Float>(
    angle: T,
    inner_distance: T,
    stair_width: T,
    walkline_distance: T,
) -> Result<WinderTread<T>, Error> {
    check_positive("angle", angle)?;
    if angle >= T::PI {
        return Err(invalid("angle", "must be less than PI"));
    }
    check_nonnegative("inner_distance", inner_distance)?;
    check_positive("stair_width", stair_width)?;
    check_nonnegative("walkline_distance", walkline_distance)?;
    if walkline_distance > stair_width {
        return Err(invalid("walkline_distance", "must not exceed stair_width"));
    }
    let t = (angle * T::HALF).tan();
    let walk_from_pivot = inner_distance + walkline_distance;
    let wide_from_pivot = inner_distance + stair_width;
    Ok(WinderTread {
        narrow_width: finite(T::TWO * inner_distance * t)?,
        walkline_width: finite(T::TWO * walk_from_pivot * t)?,
        wide_width: finite(T::TWO * wide_from_pivot * t)?,
        area: finite(t * stair_width * (T::TWO * inner_distance + stair_width))?,
    })
}

/// The result of [`winder_tread`] with one uncertain field for each width and the area.
/// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WinderTreadU<F> {
    /// Width at the narrow end.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub narrow_width: F,
    /// Width on the walking line.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub walkline_width: F,
    /// Width at the wide end.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub wide_width: F,
    /// Area between the narrow and the wide end.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub area: F,
}

pub use uncertain_forms::*;
/// The uncertain forms of this module, in a module so that the plain functions stay together.
mod uncertain_forms {
    use super::{Float, WinderTreadU, winder_tread};
    use crate::uncertain::{
        Context, Field, Measured, Plan, Propagated, Unavailable, UncertainError, field,
    };

    type Fields<T> = WinderTreadU<Result<Propagated<T, 4>, Unavailable>>;

    fn run<T: Float>(
        values: [T; 4],
        std_dev: [T; 4],
        correlation: Option<[[T; 4]; 4]>,
        strict: bool,
    ) -> Result<Fields<T>, UncertainError> {
        let [angle, inner_distance, stair_width, walkline_distance] = values;
        let nominal = winder_tread(angle, inner_distance, stair_width, walkline_distance)?;
        let names = [
            "angle",
            "inner_distance",
            "stair_width",
            "walkline_distance",
        ];
        let bounds = [
            (0.0, core::f64::consts::PI),
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
        ];
        let context = Context::new(values, std_dev, correlation, names, bounds)?;
        let [a, d, w, k] = values.map(Float::to_f64);
        let t = libm::tan(a / 2.0);
        let dt = f64::midpoint(1.0, t * t);
        // The walking line cannot pass the wide end: compare with the spread of walkline - width.
        let spread = 2.0 * context.sigma([0.0, 0.0, -1.0, 1.0]);
        let extra = (spread > 0.0 && k - w + spread >= 0.0).then_some("walkline_distance");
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
                    reasons: ["input has no finite single slope here"; 4],
                    strict,
                }
                .run(),
            )
        };
        Ok(WinderTreadU {
            narrow_width: make(nominal.narrow_width, [2.0 * d * dt, 2.0 * t, 0.0, 0.0]),
            walkline_width: make(
                nominal.walkline_width,
                [2.0 * (d + k) * dt, 2.0 * t, 0.0, 2.0 * t],
            ),
            wide_width: make(
                nominal.wide_width,
                [2.0 * (d + w) * dt, 2.0 * t, 2.0 * t, 0.0],
            ),
            area: make(
                nominal.area,
                [
                    dt * w * (2.0 * d + w),
                    2.0 * t * w,
                    t * (2.0 * d + 2.0 * w),
                    0.0,
                ],
            ),
        })
    }

    /// Full gradient and covariance propagation for [`winder_tread`].
    /// # Usage
    /// Lengths share one unit; the angle is in radians. Within two standard deviations of a limit
    /// of an input the result carries the `near_limit` warning.
    /// # Errors
    /// Returns the plain error or invalid standard deviations or correlations.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::stair_winder::winder_tread_propagate;
    /// assert!(winder_tread_propagate([1.0_f64, 0.1, 0.9, 0.5], [0.01; 4], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`winder_tread`], [`winder_tread_u`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`winder_tread`].
    ///
    /// Gap: same-as `winder_tread`, which is incomplete.
    pub fn winder_tread_propagate<T: Float>(
        values: [T; 4],
        std_dev: [T; 4],
        correlation: Option<[[T; 4]; 4]>,
    ) -> Result<Fields<T>, UncertainError> {
        run(values, std_dev, correlation, true)
    }

    /// Measured inputs for [`winder_tread`], in the order of the plain call.
    /// # Usage
    /// Same units and ranges as the plain call; exact inputs give `std_dev` 0.
    /// # Errors
    /// Returns the plain error or an invalid standard deviation.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{stair_winder::winder_tread_u, uncertain::Measured};
    /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
    /// assert!(winder_tread_u(m(1.0), m(0.1), m(0.9), m(0.5)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`winder_tread`], [`winder_tread_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`winder_tread`].
    ///
    /// Gap: same-as `winder_tread`, which is incomplete.
    pub fn winder_tread_u<T: Float>(
        angle: Measured<T>,
        inner_distance: Measured<T>,
        stair_width: Measured<T>,
        walkline_distance: Measured<T>,
    ) -> Result<WinderTreadU<Field<T>>, UncertainError> {
        let r = run(
            [
                angle.value(),
                inner_distance.value(),
                stair_width.value(),
                walkline_distance.value(),
            ],
            [
                angle.std_dev(),
                inner_distance.std_dev(),
                stair_width.std_dev(),
                walkline_distance.std_dev(),
            ],
            None,
            false,
        )?;
        Ok(WinderTreadU {
            narrow_width: r.narrow_width.map(|p| p.output),
            walkline_width: r.walkline_width.map(|p| p.output),
            wide_width: r.wide_width.map(|p| p.output),
            area: r.area.map(|p| p.output),
        })
    }
}

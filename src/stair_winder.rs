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

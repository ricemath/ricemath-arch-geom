//! Rafter list (common, hip and jack) of a hip roof over a rectangle, equal pitch on all sides.
//!
//! Derivation (plain plan and slope geometry; no source text was read). The plan is a
//! rectangle `length` by `width` with `length >= width`; all four planes have the pitch
//! `pitch = rise / run`, so the slope factor is `f = sqrt(1 + pitch^2)` and the hips run at
//! 45 degrees in plan. The ridge starts at `width/2` from the short walls. Rafters stand at the
//! spacing `s` along the long walls, measured from the near short wall (`x = k*s`, `k = 0, 1, ...`).
//!
//! - Common rafters: run `width/2`, length `(width/2)*f`; one on each long side at each `x` with
//!   `width/2 <= x <= length - width/2`. Count is twice the number of such `x`.
//! - Hip rafters: four; plan run `(width/2)*sqrt(2)`, rise `pitch*width/2`, so the length is
//!   `(width/2)*hypot(sqrt(2), pitch)`.
//! - Jack rafters: at `k*s` from a corner with `k >= 1` and `k*s < width/2` the jack meets the hip
//!   at 45 degrees, so its run is `k*s` and its length `k*s*f`. Each `k` gives 8 jacks (4 corners,
//!   2 planes at each corner); the layout is measured from each corner.

use crate::error::{Error, check_positive, finite, invalid};
use crate::float::Float;

/// The kind of a rafter group.
/// Units: none. Range: three kinds. Example: see [`hip_roof_framing`]. Citation: none cited.
///  Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RafterKind {
    /// A common rafter, from eave to ridge.
    Common,
    /// A hip rafter, from corner to ridge end.
    Hip,
    /// A jack rafter, from eave to hip.
    Jack,
}

/// A group of rafters of the same length.
/// Units: the caller's length unit. Range: finite. Example: see [`hip_roof_framing`]. Citation: none cited.
///  Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RafterGroup<T> {
    /// The kind of the rafters.
    /// Units: none. Range: three kinds. Example: see [`hip_roof_framing`]. Citation: none cited.
    ///  Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub kind: RafterKind,
    /// The number of rafters in the group.
    /// Units: none. Range: whole number. Example: see [`hip_roof_framing`]. Citation: none cited.
    ///  Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub count: u32,
    /// The true length of each rafter, along the slope.
    /// Units: the caller's length unit. Range: finite. Example: see [`hip_roof_framing`]. Citation: none cited.
    ///  Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub length: T,
}

/// Largest number of spacings along the length that the function accepts.
const MAX_STEPS: u32 = 1_000_000;

/// Lists the rafters of a hip roof over a rectangle into the caller's buffer.
///
/// The list is the common rafters, the hips, then one group of 8 jacks for each `k`. It writes
/// nothing when the buffer is too small. Returns the number of groups written.
///
/// # Usage
///
/// Call `hip_roof_framing(length, width, pitch, spacing, &mut out)`; all lengths in one unit,
/// `pitch = rise / run`. Make `out` 2 groups plus one group per jack step: when it is too short,
/// the error holds the needed length; call again with a buffer of that length.
///
/// # Errors
///
/// `InvalidInput` `"length"`, `"width"` (also when `length < width`), `"pitch"`, `"spacing"`
/// (also when more than 1,000,000 spacings fit along the length), in this order.
/// `BufferTooSmall { needed }` when `out.len() < needed`. `NotFinite` for overflow.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::framing::{RafterGroup, RafterKind, hip_roof_framing};
/// let blank = RafterGroup { kind: RafterKind::Common, count: 0, length: 0.0_f64 };
/// let mut out = [blank; 4];
/// let n = hip_roof_framing(10.0_f64, 6.0, 0.75, 2.0, &mut out).unwrap();
/// assert_eq!(n, 3); // common, hip, one jack step (k = 1)
/// assert_eq!(out[0].count, 4); // x = 4 and 6 on both long sides
/// ```
///
/// # How it fits
///
/// It uses the same slope factor as [`slope_factor`](crate::slope_factor).
/// [`rafter_cuts`](crate::rafter_cuts()) gives the saw angles for the hips and the jacks.
/// [`hip_valley`](crate::hip_valley) describes a single hip. For the method, see [hip
/// roof](https://en.wikipedia.org/wiki/Hip_roof).
///
/// # See also
///
/// [`rafter_length`](crate::rafter_length), [`hip_valley`](crate::hip_valley).
///
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/framing.md#hip_roof_framing`.
///
/// - No source text was read; the method is derived here.
pub fn hip_roof_framing<T: Float>(
    length: T,
    width: T,
    pitch: T,
    spacing: T,
    out: &mut [RafterGroup<T>],
) -> Result<usize, Error> {
    check_positive("length", length)?;
    check_positive("width", width)?;
    if width > length {
        return Err(invalid("width", "must not exceed length"));
    }
    check_positive("pitch", pitch)?;
    check_positive("spacing", spacing)?;
    let steps = finite(length / spacing)?;
    if steps > T::from_u32(MAX_STEPS) {
        return Err(invalid("spacing", "too small: over 1000000 spacings fit"));
    }
    let half = width * T::HALF;
    let top = length - half;
    let mut commons = 0_u32;
    let mut jacks = 0_u32;
    let mut k = T::ZERO;
    let mut x = T::ZERO;
    while x <= top {
        if x >= half {
            commons += 1;
        } else if x > T::ZERO {
            jacks += 1;
        }
        k = k + T::ONE;
        x = k * spacing;
    }
    let needed = 2 + jacks as usize;
    if out.len() < needed {
        return Err(Error::BufferTooSmall { needed });
    }
    let slope = (T::ONE + pitch * pitch).sqrt();
    let common_length = finite(half * slope)?;
    let hip_length = finite(half * T::TWO.sqrt().hypot(pitch))?;
    let mut groups = out.iter_mut();
    let mut put = |kind: RafterKind, count: u32, length: T| {
        if let Some(g) = groups.next() {
            *g = RafterGroup {
                kind,
                count,
                length,
            };
        }
    };
    put(RafterKind::Common, 2 * commons, common_length);
    put(RafterKind::Hip, 4, hip_length);
    let mut k = T::ONE;
    for _ in 0..jacks {
        put(RafterKind::Jack, 8, finite(k * spacing * slope)?);
        k = k + T::ONE;
    }
    Ok(needed)
}

#[rustfmt::skip]
#[path = "generated/framing.rs"]
mod forms;
pub use forms::*;

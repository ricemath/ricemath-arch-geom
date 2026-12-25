//! Backing and side-cut angles of a hip or valley rafter over a right-angle corner.
//!
//! Derivation (plain vector geometry; no source text was read). Wall A runs along the x axis
//! and wall B along the y axis; the eaves are at height 0. The plane of pitch `pa` is
//! `z = pa*y` (normal `nA = (0, -pa, 1)`); the plane of pitch `pb` is `z = pb*x` (normal
//! `nB = (-pb, 0, 1)`). Both planes contain the line with direction `d = (pa, pb, pa*pb)`:
//! this is the hip (or the valley, the same line seen from below).
//!
//! - Backing angle of a plane: an unbacked hip rafter has a flat top that holds `d` and the
//!   horizontal direction `h = (-pb, pa, 0)` square to `d` in plan. Its normal is
//!   `n0 = d x h = (-pa^2*pb, -pa*pb^2, pa^2 + pb^2)`. The angle between `n0` and the normal of a
//!   roof plane is the angle the top edge is cut back (bevelled) to lie in that plane.
//! - Side cut of a plane: a jack rafter in plane A runs down the slope with direction
//!   `ja = (0, 1, pa)`; in plane B with `jb = (1, 0, pb)`. The jack meets the hip at the angle
//!   `theta` between its direction and `d` (measured in the roof plane). The side cut is the
//!   angle from a square cut: `pi/2 - theta`.
//!
//! The angle between two vectors is `atan2(|u x v|, u . v)`.

use crate::error::{Error, check_positive, finite};
use crate::float::Float;

/// The cut angles of a hip or valley rafter, in radians.
/// Units: radians. Range: in `(0, pi/2)`. Example: see [`rafter_cuts`]. Citation: none cited.
///  Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RafterCuts<T> {
    /// Backing angle against the plane of pitch `pitch_a`.
    /// Units: radians. Range: in `(0, pi/2)`. Example: see [`rafter_cuts`]. Citation: none cited.
    ///  Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub backing_a: T,
    /// Backing angle against the plane of pitch `pitch_b`.
    /// Units: radians. Range: in `(0, pi/2)`. Example: see [`rafter_cuts`]. Citation: none cited.
    ///  Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub backing_b: T,
    /// Side cut of a jack rafter in the plane of pitch `pitch_a`.
    /// Units: radians. Range: in `(0, pi/2)`. Example: see [`rafter_cuts`]. Citation: none cited.
    ///  Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub side_cut_a: T,
    /// Side cut of a jack rafter in the plane of pitch `pitch_b`.
    /// Units: radians. Range: in `(0, pi/2)`. Example: see [`rafter_cuts`]. Citation: none cited.
    ///  Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub side_cut_b: T,
}

type V<T> = (T, T, T);

fn cross<T: Float>(u: V<T>, v: V<T>) -> V<T> {
    (
        u.1 * v.2 - u.2 * v.1,
        u.2 * v.0 - u.0 * v.2,
        u.0 * v.1 - u.1 * v.0,
    )
}

fn dot<T: Float>(u: V<T>, v: V<T>) -> T {
    u.0 * v.0 + u.1 * v.1 + u.2 * v.2
}

/// The angle between two vectors in `[0, pi]`.
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
fn angle<T: Float>(u: V<T>, v: V<T>) -> T {
    let c = cross(u, v);
    c.0.hypot(c.1).hypot(c.2).atan2(dot(u, v))
}

/// Backing and side-cut angles of the hip or valley over a right-angle corner.
///
/// Formula: with `d = (pa, pb, pa*pb)`, `n0 = (-pa^2*pb, -pa*pb^2, pa^2 + pb^2)`,
/// `backing_a = angle(n0, (0, -pa, 1))`, `backing_b = angle(n0, (-pb, 0, 1))`,
/// `side_cut_a = pi/2 - angle((0, 1, pa), d)`, `side_cut_b = pi/2 - angle((1, 0, pb), d)`.
///
/// # Usage
///
/// Call `rafter_cuts(pitch_a, pitch_b)` with the two pitches (`rise / run`, no unit), each
/// finite and greater than 0. The angles come out in radians. The plain call is all you need;
/// for equal pitches both angles of each kind are equal.
///
/// # Errors
///
/// `InvalidInput` `"pitch_a"`, then `"pitch_b"`, when a pitch is not finite and greater than 0.
/// `NotFinite` when a result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::rafter_cuts;
/// // Equal pitches: the two planes give the same angles.
/// let c = rafter_cuts(1.0_f64, 1.0).unwrap();
/// assert!((c.backing_a - c.backing_b).abs() < 1e-15);
/// assert!((c.side_cut_a - c.side_cut_b).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Use the same pitches as for [`hip_valley`](crate::hip_valley).
/// [`hip_roof_framing`](crate::hip_roof_framing) lists the rafters of a whole hip roof with
/// their lengths. For the method, see [cross
/// product](https://en.wikipedia.org/wiki/Cross_product).
///
/// # See also
///
/// [`hip_valley`](crate::hip_valley): the length and plan angle of the same line.
///
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/rafter_cuts.md#rafter_cuts`.
///
/// - No source text was read; the method is derived in this repository.
///
/// Gap: derivation not yet written in the method section.
pub fn rafter_cuts<T: Float>(pitch_a: T, pitch_b: T) -> Result<RafterCuts<T>, Error> {
    check_positive("pitch_a", pitch_a)?;
    check_positive("pitch_b", pitch_b)?;
    let (pa, pb) = (pitch_a, pitch_b);
    let d = (pa, pb, pa * pb);
    let n0 = (-(pa * pa * pb), -(pa * pb * pb), pa * pa + pb * pb);
    let half = T::FRAC_PI_2;
    Ok(RafterCuts {
        backing_a: finite(angle(n0, (T::ZERO, -pa, T::ONE)))?,
        backing_b: finite(angle(n0, (-pb, T::ZERO, T::ONE)))?,
        side_cut_a: finite(half - angle((T::ZERO, T::ONE, pa), d))?,
        side_cut_b: finite(half - angle((T::ONE, T::ZERO, pb), d))?,
    })
}

/// The uncertain forms of this module, in a module so that the plain functions stay together.
mod uncertain_forms {
    use super::{Float, RafterCuts, rafter_cuts};
    use crate::uncertain::dual::D;
    use crate::uncertain::{Context, Field, Measured, Propagated, UncertainError, field};

    /// Full gradient and covariance propagation for [`rafter_cuts`].
    /// # Usage
    /// Input and output units and nominal ranges match the plain call. Derivatives and
    /// covariance use f64; the nominal value retains the plain result bits. Near limits
    /// return a warning; individual unavailable outputs carry a reason.
    /// # Errors
    /// Plain input errors, invalid standard deviations or correlations, or no available output.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{rafter_cuts::rafter_cuts_propagate, uncertain::Measured};
    /// assert!(rafter_cuts_propagate([1.0_f64, 1.0_f64], [0.01; 2], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`rafter_cuts`], [`rafter_cuts_u`], [`rafter_cuts_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`rafter_cuts`].
    ///
    /// Gap: same-as `rafter_cuts`, which is incomplete.
    pub fn rafter_cuts_propagate<T: Float>(
        values: [T; 2],
        std_dev: [T; 2],
        correlation: Option<[[T; 2]; 2]>,
    ) -> Result<RafterCuts<Result<Propagated<T, 2>, crate::uncertain::Unavailable>>, UncertainError>
    {
        let [pitch_a, pitch_b] = values;
        let nominal = rafter_cuts(pitch_a, pitch_b)?;
        let context = Context::new(
            values,
            std_dev,
            correlation,
            ["pitch_a", "pitch_b"],
            [(0.0, f64::INFINITY), (0.0, f64::INFINITY)],
        )?;
        let [pitch_a, pitch_b] = D::inputs(values.map(Float::to_f64));
        let pa = pitch_a;
        let pb = pitch_b;
        let norm = ((pa).hypot(pb)).hypot((pa).times(pb));
        let result = RafterCuts {
            backing_a: field(context.finish(
                nominal.backing_a,
                ((((pa).times(pa)).over((pb).times(norm))).atan()).gradient,
            )),
            backing_b: field(context.finish(
                nominal.backing_b,
                ((((pb).times(pb)).over((pa).times(norm))).atan()).gradient,
            )),
            side_cut_a: field(context.finish(
                nominal.side_cut_a,
                (((pb).times((D::c(1.0)).hypot(pa))).atan2(pa)).gradient,
            )),
            side_cut_b: field(context.finish(
                nominal.side_cut_b,
                (((pa).times((D::c(1.0)).hypot(pb))).atan2(pb)).gradient,
            )),
        };
        if result.backing_a.is_err()
            && result.backing_b.is_err()
            && result.side_cut_a.is_err()
            && result.side_cut_b.is_err()
        {
            return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
                reason: "no output has a representable uncertainty",
            }));
        }
        Ok(result)
    }

    /// Independent measured inputs for [`rafter_cuts`].
    /// # Usage
    /// Input and output units and nominal ranges match the plain call. Derivatives and
    /// covariance use f64; the nominal value retains the plain result bits. Near limits
    /// return a warning; individual unavailable outputs carry a reason.
    /// # Errors
    /// Plain input errors, invalid standard deviations or correlations, or no available output.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{rafter_cuts::rafter_cuts_u, uncertain::Measured};
    /// assert!(rafter_cuts_u(Measured::exact(1.0_f64), Measured::exact(1.0_f64)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`rafter_cuts`], [`rafter_cuts_u`], [`rafter_cuts_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`rafter_cuts`].
    ///
    /// Gap: same-as `rafter_cuts`, which is incomplete.
    pub fn rafter_cuts_u<T: Float>(
        pitch_a: Measured<T>,
        pitch_b: Measured<T>,
    ) -> Result<RafterCuts<Field<T>>, UncertainError> {
        let result = rafter_cuts_propagate(
            [pitch_a.value(), pitch_b.value()],
            [pitch_a.std_dev(), pitch_b.std_dev()],
            None,
        )?;
        Ok(RafterCuts {
            backing_a: result.backing_a.map(|p| p.output),
            backing_b: result.backing_b.map(|p| p.output),
            side_cut_a: result.side_cut_a.map(|p| p.output),
            side_cut_b: result.side_cut_b.map(|p| p.output),
        })
    }
}

pub use uncertain_forms::*;

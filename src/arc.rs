//! Circular arcs and segment areas from a chord and rise or a radius and central angle.
//!
//! Lengths use one caller-selected unit; areas use its square and angles are in radians.
//! The rise can exceed half the chord, describing an arc larger than a semicircle.
//! Segment areas use the series for `angle - sin(angle)` below one radian to avoid
//! cancellation for nearly flat arcs. Multiplication by the radius is staged to avoid
//! squaring a large radius before multiplying by a small segment factor.

use crate::error::{Error, check_finite, check_positive, finite, invalid};
use crate::float::Float;

/// The geometry of a circular arc and the segment between the arc and its chord.
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArcSegment<T> {
    /// Radius of the circle, in the caller's length unit; finite and > 0. Example: 1.25 for a chord 2 and rise 0.5.
    /// Citation: none cited. Evaluated in `f32` or `f64`.
    pub radius: T,
    /// Central angle of the arc, in radians, in `(0, 2 pi)`. Example: `pi` for a half circle.
    /// Range: finite. Citation: none cited. Evaluated in `f32` or `f64`.
    pub angle: T,
    /// Straight distance between the arc's ends, in the length unit; >= 0. Example: 2 for a half circle of radius 1.
    /// Range: finite. Citation: none cited. Evaluated in `f32` or `f64`.
    pub chord: T,
    /// Largest distance from the chord to the arc, in the length unit; >= 0. Example: 1 for a half circle of radius 1.
    /// Range: finite. Citation: none cited. Evaluated in `f32` or `f64`.
    pub rise: T,
    /// Length along the arc, in the length unit; `radius * angle`. Example: `pi` for a half circle of radius 1.
    /// Range: finite. Citation: none cited. Evaluated in `f32` or `f64`.
    pub arc_length: T,
    /// Area between the chord and the arc, in the length unit squared; >= 0. Example: `pi / 2` for a half circle of radius 1.
    /// Each field is evaluated in the caller's type `T` (D45); no citation is attached (`read: none`).
    /// Range: finite.
    pub area: T,
}

/// The power series of `a - sin(a)`, including at most twelve correction terms.
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
fn segment_series<T: Float>(a: T) -> T {
    let q = a * a;
    let mut t = a * q / T::from_u32(6);
    let mut s = t;
    for k in 1..=12 {
        t = -t * q / T::from_u32((2 * k + 2) * (2 * k + 3));
        s = s + t;
        if t.abs() <= T::EPSILON * s.abs() {
            break;
        }
    }
    s
}

/// The segment factor, using the series below one radian.
/// Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
fn seg<T: Float>(a: T) -> T {
    if a < T::ONE {
        segment_series(a)
    } else {
        a - a.sin()
    }
}

/// Completes the geometry and checks every result field for finiteness.
/// Units: caller's units; radians for angles. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
fn segment<T: Float>(radius: T, angle: T, chord: T, rise: T) -> Result<ArcSegment<T>, Error> {
    let arc_length = radius * angle;
    let area = ((radius * seg(angle)) * radius) * T::HALF;
    Ok(ArcSegment {
        radius: finite(radius)?,
        angle: finite(angle)?,
        chord: finite(chord)?,
        rise: finite(rise)?,
        arc_length: finite(arc_length)?,
        area: finite(area)?,
    })
}

/// Computes a circular arc from its positive, finite `chord` and `rise`.
///
/// With `h = chord / 2`, the radius is `(h * (h / rise) + rise) / 2` and the
/// angle is `4 * atan(rise / h)`. Arc length is `radius * angle`; segment area is
/// `radius^2 * (angle - sin(angle)) / 2`, evaluated with a series below one radian.
///
/// # Usage
///
/// Use this when you know the chord (span) and the rise (sagitta) of an arc, for example a
/// curved head or an arched opening. Use
/// [`arc_from_radius_angle`] when the radius and the angle
/// are known instead. `chord` and `rise` are lengths in one unit, finite and greater than
/// 0. The angle is in radians. Use `f64` for a very shallow arc (a small `rise / chord`);
/// `f32` loses digits in the radius. Common mistake: a rise that is more than half the
/// chord is a major arc; the function accepts it.
///
/// # Errors
///
/// `InvalidInput` names `"chord"` or `"rise"` when it is not finite and greater
/// than zero, checked in that order. `NotFinite` means a result field is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::arc_from_chord_rise;
/// let arc = arc_from_chord_rise(4.0_f64, 2.0).unwrap();
/// assert!((arc.radius - 2.0).abs() < 1e-14);
/// assert!((arc.angle - core::f64::consts::PI).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// [`arc_from_radius_angle`] starts from the radius and the angle
/// instead. Both return the same `ArcSegment`. For the method, see [Pythagorean
/// theorem](https://en.wikipedia.org/wiki/Pythagorean_theorem).
///
/// # See also
///
/// - [`arc_from_radius_angle`]: from a radius and an angle.
///
/// Citation: none cited.
/// # References
///
/// Method: `docs/methods/arc.md#arc_from_chord_rise`.
///
/// - elementary-plane-and-solid, missing (nobody read it).
///
/// Gap: textbook source not read (`read: none`, locator missing).
pub fn arc_from_chord_rise<T: Float>(chord: T, rise: T) -> Result<ArcSegment<T>, Error> {
    check_positive("chord", chord)?;
    check_positive("rise", rise)?;
    let h = chord * T::HALF;
    let radius = (h * (h / rise) + rise) * T::HALF;
    let angle = T::from_u32(4) * (rise / h).atan();
    segment(radius, angle, chord, rise)
}

/// Computes a circular arc from a positive, finite `radius` and an `angle` in `(0, 2 pi)`.
///
/// The chord is `2 * radius * sin(angle / 2)` and the rise is
/// `2 * radius * sin(angle / 4)^2`. Arc length is `radius * angle`; segment area is
/// `radius^2 * (angle - sin(angle)) / 2`, evaluated with a series below one radian.
/// Angles are finite radians and the upper bound is the floating-point type's `TAU`.
///
/// # Usage
///
/// Use this when you know the radius and the central angle of an arc. Use
/// [`arc_from_chord_rise`] when the chord and the rise are
/// known instead. `radius` is a length, finite and greater than 0. `angle` is in radians,
/// in `(0, 2 pi)`. Common mistake: passing degrees. Convert with `deg * PI / 180` first.
///
/// # Errors
///
/// `InvalidInput` names `"radius"` when it is not finite and greater than zero,
/// or `"angle"` when it is not finite or outside `(0, 2 pi)`, checked in that order.
/// `NotFinite` means a result field is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::arc_from_radius_angle;
/// let arc = arc_from_radius_angle(2.0_f64, core::f64::consts::PI).unwrap();
/// assert!((arc.chord - 4.0).abs() < 1e-14);
/// assert!((arc.rise - 2.0).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// [`arc_from_chord_rise`] starts from a measured width and rise
/// instead. Both return the same `ArcSegment`. For the method, see [Taylor
/// series](https://en.wikipedia.org/wiki/Taylor_series).
///
/// # See also
///
/// - [`arc_from_chord_rise`]: from a chord and a rise.
///
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/arc.md#arc_from_radius_angle`.
///
/// - elementary-plane-and-solid, missing (nobody read it).
///
/// Gap: textbook source not read (`read: none`, locator missing).
pub fn arc_from_radius_angle<T: Float>(radius: T, angle: T) -> Result<ArcSegment<T>, Error> {
    check_positive("radius", radius)?;
    check_finite("angle", angle)?;
    if angle <= T::ZERO || angle >= T::TAU {
        return Err(invalid("angle", "must be in (0, 2 pi)"));
    }
    let s4 = (angle * T::from_f64(0.25)).sin();
    let chord = T::TWO * radius * (angle * T::HALF).sin();
    let rise = T::TWO * radius * s4 * s4;
    segment(radius, angle, chord, rise)
}

/// The uncertain forms of this module, in a module so that the plain functions stay together.
mod uncertain_forms {
    use super::{ArcSegment, Float, arc_from_chord_rise, arc_from_radius_angle};
    use crate::uncertain::dual::D;
    use crate::uncertain::{Context, Field, Measured, Propagated, UncertainError, field};

    /// Full gradient and covariance propagation for [`arc_from_radius_angle`].
    /// # Usage
    /// Input and output units and nominal ranges match the plain call. Derivatives and
    /// covariance use f64; the nominal value retains the plain result bits. Near limits
    /// return a warning; individual unavailable outputs carry a reason.
    /// # Errors
    /// Plain input errors, invalid standard deviations or correlations, or no available output.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{arc::arc_from_radius_angle_propagate, uncertain::Measured};
    /// assert!(arc_from_radius_angle_propagate([1.0_f64, 1.0_f64], [0.01; 2], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`arc_from_radius_angle`], [`arc_from_radius_angle_u`], [`arc_from_radius_angle_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`arc_from_radius_angle`].
    ///
    /// Gap: same-as `arc_from_radius_angle`, which is incomplete.
    pub fn arc_from_radius_angle_propagate<T: Float>(
        values: [T; 2],
        std_dev: [T; 2],
        correlation: Option<[[T; 2]; 2]>,
    ) -> Result<ArcSegment<Result<Propagated<T, 2>, crate::uncertain::Unavailable>>, UncertainError>
    {
        let [radius, angle] = values;
        let nominal = arc_from_radius_angle(radius, angle)?;
        let context = Context::new(
            values,
            std_dev,
            correlation,
            ["radius", "angle"],
            [(0.0, f64::INFINITY), (0.0, core::f64::consts::TAU)],
        )?;
        let [radius, angle] = D::inputs(values.map(Float::to_f64));
        let chord = ((D::c(2.0)).times(radius)).times(((angle).over(D::c(2.0))).sin());
        let rise = (((D::c(2.0)).times(radius)).times(((angle).over(D::c(4.0))).sin()))
            .times(((angle).over(D::c(4.0))).sin());
        let result = ArcSegment {
            radius: field(context.finish(nominal.radius, (radius).gradient)),
            angle: field(context.finish(nominal.angle, (angle).gradient)),
            chord: field(context.finish(nominal.chord, (chord).gradient)),
            rise: field(context.finish(nominal.rise, (rise).gradient)),
            arc_length: field(context.finish(nominal.arc_length, ((radius).times(angle)).gradient)),
            area: field(
                context.finish(
                    nominal.area,
                    ((((radius).times(radius)).times((angle).minus((angle).sin())))
                        .over(D::c(2.0)))
                    .gradient,
                ),
            ),
        };
        if result.radius.is_err()
            && result.angle.is_err()
            && result.chord.is_err()
            && result.rise.is_err()
            && result.arc_length.is_err()
            && result.area.is_err()
        {
            return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
                reason: "no output has a representable uncertainty",
            }));
        }
        Ok(result)
    }

    /// Independent measured inputs for [`arc_from_radius_angle`].
    /// # Usage
    /// Input and output units and nominal ranges match the plain call. Derivatives and
    /// covariance use f64; the nominal value retains the plain result bits. Near limits
    /// return a warning; individual unavailable outputs carry a reason.
    /// # Errors
    /// Plain input errors, invalid standard deviations or correlations, or no available output.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{arc::arc_from_radius_angle_u, uncertain::Measured};
    /// assert!(arc_from_radius_angle_u(Measured::exact(1.0_f64), Measured::exact(1.0_f64)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`arc_from_radius_angle`], [`arc_from_radius_angle_u`], [`arc_from_radius_angle_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`arc_from_radius_angle`].
    ///
    /// Gap: same-as `arc_from_radius_angle`, which is incomplete.
    pub fn arc_from_radius_angle_u<T: Float>(
        radius: Measured<T>,
        angle: Measured<T>,
    ) -> Result<ArcSegment<Field<T>>, UncertainError> {
        let result = arc_from_radius_angle_propagate(
            [radius.value(), angle.value()],
            [radius.std_dev(), angle.std_dev()],
            None,
        )?;
        Ok(ArcSegment {
            radius: result.radius.map(|p| p.output),
            angle: result.angle.map(|p| p.output),
            chord: result.chord.map(|p| p.output),
            rise: result.rise.map(|p| p.output),
            arc_length: result.arc_length.map(|p| p.output),
            area: result.area.map(|p| p.output),
        })
    }

    /// Full gradient and covariance propagation for [`arc_from_chord_rise`].
    /// # Usage
    /// Input and output units and nominal ranges match the plain call. Derivatives and
    /// covariance use f64; the nominal value retains the plain result bits. Near limits
    /// return a warning; individual unavailable outputs carry a reason.
    /// # Errors
    /// Plain input errors, invalid standard deviations or correlations, or no available output.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{arc::arc_from_chord_rise_propagate, uncertain::Measured};
    /// assert!(arc_from_chord_rise_propagate([1.0_f64, 1.0_f64], [0.01; 2], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`arc_from_chord_rise`], [`arc_from_chord_rise_u`], [`arc_from_chord_rise_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`arc_from_chord_rise`].
    ///
    /// Gap: same-as `arc_from_chord_rise`, which is incomplete.
    pub fn arc_from_chord_rise_propagate<T: Float>(
        values: [T; 2],
        std_dev: [T; 2],
        correlation: Option<[[T; 2]; 2]>,
    ) -> Result<ArcSegment<Result<Propagated<T, 2>, crate::uncertain::Unavailable>>, UncertainError>
    {
        let [chord, rise] = values;
        let nominal = arc_from_chord_rise(chord, rise)?;
        let context = Context::new(
            values,
            std_dev,
            correlation,
            ["chord", "rise"],
            [(0.0, f64::INFINITY), (0.0, f64::INFINITY)],
        )?;
        let [chord, rise] = D::inputs(values.map(Float::to_f64));
        let radius =
            ((((chord).times(chord)).over((D::c(4.0)).times(rise))).plus(rise)).over(D::c(2.0));
        let angle = (D::c(4.0)).times((((D::c(2.0)).times(rise)).over(chord)).atan());
        let result = ArcSegment {
            radius: field(context.finish(nominal.radius, (radius).gradient)),
            angle: field(context.finish(nominal.angle, (angle).gradient)),
            chord: field(context.finish(nominal.chord, (chord).gradient)),
            rise: field(context.finish(nominal.rise, (rise).gradient)),
            arc_length: field(context.finish(nominal.arc_length, ((radius).times(angle)).gradient)),
            area: field(
                context.finish(
                    nominal.area,
                    ((((radius).times(radius)).times((angle).minus((angle).sin())))
                        .over(D::c(2.0)))
                    .gradient,
                ),
            ),
        };
        if result.radius.is_err()
            && result.angle.is_err()
            && result.chord.is_err()
            && result.rise.is_err()
            && result.arc_length.is_err()
            && result.area.is_err()
        {
            return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
                reason: "no output has a representable uncertainty",
            }));
        }
        Ok(result)
    }

    /// Independent measured inputs for [`arc_from_chord_rise`].
    /// # Usage
    /// Input and output units and nominal ranges match the plain call. Derivatives and
    /// covariance use f64; the nominal value retains the plain result bits. Near limits
    /// return a warning; individual unavailable outputs carry a reason.
    /// # Errors
    /// Plain input errors, invalid standard deviations or correlations, or no available output.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{arc::arc_from_chord_rise_u, uncertain::Measured};
    /// assert!(arc_from_chord_rise_u(Measured::exact(1.0_f64), Measured::exact(1.0_f64)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`arc_from_chord_rise`], [`arc_from_chord_rise_u`], [`arc_from_chord_rise_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`arc_from_chord_rise`].
    ///
    /// Gap: same-as `arc_from_chord_rise`, which is incomplete.
    pub fn arc_from_chord_rise_u<T: Float>(
        chord: Measured<T>,
        rise: Measured<T>,
    ) -> Result<ArcSegment<Field<T>>, UncertainError> {
        let result = arc_from_chord_rise_propagate(
            [chord.value(), rise.value()],
            [chord.std_dev(), rise.std_dev()],
            None,
        )?;
        Ok(ArcSegment {
            radius: result.radius.map(|p| p.output),
            angle: result.angle.map(|p| p.output),
            chord: result.chord.map(|p| p.output),
            rise: result.rise.map(|p| p.output),
            arc_length: result.arc_length.map(|p| p.output),
            area: result.area.map(|p| p.output),
        })
    }
}

pub use uncertain_forms::*;

#[cfg(test)]
mod tests {
    use super::segment_series;
    use crate::float::Float;

    #[test]
    fn series_agrees_at_one() {
        let a = 1.0_f64;
        let direct = a - Float::sin(a);
        assert!(Float::abs(segment_series(a) - direct) <= 8.0 * f64::EPSILON * direct);
    }
}

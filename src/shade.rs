//! Sun-shading geometry for a wall, an infinitely long overhang and an infinitely tall fin.
//!
//! The caller supplies the sun altitude and both azimuths in one convention. All angles are
//! radians and all lengths use one unit. Horizontal shadow angles wrap to `(-pi, pi]`;
//! vertical shadow angles describe the sun ray in the vertical plane normal to the wall.
//! Shading fractions clamp to `[0, 1]`. The caller selects the fin on the sun side.

use crate::error::{Error, check_finite, check_nonnegative, check_positive, finite, invalid};
use crate::float::Float;

/// Shadow angles of the sun relative to the outward normal of a wall.
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowAngles<T> {
    /// Azimuth difference in radians, reduced to `(-pi, pi]`.
    /// Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub horizontal: T,
    /// Profile angle in radians, from the ray projected normal to the wall.
    /// Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub vertical: T,
    /// True when the sun is above the horizon and in front of the wall.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub facing: bool,
}

/// Computes `horizontal = wrap(azimuth - wall_azimuth)` and the profile angle
/// `atan2(sin(altitude), cos(altitude) * cos(horizontal))`.
///
/// Inputs are finite: altitude in `[-pi/2, pi/2]`, both azimuths in `[-TAU, TAU]`.
/// The wall azimuth describes its outward normal, in the sun azimuth convention.
///
/// # Usage
///
/// Use this to get the angles that the shading functions need from the sun position and the
/// wall direction. Pass its `vertical` to [`overhang_shade`] and its
/// `horizontal` to [`fin_shade`]. `altitude` is in `[-pi/2, pi/2]` and
/// both azimuths are in `[-TAU, TAU]`, all in radians. Common mistake: degrees instead of
/// radians, or a wall azimuth that points along the wall instead of along its outward
/// normal. The `facing` flag is false when the sun is behind the wall.
///
/// # Errors
///
/// Returns `InvalidInput` with the first invalid argument name, or `NotFinite` if a result
/// is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::shadow_angles;
/// let s = shadow_angles(0.5_f64, 0.0, 0.0).unwrap();
/// assert!(s.facing);
/// assert!((s.vertical - 0.5).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Pass `vertical` to [`overhang_shade`],
/// [`overhang_projection`] and
/// [`finite_overhang_shade`]. Pass `horizontal` to
/// [`fin_shade`] and [`finite_overhang_shade`].
/// For the method, see [horizontal coordinate
/// system](https://en.wikipedia.org/wiki/Horizontal_coordinate_system).
///
/// # See also
///
/// - [`overhang_shade`]: use the vertical angle.
/// - [`fin_shade`]: use the horizontal angle.
///
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/shade.md#shadow_angles`.
///
/// - shadow-angle-geometry-of, missing (nobody read it).
///
/// Gap: textbook source not read (`read: none`, locator missing).
pub fn shadow_angles<T: Float>(
    altitude: T,
    azimuth: T,
    wall_azimuth: T,
) -> Result<ShadowAngles<T>, Error> {
    check_finite("altitude", altitude)?;
    if altitude < -T::FRAC_PI_2 || altitude > T::FRAC_PI_2 {
        return Err(invalid("altitude", "must be in [-pi/2, pi/2]"));
    }
    check_finite("azimuth", azimuth)?;
    if azimuth < -T::TAU || azimuth > T::TAU {
        return Err(invalid("azimuth", "must be in [-TAU, TAU]"));
    }
    check_finite("wall_azimuth", wall_azimuth)?;
    if wall_azimuth < -T::TAU || wall_azimuth > T::TAU {
        return Err(invalid("wall_azimuth", "must be in [-TAU, TAU]"));
    }
    let mut d = azimuth - wall_azimuth;
    if d > T::PI {
        d = d - T::TAU;
    }
    if d > T::PI {
        d = d - T::TAU;
    }
    if d <= -T::PI {
        d = d + T::TAU;
    }
    if d <= -T::PI {
        d = d + T::TAU;
    }
    let cd = d.cos();
    let vertical = altitude.sin().atan2(altitude.cos() * cd);
    Ok(ShadowAngles {
        horizontal: finite(d)?,
        vertical: finite(vertical)?,
        facing: altitude > T::ZERO && cd > T::ZERO,
    })
}

/// Fraction of window height shaded: `clamp((projection * tan(vertical_angle) - gap) /
/// height, 0, 1)` for an infinitely long overhang.
///
/// All inputs are finite; projection and height are greater than zero, gap is nonnegative,
/// and vertical angle is in `[0, pi/2)` radians.
///
/// # Usage
///
/// Use this for the share of a window height that a horizontal overhang shades. Use
/// [`overhang_projection`] for the reverse: the projection
/// needed for a share. `projection`, `height` greater than 0, `gap` not negative, in one
/// unit; `vertical_angle` is the profile angle in radians in `[0, pi/2)`, for example from
/// [`shadow_angles`]. Common mistake: the plain altitude is not the
/// profile angle when the sun is off the wall normal.
///
/// # Errors
///
/// Returns `InvalidInput` with the first invalid argument name, or `NotFinite` if the
/// result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::overhang_shade;
/// let f = overhang_shade(1.0_f64, 0.0, 2.0, core::f64::consts::FRAC_PI_4).unwrap();
/// assert!((f - 0.5).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Take the vertical angle from [`shadow_angles`].
/// [`overhang_projection`] answers the reverse question. For an
/// overhang of limited width use [`finite_overhang_shade`]. For
/// the method, see [overhang](https://en.wikipedia.org/wiki/Overhang_(architecture)).
///
/// # See also
///
/// - [`overhang_projection`]: the inverse: projection for a fraction.
/// - [`fin_shade`]: a vertical fin.
/// - [`shadow_angles`]: the angles.
///
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/shade.md#overhang_shade`.
///
/// - shadow-angle-geometry-of, missing (nobody read it).
///
/// Gap: textbook source not read (`read: none`, locator missing).
pub fn overhang_shade<T: Float>(
    projection: T,
    gap: T,
    height: T,
    vertical_angle: T,
) -> Result<T, Error> {
    check_positive("projection", projection)?;
    check_nonnegative("gap", gap)?;
    check_positive("height", height)?;
    check_finite("vertical_angle", vertical_angle)?;
    if vertical_angle < T::ZERO || vertical_angle >= T::FRAC_PI_2 {
        return Err(invalid("vertical_angle", "must be in [0, pi/2)"));
    }
    let v = (projection * vertical_angle.tan() - gap) / height;
    finite(clamp_fraction(v))
}

/// Overhang projection `(gap + fraction * height) / tan(vertical_angle)` needed to shade
/// a fraction of window height.
///
/// All inputs are finite; gap is nonnegative, height is greater than zero, vertical angle
/// is in `(0, pi/2)` radians, and fraction is in `[0, 1]`.
///
/// # Usage
///
/// Use this to find how far an overhang must project to shade a fraction of a window
/// height. Use [`overhang_shade`] to find the fraction for a given
/// projection. `gap` is not negative, `height` is greater than 0, `vertical_angle` is in
/// `(0, pi/2)` radians, and `fraction` is in `[0, 1]`. Common mistake: a fraction in
/// percent; give `0.5`, not `50`.
///
/// # Errors
///
/// Returns `InvalidInput` with the first invalid argument name, or `NotFinite` if the
/// projection overflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::overhang_projection;
/// let p = overhang_projection(0.0_f64, 2.0, core::f64::consts::FRAC_PI_4, 0.5).unwrap();
/// assert!((p - 1.0).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// It is the reverse of [`overhang_shade`]. Take the vertical angle from
/// [`shadow_angles`]. For the method, see
/// [tangent](https://en.wikipedia.org/wiki/Trigonometric_functions).
///
/// # See also
///
/// - [`overhang_shade`]: the inverse: fraction for a projection.
/// - [`shadow_angles`]: the vertical angle.
///
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/shade.md#overhang_projection`.
///
/// - shadow-angle-geometry-of, missing (nobody read it).
///
/// Gap: textbook source not read (`read: none`, locator missing).
pub fn overhang_projection<T: Float>(
    gap: T,
    height: T,
    vertical_angle: T,
    fraction: T,
) -> Result<T, Error> {
    check_nonnegative("gap", gap)?;
    check_positive("height", height)?;
    check_finite("vertical_angle", vertical_angle)?;
    if vertical_angle <= T::ZERO || vertical_angle >= T::FRAC_PI_2 {
        return Err(invalid("vertical_angle", "must be in (0, pi/2)"));
    }
    check_finite("fraction", fraction)?;
    if fraction < T::ZERO || fraction > T::ONE {
        return Err(invalid("fraction", "must be in [0, 1]"));
    }
    finite((gap + fraction * height) / vertical_angle.tan())
}

/// Fraction of window width shaded: `clamp((projection * abs(tan(horizontal_angle)) -
/// gap) / width, 0, 1)` for an infinitely tall fin on the sun side.
///
/// All inputs are finite; projection and width are greater than zero, gap is nonnegative,
/// and the horizontal angle has absolute value less than `pi/2` radians.
///
/// # Usage
///
/// Use this for the share of a window width that a vertical fin shades on the sun side. Use
/// [`overhang_shade`] for a horizontal overhang. `projection`,
/// `width` greater than 0, `gap` not negative, in one unit; `horizontal_angle` is in
/// radians with absolute value below `pi/2`, for example from
/// [`shadow_angles`]. Common mistake: the sign of the angle is
/// ignored, so the fin must be on the sun side.
///
/// # Errors
///
/// Returns `InvalidInput` with the first invalid argument name, or `NotFinite` if the
/// result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::fin_shade;
/// let f = fin_shade(1.0_f64, 0.0, 2.0, -core::f64::consts::FRAC_PI_4).unwrap();
/// assert!((f - 0.5).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Take the horizontal angle from [`shadow_angles`].
/// [`overhang_shade`] is the matching function for a horizontal
/// overhang. For an overhang and fins together use
/// [`overhang_fins_shade`](crate::overhang_fins_shade). For the method, see
/// [tangent](https://en.wikipedia.org/wiki/Trigonometric_functions).
///
/// # See also
///
/// - [`overhang_shade`]: a horizontal overhang.
/// - [`shadow_angles`]: the horizontal angle.
///
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/shade.md#fin_shade`.
///
/// - shadow-angle-geometry-of, missing (nobody read it).
///
/// Gap: textbook source not read (`read: none`, locator missing).
pub fn fin_shade<T: Float>(
    projection: T,
    gap: T,
    width: T,
    horizontal_angle: T,
) -> Result<T, Error> {
    check_positive("projection", projection)?;
    check_nonnegative("gap", gap)?;
    check_positive("width", width)?;
    check_finite("horizontal_angle", horizontal_angle)?;
    if horizontal_angle.abs() >= T::FRAC_PI_2 {
        return Err(invalid(
            "horizontal_angle",
            "must have absolute value less than pi/2",
        ));
    }
    let v = (projection * horizontal_angle.tan().abs() - gap) / width;
    finite(clamp_fraction(v))
}

/// Clamps a fraction in the operation order used by the fixture mirror.
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
fn clamp_fraction<T: Float>(v: T) -> T {
    let v = if v > T::ZERO { v } else { T::ZERO };
    if v < T::ONE { v } else { T::ONE }
}

/// A horizontal plate extending past both sides of a window; lengths use one unit.
/// Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FiniteOverhang<T> {
    /// Depth outward from the wall, strictly positive.
    /// Units: caller's units; radians for angles. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub projection: T,
    /// Vertical distance above the window, nonnegative.
    /// Units: caller's units; radians for angles. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub gap: T,
    /// Extension past the left window edge, nonnegative.
    /// Units: caller's units; radians for angles. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub left: T,
    /// Extension past the right window edge, nonnegative.
    /// Units: caller's units; radians for angles. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub right: T,
}

/// Fraction of window area shaded by a finite horizontal overhang.
/// # Usage
/// Seen outside: window `[0,width]` by `[0,height]`; plate `y=height+gap`, `x=-left..width+right`.
/// Depth d shifts `d*tan(vertical_angle)` down and `d*tan(horizontal_angle)`
/// toward negative x. Integrate the piecewise linear height exactly by trapezoids.
/// Finite lengths: projection, width, height > 0; gap and extensions >= 0.
/// Angles: vertical `[0, pi/2)`, horizontal `(-pi/2, pi/2)`.
/// # Errors
/// Returns `InvalidInput` in order: projection, width, height, gap, left, right,
/// vertical angle, horizontal angle; `NotFinite` for intermediate overflow.
/// # Examples
/// ```
/// use ricemath_arch_geom::shade::{FiniteOverhang, finite_overhang_shade};
/// let plate = FiniteOverhang { projection: 1.0, gap: 0.0, left: 0.0, right: 0.0 };
/// assert!(finite_overhang_shade(&plate, 2.0, 2.0, 0.5, 0.0).unwrap() > 0.0);
/// ```
/// # How it fits
///
/// Take both angles from [`shadow_angles`]. Add side fins with
/// [`overhang_fins_shade`](crate::overhang_fins_shade). For many windows use
/// [`window_grid_shade`](crate::window_grid_shade). For the method, see
/// [integrates](https://en.wikipedia.org/wiki/Integral).
///
/// # See also
/// [`overhang_shade`] for an infinitely long plate; [`fin_shade`] for a vertical fin.
/// Units: caller's units; radians for angles. Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/shade.md#finite_overhang_shade`.
///
/// - No source text was read; the method is derived in this repository.
///
/// Gap: derivation not yet written in the method section.
pub fn finite_overhang_shade<T: Float>(
    overhang: &FiniteOverhang<T>,
    width: T,
    height: T,
    vertical_angle: T,
    horizontal_angle: T,
) -> Result<T, Error> {
    check_positive("projection", overhang.projection)?;
    check_positive("width", width)?;
    check_positive("height", height)?;
    check_nonnegative("gap", overhang.gap)?;
    check_nonnegative("left", overhang.left)?;
    check_nonnegative("right", overhang.right)?;
    check_finite("vertical_angle", vertical_angle)?;
    if vertical_angle < T::ZERO || vertical_angle >= T::FRAC_PI_2 {
        return Err(invalid("vertical_angle", "must be in [0, pi/2)"));
    }
    check_finite("horizontal_angle", horizontal_angle)?;
    if horizontal_angle.abs() >= T::FRAC_PI_2 {
        return Err(invalid(
            "horizontal_angle",
            "must have absolute value less than pi/2",
        ));
    }
    let v = vertical_angle.tan();
    let reach = finite(overhang.projection * v)?;
    if reach <= overhang.gap {
        return Ok(T::ZERO);
    }
    let t = horizontal_angle.tan().abs();
    if t == T::ZERO {
        return Ok(clamp_fraction((reach - overhang.gap) / height));
    }
    let extension = if horizontal_angle > T::ZERO {
        overhang.right
    } else {
        overhang.left
    };
    let span = finite(width + extension)?;
    let bottom = finite(overhang.gap + height)?;
    let plateau = clamp_fraction((reach - overhang.gap) / height);
    let clip = |x: T| x.max(T::ZERO).min(width);
    let full = clip(span - finite(overhang.projection.min(bottom / v) * t)?);
    let end = clip(span - overhang.gap / v * t);
    let shaded = |x: T| {
        clamp_fraction((overhang.projection.min((span - x) / t) * v - overhang.gap) / height)
    };
    finite(clamp_fraction(
        full / width * plateau
            + (end - full) / width * (shaded(full) * T::HALF + shaded(end) * T::HALF),
    ))
}

pub use crate::uncertain::ShadowAnglesU;
/// The uncertain forms of this module, in a module so that the plain functions stay together.
mod uncertain_forms {
    use super::{FiniteOverhang, finite_overhang_shade};
    use super::{
        Float, ShadowAnglesU, fin_shade, overhang_projection, overhang_shade, shadow_angles,
    };
    use crate::uncertain::Plan;
    use crate::uncertain::dual::D;
    use crate::uncertain::window_trace::{Problem, Tr, Win, drive, fraction};
    use crate::uncertain::{
        Context, Field, Measured, Propagated, Unavailable, Uncertain, UncertainError, field,
    };

    /// Full gradient and covariance propagation for [`shadow_angles`].
    /// # Usage
    /// Angles are radians. Within two standard deviations of the wrap at plus or minus pi the
    /// horizontal angle is unavailable; the vertical angle is continuous there. Where the
    /// vertical angle has no single slope (altitude 0 and the sun at right angles) it is unavailable.
    /// # Errors
    /// Returns the plain error, invalid standard deviations or correlations, or unavailable when no output is left.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::shade::shadow_angles_propagate;
    /// assert!(shadow_angles_propagate([0.5_f64, 0.1, 0.0], [0.01; 3], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`shadow_angles`], [`shadow_angles_u`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`shadow_angles`].
    ///
    /// Gap: same-as `shadow_angles`, which is incomplete.
    pub fn shadow_angles_propagate<T: Float>(
        values: [T; 3],
        std_dev: [T; 3],
        correlation: Option<[[T; 3]; 3]>,
    ) -> Result<ShadowAnglesU<Result<Propagated<T, 3>, Unavailable>>, UncertainError> {
        let [altitude, azimuth, wall_azimuth] = values;
        let nominal = shadow_angles(altitude, azimuth, wall_azimuth)?;
        let context = Context::new(
            values,
            std_dev,
            correlation,
            ["altitude", "azimuth", "wall_azimuth"],
            [
                (-core::f64::consts::FRAC_PI_2, core::f64::consts::FRAC_PI_2),
                (-core::f64::consts::TAU, core::f64::consts::TAU),
                (-core::f64::consts::TAU, core::f64::consts::TAU),
            ],
        )?;
        let [alt, az, wall] = D::inputs(values.map(Float::to_f64));
        let raw = az.minus(wall);
        let sigma_d = context.sigma(raw.gradient);
        let pi = core::f64::consts::PI;
        let wrap = (libm::round((raw.value / pi - 1.0) / 2.0) * 2.0 + 1.0) * pi;
        let horizontal = if sigma_d > 0.0 && (raw.value - wrap).abs() <= 2.0 * sigma_d {
            Err(Unavailable {
                reason: "azimuth difference wraps within two standard deviations",
            })
        } else {
            field(context.finish(nominal.horizontal, raw.gradient))
        };
        let y = alt.sin();
        let x = alt.cos().times(raw.cos());
        let spread = libm::hypot(context.sigma(y.gradient), context.sigma(x.gradient));
        let reach = libm::hypot(y.value, x.value);
        let vertical = if reach == 0.0 || (spread > 0.0 && reach <= 2.0 * spread) {
            Err(Unavailable {
                reason: "vertical angle has no single slope where altitude and the horizontal cosine are both near 0",
            })
        } else {
            field(context.finish(nominal.vertical, y.atan2(x).gradient))
        };
        if horizontal.is_err() && vertical.is_err() {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: "no output has a representable uncertainty",
            }));
        }
        Ok(ShadowAnglesU {
            horizontal,
            vertical,
            facing: nominal.facing,
        })
    }

    /// Independent measured inputs for [`shadow_angles`].
    /// # Usage
    /// Same units and ranges as the plain call; exact inputs give `std_dev` 0 for both angles.
    /// # Errors
    /// Returns the plain error, an invalid standard deviation, or unavailable when no output is left.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{shade::shadow_angles_u, uncertain::Measured};
    /// assert!(shadow_angles_u(Measured::exact(0.5_f64), Measured::exact(0.1), Measured::exact(0.0)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`shadow_angles`], [`shadow_angles_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`shadow_angles`].
    ///
    /// Gap: same-as `shadow_angles`, which is incomplete.
    pub fn shadow_angles_u<T: Float>(
        altitude: Measured<T>,
        azimuth: Measured<T>,
        wall_azimuth: Measured<T>,
    ) -> Result<ShadowAnglesU<Field<T>>, UncertainError> {
        if altitude.std_dev() == T::ZERO
            && azimuth.std_dev() == T::ZERO
            && wall_azimuth.std_dev() == T::ZERO
        {
            let n = shadow_angles(altitude.value(), azimuth.value(), wall_azimuth.value())?;
            let exact = |value: T| {
                Ok(Uncertain {
                    value,
                    std_dev: T::ZERO,
                    warning: None,
                })
            };
            return Ok(ShadowAnglesU {
                horizontal: exact(n.horizontal),
                vertical: exact(n.vertical),
                facing: n.facing,
            });
        }
        let r = shadow_angles_propagate(
            [altitude.value(), azimuth.value(), wall_azimuth.value()],
            [
                altitude.std_dev(),
                azimuth.std_dev(),
                wall_azimuth.std_dev(),
            ],
            None,
        )?;
        Ok(ShadowAnglesU {
            horizontal: r.horizontal.map(|p| p.output),
            vertical: r.vertical.map(|p| p.output),
            facing: r.facing,
        })
    }

    /// Full gradient and covariance propagation for [`overhang_shade`].
    /// # Usage
    /// Lengths share one unit and the angle is in radians. The fraction clamps at 0 and 1; within
    /// two standard deviations of a clamp the result carries the `near_limit` warning and the
    /// slope of the unclamped side.
    /// # Errors
    /// Returns the plain error or invalid standard deviations or correlations.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::shade::overhang_shade_propagate;
    /// assert!(overhang_shade_propagate([0.5_f64, 0.1, 1.0, 0.8], [0.01; 4], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`overhang_shade`], [`overhang_shade_u`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`overhang_shade`].
    ///
    /// Gap: same-as `overhang_shade`, which is incomplete.
    pub fn overhang_shade_propagate<T: Float>(
        values: [T; 4],
        std_dev: [T; 4],
        correlation: Option<[[T; 4]; 4]>,
    ) -> Result<Propagated<T, 4>, UncertainError> {
        let [projection, gap, height, vertical_angle] = values;
        let nominal = overhang_shade(projection, gap, height, vertical_angle)?;
        let mut context = Context::new(
            values,
            std_dev,
            correlation,
            ["projection", "gap", "height", "vertical_angle"],
            [
                (0.0, f64::INFINITY),
                (0.0, f64::INFINITY),
                (0.0, f64::INFINITY),
                (0.0, core::f64::consts::FRAC_PI_2),
            ],
        )?;
        let [p, g, h, va] = D::inputs(values.map(Float::to_f64));
        let v = p.times(va.sin().over(va.cos())).minus(g).over(h);
        let spread = 2.0 * context.sigma(v.gradient);
        let (low, high) = (v.value - spread, v.value + spread);
        let near_edge =
            spread > 0.0 && ((low <= 0.0 && high >= 0.0) || (low <= 1.0 && high >= 1.0));
        if near_edge {
            context.warning = context
                .warning
                .or(Some(crate::uncertain::warning("projection")));
        }
        let gradient = if (0.0..=1.0).contains(&v.value) || near_edge {
            v.gradient
        } else {
            [0.0; 4]
        };
        context.finish(nominal, gradient)
    }

    /// Independent measured inputs for [`overhang_shade`].
    /// # Usage
    /// Same units and ranges as the plain call; see [`overhang_shade_propagate`] for the clamps.
    /// # Errors
    /// Returns the plain error or an invalid standard deviation.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{shade::overhang_shade_u, uncertain::Measured};
    /// assert!(overhang_shade_u(Measured::exact(0.5_f64), Measured::exact(0.1), Measured::exact(1.0), Measured::exact(0.8)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`overhang_shade`], [`overhang_shade_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`overhang_shade`].
    ///
    /// Gap: same-as `overhang_shade`, which is incomplete.
    pub fn overhang_shade_u<T: Float>(
        projection: Measured<T>,
        gap: Measured<T>,
        height: Measured<T>,
        vertical_angle: Measured<T>,
    ) -> Result<Uncertain<T>, UncertainError> {
        Ok(overhang_shade_propagate(
            [
                projection.value(),
                gap.value(),
                height.value(),
                vertical_angle.value(),
            ],
            [
                projection.std_dev(),
                gap.std_dev(),
                height.std_dev(),
                vertical_angle.std_dev(),
            ],
            None,
        )?
        .output)
    }
    fn overhang_projection_run<T: Float>(
        values: [T; 4],
        std_dev: [T; 4],
        correlation: Option<[[T; 4]; 4]>,
        strict: bool,
    ) -> Result<Propagated<T, 4>, UncertainError> {
        let [gap, height, vertical_angle, fraction] = values;
        let nominal = overhang_projection(gap, height, vertical_angle, fraction)?;
        let [g, h, va, f] = D::inputs(values.map(Float::to_f64));
        let out = g.plus(f.times(h)).times(va.cos().over(va.sin()));
        Plan {
            nominal,
            values,
            std_dev,
            correlation,
            names: ["gap", "height", "vertical_angle", "fraction"],
            bounds: [
                (0.0, f64::INFINITY),
                (0.0, f64::INFINITY),
                (0.0, core::f64::consts::FRAC_PI_2),
                (0.0, 1.0),
            ],
            gradient: out.gradient,
            extra_warning: None,
            reasons: ["input has no finite single slope here"; 4],
            strict,
        }
        .run()
    }

    /// Full gradient and covariance propagation for [`overhang_projection`].
    /// # Usage
    /// Lengths share one unit; the angle is in radians. Within two standard deviations of a limit
    /// of an input the result carries the `near_limit` warning.
    /// # Errors
    /// Returns the plain error or invalid standard deviations or correlations.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::shade::overhang_projection_propagate;
    /// assert!(overhang_projection_propagate([0.1_f64, 1.0, 0.8, 0.5], [0.01; 4], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`overhang_projection`], [`overhang_projection_u`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`overhang_projection`].
    ///
    /// Gap: same-as `overhang_projection`, which is incomplete.
    pub fn overhang_projection_propagate<T: Float>(
        values: [T; 4],
        std_dev: [T; 4],
        correlation: Option<[[T; 4]; 4]>,
    ) -> Result<Propagated<T, 4>, UncertainError> {
        overhang_projection_run(values, std_dev, correlation, true)
    }

    /// Measured inputs for [`overhang_projection`], in the order of the plain call.
    /// # Usage
    /// Same units and ranges as the plain call; exact inputs give `std_dev` 0.
    /// # Errors
    /// Returns the plain error or an invalid standard deviation.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{shade::overhang_projection_u, uncertain::Measured};
    /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
    /// assert!(overhang_projection_u(m(0.1), m(1.0), m(0.8), m(0.5)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`overhang_projection`], [`overhang_projection_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`overhang_projection`].
    ///
    /// Gap: same-as `overhang_projection`, which is incomplete.
    pub fn overhang_projection_u<T: Float>(
        gap: Measured<T>,
        height: Measured<T>,
        vertical_angle: Measured<T>,
        fraction: Measured<T>,
    ) -> Result<Uncertain<T>, UncertainError> {
        Ok(overhang_projection_run(
            [
                gap.value(),
                height.value(),
                vertical_angle.value(),
                fraction.value(),
            ],
            [
                gap.std_dev(),
                height.std_dev(),
                vertical_angle.std_dev(),
                fraction.std_dev(),
            ],
            None,
            false,
        )?
        .output)
    }

    fn finite_overhang_run<T: Float>(
        values: [T; 8],
        std_dev: [T; 8],
        correlation: Option<[[T; 8]; 8]>,
        strict: bool,
    ) -> Result<Propagated<T, 8>, UncertainError> {
        let [
            projection,
            gap,
            left,
            right,
            width,
            height,
            vertical,
            horizontal,
        ] = values;
        let nominal = finite_overhang_shade(
            &FiniteOverhang {
                projection,
                gap,
                left,
                right,
            },
            width,
            height,
            vertical,
            horizontal,
        )?;
        let names = [
            "projection",
            "gap",
            "left",
            "right",
            "width",
            "height",
            "vertical_angle",
            "horizontal_angle",
        ];
        let half_pi = core::f64::consts::FRAC_PI_2;
        let bounds = [
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
            (0.0, half_pi),
            (-half_pi, half_pi),
        ];
        let eval = |tr: &mut Tr, raw: [f64; 8]| {
            let [p, g, l, r, w, h, v, a] = D::inputs(raw);
            fraction(
                tr,
                &Win {
                    projection: p,
                    gap: g,
                    far: if raw[7] > 0.0 { r } else { l },
                    width: w,
                    height: h,
                    vertical: v,
                    horizontal: a,
                    fin: D::c(0.0),
                },
            )
        };
        drive(&Problem {
            nominal,
            values,
            std_dev,
            correlation,
            names,
            bounds,
            strict,
            h_index: 7,
            eval: &eval,
        })
    }

    /// Full gradient and covariance propagation for [`finite_overhang_shade`].
    /// # Usage
    /// Inputs in the order projection, gap, left, right, width, height, vertical angle,
    /// horizontal angle (radians). The result is continuous; at a change of branch within two
    /// standard deviations the result carries the `near_limit` warning and the larger slope is used.
    /// # Errors
    /// Returns the plain error, invalid standard deviations or correlations, or unavailable.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::shade::finite_overhang_shade_propagate;
    /// let v = [1.0_f64, 0.1, 0.2, 0.2, 1.0, 1.0, 0.8, 0.3];
    /// assert!(finite_overhang_shade_propagate(v, [0.01; 8], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`finite_overhang_shade`], [`finite_overhang_shade_u`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`finite_overhang_shade`].
    ///
    /// Gap: same-as `finite_overhang_shade`, which is incomplete.
    pub fn finite_overhang_shade_propagate<T: Float>(
        values: [T; 8],
        std_dev: [T; 8],
        correlation: Option<[[T; 8]; 8]>,
    ) -> Result<Propagated<T, 8>, UncertainError> {
        finite_overhang_run(values, std_dev, correlation, true)
    }

    /// Measured inputs for [`finite_overhang_shade`], in the order of the plain call with the plate
    /// fields (projection, gap, left, right) first.
    /// # Usage
    /// Same units and ranges as the plain call; exact inputs give `std_dev` 0.
    /// # Errors
    /// Returns the plain error, an invalid standard deviation, or unavailable.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{shade::finite_overhang_shade_u, uncertain::Measured};
    /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
    /// let r = finite_overhang_shade_u(m(1.0), m(0.1), m(0.2), m(0.2), m(1.0), m(1.0), m(0.8), m(0.3));
    /// assert!(r.is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`finite_overhang_shade`], [`finite_overhang_shade_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`finite_overhang_shade`].
    ///
    /// Gap: same-as `finite_overhang_shade`, which is incomplete.
    pub fn finite_overhang_shade_u<T: Float>(
        projection: Measured<T>,
        gap: Measured<T>,
        left: Measured<T>,
        right: Measured<T>,
        width: Measured<T>,
        height: Measured<T>,
        vertical_angle: Measured<T>,
        horizontal_angle: Measured<T>,
    ) -> Result<Uncertain<T>, UncertainError> {
        let all = [
            projection,
            gap,
            left,
            right,
            width,
            height,
            vertical_angle,
            horizontal_angle,
        ];
        Ok(finite_overhang_run(
            all.map(Measured::value),
            all.map(Measured::std_dev),
            None,
            false,
        )?
        .output)
    }

    fn fin_shade_run<T: Float>(
        values: [T; 4],
        std_dev: [T; 4],
        correlation: Option<[[T; 4]; 4]>,
        strict: bool,
    ) -> Result<Propagated<T, 4>, UncertainError> {
        let [projection, gap, width, horizontal_angle] = values;
        let nominal = fin_shade(projection, gap, width, horizontal_angle)?;
        let names = ["projection", "gap", "width", "horizontal_angle"];
        let bounds = [
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
            (-core::f64::consts::FRAC_PI_2, core::f64::consts::FRAC_PI_2),
        ];
        let context = Context::new(values, std_dev, correlation, names, bounds)?;
        let raw = values.map(Float::to_f64);
        let [p, g, w, h] = D::inputs(raw);
        let sign = if raw[3] < 0.0 { -1.0 } else { 1.0 };
        let abs_tan = h.sin().over(h.cos()).times(D::c(sign));
        let v = p.times(abs_tan).minus(g).over(w);
        let spread = 2.0 * context.sigma(v.gradient);
        let (low, high) = (v.value - spread, v.value + spread);
        let near_edge =
            spread > 0.0 && ((low <= 0.0 && high >= 0.0) || (low <= 1.0 && high >= 1.0));
        let mut gradient = if (0.0..=1.0).contains(&v.value) || near_edge {
            v.gradient
        } else {
            [0.0; 4]
        };
        // |tan| has a corner at 0: where the output is not flat there, the slope depends on the direction.
        let sigma_h = context.std[3];
        let reach = raw[0] * libm::tan(raw[3].abs() + 2.0 * sigma_h);
        let kink = (raw[3] == 0.0 && raw[1] == 0.0)
            || (sigma_h > 0.0 && raw[3].abs() <= 2.0 * sigma_h && raw[1] < reach);
        if kink {
            gradient[3] = f64::NAN;
        }
        Plan {
            nominal,
            values,
            std_dev,
            correlation,
            names,
            bounds,
            gradient,
            extra_warning: near_edge.then_some("projection"),
            reasons: [
                "input has no finite single slope here",
                "input has no finite single slope here",
                "input has no finite single slope here",
                "horizontal_angle has no single slope near 0",
            ],
            strict,
        }
        .run()
    }

    /// Full gradient and covariance propagation for [`fin_shade`].
    /// # Usage
    /// Lengths share one unit; the angle is in radians. The fraction clamps at 0 and 1; near a
    /// clamp the result carries the `near_limit` warning. Where the horizontal angle is near 0 and
    /// the output is not flat there, the slope depends on the direction and the output is unavailable.
    /// # Errors
    /// Returns the plain error, invalid standard deviations or correlations, or unavailable.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::shade::fin_shade_propagate;
    /// assert!(fin_shade_propagate([0.5_f64, 0.1, 1.0, 0.8], [0.01; 4], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`fin_shade`], [`fin_shade_u`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`fin_shade`].
    ///
    /// Gap: same-as `fin_shade`, which is incomplete.
    pub fn fin_shade_propagate<T: Float>(
        values: [T; 4],
        std_dev: [T; 4],
        correlation: Option<[[T; 4]; 4]>,
    ) -> Result<Propagated<T, 4>, UncertainError> {
        fin_shade_run(values, std_dev, correlation, true)
    }

    /// Measured inputs for [`fin_shade`], in the order of the plain call.
    /// # Usage
    /// Same units and ranges as the plain call; see [`fin_shade_propagate`] for the clamps.
    /// # Errors
    /// Returns the plain error, an invalid standard deviation, or unavailable.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{shade::fin_shade_u, uncertain::Measured};
    /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
    /// assert!(fin_shade_u(m(0.5), m(0.1), m(1.0), m(0.8)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`fin_shade`], [`fin_shade_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`fin_shade`].
    ///
    /// Gap: same-as `fin_shade`, which is incomplete.
    pub fn fin_shade_u<T: Float>(
        projection: Measured<T>,
        gap: Measured<T>,
        width: Measured<T>,
        horizontal_angle: Measured<T>,
    ) -> Result<Uncertain<T>, UncertainError> {
        Ok(fin_shade_run(
            [
                projection.value(),
                gap.value(),
                width.value(),
                horizontal_angle.value(),
            ],
            [
                projection.std_dev(),
                gap.std_dev(),
                width.std_dev(),
                horizontal_angle.std_dev(),
            ],
            None,
            false,
        )?
        .output)
    }
}

pub use uncertain_forms::*;

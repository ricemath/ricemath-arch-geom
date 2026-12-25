//! Roof pitch: the angle of a pitch, the pitch of an angle, the slope factor and the length of
//! a common rafter.
//!
//! Design point D6 (`PLAN.md`). A pitch is the ratio `p = rise / run` (rise per unit of
//! horizontal run; "6 in 12" is `p = 0.5`). The angle of the slope is `atan2(rise, run)`. The
//! slope factor `sqrt(1 + p^2)` is the length along the slope per unit of horizontal run; a
//! common rafter over the horizontal run `run` is `run * sqrt(1 + p^2)` long (the line of the
//! rafter from the plate to the ridge; the caller adds an overhang as its own run and removes
//! half the ridge board). The functions are unit-neutral; angles are in radians.
//! Operation order (the fixtures were measured with it): `atan2(rise, run)`, `tan(angle)`,
//! `hypot(1, pitch)`, `run * hypot(1, pitch)`.

use crate::error::{Error, check_finite, check_nonnegative, check_positive, finite, invalid};
use crate::float::Float;

/// The angle of a slope with the rise `rise` over the horizontal run `run`, in radians, in
/// `[0, pi/2)`.
///
/// # Usage
///
/// Use this to turn a rise over a run into a slope angle in radians. Use
/// [`pitch_from_angle`] for the ratio form (`rise / run`) of a
/// known angle. `rise` is not negative and `run` is greater than 0, both finite and in one
/// unit. Common mistake: giving the slope length instead of the horizontal run; a vertical
/// wall (run 0) is an error, not an angle of 90 degrees.
///
/// # Errors
///
/// `InvalidInput` `"rise"` when the rise is not finite and >= 0; `"run"` when the run is not
/// finite and > 0.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::pitch_angle;
/// // A 6 in 12 roof: 26.565 degrees.
/// let a = pitch_angle(6.0_f64, 12.0).unwrap();
/// assert!((a - 0.463_647_609_000_806_1).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Use [`pitch_from_angle`] to go back from an angle to a pitch.
/// [`slope_factor`] and [`rafter_length`] take the
/// pitch (rise over run), not the angle. For the method, see [inverse
/// tangent](https://en.wikipedia.org/wiki/Atan2).
///
/// # See also
///
/// - [`pitch_from_angle`]: the inverse: angle to pitch.
/// - [`slope_factor`]: the length per unit of run.
///
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/pitch.md#pitch_angle`.
///
/// - roof-framing-geometry-pitch, missing (nobody read it).
///
/// Gap: textbook source not read (`read: none`, locator missing).
pub fn pitch_angle<T: Float>(rise: T, run: T) -> Result<T, Error> {
    check_nonnegative("rise", rise)?;
    check_positive("run", run)?;
    Ok(rise.atan2(run))
}

/// The pitch `rise / run = tan(angle)` of a slope at the angle `angle` (radians).
///
/// # Usage
///
/// Use this to get the pitch `rise / run` from a slope angle in radians. Use
/// [`pitch_angle`] for the other direction. `angle` is finite radians
/// in `[0, pi/2)`. Common mistake: passing degrees. At an angle near `pi/2` the pitch is
/// very large.
///
/// # Errors
///
/// `InvalidInput` `"angle"` when the angle is not finite or not in `[0, pi/2)` (`pi/2` is the
/// `FRAC_PI_2` of the type); `NotFinite` when the pitch overflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::pitch_from_angle;
/// let p = pitch_from_angle(core::f64::consts::FRAC_PI_4).unwrap();
/// assert!((p - 1.0).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// It is the inverse of [`pitch_angle`]. Pass its result to
/// [`slope_factor`] or [`rafter_length`]. For the
/// method, see [tangent](https://en.wikipedia.org/wiki/Trigonometric_functions).
///
/// # See also
///
/// - [`pitch_angle`]: the inverse: rise and run to angle.
/// - [`slope_factor`]: the slope factor of a pitch.
///
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/pitch.md#pitch_from_angle`.
///
/// - roof-framing-geometry-pitch, missing (nobody read it).
///
/// Gap: textbook source not read (`read: none`, locator missing).
pub fn pitch_from_angle<T: Float>(angle: T) -> Result<T, Error> {
    check_finite("angle", angle)?;
    if angle < T::ZERO || angle >= T::FRAC_PI_2 {
        return Err(invalid("angle", "must be in [0, pi/2)"));
    }
    finite(angle.tan())
}

/// The slope factor `sqrt(1 + pitch^2)`: the length along the slope per unit of horizontal
/// run.
///
/// # Usage
///
/// Use this to scale a horizontal length or a plan area to the length along the slope. Use
/// [`rafter_length`] when you have a run and want the length
/// directly. `pitch` is `rise / run`, finite and not negative. Common mistake: giving an
/// angle instead of a pitch; convert it with [`pitch_from_angle`].
///
/// # Errors
///
/// `InvalidInput` `"pitch"` when the pitch is not finite and >= 0; `NotFinite` when the result
/// overflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::slope_factor;
/// // A 12 in 12 roof: sqrt(2).
/// let f = slope_factor(1.0_f64).unwrap();
/// assert!((f - core::f64::consts::SQRT_2).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// [`rafter_length`] multiplies a run by this factor.
/// [`roof_surface_area`](crate::roof_surface_area) multiplies a plan area by it. Use
/// [`pitch_from_angle`] first when you only know an angle. For the
/// method, see [Pythagorean theorem](https://en.wikipedia.org/wiki/Pythagorean_theorem).
///
/// # See also
///
/// - [`rafter_length`]: run times the slope factor.
/// - [`pitch_from_angle`]: angle to pitch.
/// - [`roof_surface_area`](crate::roof_surface_area): the same factor on an area.
///
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/pitch.md#slope_factor`.
///
/// - roof-framing-geometry-pitch, missing (nobody read it).
///
/// Gap: textbook source not read (`read: none`, locator missing).
pub fn slope_factor<T: Float>(pitch: T) -> Result<T, Error> {
    check_nonnegative("pitch", pitch)?;
    finite(T::ONE.hypot(pitch))
}

/// The length `run * sqrt(1 + pitch^2)` of a common rafter over the horizontal run `run`.
///
/// # Usage
///
/// Use this for the length of a common rafter over a horizontal run. Use
/// [`slope_factor`] when you need only the factor, and
/// [`hip_valley`](crate::hip_valley) for a hip or valley rafter. `run` is a length greater
/// than 0 and `pitch` is `rise / run`, finite and not negative. Common mistake: the result
/// has no overhang or ridge allowance; add the overhang to `run`.
///
/// # Errors
///
/// `InvalidInput` `"run"` when the run is not finite and > 0; `"pitch"` when the pitch is not
/// finite and >= 0; `NotFinite` when the length overflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::rafter_length;
/// // Run 12, pitch 0.5: 13.416.
/// let l = rafter_length(12.0_f64, 0.5).unwrap();
/// assert!((l - 13.416_407_864_998_739).abs() < 1e-13);
/// ```
///
/// # How it fits
///
/// [`slope_factor`] gives the same factor without the run. For a hip or
/// valley rafter use [`hip_valley`](crate::hip_valley). [`rafter_cuts`](crate::rafter_cuts())
/// gives the saw angles for that rafter. For the method, see
/// [rafter](https://en.wikipedia.org/wiki/Rafter).
///
/// # See also
///
/// - [`slope_factor`]: the factor without the run.
/// - [`hip_valley`](crate::hip_valley): hip and valley rafters.
///
/// Units: caller's units; radians for angles. Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/pitch.md#rafter_length`.
///
/// - roof-framing-geometry-pitch, missing (nobody read it).
///
/// Gap: textbook source not read (`read: none`, locator missing).
pub fn rafter_length<T: Float>(run: T, pitch: T) -> Result<T, Error> {
    check_positive("run", run)?;
    check_nonnegative("pitch", pitch)?;
    finite(run * T::ONE.hypot(pitch))
}

/// The uncertain forms of this module, in a module so that the plain functions stay together.
mod uncertain_forms {
    use super::{Float, pitch_angle, pitch_from_angle, rafter_length, slope_factor};
    use crate::uncertain::{Context, Measured, Propagated, Uncertain, UncertainError};

    /// Propagate a full covariance matrix for [`pitch_angle`]; units and nominal ranges are identical.
    /// # Usage
    /// Standard deviations use input units. A two-sigma interval reaching a range
    /// boundary returns `near_limit`; the nominal value retains the plain result bits.
    /// # Errors
    /// Returns the plain error, invalid standard deviations or correlations, or
    /// unavailable when a finite gradient or standard deviation cannot be represented.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::pitch::pitch_angle_propagate;
    /// assert!(pitch_angle_propagate([1.0_f64, 1.0_f64], [0.01; 2], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`pitch_angle`], [`pitch_angle_u`], [`pitch_angle_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`pitch_angle`].
    ///
    /// Gap: same-as `pitch_angle`, which is incomplete.
    pub fn pitch_angle_propagate<T: Float>(
        values: [T; 2],
        std_dev: [T; 2],
        correlation: Option<[[T; 2]; 2]>,
    ) -> Result<Propagated<T, 2>, UncertainError> {
        let [rise, run] = values;
        let nominal = pitch_angle(rise, run)?;
        let context = Context::new(
            values,
            std_dev,
            correlation,
            ["rise", "run"],
            [(0.0, f64::INFINITY), (0.0, f64::INFINITY)],
        )?;
        let [rise, run] = values.map(Float::to_f64);
        let scale = rise.max(run);
        let norm = (rise / scale) * (rise / scale) + (run / scale) * (run / scale);
        context.finish(
            nominal,
            [run / scale / norm / scale, -rise / scale / norm / scale],
        )
    }

    /// Independent measured inputs for [`pitch_angle`]; units and nominal ranges are identical.
    /// # Usage
    /// Standard deviations use input units. A two-sigma interval reaching a range
    /// boundary returns `near_limit`; the nominal value retains the plain result bits.
    /// # Errors
    /// Returns the plain error, invalid standard deviations or correlations, or
    /// unavailable when a finite gradient or standard deviation cannot be represented.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{pitch::pitch_angle_u, uncertain::Measured};
    /// assert!(pitch_angle_u(Measured::exact(1.0_f64), Measured::exact(1.0_f64)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`pitch_angle`], [`pitch_angle_u`], [`pitch_angle_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`pitch_angle`].
    ///
    /// Gap: same-as `pitch_angle`, which is incomplete.
    pub fn pitch_angle_u<T: Float>(
        rise: Measured<T>,
        run: Measured<T>,
    ) -> Result<Uncertain<T>, UncertainError> {
        Ok(pitch_angle_propagate(
            [rise.value(), run.value()],
            [rise.std_dev(), run.std_dev()],
            None,
        )?
        .output)
    }

    /// Propagate a full covariance matrix for [`pitch_from_angle`]; units and nominal ranges are identical.
    /// # Usage
    /// Standard deviations use input units. A two-sigma interval reaching a range
    /// boundary returns `near_limit`; the nominal value retains the plain result bits.
    /// # Errors
    /// Returns the plain error, invalid standard deviations or correlations, or
    /// unavailable when a finite gradient or standard deviation cannot be represented.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::pitch::pitch_from_angle_propagate;
    /// assert!(pitch_from_angle_propagate([1.0_f64], [0.01; 1], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`pitch_from_angle`], [`pitch_from_angle_u`], [`pitch_from_angle_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`pitch_from_angle`].
    ///
    /// Gap: same-as `pitch_from_angle`, which is incomplete.
    pub fn pitch_from_angle_propagate<T: Float>(
        values: [T; 1],
        std_dev: [T; 1],
        correlation: Option<[[T; 1]; 1]>,
    ) -> Result<Propagated<T, 1>, UncertainError> {
        let [angle] = values;
        let nominal = pitch_from_angle(angle)?;
        let context = Context::new(
            values,
            std_dev,
            correlation,
            ["angle"],
            [(0.0, core::f64::consts::FRAC_PI_2)],
        )?;
        let [angle] = values.map(Float::to_f64);
        context.finish(nominal, [1.0 / (libm::cos(angle) * libm::cos(angle))])
    }

    /// Independent measured inputs for [`pitch_from_angle`]; units and nominal ranges are identical.
    /// # Usage
    /// Standard deviations use input units. A two-sigma interval reaching a range
    /// boundary returns `near_limit`; the nominal value retains the plain result bits.
    /// # Errors
    /// Returns the plain error, invalid standard deviations or correlations, or
    /// unavailable when a finite gradient or standard deviation cannot be represented.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{pitch::pitch_from_angle_u, uncertain::Measured};
    /// assert!(pitch_from_angle_u(Measured::exact(1.0_f64)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`pitch_from_angle`], [`pitch_from_angle_u`], [`pitch_from_angle_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`pitch_from_angle`].
    ///
    /// Gap: same-as `pitch_from_angle`, which is incomplete.
    pub fn pitch_from_angle_u<T: Float>(
        angle: Measured<T>,
    ) -> Result<Uncertain<T>, UncertainError> {
        Ok(pitch_from_angle_propagate([angle.value()], [angle.std_dev()], None)?.output)
    }

    /// Propagate a full covariance matrix for [`slope_factor`]; units and nominal ranges are identical.
    /// # Usage
    /// Standard deviations use input units. A two-sigma interval reaching a range
    /// boundary returns `near_limit`; the nominal value retains the plain result bits.
    /// # Errors
    /// Returns the plain error, invalid standard deviations or correlations, or
    /// unavailable when a finite gradient or standard deviation cannot be represented.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::pitch::slope_factor_propagate;
    /// assert!(slope_factor_propagate([1.0_f64], [0.01; 1], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`slope_factor`], [`slope_factor_u`], [`slope_factor_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`slope_factor`].
    ///
    /// Gap: same-as `slope_factor`, which is incomplete.
    pub fn slope_factor_propagate<T: Float>(
        values: [T; 1],
        std_dev: [T; 1],
        correlation: Option<[[T; 1]; 1]>,
    ) -> Result<Propagated<T, 1>, UncertainError> {
        let [pitch] = values;
        let nominal = slope_factor(pitch)?;
        let context = Context::new(
            values,
            std_dev,
            correlation,
            ["pitch"],
            [(0.0, f64::INFINITY)],
        )?;
        let [pitch] = values.map(Float::to_f64);
        context.finish(nominal, [pitch / libm::hypot(1.0, pitch)])
    }

    /// Independent measured inputs for [`slope_factor`]; units and nominal ranges are identical.
    /// # Usage
    /// Standard deviations use input units. A two-sigma interval reaching a range
    /// boundary returns `near_limit`; the nominal value retains the plain result bits.
    /// # Errors
    /// Returns the plain error, invalid standard deviations or correlations, or
    /// unavailable when a finite gradient or standard deviation cannot be represented.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{pitch::slope_factor_u, uncertain::Measured};
    /// assert!(slope_factor_u(Measured::exact(1.0_f64)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`slope_factor`], [`slope_factor_u`], [`slope_factor_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`slope_factor`].
    ///
    /// Gap: same-as `slope_factor`, which is incomplete.
    pub fn slope_factor_u<T: Float>(pitch: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
        Ok(slope_factor_propagate([pitch.value()], [pitch.std_dev()], None)?.output)
    }

    /// Propagate a full covariance matrix for [`rafter_length`]; units and nominal ranges are identical.
    /// # Usage
    /// Standard deviations use input units. A two-sigma interval reaching a range
    /// boundary returns `near_limit`; the nominal value retains the plain result bits.
    /// # Errors
    /// Returns the plain error, invalid standard deviations or correlations, or
    /// unavailable when a finite gradient or standard deviation cannot be represented.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::pitch::rafter_length_propagate;
    /// assert!(rafter_length_propagate([1.0_f64, 1.0_f64], [0.01; 2], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`rafter_length`], [`rafter_length_u`], [`rafter_length_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`rafter_length`].
    ///
    /// Gap: same-as `rafter_length`, which is incomplete.
    pub fn rafter_length_propagate<T: Float>(
        values: [T; 2],
        std_dev: [T; 2],
        correlation: Option<[[T; 2]; 2]>,
    ) -> Result<Propagated<T, 2>, UncertainError> {
        let [run, pitch] = values;
        let nominal = rafter_length(run, pitch)?;
        let context = Context::new(
            values,
            std_dev,
            correlation,
            ["run", "pitch"],
            [(0.0, f64::INFINITY), (0.0, f64::INFINITY)],
        )?;
        let [run, pitch] = values.map(Float::to_f64);
        context.finish(
            nominal,
            [
                libm::hypot(1.0, pitch),
                run * (pitch / libm::hypot(1.0, pitch)),
            ],
        )
    }

    /// Independent measured inputs for [`rafter_length`]; units and nominal ranges are identical.
    /// # Usage
    /// Standard deviations use input units. A two-sigma interval reaching a range
    /// boundary returns `near_limit`; the nominal value retains the plain result bits.
    /// # Errors
    /// Returns the plain error, invalid standard deviations or correlations, or
    /// unavailable when a finite gradient or standard deviation cannot be represented.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{pitch::rafter_length_u, uncertain::Measured};
    /// assert!(rafter_length_u(Measured::exact(1.0_f64), Measured::exact(1.0_f64)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`rafter_length`], [`rafter_length_u`], [`rafter_length_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`rafter_length`].
    ///
    /// Gap: same-as `rafter_length`, which is incomplete.
    pub fn rafter_length_u<T: Float>(
        run: Measured<T>,
        pitch: Measured<T>,
    ) -> Result<Uncertain<T>, UncertainError> {
        Ok(rafter_length_propagate(
            [run.value(), pitch.value()],
            [run.std_dev(), pitch.std_dev()],
            None,
        )?
        .output)
    }
}

pub use uncertain_forms::*;

#[cfg(test)]
mod tests {
    use super::{pitch_angle, pitch_from_angle, rafter_length, slope_factor};
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn inputs_are_checked() {
        assert!(matches!(
            pitch_angle(-1.0_f64, 1.0),
            Err(Error::InvalidInput { name: "rise", .. })
        ));
        assert!(matches!(
            pitch_angle(1.0_f32, 0.0),
            Err(Error::InvalidInput { name: "run", .. })
        ));
        assert!(matches!(
            pitch_from_angle(<f64 as Float>::FRAC_PI_2),
            Err(Error::InvalidInput { name: "angle", .. })
        ));
        assert!(matches!(
            pitch_from_angle(f32::NAN),
            Err(Error::InvalidInput { name: "angle", .. })
        ));
        assert!(matches!(
            slope_factor(-0.5_f64),
            Err(Error::InvalidInput { name: "pitch", .. })
        ));
        assert!(matches!(
            rafter_length(1.0_f64, f64::INFINITY),
            Err(Error::InvalidInput { name: "pitch", .. })
        ));
        assert_eq!(rafter_length(1e30_f32, 1e10), Err(Error::NotFinite));
    }

    #[test]
    fn angle_and_pitch_are_inverse() {
        let p = pitch_from_angle(pitch_angle(5.0_f64, 12.0).unwrap()).unwrap();
        assert!((p - 5.0 / 12.0).abs() <= 4.0 * f64::EPSILON);
        let f = slope_factor(0.75_f32).unwrap();
        assert!((f - 1.25).abs() <= 2.0 * f32::EPSILON);
        let l = rafter_length(4.0_f64, 0.75).unwrap();
        assert!((l - 5.0).abs() <= 4.0 * f64::EPSILON);
    }
}

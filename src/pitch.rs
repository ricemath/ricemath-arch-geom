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
/// Use [`pitch_from_angle`](crate::pitch_from_angle) to go back from an angle to a pitch.
/// [`slope_factor`](crate::slope_factor) and [`rafter_length`](crate::rafter_length) take the
/// pitch (rise over run), not the angle. For the method, see [inverse
/// tangent](https://en.wikipedia.org/wiki/Atan2).
///
/// # See also
///
/// - [`pitch_from_angle`]: the inverse: angle to pitch.
/// - [`slope_factor`]: the length per unit of run.
///
/// Citation: none cited. Evaluated in `f32` or `f64`.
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
/// It is the inverse of [`pitch_angle`](crate::pitch_angle). Pass its result to
/// [`slope_factor`](crate::slope_factor) or [`rafter_length`](crate::rafter_length). For the
/// method, see [tangent](https://en.wikipedia.org/wiki/Trigonometric_functions).
///
/// # See also
///
/// - [`pitch_angle`]: the inverse: rise and run to angle.
/// - [`slope_factor`]: the slope factor of a pitch.
///
/// Citation: none cited. Evaluated in `f32` or `f64`.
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
/// [`rafter_length`](crate::rafter_length) multiplies a run by this factor.
/// [`roof_surface_area`](crate::roof_surface_area) multiplies a plan area by it. Use
/// [`pitch_from_angle`](crate::pitch_from_angle) first when you only know an angle. For the
/// method, see [Pythagorean theorem](https://en.wikipedia.org/wiki/Pythagorean_theorem).
///
/// # See also
///
/// - [`rafter_length`]: run times the slope factor.
/// - [`pitch_from_angle`]: angle to pitch.
/// - [`roof_surface_area`](crate::roof_surface_area): the same factor on an area.
///
/// Citation: none cited. Evaluated in `f32` or `f64`.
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
/// [`slope_factor`](crate::slope_factor) gives the same factor without the run. For a hip or
/// valley rafter use [`hip_valley`](crate::hip_valley). [`rafter_cuts`](crate::rafter_cuts)
/// gives the saw angles for that rafter. For the method, see
/// [rafter](https://en.wikipedia.org/wiki/Rafter).
///
/// # See also
///
/// - [`slope_factor`]: the factor without the run.
/// - [`hip_valley`](crate::hip_valley): hip and valley rafters.
///
/// Units: caller's units; radians for angles. Citation: none cited. Evaluated in `f32` or `f64`.
pub fn rafter_length<T: Float>(run: T, pitch: T) -> Result<T, Error> {
    check_positive("run", run)?;
    check_nonnegative("pitch", pitch)?;
    finite(run * T::ONE.hypot(pitch))
}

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

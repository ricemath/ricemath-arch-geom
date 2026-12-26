//! The measured-value types are those of `ricemath-core`: they go into a `_u` function with no
//! conversion, and the error of `Measured::new` becomes the error of this library with `?`.

use num_core::Fraction;
use num_core::measured::Measured;
use ricemath_arch_geom::pitch::slope_factor_u;
use ricemath_arch_geom::uncertain::{Measured as Local, UncertainError};

#[test]
fn shared_measured_goes_into_a_u_function() {
    let shared: Measured<f64> = Measured::new(0.5, 0.01).unwrap();
    let result = slope_factor_u(shared).unwrap();
    let same: Local<f64> = shared;
    assert_eq!(result, slope_factor_u(same).unwrap());
    assert_eq!(
        result.value.to_bits(),
        ricemath_arch_geom::pitch::slope_factor(0.5_f64)
            .unwrap()
            .to_bits()
    );
    assert!(result.std_dev > 0.0);
}

#[test]
fn from_fraction_has_no_uncertainty() {
    let third = Fraction::new(1, 3).unwrap();
    let input = Measured::<f64>::from_fraction(third).unwrap();
    assert_eq!(input.std_dev(), 0.0);
    let result = slope_factor_u(input).unwrap();
    assert_eq!(result.std_dev, 0.0);
}

fn build(std_dev: f64) -> Result<Measured<f64>, UncertainError> {
    Ok(Measured::new(1.0, std_dev)?)
}

#[test]
fn bad_std_dev_text_is_unchanged() {
    let error = build(-1.0).unwrap_err();
    assert_eq!(error, UncertainError::BadStdDev { input: "" });
    assert_eq!(error.to_string(), "std_dev is negative, infinite or NaN");
}

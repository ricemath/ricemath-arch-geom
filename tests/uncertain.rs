//! Uncertainty contracts: validation, covariance, limits, and unchanged nominal values.

mod common;

use common::Case;
use ricemath_arch_geom::pitch::{pitch_angle_propagate, pitch_angle_u};
use ricemath_arch_geom::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_arch_geom::{Error, Float};

fn plain<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![ricemath_arch_geom::pitch_angle(c.arg(0), c.arg(1))?])
}

#[test]
fn pitch_nominal_bits_and_exact_inputs() {
    common::replay::<f64, _>("pitch_angle", "-", plain);
    for (rise, run) in [(6.0_f64, 12.0), (0.0, 1.0), (1e-10, 3.0)] {
        let result = pitch_angle_u(Measured::exact(rise), Measured::exact(run)).unwrap();
        assert_eq!(
            result.value.to_bits(),
            ricemath_arch_geom::pitch_angle(rise, run)
                .unwrap()
                .to_bits()
        );
        assert_eq!(result.std_dev, 0.0);
    }
}

#[test]
fn measured_validation_and_displays() {
    for std in [-1.0, f64::INFINITY, f64::NAN] {
        assert!(matches!(
            Measured::new(1.0, std).map_err(UncertainError::from),
            Err(UncertainError::BadStdDev { input: "" })
        ));
    }
    assert!(Measured::new(f64::NAN, 0.0).is_ok());
    assert_eq!(Measured::exact(3.0).value(), 3.0);
    assert_eq!(Measured::exact(3.0).std_dev(), 0.0);
    let result = pitch_angle_u(Measured::new(0.01, 0.1).unwrap(), Measured::exact(2.0)).unwrap();
    let warning = result.warning.unwrap();
    assert_eq!(warning.kind, WarningKind::NearLimit);
    assert_eq!(warning.input, "rise");
    assert!(result.to_string().contains("warning: near_limit: rise"));
}

#[test]
fn covariance_validation_and_full_gradient() {
    let result = pitch_angle_propagate([6.0_f64, 12.0], [0.0, 0.0], None).unwrap();
    assert!((result.gradient[0] - 1.0 / 15.0).abs() < 1e-15);
    assert!((result.gradient[1] + 1.0 / 30.0).abs() < 1e-15);
    for matrix in [
        [[1.0, 0.2], [0.1, 1.0]],
        [[0.0, 0.0], [0.0, 1.0]],
        [[1.0, 2.0], [2.0, 1.0]],
        [[1.0, f64::NAN], [f64::NAN, 1.0]],
    ] {
        assert!(matches!(
            pitch_angle_propagate([6.0, 12.0], [0.1, 0.1], Some(matrix)),
            Err(UncertainError::BadCorrelation { .. })
        ));
    }
    let linked =
        pitch_angle_propagate([6.0, 12.0], [0.1, 0.2], Some([[1.0, 1.0], [1.0, 1.0]])).unwrap();
    assert_eq!(linked.output.std_dev, 0.0);
    assert!(matches!(
        pitch_angle_propagate([6.0, 12.0], [-1.0, 0.1], None),
        Err(UncertainError::BadStdDev { input: "rise" })
    ));
}

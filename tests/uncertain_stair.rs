//! Tests of the uncertain forms of the stair layouts: same bits, exact inputs, and the count jump.
use ricemath_arch_geom::stair::{spiral_stair_layout, spiral_stair_layout_u, stair_layout_u};
use ricemath_arch_geom::stair_layout;
use ricemath_arch_geom::uncertain::{Measured, UncertainError};

fn m(v: f64, u: f64) -> Measured<f64> {
    Measured::new(v, u).unwrap()
}

#[test]
fn stair_value_bits_and_exact_inputs() {
    let plain = stair_layout(2790.0_f64, 175.0, 280.0).unwrap();
    let exact = stair_layout_u(m(2790.0, 0.0), m(175.0, 0.0), m(280.0, 0.0)).unwrap();
    assert_eq!(exact.riser.unwrap().value.to_bits(), plain.riser.to_bits());
    assert_eq!(exact.angle.unwrap().std_dev, 0.0);
    let noisy = stair_layout_u(m(2790.0, 0.01), m(175.0, 0.0), m(280.0, 0.01)).unwrap();
    assert_eq!(
        noisy.step_sum.unwrap().value.to_bits(),
        plain.step_sum.to_bits()
    );
    assert!(noisy.step_sum.unwrap().std_dev > 0.0);
}

#[test]
fn stair_jump_is_an_error_and_bad_std_dev_is_refused() {
    let seam = stair_layout_u(m(2800.0, 1.0), m(175.0, 0.0), m(280.0, 0.0));
    assert!(matches!(seam, Err(UncertainError::Unavailable(_))));
    assert!(Measured::new(1.0_f64, -1.0).is_err());
}

#[test]
fn spiral_value_bits_and_jump() {
    let plain = spiral_stair_layout(2790.0_f64, 175.0, 6.0, 500.0).unwrap();
    let r =
        spiral_stair_layout_u(m(2790.0, 0.01), m(175.0, 0.0), m(6.0, 0.01), m(500.0, 0.1)).unwrap();
    assert_eq!(
        r.rise_per_turn.unwrap().value.to_bits(),
        plain.rise_per_turn.to_bits()
    );
    let seam = spiral_stair_layout_u(m(2800.0, 1.0), m(175.0, 0.0), m(6.0, 0.0), m(500.0, 0.0));
    assert!(matches!(seam, Err(UncertainError::Unavailable(_))));
}

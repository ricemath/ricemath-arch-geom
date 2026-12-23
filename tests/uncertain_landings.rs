//! Checks of `stair_landings_u`: value bits, the gradient and the jump of a count.
use ricemath_arch_geom::stair_headroom::{
    stair_landings, stair_landings_propagate, stair_landings_u,
};
use ricemath_arch_geom::uncertain::{Measured, UncertainError};

fn measured(values: [f64; 5], sd: [f64; 5]) -> [Measured<f64>; 5] {
    core::array::from_fn(|i| Measured::new(values[i], sd[i]).unwrap())
}

#[test]
fn exact_inputs_keep_plain_bits_and_zero_std_dev() {
    let v = [3.0, 0.18, 1.5, 0.28, 1.0];
    let plain = stair_landings(v[0], v[1], v[2], v[3], v[4]).unwrap();
    let [a, b, c, d, e] = measured(v, [0.0; 5]);
    let r = stair_landings_u(a, b, c, d, e).unwrap();
    assert_eq!(r.riser.unwrap().value.to_bits(), plain.riser.to_bits());
    assert_eq!(
        r.total_run.unwrap().value.to_bits(),
        plain.total_run.to_bits()
    );
    assert_eq!(r.landing_height.unwrap().std_dev, 0.0);
}

#[test]
fn gradient_is_exact_inside_a_count() {
    let v = [3.0, 0.18, 1.4, 0.28, 1.0];
    let p = stair_landings_propagate(v, [1e-6, 0.0, 0.0, 0.0, 0.0], None).unwrap();
    let plain = stair_landings(v[0], v[1], v[2], v[3], v[4]).unwrap();
    let riser = p.riser.unwrap();
    assert!((riser.gradient[0] - 1.0 / f64::from(plain.risers)).abs() < 1e-12);
    assert!((riser.output.std_dev - 1e-6 / f64::from(plain.risers)).abs() < 1e-15);
    assert!(riser.output.warning.is_none());
}

#[test]
fn a_count_jump_makes_the_lengths_unavailable() {
    // 3.59 / 0.18 is 19.9: one standard deviation of 0.01 on the rise reaches 20.
    let v = [3.59, 0.18, 1.5, 0.28, 1.0];
    let [a, b, c, d, e] = measured(v, [0.01, 0.0, 0.0, 0.0, 0.0]);
    let r = stair_landings_u(a, b, c, d, e);
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
}

#[test]
fn a_flight_count_jump_keeps_the_riser() {
    // The flight count changes with max_flight_rise only, so the riser does not jump.
    let v = [3.0, 0.18, 1.0, 0.28, 1.0];
    let [a, b, c, d, e] = measured(v, [0.0, 0.0, 0.01, 0.0, 0.0]);
    let r = stair_landings_u(a, b, c, d, e).unwrap();
    assert!(r.riser.is_ok());
    assert!(r.total_run.is_err());
}

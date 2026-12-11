//! Boundary checks near the equivalent mutants of `docs/mutants/8-float-shade.md`.
use ricemath_arch_geom::shade::shadow_angles;

#[test]
fn shadow_angle_at_pi_is_pi() {
    let a = shadow_angles(0.5_f64, core::f64::consts::PI, 0.0).unwrap();
    assert_eq!(a.horizontal.to_bits(), core::f64::consts::PI.to_bits());
}

#[test]
fn zero_altitude_does_not_face() {
    let a = shadow_angles(0.0_f64, 0.0, 0.0).unwrap();
    assert!(!a.facing);
}

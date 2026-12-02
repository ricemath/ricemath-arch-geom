//! Corner roof geometry: oracle rows, independent route X, and symmetry properties.

mod common;

use ricemath_arch_geom::roof::{hip_valley, hip_valley_at_corner};

#[test]
fn right_corner_matches_existing_hip() {
    let a = hip_valley(2.0_f64, 0.5, 0.75).unwrap();
    let b = hip_valley_at_corner(2.0_f64, 0.5, 0.75, core::f64::consts::FRAC_PI_2).unwrap();
    assert!((a.plan_length - b.plan_length).abs() <= 16.0 * f64::EPSILON * a.plan_length);
}

//! Boundary tests for `shadow_angles`, `overhang_shade` and `stair_check`.

use core::f64::consts::{FRAC_PI_2, PI, TAU};
use ricemath_arch_geom::stair::{StairLimits, stair_check};
use ricemath_arch_geom::{overhang_shade, shadow_angles};

macro_rules! names_arg {
    ($r:expr, $name:expr) => {
        match &$r {
            Ok(_) => false,
            Err(e) => format!("{e:?}").contains($name),
        }
    };
}

#[test]
fn altitude_limits_are_inclusive() {
    assert!(shadow_angles(FRAC_PI_2, 0.0, 0.0).is_ok());
    assert!(shadow_angles(-FRAC_PI_2, 0.0, 0.0).is_ok());
    assert!(names_arg!(
        shadow_angles(FRAC_PI_2 + 0.1, 0.0, 0.0),
        "altitude"
    ));
    assert!(names_arg!(
        shadow_angles(-FRAC_PI_2 - 0.1, 0.0, 0.0),
        "altitude"
    ));
}

#[test]
fn azimuth_limits_are_inclusive() {
    assert!(shadow_angles(0.5, TAU, 0.0).is_ok());
    assert!(shadow_angles(0.5, -TAU, 0.0).is_ok());
    assert!(names_arg!(shadow_angles(0.5, TAU + 0.1, 0.0), "azimuth"));
    assert!(names_arg!(shadow_angles(0.5, -TAU - 0.1, 0.0), "azimuth"));
}

#[test]
fn wall_azimuth_limits_are_inclusive() {
    assert!(shadow_angles(0.5, 0.0, TAU).is_ok());
    assert!(shadow_angles(0.5, 0.0, -TAU).is_ok());
    assert!(names_arg!(
        shadow_angles(0.5, 0.0, TAU + 0.1),
        "wall_azimuth"
    ));
    assert!(names_arg!(
        shadow_angles(0.5, 0.0, -TAU - 0.1),
        "wall_azimuth"
    ));
}

#[test]
fn horizontal_angle_wraps_to_half_open_interval() {
    let h = |az: f64, wall: f64| shadow_angles(0.5, az, wall).unwrap().horizontal;
    assert_eq!(h(PI, 0.0).to_bits(), PI.to_bits());
    assert_eq!(h(-PI, 0.0).to_bits(), PI.to_bits());
    // Difference of 3*pi wraps once to pi.
    assert_eq!(h(TAU, -PI).to_bits(), PI.to_bits());
    // Difference of 4*pi wraps twice to zero.
    assert!(h(TAU, -TAU).abs() < 1e-15);
    assert!(h(-TAU, TAU).abs() < 1e-15);
    // Difference of -3*pi wraps to pi.
    assert!((h(-TAU, PI) - PI).abs() < 1e-15);
    assert!((h(TAU, 0.0)).abs() < 1e-15);
}

#[test]
fn facing_needs_sun_above_horizon() {
    assert!(!shadow_angles(0.0, 0.0, 0.0).unwrap().facing);
    assert!(shadow_angles(1e-9, 0.0, 0.0).unwrap().facing);
    assert!(!shadow_angles(0.5, PI, 0.0).unwrap().facing);
}

#[test]
fn negative_zero_fraction_is_clamped_to_positive_zero() {
    let f = overhang_shade(1.0_f64, 0.0, 2.0, -0.0).unwrap();
    assert_eq!(f.to_bits(), 0);
}

#[test]
fn equal_stair_limits_are_accepted() {
    let l = StairLimits {
        riser_min: 0.2_f64,
        riser_max: 0.2,
        tread_min: 0.25,
        tread_max: 0.25,
        step_sum_min: 0.65,
        step_sum_max: 0.65,
    };
    let s = stair_check(0.2, 0.25, &l).unwrap();
    assert!(s.riser_ok && s.tread_ok);
    let bad = StairLimits {
        riser_max: 0.1,
        ..l
    };
    assert!(names_arg!(stair_check(0.2, 0.25, &bad), "riser_max"));
}

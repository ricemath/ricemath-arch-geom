//! Tests that kill the sign mutants of `polygon_with_holes_props` and pin the boundary
//! results of `shadow_angles` and `finite_overhang_shade`.

use core::f64::consts::PI;
use ricemath_arch_geom::polygon::polygon_with_holes_props;
use ricemath_arch_geom::shade::{FiniteOverhang, finite_overhang_shade};
use ricemath_arch_geom::shadow_angles;

#[test]
fn clockwise_outer_ring_gives_negative_signed_area() {
    let outer = [[0.0_f64, 0.0], [0.0, 8.0], [8.0, 8.0], [8.0, 0.0]];
    let hole = [[1.0, 1.0], [3.0, 1.0], [3.0, 3.0], [1.0, 3.0]];
    let p = polygon_with_holes_props(&outer, &[&hole]).unwrap();
    assert_eq!(p.area, 60.0);
    assert_eq!(p.signed_area, -60.0);
}

#[test]
fn counterclockwise_outer_ring_gives_positive_signed_area() {
    let outer = [[0.0_f64, 0.0], [8.0, 0.0], [8.0, 8.0], [0.0, 8.0]];
    let hole = [[1.0, 1.0], [3.0, 1.0], [3.0, 3.0], [1.0, 3.0]];
    let p = polygon_with_holes_props(&outer, &[&hole]).unwrap();
    assert_eq!(p.signed_area, 60.0);
}

#[test]
fn half_turn_difference_keeps_horizontal_angle_at_pi() {
    let s = shadow_angles(0.5_f64, PI, 0.0).unwrap();
    assert_eq!(s.horizontal, PI);
    let s = shadow_angles(0.5_f64, 3.0 * PI / 2.0, -3.0 * PI / 2.0).unwrap();
    assert!((s.horizontal - PI).abs() < 1e-12);
}

#[test]
fn facing_is_false_when_sun_is_on_the_wall_plane_or_behind() {
    assert!(!shadow_angles(0.5_f64, PI / 2.0 + 1e-9, 0.0).unwrap().facing);
    assert!(
        !shadow_angles(0.5_f64, -PI / 2.0 - 1e-9, 0.0)
            .unwrap()
            .facing
    );
    assert!(shadow_angles(0.5_f64, 0.0, 0.0).unwrap().facing);
}

#[test]
fn finite_overhang_full_shade_is_exactly_one() {
    let plate = FiniteOverhang {
        projection: 1.0,
        gap: 0.0,
        left: 0.0,
        right: 0.0,
    };
    // tan(pi/4) is about 1, so reach covers the whole height of 0.5.
    let f = finite_overhang_shade(&plate, 2.0, 0.5, PI / 4.0, 0.0).unwrap();
    assert_eq!(f, 1.0);
}

#[test]
fn finite_overhang_uses_extension_on_the_side_of_the_sun() {
    let right = FiniteOverhang {
        projection: 1.0,
        gap: 0.0,
        left: 0.0,
        right: 5.0,
    };
    let left = FiniteOverhang {
        projection: 1.0,
        gap: 0.0,
        left: 5.0,
        right: 0.0,
    };
    let a = finite_overhang_shade(&right, 2.0, 2.0, 0.5, 0.4).unwrap();
    let b = finite_overhang_shade(&left, 2.0, 2.0, 0.5, 0.4).unwrap();
    let c = finite_overhang_shade(&left, 2.0, 2.0, 0.5, -0.4).unwrap();
    assert!(a > b);
    assert_eq!(a, c);
    // Zero horizontal angle: the extension does not matter.
    let z1 = finite_overhang_shade(&right, 2.0, 2.0, 0.5, 0.0).unwrap();
    let z2 = finite_overhang_shade(&left, 2.0, 2.0, 0.5, 0.0).unwrap();
    assert_eq!(z1, z2);
    assert_eq!(
        finite_overhang_shade(&right, 2.0, 2.0, 0.5, -0.0).unwrap(),
        z1
    );
}

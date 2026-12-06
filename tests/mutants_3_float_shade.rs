//! Boundary evidence for the equivalent float, shade and polygon mutations.

mod common;

use common::Case;
use ricemath_arch_geom::polygon::polygon_with_holes_props;
use ricemath_arch_geom::shade::{FiniteOverhang, finite_overhang_shade};
use ricemath_arch_geom::{Error, Float, shadow_angles};

fn angles<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let s = shadow_angles(c.arg(0), c.arg(1), c.arg(2))?;
    Ok(vec![
        s.horizontal,
        s.vertical,
        T::from_u32(u32::from(s.facing)),
    ])
}

#[test]
fn shadow_fixture_routes_cover_both_float_types() {
    let a = common::replay::<f64, _>("shadow_angles", "-", angles);
    let b = common::replay::<f32, _>("shadow_angles", "-", angles);
    assert_eq!((a.rows, b.rows), (124, 124));
}

fn half_turn_boundaries<T: Float>() {
    // Given exact half-turn endpoints, wrapping must choose positive pi.
    for (azimuth, wall) in [(T::PI, T::ZERO), (-T::PI, T::ZERO)] {
        let s = shadow_angles(T::HALF, azimuth, wall).unwrap();
        assert_eq!(s.horizontal.to_f64().to_bits(), T::PI.to_f64().to_bits());
        assert!(!s.facing);
    }
    // Forming three pi can round before wrapping, especially in binary32.
    for (azimuth, wall) in [(T::TAU, -T::PI), (-T::TAU, T::PI)] {
        let s = shadow_angles(T::HALF, azimuth, wall).unwrap();
        assert!((s.horizontal.abs() - T::PI).abs() <= T::EPSILON * T::PI);
        assert!(!s.facing);
    }
}

#[test]
fn half_turn_corrections_preserve_endpoint_bits() {
    half_turn_boundaries::<f32>();
    half_turn_boundaries::<f64>();
}

fn grazing_boundaries<T: Float>(below: T, above: T) {
    // Given adjacent represented angles on either side of pi/2, cosine is nonzero.
    for sign in [T::ONE, -T::ONE] {
        let front = shadow_angles(T::HALF, sign * below, T::ZERO).unwrap();
        let back = shadow_angles(T::HALF, sign * above, T::ZERO).unwrap();
        assert!(front.facing);
        assert!(!back.facing);
        assert!(front.horizontal.cos() > T::ZERO);
        assert!(back.horizontal.cos() < T::ZERO);
    }
}

#[test]
fn nearest_grazing_angles_straddle_the_wall_plane() {
    // Binary64 pi/2 rounds down; binary32 pi/2 rounds up.
    let half64 = core::f64::consts::FRAC_PI_2;
    grazing_boundaries(half64, f64::from_bits(half64.to_bits() + 1));
    let half32 = core::f32::consts::FRAC_PI_2;
    grazing_boundaries(f32::from_bits(half32.to_bits() - 1), half32);
}

fn normal_overhang<T: Float>() {
    // Given unequal extensions, either signed zero must take the normal-ray path.
    let plate = FiniteOverhang {
        projection: T::ONE,
        gap: T::ZERO,
        left: T::ZERO,
        right: T::MAX,
    };
    let angle = T::HALF;
    let reach = angle.tan();
    for horizontal in [T::ZERO, -T::ZERO] {
        // Choosing height equal to reach puts the unclamped fraction exactly at one.
        let full = finite_overhang_shade(&plate, T::ONE, reach, angle, horizontal).unwrap();
        assert_eq!(full.to_f64().to_bits(), 1.0_f64.to_bits());
        let half =
            finite_overhang_shade(&plate, T::ONE, reach * T::TWO, angle, horizontal).unwrap();
        assert_eq!(half.to_f64().to_bits(), 0.5_f64.to_bits());
    }
}

#[test]
fn normal_ray_and_exact_saturation_ignore_side_extensions() {
    normal_overhang::<f32>();
    normal_overhang::<f64>();
}

fn zero_area_outer<T: Float>() {
    let z = T::ZERO;
    let one = T::ONE;
    let two = T::TWO;
    // Given collinear vertices, no signed-area selection is reached.
    for outer in [
        [[z, z], [one, one], [two, two]],
        [[two, two], [one, one], [z, z]],
    ] {
        assert!(matches!(
            polygon_with_holes_props(&outer, &[]),
            Err(Error::InvalidInput { name: "outer", .. })
        ));
    }
}

#[test]
fn zero_cross_sum_is_rejected_before_signed_area_selection() {
    zero_area_outer::<f32>();
    zero_area_outer::<f64>();
}

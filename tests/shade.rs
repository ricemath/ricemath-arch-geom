//! Shading fixture replays (routes O and X), inverse and symmetry properties (route P).

mod common;

use common::Case;
use ricemath_arch_geom::shade::{
    ShadowAngles, fin_shade, overhang_projection, overhang_shade, shadow_angles,
};
use ricemath_arch_geom::{Error, Float};

fn angles<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let s: ShadowAngles<T> = shadow_angles(c.arg(0), c.arg(1), c.arg(2))?;
    Ok(vec![
        s.horizontal,
        s.vertical,
        T::from_u32(u32::from(s.facing)),
    ])
}

fn overhang<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![overhang_shade(
        c.arg(0),
        c.arg(1),
        c.arg(2),
        c.arg(3),
    )?])
}

fn projection<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![overhang_projection(
        c.arg(0),
        c.arg(1),
        c.arg(2),
        c.arg(3),
    )?])
}

fn fin<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![fin_shade(c.arg(0), c.arg(1), c.arg(2), c.arg(3))?])
}

#[test]
fn shade_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("shadow_angles", "-", angles);
    let b = common::replay::<f32, _>("shadow_angles", "-", angles);
    assert_eq!(
        (a.rows, a.error_rows, b.rows, b.error_rows),
        (124, 4, 124, 4)
    );
    let a = common::replay::<f64, _>("overhang_shade", "-", overhang);
    let b = common::replay::<f32, _>("overhang_shade", "-", overhang);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (12, 5, 12, 5));
    let a = common::replay::<f64, _>("overhang_projection", "-", projection);
    let b = common::replay::<f32, _>("overhang_projection", "-", projection);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (9, 4, 9, 4));
    let a = common::replay::<f64, _>("fin_shade", "-", fin);
    let b = common::replay::<f32, _>("fin_shade", "-", fin);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (10, 4, 10, 4));
}

#[test]
fn overhang_projection_round_trip() {
    for (gap, height, angle) in [(0.0_f64, 2.0, 0.3), (0.2, 1.5, 0.8), (2.0, 4.0, 1.2)] {
        for fraction in [0.25, 0.5, 1.0] {
            let p = overhang_projection(gap, height, angle, fraction).unwrap();
            let f = overhang_shade(p, gap, height, angle).unwrap();
            assert!((f - fraction).abs() <= 16.0 * f64::EPSILON);
        }
    }
}

#[test]
fn fin_is_symmetric() {
    for angle in [0.0_f64, 0.2, 0.7, 1.4] {
        let positive = fin_shade(0.8, 0.1, 1.5, angle).unwrap();
        let negative = fin_shade(0.8, 0.1, 1.5, -angle).unwrap();
        assert!((positive - negative).abs() <= f64::EPSILON);
    }
}

#[test]
fn horizontal_angle_wraps_a_full_turn() {
    for difference in [-6.0_f64, -3.0, -0.1, 0.0] {
        let a = shadow_angles(0.5, difference, 0.0).unwrap();
        let b = shadow_angles(0.5, difference + core::f64::consts::TAU, 0.0).unwrap();
        assert!((a.horizontal - b.horizontal).abs() <= 8.0 * f64::EPSILON);
    }
}

#[test]
fn invalid_inputs_name_the_argument() {
    assert!(matches!(
        shadow_angles(2.0, 0.0, 0.0),
        Err(Error::InvalidInput {
            name: "altitude",
            ..
        })
    ));
    assert!(matches!(
        shadow_angles(0.5, 7.0, 0.0),
        Err(Error::InvalidInput {
            name: "azimuth",
            ..
        })
    ));
    assert!(matches!(
        overhang_projection(0.2, 1.0, 0.5, 1.5),
        Err(Error::InvalidInput {
            name: "fraction",
            ..
        })
    ));
    assert!(matches!(
        overhang_projection(0.2, 1.0, 0.0, 0.5),
        Err(Error::InvalidInput {
            name: "vertical_angle",
            ..
        })
    ));
}

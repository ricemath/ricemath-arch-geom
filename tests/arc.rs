//! Circular arc fixture replays (routes O and X) and geometric properties (route P).

mod common;

use common::Case;
use ricemath_arch_geom::arc::{ArcSegment, arc_from_chord_rise, arc_from_radius_angle};
use ricemath_arch_geom::{Error, Float};

fn values<T: Float>(a: ArcSegment<T>) -> Vec<T> {
    vec![a.radius, a.angle, a.chord, a.rise, a.arc_length, a.area]
}

fn from_chord_rise<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(values(arc_from_chord_rise(c.arg(0), c.arg(1))?))
}

fn from_radius_angle<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(values(arc_from_radius_angle(c.arg(0), c.arg(1))?))
}

#[test]
fn chord_rise_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("arc_from_chord_rise", "-", from_chord_rise);
    let b = common::replay::<f32, _>("arc_from_chord_rise", "-", from_chord_rise);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (64, 4, 59, 5));
}

#[test]
fn radius_angle_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("arc_from_radius_angle", "-", from_radius_angle);
    let b = common::replay::<f32, _>("arc_from_radius_angle", "-", from_radius_angle);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (58, 4, 58, 4));
}

#[test]
fn chord_and_rise_round_trip() {
    for (chord, rise) in [(4.0_f64, 0.5), (4.0, 3.0), (3.6, 0.9)] {
        let a = arc_from_chord_rise(chord, rise).unwrap();
        let b = arc_from_radius_angle(a.radius, a.angle).unwrap();
        assert!((b.chord - chord).abs() <= 64.0 * f64::EPSILON * chord);
        assert!((b.rise - rise).abs() <= 64.0 * f64::EPSILON * rise);
    }
}

#[test]
fn semicircle_angle_and_area() {
    let a = arc_from_chord_rise(4.0_f64, 2.0).unwrap();
    let pi = core::f64::consts::PI;
    assert!((a.angle - pi).abs() <= 8.0 * f64::EPSILON * pi);
    let area = pi * a.radius * a.radius / 2.0;
    assert!((a.area - area).abs() <= 8.0 * f64::EPSILON * area);
}

#[test]
fn invalid_inputs_name_the_argument() {
    assert!(matches!(
        arc_from_chord_rise(0.0_f64, 1.0),
        Err(Error::InvalidInput { name: "chord", .. })
    ));
    assert!(matches!(
        arc_from_radius_angle(1.0_f64, 6.3),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
    assert!(matches!(
        arc_from_chord_rise(1.0_f64, f64::NAN),
        Err(Error::InvalidInput { name: "rise", .. })
    ));
}

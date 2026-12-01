//! Tests of the hip and valley, the roof plane area and the gable end area: the replay of
//! every fixture row with the routes O and X, and route P properties.

mod common;

use common::Case;
use ricemath_arch_geom::roof::{HipValley, gable_end_area, hip_valley, roof_surface_area};
use ricemath_arch_geom::{Error, Float};

/// One `hip_valley` row: `args` = `rise,pitch_a,pitch_b`.
fn hips<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let h: HipValley<T> = hip_valley(c.arg(0), c.arg(1), c.arg(2))?;
    Ok(vec![
        h.plan_length,
        h.length,
        h.pitch,
        h.plan_angle,
        h.dihedral,
    ])
}

/// One `roof_surface_area` row: `args` = `plan_area,pitch`.
fn roof_area<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![roof_surface_area(c.arg(0), c.arg(1))?])
}

/// One `gable_end_area` row: `args` = `span,pitch`.
fn gable<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![gable_end_area(c.arg(0), c.arg(1))?])
}

#[test]
fn roof_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("hip_valley", "-", hips);
    let b = common::replay::<f32, _>("hip_valley", "-", hips);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (44, 4, 40, 5));
    let a = common::replay::<f64, _>("roof_surface_area", "-", roof_area);
    let b = common::replay::<f32, _>("roof_surface_area", "-", roof_area);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (8, 3, 8, 4));
    let a = common::replay::<f64, _>("gable_end_area", "-", gable);
    let b = common::replay::<f32, _>("gable_end_area", "-", gable);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (8, 3, 8, 4));
}

/// Equal pitches `p` give the plan angle pi/4 and `length = rise * sqrt(2 + p^2) / p`.
#[test]
fn equal_pitches_bisect_the_corner() {
    let tol = 8.0 * f64::EPSILON;
    let quarter = core::f64::consts::FRAC_PI_4;
    for (rise, p) in [
        (1.0_f64, 1.0_f64),
        (1.0, 0.5),
        (1.0, 2.0),
        (1.0, 0.75),
        (3.0, 1.0),
    ] {
        let h = hip_valley(rise, p, p).unwrap();
        let length = rise * (2.0 + p * p).sqrt() / p;
        assert!(
            (h.plan_angle - quarter).abs() <= tol,
            "angle {p}: {}",
            h.plan_angle
        );
        assert!(
            (h.length - length).abs() <= tol,
            "length {rise} {p}: {} vs {length}",
            h.length
        );
    }
}

/// Swapping the two pitches gives `pi/2 - plan_angle` and the same lengths.
#[test]
fn swapped_pitches_mirror_the_plan_angle() {
    let tol = 8.0 * f64::EPSILON;
    let half = core::f64::consts::FRAC_PI_2;
    for (rise, pa, pb) in [
        (1.0_f64, 0.5_f64, 0.75_f64),
        (2.4, 0.5, 1.0),
        (1.0, 1.0 / 3.0, 1.5),
        (1.75, 0.5, 0.8),
    ] {
        let a = hip_valley(rise, pa, pb).unwrap();
        let b = hip_valley(rise, pb, pa).unwrap();
        assert!(
            (b.plan_angle - (half - a.plan_angle)).abs() <= tol,
            "angle {pa} {pb}: {} vs {}",
            b.plan_angle,
            half - a.plan_angle
        );
        assert!(
            (a.plan_length - b.plan_length).abs() <= tol,
            "plan {pa} {pb}"
        );
        assert!((a.length - b.length).abs() <= tol, "length {pa} {pb}");
    }
}

/// `roof_surface_area(a, p)` equals `a * slope_factor(p)`.
#[test]
fn roof_area_is_plan_times_slope_factor() {
    let tol = 8.0 * f64::EPSILON;
    for (area, p) in [
        (120.0_f64, 0.5_f64),
        (55.5, 0.0),
        (1.0, 1e-8),
        (88.0, 1.25),
        (4.0, 1.0),
    ] {
        let s = roof_surface_area(area, p).unwrap();
        let f = ricemath_arch_geom::slope_factor(p).unwrap();
        assert!(
            (s - area * f).abs() <= tol,
            "{area} {p}: {s} vs {}",
            area * f
        );
    }
}

#[test]
fn input_errors() {
    assert!(matches!(
        hip_valley(0.0_f64, 1.0, 1.0),
        Err(Error::InvalidInput { name: "rise", .. })
    ));
    assert!(matches!(
        hip_valley(1.0_f64, 1.0, f64::NAN),
        Err(Error::InvalidInput {
            name: "pitch_b",
            ..
        })
    ));
    assert!(matches!(
        gable_end_area(0.0_f64, 1.0),
        Err(Error::InvalidInput { name: "span", .. })
    ));
}

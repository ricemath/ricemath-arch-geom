//! Tests of the roof pitch functions (seed): the replay of every fixture row with the routes O
//! and X, and route P properties.

mod common;

use common::Case;
use ricemath_arch_geom::{
    Error, Float, pitch_angle, pitch_from_angle, rafter_length, slope_factor,
};

/// One `pitch_angle` row: `args` = `rise,run`.
fn angle<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![pitch_angle(c.arg(0), c.arg(1))?])
}

/// One `pitch_from_angle` row: `args` = `angle`.
fn from_angle<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![pitch_from_angle(c.arg(0))?])
}

/// One `slope_factor` row: `args` = `pitch`.
fn factor<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![slope_factor(c.arg(0))?])
}

/// One `rafter_length` row: `args` = `run,pitch`.
fn rafter<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![rafter_length(c.arg(0), c.arg(1))?])
}

#[test]
fn pitch_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("pitch_angle", "-", angle);
    let b = common::replay::<f32, _>("pitch_angle", "-", angle);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (16, 4, 16, 4));
    let a = common::replay::<f64, _>("pitch_from_angle", "-", from_angle);
    let b = common::replay::<f32, _>("pitch_from_angle", "-", from_angle);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (14, 4, 14, 4));
    let a = common::replay::<f64, _>("slope_factor", "-", factor);
    let b = common::replay::<f32, _>("slope_factor", "-", factor);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (13, 3, 13, 3));
    let a = common::replay::<f64, _>("rafter_length", "-", rafter);
    let b = common::replay::<f32, _>("rafter_length", "-", rafter);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (12, 4, 12, 5));
}

#[test]
fn angle_and_pitch_round_trip() {
    for (rise, run) in [(1.0_f64, 12.0), (6.0, 12.0), (12.0, 12.0), (30.0, 12.0)] {
        let p = pitch_from_angle(pitch_angle(rise, run).unwrap()).unwrap();
        assert!(
            (p - rise / run).abs() <= 8.0 * f64::EPSILON * (rise / run),
            "{rise}"
        );
    }
}

#[test]
fn rafter_is_run_times_slope_factor() {
    for (run, p) in [(4.0_f32, 0.75_f32), (12.0, 0.5), (3.3, 1.25)] {
        let l = rafter_length(run, p).unwrap();
        let f = slope_factor(p).unwrap();
        assert!((l - run * f).abs() <= 2.0 * f32::EPSILON * l);
    }
    // The 3-4-5 triangle: run 4, rise 3.
    let l = rafter_length(4.0_f64, 0.75).unwrap();
    assert!((l - 5.0).abs() <= 4.0 * f64::EPSILON);
}

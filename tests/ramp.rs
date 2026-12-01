//! Tests of the ramp layout and the ramp check: the replay of every fixture row with the routes
//! O and X, and route P properties.

mod common;

use common::Case;
use ricemath_arch_geom::ramp::{RampCheck, RampLayout, ramp_check, ramp_layout};
use ricemath_arch_geom::{Error, Float};

/// One `ramp_layout` row: `args` = `total_rise,max_slope,max_run_rise,landing`.
fn layout<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let r: RampLayout<T> = ramp_layout(c.arg(0), c.arg(1), c.arg(2), c.arg(3))?;
    Ok(vec![
        T::from_u32(r.runs),
        r.run_rise,
        r.run_length,
        r.slope_length,
        r.total_length,
        r.angle,
    ])
}

/// One `ramp_check` row: `args` = `rise,run,max_slope,max_run_rise`.
fn check<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let r: RampCheck = ramp_check(
        c.arg::<T>(0),
        c.arg::<T>(1),
        c.arg::<T>(2),
        c.arg::<T>(3),
    )?;
    Ok(vec![
        T::from_u32(u32::from(r.slope_ok)),
        T::from_u32(u32::from(r.rise_ok)),
        T::from_u32(u32::from(r.all_ok())),
    ])
}

#[test]
fn ramp_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("ramp_layout", "-", layout);
    let b = common::replay::<f32, _>("ramp_layout", "-", layout);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (59, 5, 54, 6));
    let a = common::replay::<f64, _>("ramp_check", "-", check);
    let b = common::replay::<f32, _>("ramp_check", "-", check);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (22, 4, 22, 4));
}

/// Route P: `runs * run_rise` is the total rise, and the slope length is the hypotenuse.
#[test]
fn runs_rebuild_the_rise_and_the_slope_is_the_hypotenuse() {
    let cases = [
        (3.0_f64, 0.75, 3.0, 0.0),
        (4.0, 0.5, 2.0, 1.0),
        (2.25, 0.07, 0.4, 1.2),
        (5.0, 0.2, 1.5, 0.0),
        (1.0e-6, 0.1, 1.0, 0.0),
        (9.0, 0.25, 2.0, 3.0),
        (7.5, 0.4, 2.0, 1.5),
    ];
    for (total_rise, max_slope, max_run_rise, landing) in cases {
        let got = ramp_layout(total_rise, max_slope, max_run_rise, landing).unwrap();
        let product = f64::from(got.runs) * got.run_rise;
        let rise_bound = 4.0 * f64::EPSILON * total_rise;
        assert!(
            (product - total_rise).abs() <= rise_bound,
            "product {product} total {total_rise}"
        );
        let slope_sq = got.slope_length * got.slope_length;
        let run_sq = got.run_length * got.run_length;
        let rise_sq = got.run_rise * got.run_rise;
        let legs_sq = run_sq + rise_sq;
        let slope_bound = 8.0 * f64::EPSILON * slope_sq;
        assert!(
            (slope_sq - legs_sq).abs() <= slope_bound,
            "slope {slope_sq} legs {legs_sq}"
        );
    }
}

/// Route P: with no landing, the horizontal length is the total rise over the slope.
#[test]
fn total_length_with_no_landing_is_the_rise_over_the_slope() {
    let cases = [
        (3.0_f64, 0.75, 3.0),
        (4.0, 0.5, 4.0),
        (8.0, 0.25, 2.0),
        (1.0, 0.5, 1.0),
        (16.0, 0.5, 4.0),
        (2.0, 0.125, 2.0),
    ];
    for (total_rise, max_slope, max_run_rise) in cases {
        let got = ramp_layout(total_rise, max_slope, max_run_rise, 0.0).unwrap();
        let want = total_rise / max_slope;
        assert!(
            (got.total_length - want).abs() <= 8.0 * f64::EPSILON,
            "got {} want {want}",
            got.total_length
        );
    }
}

/// Route P: a negative landing, a slope of 0, and a count above 2^24 are input errors.
#[test]
fn layout_rejects_bad_inputs() {
    assert!(matches!(
        ramp_layout(1.0_f64, 0.1, 1.0, -1.0),
        Err(Error::InvalidInput {
            name: "landing",
            ..
        })
    ));
    assert!(matches!(
        ramp_layout(1.0_f64, 0.0, 1.0, 0.0),
        Err(Error::InvalidInput {
            name: "max_slope",
            ..
        })
    ));
    assert!(matches!(
        ramp_layout(16_777_217.0_f64, 0.1, 1.0, 0.0),
        Err(Error::InvalidInput {
            name: "max_run_rise",
            ..
        })
    ));
    assert_eq!(
        ramp_layout(1.0e30_f32, 1.0e-10, 1.0e30, 0.0),
        Err(Error::NotFinite)
    );
}

/// The check flags follow the slope and the rise limits, including a limit met exactly.
#[test]
fn check_compares_the_slope_and_the_rise() {
    let rows = [
        (0.4_f64, 5.0, 0.1, 0.5, true, true),
        (0.5, 4.0, 0.1, 0.5, false, true),
        (0.4, 5.0, 0.1, 0.3, true, false),
        (3.0, 4.0, 0.75, 3.0, true, true),
        (3.0, 4.0, 0.75, 2.9, true, false),
        (1.0, 1.0, 0.5, 1.0, false, true),
    ];
    for (rise, run, max_slope, max_run_rise, slope_ok, rise_ok) in rows {
        let got = ramp_check(rise, run, max_slope, max_run_rise).unwrap();
        assert_eq!(
            (got.slope_ok, got.rise_ok, got.all_ok()),
            (slope_ok, rise_ok, slope_ok && rise_ok)
        );
    }
}

#[test]
fn check_rejects_bad_inputs() {
    assert!(matches!(
        ramp_check(0.0_f64, 1.0, 0.1, 1.0),
        Err(Error::InvalidInput { name: "rise", .. })
    ));
    assert!(matches!(
        ramp_check(1.0_f64, f64::INFINITY, 0.1, 1.0),
        Err(Error::InvalidInput { name: "run", .. })
    ));
    assert!(matches!(
        ramp_check(1.0_f32, 1.0, -0.1, 1.0),
        Err(Error::InvalidInput {
            name: "max_slope",
            ..
        })
    ));
    assert!(matches!(
        ramp_check(1.0_f64, 1.0, 0.1, f64::NAN),
        Err(Error::InvalidInput {
            name: "max_run_rise",
            ..
        })
    ));
}

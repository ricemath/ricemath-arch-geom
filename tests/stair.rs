//! Replay and property tests for straight stair layouts and caller-supplied limits.

mod common;

use common::Case;
use ricemath_arch_geom::stair::{StairCheck, StairLayout, StairLimits, stair_check, stair_layout};
use ricemath_arch_geom::{Error, Float};

fn layout<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let s: StairLayout<T> = stair_layout(c.arg(0), c.arg(1), c.arg(2))?;
    Ok(vec![
        T::from_u32(s.risers),
        s.riser,
        T::from_u32(s.treads),
        s.total_run,
        s.angle,
        s.nosing_line,
        s.step_sum,
    ])
}

fn check<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let limits: StairLimits<T> = StairLimits {
        riser_min: c.arg(2),
        riser_max: c.arg(3),
        tread_min: c.arg(4),
        tread_max: c.arg(5),
        step_sum_min: c.arg(6),
        step_sum_max: c.arg(7),
    };
    let s = stair_check(c.arg(0), c.arg(1), &limits)?;
    Ok(vec![
        T::from_u32(u32::from(s.riser_ok)),
        T::from_u32(u32::from(s.tread_ok)),
        T::from_u32(u32::from(s.step_sum_ok)),
        T::from_u32(u32::from(s.all_ok())),
    ])
}

#[test]
fn layout_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("stair_layout", "-", layout);
    let b = common::replay::<f32, _>("stair_layout", "-", layout);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (82, 5, 76, 6));
}

#[test]
fn check_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("stair_check", "-", check);
    let b = common::replay::<f32, _>("stair_check", "-", check);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (42, 6, 42, 6));
}

#[test]
fn layout_preserves_total_rise() {
    for (rise, max_riser, tread) in [
        (2800.0_f64, 175.0, 280.0),
        (3.1, 0.2, 0.3),
        (1e-30, 1.0, 2.0),
        (1e30, 1e29, 1e29),
    ] {
        let s = stair_layout(rise, max_riser, tread).unwrap();
        assert!((f64::from(s.risers) * s.riser - rise).abs() <= 4.0 * f64::EPSILON * rise);
        assert_eq!(s.treads, s.risers - 1);
    }
    let s = stair_layout(2800.0_f64, 175.0, 280.0).unwrap();
    assert_eq!(s.risers, 16);
    assert_eq!(s.riser, 175.0);
}

#[test]
fn limits_are_inclusive_and_flags_are_combined() {
    let limits = StairLimits {
        riser_min: 1.0,
        riser_max: 2.0,
        tread_min: 3.0,
        tread_max: 4.0,
        step_sum_min: 5.0,
        step_sum_max: 8.0,
    };
    assert!(stair_check(2.0_f64, 4.0, &limits).unwrap().all_ok());
    assert!(stair_check(1.0_f64, 3.0, &limits).unwrap().all_ok());
    for (riser_ok, tread_ok, step_sum_ok) in [
        (false, true, true),
        (true, false, true),
        (true, true, false),
    ] {
        assert!(
            !StairCheck {
                riser_ok,
                tread_ok,
                step_sum_ok
            }
            .all_ok()
        );
    }
    let s = stair_check(2.0_f64, 5.0, &limits).unwrap();
    assert!(s.riser_ok);
    assert!(!s.tread_ok);
    assert!(!s.step_sum_ok);
    assert!(!s.all_ok());
}

#[test]
fn invalid_inputs_name_the_argument() {
    assert!(matches!(
        stair_layout(0.0_f64, 1.0, 1.0),
        Err(Error::InvalidInput {
            name: "total_rise",
            ..
        })
    ));
    assert!(matches!(
        stair_layout(16_777_217.0_f64, 1.0, 1.0),
        Err(Error::InvalidInput {
            name: "max_riser",
            ..
        })
    ));
    let limits = StairLimits {
        riser_min: 3.0,
        riser_max: 2.0,
        tread_min: 0.0,
        tread_max: 4.0,
        step_sum_min: 0.0,
        step_sum_max: 8.0,
    };
    assert!(matches!(
        stair_check(1.0_f64, 1.0, &limits),
        Err(Error::InvalidInput {
            name: "riser_max",
            ..
        })
    ));
}

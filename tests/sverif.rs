//! Independent release verification and recorded counterexamples.
mod common;
use ricemath_arch_geom::{Error, Float, pitch_angle, slope_factor};

#[test]
fn original_pitch_routes_remain_green() {
    fn run<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
        Ok(vec![pitch_angle(c.arg(0), c.arg(1))?])
    }
    common::replay::<f64, _>("pitch_angle", "-", run);
    common::replay::<f32, _>("pitch_angle", "-", run);
}

#[test]
fn signed_zero_and_error_variants() {
    assert_eq!(slope_factor(-0.0_f64), Ok(1.0));
    assert_eq!(slope_factor(-0.0_f32), Ok(1.0));
    assert!(matches!(pitch_angle(f64::NAN, 0.0), Err(Error::InvalidInput { name: "rise", .. })));
    assert!(matches!(ricemath_arch_geom::rafter_length(f32::MAX, 2.0), Err(Error::NotFinite)));
}

#[test]
fn fresh_points_are_present() {
    let data = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/sverif/generated/fresh_points.tsv")).unwrap();
    assert!(data.starts_with("# generator: tools/sverif/fresh_points.py"));
    assert!(data.lines().count() > 100);
}

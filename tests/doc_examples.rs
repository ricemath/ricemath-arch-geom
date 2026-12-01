//! The Rust code blocks of the documentation pages: one test per block, with the body of the block.

#[test]
fn readme_compute_roof_pitch_angle_and_rafter_length() {
    use ricemath_arch_geom::{pitch_angle, rafter_length};

    // Rise 6 over run 12: the pitch (rise / run) is 0.5.
    let angle = pitch_angle(6.0_f64, 12.0).unwrap();
    let degrees = angle.to_degrees();
    assert!((degrees - 26.565_051_177_077_99).abs() < 1e-12);
    // Common rafter over a horizontal run of 12, in the same length unit.
    let rafter = rafter_length(12.0_f64, 0.5).unwrap();
    assert!((rafter - 13.416_407_864_998_739).abs() < 1e-13);
}

#[test]
fn readme_handle_errors_f32_f64_and_no_std() {
    use ricemath_arch_geom::{Error, rafter_length, slope_factor};

    let bad = rafter_length(0.0_f64, 0.5);
    assert!(matches!(bad, Err(Error::InvalidInput { name: "run", .. })));
    assert_eq!(rafter_length(1e30_f32, 1e10), Err(Error::NotFinite));
    let factor = slope_factor(0.75_f32).unwrap();
    assert!((factor - 1.25).abs() <= 2.0 * f32::EPSILON);
}

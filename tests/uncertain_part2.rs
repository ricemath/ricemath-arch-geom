//! Uncertain forms of `resultant_slope`, `ramp_layout`, `shadow_angles` and `overhang_shade`.

use ricemath_arch_geom::ramp::{ramp_layout_u, resultant_slope, resultant_slope_u};
use ricemath_arch_geom::shade::{overhang_shade_u, shadow_angles_u};
use ricemath_arch_geom::uncertain::{
    Measured, Unavailable, Uncertain, UncertainError, WarningKind,
};
use ricemath_arch_geom::{overhang_shade, ramp_layout, shadow_angles};

type R = Result<(), UncertainError>;

fn ok<T>(f: Result<Uncertain<T>, Unavailable>) -> Result<Uncertain<T>, UncertainError> {
    f.map_err(UncertainError::Unavailable)
}

fn m(v: f64, u: f64) -> Result<Measured<f64>, UncertainError> {
    Ok(Measured::new(v, u)?)
}

#[test]
fn resultant_slope_bits_gradient_and_origin() -> R {
    // Given exact and uncertain inputs, when run, then the value bits equal the plain result.
    let plain = resultant_slope(0.03_f64, 0.04)?;
    let r = resultant_slope_u(m(0.03, 0.001)?, m(0.04, 0.002)?)?;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    let expect = ((0.6_f64 * 0.001).powi(2) + (0.8_f64 * 0.002).powi(2)).sqrt();
    assert!((r.std_dev - expect).abs() < 1e-12);
    // Given the origin, exact gives std_dev 0 and uncertain is unavailable.
    assert_eq!(resultant_slope_u(m(0.0, 0.0)?, m(0.0, 0.0)?)?.std_dev, 0.0);
    assert!(matches!(
        resultant_slope_u(m(0.0, 0.01)?, m(0.0, 0.0)?),
        Err(UncertainError::Unavailable(_))
    ));
    Ok(())
}

#[test]
fn ramp_layout_jump_makes_count_outputs_unavailable() -> R {
    let plain = ramp_layout(1.0_f64, 0.0833, 0.75, 1.5)?;
    let r = ramp_layout_u(m(1.0, 0.0)?, m(0.0833, 0.001)?, m(0.75, 0.0)?, m(1.5, 0.0)?)?;
    assert_eq!(ok(r.run_rise)?.value.to_bits(), plain.run_rise.to_bits());
    assert_eq!(r.runs, plain.runs);
    // Given total_rise 1.5 / 0.75 = 2 exactly with std_dev 0.01, the count jumps.
    let j = ramp_layout_u(
        m(1.5, 0.01)?,
        m(0.0833, 0.001)?,
        m(0.75, 0.0)?,
        m(1.5, 0.0)?,
    )?;
    assert!(
        j.run_rise.is_err()
            && j.total_length.is_err()
            && j.run_length.is_err()
            && j.slope_length.is_err()
    );
    assert!(j.angle.is_ok());
    Ok(())
}

#[test]
fn shadow_angles_wrap_is_a_jump_for_horizontal_only() -> R {
    let plain = shadow_angles(0.5_f64, 0.1, 0.0)?;
    let r = shadow_angles_u(m(0.5, 0.01)?, m(0.1, 0.01)?, m(0.0, 0.0)?)?;
    assert_eq!(
        ok(r.horizontal)?.value.to_bits(),
        plain.horizontal.to_bits()
    );
    assert_eq!(ok(r.vertical)?.value.to_bits(), plain.vertical.to_bits());
    // Given azimuth - wall_azimuth within 2 std_dev of pi, only horizontal is unavailable.
    let j = shadow_angles_u(m(0.5, 0.01)?, m(3.13, 0.01)?, m(0.0, 0.0)?)?;
    assert!(j.horizontal.is_err());
    assert!(j.vertical.is_ok());
    Ok(())
}

#[test]
fn overhang_shade_corner_warns_and_keeps_slope() -> R {
    let plain = overhang_shade(0.5_f64, 0.1, 1.0, 0.8)?;
    let r = overhang_shade_u(m(0.5, 0.01)?, m(0.1, 0.0)?, m(1.0, 0.0)?, m(0.8, 0.0)?)?;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(r.std_dev > 0.0 && r.warning.is_none());
    // Given a nominal value just inside the clamp at 0, the result warns and keeps the slope.
    let c = overhang_shade_u(m(0.0975, 0.01)?, m(0.1, 0.0)?, m(1.0, 0.0)?, m(0.8, 0.0)?)?;
    assert_eq!(c.warning.map(|w| w.kind), Some(WarningKind::NearLimit));
    assert!(c.std_dev > 0.0);
    // Far inside the clamp the result is exactly 0 with std_dev 0.
    let z = overhang_shade_u(m(0.01, 0.001)?, m(0.5, 0.0)?, m(1.0, 0.0)?, m(0.8, 0.0)?)?;
    assert_eq!((z.value, z.std_dev), (0.0, 0.0));
    Ok(())
}

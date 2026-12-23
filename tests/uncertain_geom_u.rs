//! Bits, exact inputs, `near_limit` and no-slope cases of the `_u` forms of part 2.

use ricemath_arch_geom::shade::{fin_shade_u, overhang_projection_u};
use ricemath_arch_geom::uncertain::{Measured, UncertainError};
use ricemath_arch_geom::volume::{
    average_end_area_volume_u, cone_frustum_volume_u, frustum_volume_u, prismoidal_volume_u,
    spherical_cap_volume_u,
};
use ricemath_arch_geom::{
    average_end_area_volume, cone_frustum_volume, fin_shade, frustum_volume, overhang_projection,
    prismoidal_volume, spherical_cap_volume,
};

fn m(v: f64) -> Measured<f64> {
    Measured::new(v, 0.01).unwrap()
}
fn e(v: f64) -> Measured<f64> {
    Measured::exact(v)
}

#[test]
fn values_have_the_bits_of_the_plain_call_and_exact_gives_zero() {
    let u = prismoidal_volume_u(m(4.0), m(5.0), m(6.0), m(3.0)).unwrap();
    assert_eq!(
        u.value.to_bits(),
        prismoidal_volume::<f64>(4.0, 5.0, 6.0, 3.0)
            .unwrap()
            .to_bits()
    );
    assert!(u.std_dev > 0.0);
    let u = average_end_area_volume_u(e(4.0), e(6.0), e(3.0)).unwrap();
    assert_eq!(
        u.value.to_bits(),
        average_end_area_volume::<f64>(4.0, 6.0, 3.0)
            .unwrap()
            .to_bits()
    );
    assert_eq!(u.std_dev, 0.0);
    let u = frustum_volume_u(m(4.0), m(9.0), m(3.0)).unwrap();
    assert_eq!(
        u.value.to_bits(),
        frustum_volume::<f64>(4.0, 9.0, 3.0).unwrap().to_bits()
    );
    let u = cone_frustum_volume_u(e(1.0), e(2.0), e(3.0)).unwrap();
    assert_eq!(
        u.value.to_bits(),
        cone_frustum_volume::<f64>(1.0, 2.0, 3.0).unwrap().to_bits()
    );
    assert_eq!(u.std_dev, 0.0);
    let u = spherical_cap_volume_u(m(2.0), m(1.5)).unwrap();
    assert_eq!(
        u.value.to_bits(),
        spherical_cap_volume::<f64>(2.0, 1.5).unwrap().to_bits()
    );
    let u = overhang_projection_u(m(0.1), m(1.0), m(0.8), m(0.5)).unwrap();
    assert_eq!(
        u.value.to_bits(),
        overhang_projection::<f64>(0.1, 1.0, 0.8, 0.5)
            .unwrap()
            .to_bits()
    );
    let u = fin_shade_u(m(0.5), m(0.1), m(1.0), m(0.8)).unwrap();
    assert_eq!(
        u.value.to_bits(),
        fin_shade::<f64>(0.5, 0.1, 1.0, 0.8).unwrap().to_bits()
    );
}

#[test]
fn near_limit_names_the_input() {
    let u =
        prismoidal_volume_u(Measured::new(0.01, 0.01).unwrap(), m(5.0), m(6.0), m(3.0)).unwrap();
    assert_eq!(u.warning.unwrap().input, "a1");
    let u = spherical_cap_volume_u(m(2.0), Measured::new(3.99, 0.01).unwrap()).unwrap();
    assert_eq!(u.warning.unwrap().input, "height");
    assert!(
        spherical_cap_volume_u(m(2.0), m(1.5))
            .unwrap()
            .warning
            .is_none()
    );
}

#[test]
fn frustum_square_root_at_zero_is_unavailable_only_for_an_uncertain_input() {
    let r = frustum_volume_u(m(0.0), m(9.0), m(3.0));
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    let r = frustum_volume_u(e(0.0), m(9.0), m(3.0)).unwrap();
    assert!(r.std_dev.is_finite() && r.std_dev > 0.0);
    let r = frustum_volume_u(m(0.001), m(9.0), m(3.0)).unwrap();
    assert!(r.warning.is_some());
}

#[test]
fn fin_shade_zero_angle_has_no_single_slope() {
    let r = fin_shade_u(m(0.5), e(0.0), m(1.0), m(0.0));
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    assert!(fin_shade_u(m(0.5), e(0.0), m(1.0), e(0.0)).is_ok());
}

#[test]
fn bad_std_dev_is_an_error() {
    assert!(Measured::new(1.0, -1.0).is_err());
    assert!(Measured::new(1.0, f64::NAN).is_err());
}

#[test]
fn winder_tread_bits_and_exact_zero() {
    use ricemath_arch_geom::stair_winder::{winder_tread, winder_tread_u};
    let want = winder_tread::<f64>(1.0, 0.1, 0.9, 0.5).unwrap();
    let u = winder_tread_u(m(1.0), m(0.1), m(0.9), m(0.5)).unwrap();
    assert_eq!(u.area.unwrap().value.to_bits(), want.area.to_bits());
    assert_eq!(
        u.wide_width.unwrap().value.to_bits(),
        want.wide_width.to_bits()
    );
    let z = winder_tread_u(e(1.0), e(0.1), e(0.9), e(0.5)).unwrap();
    assert_eq!(z.narrow_width.unwrap().std_dev, 0.0);
    let n = winder_tread_u(m(1.0), m(0.1), m(0.9), Measured::new(0.89, 0.01).unwrap()).unwrap();
    assert_eq!(n.area.unwrap().warning.unwrap().input, "walkline_distance");
}

#[test]
fn headroom_forms_bits_exact_and_limits() {
    use ricemath_arch_geom::stair_headroom::{
        flight_clear_height, flight_clear_height_u, headroom_opening_start,
        headroom_opening_start_u, winder_clear_height, winder_clear_height_u,
    };
    let f = flight_clear_height::<f64>(2.8, 3.6, 1.0, 2.1).unwrap();
    let u = flight_clear_height_u(m(2.8), m(3.6), m(1.0), m(2.1)).unwrap();
    assert_eq!(u.normal.unwrap().value.to_bits(), f.normal.to_bits());
    assert!(u.vertical.unwrap().std_dev > 0.0);
    let z = flight_clear_height_u(e(2.8), e(3.6), e(1.0), e(2.1)).unwrap();
    assert_eq!(z.vertical.unwrap().std_dev, 0.0);
    let w = winder_clear_height::<f64>(1.5, 0.5, 0.5, 2.1).unwrap();
    let u = winder_clear_height_u(m(1.5), m(0.5), m(0.5), m(2.1)).unwrap();
    assert_eq!(u.value.to_bits(), w.to_bits());
    let near = winder_clear_height_u(m(1.5), m(0.5), Measured::new(1.49, 0.01).unwrap(), m(2.1));
    assert_eq!(near.unwrap().warning.unwrap().input, "opening_angle");
    let h = headroom_opening_start::<f64>(2.8, 3.6, 2.5, 2.0).unwrap();
    let u = headroom_opening_start_u(m(2.8), m(3.6), m(2.5), m(2.0)).unwrap();
    assert_eq!(u.value.to_bits(), h.to_bits());
    assert!(u.std_dev > 0.0);
}

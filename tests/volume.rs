//! Tests of the volume takeoffs: the replay of every fixture row with the routes O and X,
//! and route P properties.

mod common;

use common::Case;
use ricemath_arch_geom::volume::{
    average_end_area_volume, cone_frustum_volume, frustum_volume, prismoidal_volume,
    spherical_cap_volume,
};
use ricemath_arch_geom::{Error, Float};

/// One `prismoidal_volume` row: `args` = `a1,am,a2,length`.
fn prismoidal<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![prismoidal_volume(
        c.arg(0),
        c.arg(1),
        c.arg(2),
        c.arg(3),
    )?])
}

/// One `average_end_area_volume` row: `args` = `a1,a2,length`.
fn average_end<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![average_end_area_volume(c.arg(0), c.arg(1), c.arg(2))?])
}

/// One `frustum_volume` row: `args` = `a1,a2,height`.
fn frustum<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![frustum_volume(c.arg(0), c.arg(1), c.arg(2))?])
}

/// One `cone_frustum_volume` row: `args` = `r1,r2,height`.
fn cone<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![cone_frustum_volume(c.arg(0), c.arg(1), c.arg(2))?])
}

/// One `spherical_cap_volume` row: `args` = `radius,height`.
fn cap<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![spherical_cap_volume(c.arg(0), c.arg(1))?])
}

#[test]
fn volume_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("prismoidal_volume", "-", prismoidal);
    let b = common::replay::<f32, _>("prismoidal_volume", "-", prismoidal);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (10, 4, 10, 5));
    let a = common::replay::<f64, _>("average_end_area_volume", "-", average_end);
    let b = common::replay::<f32, _>("average_end_area_volume", "-", average_end);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (8, 3, 8, 4));
    let a = common::replay::<f64, _>("frustum_volume", "-", frustum);
    let b = common::replay::<f32, _>("frustum_volume", "-", frustum);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (9, 3, 9, 4));
    let a = common::replay::<f64, _>("cone_frustum_volume", "-", cone);
    let b = common::replay::<f32, _>("cone_frustum_volume", "-", cone);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (9, 3, 9, 4));
    let a = common::replay::<f64, _>("spherical_cap_volume", "-", cap);
    let b = common::replay::<f32, _>("spherical_cap_volume", "-", cap);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (11, 4, 11, 5));
}

/// Equal end areas `a` are a prism of volume `a * length`, within `8 * f64::EPSILON`.
#[test]
fn equal_areas_are_a_prism() {
    let tol = 8.0 * f64::EPSILON;
    for (a, length) in [
        (4.0_f64, 3.0_f64),
        (1.7, 2.3),
        (0.0, 5.0),
        (0.1, 0.2),
        (25.5, 100.0),
    ] {
        let want = a * length;
        let p = prismoidal_volume(a, a, a, length).unwrap();
        assert!((p - want).abs() <= tol, "prismoidal {a} {length}: {p}");
        let e = average_end_area_volume(a, a, length).unwrap();
        assert!((e - want).abs() <= tol, "average {a} {length}: {e}");
        let f = frustum_volume(a, a, length).unwrap();
        assert!((f - want).abs() <= tol, "frustum {a} {length}: {f}");
    }
    // Equal radii are a cylinder: volume `pi * r * r * height`.
    for (r, h) in [(2.0_f64, 3.0_f64), (0.3, 3.0), (1.0, 1.0), (0.0, 4.0)] {
        let v = cone_frustum_volume(r, r, h).unwrap();
        let want = core::f64::consts::PI * r * r * h;
        assert!((v - want).abs() <= tol, "cone {r} {h}: {v}");
    }
}

/// `frustum_volume(a, 0, h)` is the pyramid `a * h / 3`.
#[test]
fn zero_end_area_is_a_pyramid() {
    let tol = 8.0 * f64::EPSILON;
    for (a, h) in [(9.0_f64, 6.0_f64), (1.7, 2.3), (0.0, 4.0), (2.0, 3.0)] {
        let v = frustum_volume(a, 0.0, h).unwrap();
        let want = a * h / 3.0;
        assert!((v - want).abs() <= tol, "pyramid {a} {h}: {v}");
    }
}

/// A hemisphere is half a sphere, within `8 * f64::EPSILON`. A cap of height 0 has volume 0.
#[test]
fn hemisphere_is_half_the_sphere() {
    let tol = 8.0 * f64::EPSILON;
    for r in [1.0_f64, 5.0, 0.5, 12.5, 7.0] {
        let hemi = spherical_cap_volume(r, r).unwrap();
        let sphere = spherical_cap_volume(r, 2.0 * r).unwrap();
        assert!(
            (hemi - sphere * 0.5).abs() <= tol,
            "{r}: {hemi} vs {}",
            sphere * 0.5
        );
    }
    let z = spherical_cap_volume(12.5_f64, 0.0).unwrap();
    assert!((z - 0.0).abs() <= tol);
}

#[test]
fn input_errors() {
    assert!(matches!(
        prismoidal_volume(-1.0_f64, 1.0, 1.0, 1.0),
        Err(Error::InvalidInput { name: "a1", .. })
    ));
    assert!(matches!(
        average_end_area_volume(-1.0_f64, 1.0, 1.0),
        Err(Error::InvalidInput { name: "a1", .. })
    ));
    assert!(matches!(
        frustum_volume(-1.0_f64, 1.0, 1.0),
        Err(Error::InvalidInput { name: "a1", .. })
    ));
    assert!(matches!(
        spherical_cap_volume(1.0_f64, 2.5),
        Err(Error::InvalidInput {
            name: "height",
            reason: "must be in [0, 2 radius]",
        })
    ));
    assert!(matches!(
        prismoidal_volume(1.0_f64, 1.0, 1.0, 0.0),
        Err(Error::InvalidInput { name: "length", .. })
    ));
    assert!(matches!(
        average_end_area_volume(1.0_f64, 1.0, 0.0),
        Err(Error::InvalidInput { name: "length", .. })
    ));
    assert_eq!(
        prismoidal_volume(1e30_f32, 1e30, 1e30, 1e10),
        Err(Error::NotFinite)
    );
}

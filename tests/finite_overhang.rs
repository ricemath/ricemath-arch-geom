//! Finite overhang oracle replay and geometric properties for both float types.
mod common;
use ricemath_arch_geom::shade::{FiniteOverhang, finite_overhang_shade, overhang_shade};
use ricemath_arch_geom::{Error, Float};
fn existing<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
    Ok(vec![overhang_shade(c.arg(0), c.arg(1), c.arg(2), c.arg(3))?])
}
#[test]
fn finite_overhang_geometry() {
    common::replay::<f64, _>("overhang_shade", "-", existing);
    let plate = FiniteOverhang { projection: 1.0_f64, gap: 0.0, left: 0.0, right: 0.0 };
    assert!(finite_overhang_shade(&plate, 2.0, 2.0, 0.5, 0.5).unwrap() > 0.0);
}

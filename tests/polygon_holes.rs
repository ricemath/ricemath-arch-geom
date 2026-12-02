//! Polygon holes: generated routes O and X, existing replay, and route P properties.
mod common;

use common::Case;
use ricemath_arch_geom::polygon::{polygon_props, polygon_with_holes_props};
use ricemath_arch_geom::{Error, Float};

fn props<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let vertices: Vec<_> = (0..c.arg_count() / 2)
        .map(|i| [c.arg(2 * i), c.arg(2 * i + 1)])
        .collect();
    let p = polygon_props(&vertices)?;
    Ok(vec![p.area, p.signed_area, p.perimeter, p.cx, p.cy])
}

#[test]
fn no_holes_matches_polygon_props() {
    let ring = [[0.0_f64, 0.0], [8.0, 0.0], [8.0, 8.0], [0.0, 8.0]];
    assert_eq!(polygon_with_holes_props(&ring, &[]), polygon_props(&ring));
    let stats = common::replay::<f64, _>("polygon_props", "-", props);
    assert_eq!((stats.rows, stats.error_rows), (75, 5));
}

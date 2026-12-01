//! Tests of the polygon takeoffs: replay of every fixture row (routes O and X) and route P
//! properties (shift, reverse, scale, a flat plane, and the input errors).

mod common;

use common::Case;
use ricemath_arch_geom::polygon::{PolygonProps, polygon_props, polygon_volume_under_plane};
use ricemath_arch_geom::{Error, Float};

/// Vertices from argument pairs. A last odd argument is not a vertex.
fn vertices_of<T: Float>(c: &Case, start: usize) -> Vec<[T; 2]> {
    let mut vertices = Vec::new();
    let mut i = start;
    while i + 1 < c.arg_count() {
        vertices.push([c.arg(i), c.arg(i + 1)]);
        i += 2;
    }
    vertices
}

/// One `polygon_props` row: `args` = `x0,y0,x1,y1,...`.
fn props<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let p: PolygonProps<T> = polygon_props(&vertices_of(c, 0))?;
    Ok(vec![p.area, p.signed_area, p.perimeter, p.cx, p.cy])
}

/// One `polygon_volume_under_plane` row: `args` = `z0,gx,gy,x0,y0,...`.
fn volume<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let v = polygon_volume_under_plane(&vertices_of(c, 3), c.arg(0), c.arg(1), c.arg(2))?;
    Ok(vec![v])
}

#[test]
fn polygon_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("polygon_props", "-", props);
    let b = common::replay::<f32, _>("polygon_props", "-", props);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (75, 5, 67, 7));
    let a = common::replay::<f64, _>("polygon_volume_under_plane", "-", volume);
    let b = common::replay::<f32, _>("polygon_volume_under_plane", "-", volume);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (12, 5, 12, 5));
}

/// An L outline in the first quadrant, counterclockwise.
fn ell() -> [[f64; 2]; 6] {
    [
        [0.0, 0.0],
        [6.0, 0.0],
        [6.0, 2.0],
        [2.0, 2.0],
        [2.0, 5.0],
        [0.0, 5.0],
    ]
}

/// `|got - want| <= 16 * eps * size`, with `size` the larger magnitude.
fn close_to(got: f64, want: f64) {
    let size = got.abs().max(want.abs());
    assert!(
        (got - want).abs() <= 16.0 * f64::EPSILON * size,
        "got {got:e} want {want:e}"
    );
}

fn invalid_parts<T: core::fmt::Debug>(result: Result<T, Error>) -> (&'static str, &'static str) {
    match result {
        Err(Error::InvalidInput { name, reason }) => (name, reason),
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

#[test]
fn shift_moves_the_centroid_only() {
    let dx = 1_000_003.0;
    let dy = -2_000_009.0;
    let base = ell();
    let moved = base.map(|[x, y]| [x + dx, y + dy]);
    let a = polygon_props(&base).unwrap();
    let b = polygon_props(&moved).unwrap();
    close_to(b.area, a.area);
    close_to(b.signed_area, a.signed_area);
    close_to(b.perimeter, a.perimeter);
    close_to(b.cx, a.cx + dx);
    close_to(b.cy, a.cy + dy);
}

#[test]
fn reversed_order_flips_only_the_signed_area() {
    let base = ell();
    let mut rev = base;
    rev.reverse();
    let a = polygon_props(&base).unwrap();
    let b = polygon_props(&rev).unwrap();
    assert!(a.signed_area > 0.0);
    close_to(b.signed_area, -a.signed_area);
    close_to(b.area, a.area);
    close_to(b.perimeter, a.perimeter);
    close_to(b.cx, a.cx);
    close_to(b.cy, a.cy);
    let z0 = 1.25;
    let gx = 0.25;
    let gy = -0.5;
    close_to(
        polygon_volume_under_plane(&base, z0, gx, gy).unwrap(),
        polygon_volume_under_plane(&rev, z0, gx, gy).unwrap(),
    );
}

#[test]
fn scale_by_three_multiplies_the_area_by_nine() {
    let base = ell();
    let scaled = base.map(|[x, y]| [x * 3.0, y * 3.0]);
    let a = polygon_props(&base).unwrap();
    let b = polygon_props(&scaled).unwrap();
    close_to(b.area, 9.0 * a.area);
    close_to(b.signed_area, 9.0 * a.signed_area);
    close_to(b.perimeter, 3.0 * a.perimeter);
    close_to(b.cx, 3.0 * a.cx);
    close_to(b.cy, 3.0 * a.cy);
    let unit = [[0.0_f32, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let p = polygon_props(&unit).unwrap();
    assert!((p.area - 1.0).abs() <= 16.0 * f32::EPSILON);
    assert!((p.perimeter - 4.0).abs() <= 16.0 * f32::EPSILON * 4.0);
}

#[test]
fn flat_plane_volume_is_area_times_height() {
    let base = ell();
    let a = polygon_props(&base).unwrap();
    let flat = polygon_volume_under_plane(&base, 2.5, 0.0, 0.0).unwrap();
    close_to(flat, a.area * 2.5);
    let below = polygon_volume_under_plane(&base, -2.0, 0.0, 0.0).unwrap();
    close_to(below, a.area * -2.0);
    let on_zero = polygon_volume_under_plane(&base, 0.0, 0.0, 0.0).unwrap();
    close_to(on_zero, 0.0);
    let z0 = 1.5;
    let gx = -0.125;
    let gy = 0.25;
    close_to(
        polygon_volume_under_plane(&base, z0, gx, gy).unwrap(),
        a.area * (z0 + gx * a.cx + gy * a.cy),
    );
    let mut closed = base.to_vec();
    closed.push(base[0]);
    let c = polygon_props(&closed).unwrap();
    close_to(c.area, a.area);
    close_to(c.signed_area, a.signed_area);
    close_to(c.perimeter, a.perimeter);
    close_to(c.cx, a.cx);
    close_to(c.cy, a.cy);
}

#[test]
fn bad_inputs_are_invalid() {
    let none: [[f64; 2]; 0] = [];
    assert_eq!(
        invalid_parts(polygon_props(&none)),
        ("vertices", "needs at least 3 vertices")
    );
    assert_eq!(
        invalid_parts(polygon_props(&[[0.0_f64, 0.0]])),
        ("vertices", "needs at least 3 vertices")
    );
    let two = [[0.0_f64, 0.0], [1.0, 1.0]];
    assert_eq!(
        invalid_parts(polygon_props(&two)),
        ("vertices", "needs at least 3 vertices")
    );
    let nan_point = [[0.0_f64, 0.0], [1.0, 0.0], [f64::NAN, 1.0]];
    assert_eq!(
        invalid_parts(polygon_props(&nan_point)),
        ("vertices", "must be finite")
    );
    let line = [[0.0_f64, 0.0], [1.0, 1.0], [2.0, 2.0]];
    assert_eq!(
        invalid_parts(polygon_props(&line)),
        ("vertices", "has zero area")
    );
    let square = [[0.0_f64, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    assert_eq!(
        invalid_parts(polygon_volume_under_plane(&square, f64::NAN, 0.0, 0.0)),
        ("z0", "must be finite")
    );
    assert_eq!(
        invalid_parts(polygon_volume_under_plane(&two, f64::NAN, 0.0, 0.0)),
        ("vertices", "needs at least 3 vertices")
    );
    assert_eq!(
        invalid_parts(polygon_volume_under_plane(&nan_point, 1.0, 0.0, 0.0)),
        ("vertices", "must be finite")
    );
    assert_eq!(
        invalid_parts(polygon_volume_under_plane(&line, 1.0, 0.0, 0.0)),
        ("vertices", "has zero area")
    );
    assert_eq!(
        invalid_parts(polygon_props(&[
            [0.0_f64, 0.0],
            [f64::INFINITY, 0.0],
            [0.0, 1.0]
        ])),
        ("vertices", "must be finite")
    );
    assert_eq!(
        invalid_parts(polygon_volume_under_plane(&square, 1.0, f64::INFINITY, 0.0)),
        ("gx", "must be finite")
    );
    assert_eq!(
        invalid_parts(polygon_volume_under_plane(&square, 1.0, 0.0, f64::NAN)),
        ("gy", "must be finite")
    );
    // 2^67 is exact in f32; the shoelace products overflow the type.
    let huge = 2.0_f32.powi(67);
    assert!(matches!(
        polygon_props(&[[0.0_f32, 0.0], [huge, 0.0], [huge, huge], [0.0, huge]]),
        Err(Error::NotFinite)
    ));
}

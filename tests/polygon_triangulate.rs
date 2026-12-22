//! Ear clipping: reference areas, orientation, invalid rings and buffer lengths.
mod common;
use common::Case;
use ricemath_arch_geom::{Error, Float, PolygonToolsError, polygon_props, polygon_triangulate};

fn props<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let v: Vec<_> = (0..c.arg_count() / 2)
        .map(|i| [c.arg(2 * i), c.arg(2 * i + 1)])
        .collect();
    let p = polygon_props(&v)?;
    Ok(vec![p.area, p.signed_area, p.perimeter, p.cx, p.cy])
}
#[test]
fn existing_polygon_replay() {
    assert!(common::replay::<f64, _>("polygon_props", "-", props).rows > 0);
}
#[test]
fn concave_area_and_orientation() {
    let mut v = [
        [0.0_f64, 0.0],
        [4.0, 0.0],
        [4.0, 1.0],
        [1.0, 1.0],
        [1.0, 4.0],
        [0.0, 4.0],
    ];
    for _ in 0..2 {
        let mut work = [0; 6];
        let mut out = [[0; 3]; 4];
        assert_eq!(polygon_triangulate(&v, &mut out, &mut work), Ok(4));
        let mut sum = 0.0;
        for [a, b, c] in out {
            let p = polygon_props(&[v[a], v[b], v[c]]).unwrap();
            assert_eq!(
                p.signed_area.signum(),
                polygon_props(&v).unwrap().signed_area.signum()
            );
            sum += p.area;
        }
        assert_eq!(sum, polygon_props(&v).unwrap().area);
        v.reverse();
    }
}
#[test]
fn invalid_rings_and_capacity() {
    let v = [[0.0_f32, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]];
    assert_eq!(
        polygon_triangulate(&v, &mut [], &mut [0; 4]),
        Err(PolygonToolsError::BufferTooSmall {
            name: "output",
            needed: 2
        })
    );
    assert_eq!(
        polygon_triangulate(&v, &mut [[0; 3]; 2], &mut []),
        Err(PolygonToolsError::BufferTooSmall {
            name: "scratch",
            needed: 4
        })
    );
    for bad in [
        vec![],
        vec![[0.0, 0.0]; 3],
        vec![[0.0, 0.0], [2.0, 2.0], [0.0, 2.0], [2.0, 0.0]],
        vec![[0.0, 0.0], [f32::NAN, 0.0], [0.0, 1.0]],
    ] {
        assert!(polygon_triangulate(&bad, &mut [[0; 3]; 8], &mut [0; 10]).is_err());
    }
}
#[path = "polygon_tools_support/mod.rs"]
mod reference;
#[test]
fn exact_reference_f32_and_f64() {
    let text = include_str!("data/polygon_tools/polygon_triangulate.tsv");
    reference::replay::<f32>(text);
    reference::replay::<f64>(text);
}
#[test]
fn collinear_touch_and_closing_duplicate_are_rejected() {
    for v in [
        vec![[0.0, 0.0], [1.0, 0.0], [2.0, 0.0], [0.0, 2.0]],
        vec![
            [0.0, 0.0],
            [4.0, 0.0],
            [2.0, 2.0],
            [4.0, 4.0],
            [0.0, 4.0],
            [2.0, 2.0],
        ],
        vec![[0.0, 0.0], [2.0, 0.0], [0.0, 2.0], [0.0, 0.0]],
    ] {
        assert!(polygon_triangulate(&v, &mut [[0; 3]; 8], &mut [0; 10]).is_err());
    }
    let v = [[0.0_f64, 0.0], [1e200, 0.0], [0.0, 1e200]];
    assert_eq!(
        polygon_triangulate(&v, &mut [[0; 3]; 1], &mut [0; 3]),
        Err(PolygonToolsError::Geometry(Error::NotFinite))
    );
}

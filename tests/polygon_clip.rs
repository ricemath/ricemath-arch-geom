//! Half-plane and convex clipping: area conservation, boundary rules and buffer errors.
mod common;
use common::Case;
use ricemath_arch_geom::{
    Error, Float, PolygonToolsError, polygon_clip_convex, polygon_clip_half_plane, polygon_props,
};
fn props<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let v: Vec<_> = (0..c.arg_count() / 2)
        .map(|i| [c.arg(2 * i), c.arg(2 * i + 1)])
        .collect();
    let p = polygon_props(&v)?;
    Ok(vec![p.area, p.signed_area, p.perimeter, p.cx, p.cy])
}
#[test]
fn existing_polygon_replay() {
    assert!(common::replay::<f32, _>("polygon_props", "-", props).rows > 0);
}
#[test]
fn cut_area_conservation_and_touch() {
    let v = [[0.0_f64, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]];
    let mut a = [[0.0; 2]; 10];
    let mut b = a;
    let na = polygon_clip_half_plane(&v, [2.0, -1.0], [2.0, 5.0], &mut a).unwrap();
    let nb = polygon_clip_half_plane(&v, [2.0, 5.0], [2.0, -1.0], &mut b).unwrap();
    assert_eq!(
        polygon_props(&a[..na]).unwrap().area + polygon_props(&b[..nb]).unwrap().area,
        polygon_props(&v).unwrap().area
    );
    assert_eq!(
        polygon_clip_half_plane(&v, [0.0, 0.0], [0.0, 1.0], &mut a),
        Ok(0)
    );
    assert_eq!(
        polygon_clip_half_plane(&v, [0.0, 1.0], [0.0, 0.0], &mut a),
        Ok(4)
    );
    let before = [[9.0; 2]; 1];
    let mut small = before;
    assert_eq!(
        polygon_clip_half_plane(&v, [2.0, -1.0], [2.0, 5.0], &mut small),
        Err(PolygonToolsError::BufferTooSmall {
            name: "output",
            needed: 4
        })
    );
    assert_eq!(small, before);
    for (p, q) in [
        ([0.0, 0.0], [0.0, 0.0]),
        ([f64::NAN, 0.0], [1.0, 1.0]),
        ([0.0, 0.0], [f64::INFINITY, 1.0]),
    ] {
        assert!(polygon_clip_half_plane(&v, p, q, &mut a).is_err());
    }
}
#[test]
fn convex_clip_orientations_and_invalid_clip() {
    let v = [[0.0_f32, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]];
    let mut clip = [[1.0, 1.0], [3.0, 1.0], [3.0, 3.0], [1.0, 3.0]];
    for _ in 0..2 {
        let mut out = [[0.0; 2]; 12];
        let n = polygon_clip_convex(
            &v,
            &clip,
            &mut out,
            &mut [[0.0; 2]; 12],
            &mut [[0.0; 2]; 12],
        )
        .unwrap();
        assert_eq!(
            polygon_props(&out[..n]).unwrap().area,
            polygon_props(&clip).unwrap().area
        );
        clip.reverse();
    }
    let bad = [[0.0, 0.0], [4.0, 0.0], [1.0, 1.0], [0.0, 4.0]];
    assert!(
        polygon_clip_convex(
            &v,
            &bad,
            &mut [[0.0; 2]; 12],
            &mut [[0.0; 2]; 12],
            &mut [[0.0; 2]; 12]
        )
        .is_err()
    );
    assert!(matches!(
        polygon_clip_convex(&v, &clip, &mut [[0.0; 2]; 12], &mut [], &mut [[0.0; 2]; 12]),
        Err(PolygonToolsError::BufferTooSmall {
            name: "scratch_a",
            ..
        })
    ));
}
#[path = "polygon_tools_support/mod.rs"]
mod reference;
#[test]
fn exact_reference_f32_and_f64() {
    for text in [
        include_str!("data/polygon_tools/polygon_clip_half_plane.tsv"),
        include_str!("data/polygon_tools/polygon_clip_convex.tsv"),
    ] {
        reference::replay::<f32>(text);
        reference::replay::<f64>(text);
    }
}
#[test]
fn disconnected_and_all_buffer_errors() {
    let u = [
        [0.0_f64, 0.0],
        [6.0, 0.0],
        [6.0, 6.0],
        [4.0, 6.0],
        [4.0, 2.0],
        [2.0, 2.0],
        [2.0, 6.0],
        [0.0, 6.0],
    ];
    assert_eq!(
        polygon_clip_half_plane(&u, [-1.0, 3.0], [7.0, 3.0], &mut [[0.0; 2]; 16]),
        Err(PolygonToolsError::Disconnected)
    );
    let square = [[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]];
    let mut output = [[9.0; 2]; 1];
    assert_eq!(
        polygon_clip_convex(
            &square,
            &square,
            &mut output,
            &mut [[0.0; 2]; 8],
            &mut [[0.0; 2]; 8]
        ),
        Err(PolygonToolsError::BufferTooSmall {
            name: "output",
            needed: 4
        })
    );
    assert_eq!(output, [[9.0; 2]; 1]);
    assert_eq!(
        polygon_clip_convex(&square, &square, &mut output, &mut [[0.0; 2]; 8], &mut []),
        Err(PolygonToolsError::BufferTooSmall {
            name: "scratch_b",
            needed: 4
        })
    );
    let mut invalid = square;
    invalid[1][0] = f64::INFINITY;
    assert!(
        polygon_clip_convex(
            &square,
            &invalid,
            &mut output,
            &mut [[0.0; 2]; 8],
            &mut [[0.0; 2]; 8]
        )
        .is_err()
    );
    assert!(polygon_clip_half_plane(&invalid, [0.0, 0.0], [1.0, 0.0], &mut output).is_err());
}

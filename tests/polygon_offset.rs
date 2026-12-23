//! Polygon offset: exact vertices, miter limit, vanishing, splitting, crossing and buffers.
use ricemath_arch_geom::{Error, Float, PolygonOffsetError, polygon_offset, polygon_props};

const DATA: &str = include_str!("data/polygon_tools/polygon_offset.tsv");

fn ring<T: Float>(flat: &[f64]) -> Vec<[T; 2]> {
    flat.chunks_exact(2)
        .map(|p| [T::from_f64(p[0]), T::from_f64(p[1])])
        .collect()
}

fn replay<T: Float>() -> usize {
    let mut checked = 0;
    for line in DATA.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let (points, params) = f[3].split_once(';').unwrap();
        let flat: Vec<f64> = points.split(',').map(|x| x.parse().unwrap()).collect();
        let par: Vec<f64> = params.split(',').map(|x| x.parse().unwrap()).collect();
        let mut out = vec![[T::ZERO; 2]; 2 * flat.len()];
        let n = polygon_offset(
            &ring::<T>(&flat),
            T::from_f64(par[0]),
            T::from_f64(par[1]),
            &mut out,
        )
        .unwrap();
        let mut values = vec![T::from_f64(f64::from(u32::try_from(n).unwrap()))];
        values.extend(out[..n].iter().flatten());
        let got = values[f[4].parse::<usize>().unwrap()].to_f64();
        let oracle: f64 = f[6].parse().unwrap();
        let coarse: f64 = f[9].parse().unwrap();
        let bound =
            f[8].parse::<f64>().unwrap() * T::EPSILON.to_f64() * f[7].parse::<f64>().unwrap();
        assert!((got - oracle).abs() <= bound, "{line}: O got {got}");
        assert!(
            (got - coarse).abs() <= bound + (oracle - coarse).abs(),
            "{line}: X got {got}"
        );
        checked += 1;
    }
    checked
}

#[test]
fn oracle_rows_replay_in_both_types() {
    assert!(replay::<f64>() > 80);
    assert!(replay::<f32>() > 80);
}

const SQUARE: [[f64; 2]; 4] = [[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]];
const ELL: [[f64; 2]; 6] = [
    [0.0, 0.0],
    [4.0, 0.0],
    [4.0, 1.0],
    [1.0, 1.0],
    [1.0, 4.0],
    [0.0, 4.0],
];

#[test]
fn square_and_ell_exact_vertices() {
    let mut out = [[0.0; 2]; 12];
    assert_eq!(polygon_offset(&SQUARE, 1.0, 2.0, &mut out), Ok(4));
    assert_eq!(
        out[..4],
        [[-1.0, -1.0], [5.0, -1.0], [5.0, 5.0], [-1.0, 5.0]]
    );
    assert_eq!(polygon_offset(&SQUARE, -1.0, 2.0, &mut out), Ok(4));
    assert_eq!(out[..4], [[1.0, 1.0], [3.0, 1.0], [3.0, 3.0], [1.0, 3.0]]);
    assert_eq!(polygon_offset(&ELL, 0.5, 2.0, &mut out), Ok(6));
    assert_eq!(
        out[..6],
        [
            [-0.5, -0.5],
            [4.5, -0.5],
            [4.5, 1.5],
            [1.5, 1.5],
            [1.5, 4.5],
            [-0.5, 4.5]
        ]
    );
    assert_eq!(polygon_offset(&ELL, -0.25, 2.0, &mut out), Ok(6));
    assert_eq!(
        out[..6],
        [
            [0.25, 0.25],
            [3.75, 0.25],
            [3.75, 0.75],
            [0.75, 0.75],
            [0.75, 3.75],
            [0.25, 3.75]
        ]
    );
    assert_eq!(polygon_offset(&SQUARE, 0.0, 1.0, &mut out), Ok(4));
    assert_eq!(out[..4], SQUARE);
}

#[test]
fn area_and_orientation_follow_the_offset() {
    let mut out = [[0.0; 2]; 12];
    let mut flipped = ELL;
    flipped.reverse();
    let n = polygon_offset(&flipped, 0.5, 2.0, &mut out).unwrap();
    let p = polygon_props(&out[..n]).unwrap();
    assert!(p.signed_area < 0.0);
    let n = polygon_offset(&ELL, 0.5, 2.0, &mut out).unwrap();
    assert_eq!(polygon_props(&out[..n]).unwrap().area, p.area);
}

#[test]
fn sharp_corner_beyond_limit_is_cut() {
    // The corner at (4,0) has mitre ratio sqrt(10) = 3.16; (0,3) has sqrt(5); (0,0) sqrt(2).
    let tri = [[0.0, 0.0], [4.0, 0.0], [0.0, 3.0]];
    let mut out = [[0.0; 2]; 6];
    assert_eq!(polygon_offset(&tri, 1.0, 3.0, &mut out), Ok(4));
    assert_eq!(out[1], [4.0, -1.0]);
    assert_eq!(polygon_offset(&tri, 1.0, 3.17, &mut out), Ok(3));
    assert_eq!(polygon_offset(&tri, 1.0, 1.0, &mut out), Ok(6));
    // A limit of exactly the ratio keeps the mitre; the L reflex corner inward has ratio sqrt(2).
    assert_eq!(polygon_offset(&ELL, -0.25, 1.0, &mut [[0.0; 2]; 12]), Ok(7));
    assert_eq!(polygon_offset(&ELL, -0.25, 2.0, &mut [[0.0; 2]; 12]), Ok(6));
    // Inward at convex corners the lines cross, so the limit does not apply.
    assert_eq!(
        polygon_offset(&SQUARE, -1.0, 1.0, &mut [[0.0; 2]; 8]),
        Ok(4)
    );
}

#[test]
fn vanishing_cases() {
    let mut out = [[0.0; 2]; 8];
    let rect = [[0.0, 0.0], [4.0, 0.0], [4.0, 2.0], [0.0, 2.0]];
    for d in [-1.0, -1.5, -2.0, -10.0] {
        assert_eq!(
            polygon_offset(&rect, d, 2.0, &mut out),
            Err(PolygonOffsetError::Vanished),
            "{d}"
        );
        assert_eq!(
            polygon_offset(&SQUARE, d * 2.0, 2.0, &mut out),
            Err(PolygonOffsetError::Vanished)
        );
    }
}

#[test]
fn splitting_and_self_crossing_cases() {
    // Two 4 by 4 squares joined by a neck 1 wide: inward by 0.75 the neck walls cross: a split.
    let dumbbell = [
        [0.0, 0.0],
        [4.0, 0.0],
        [4.0, 1.5],
        [8.0, 1.5],
        [8.0, 0.0],
        [12.0, 0.0],
        [12.0, 4.0],
        [8.0, 4.0],
        [8.0, 2.5],
        [4.0, 2.5],
        [4.0, 4.0],
        [0.0, 4.0],
    ];
    let mut out = [[0.0; 2]; 24];
    assert!(polygon_offset(&dumbbell, -0.25, 2.0, &mut out).is_ok());
    assert_eq!(
        polygon_offset(&dumbbell, -0.75, 2.0, &mut out),
        Err(PolygonOffsetError::SelfIntersecting)
    );
    // Neck exactly 2 d wide: the walls touch.
    assert_eq!(
        polygon_offset(&dumbbell, -0.5, 2.0, &mut out),
        Err(PolygonOffsetError::SelfIntersecting)
    );
    // Outward the jaws of a C shape (opening 1 wide) meet: the offset ring crosses itself.
    let jaws = [
        [0.0, 0.0],
        [6.0, 0.0],
        [6.0, 6.0],
        [0.0, 6.0],
        [0.0, 3.5],
        [1.0, 3.5],
        [1.0, 5.0],
        [5.0, 5.0],
        [5.0, 1.0],
        [1.0, 1.0],
        [1.0, 2.5],
        [0.0, 2.5],
    ];
    assert!(polygon_offset(&jaws, 0.25, 2.0, &mut out).is_ok());
    assert_eq!(
        polygon_offset(&jaws, 0.75, 2.0, &mut out),
        Err(PolygonOffsetError::SelfIntersecting)
    );
    // A notch 1 wide closes outward: its bottom edge reverses, so it is reported as vanished.
    let notch = [
        [0.0, 0.0],
        [3.0, 0.0],
        [3.0, 4.0],
        [2.0, 4.0],
        [2.0, 1.0],
        [1.0, 1.0],
        [1.0, 4.0],
        [0.0, 4.0],
    ];
    assert!(polygon_offset(&notch, 0.25, 2.0, &mut out).is_ok());
    assert_eq!(
        polygon_offset(&notch, 0.75, 2.0, &mut out),
        Err(PolygonOffsetError::Vanished)
    );
}

#[test]
fn input_and_buffer_errors() {
    let mut out = [[0.0; 2]; 12];
    let before = [[9.0; 2]; 3];
    let mut small = before;
    assert_eq!(
        polygon_offset(&ELL, 0.5, 2.0, &mut small),
        Err(PolygonOffsetError::BufferTooSmall { needed: 6 })
    );
    assert_eq!(small, before);
    let tri = [[0.0, 0.0], [4.0, 0.0], [0.0, 3.0]];
    assert_eq!(
        polygon_offset(&tri, 1.0, 1.0, &mut [[0.0; 2]; 4]),
        Err(PolygonOffsetError::BufferTooSmall { needed: 6 })
    );
    for (d, l) in [
        (f64::NAN, 2.0),
        (1.0, f64::INFINITY),
        (1.0, 0.5),
        (f64::INFINITY, 2.0),
    ] {
        assert!(matches!(
            polygon_offset(&SQUARE, d, l, &mut out),
            Err(PolygonOffsetError::Geometry(Error::InvalidInput { .. }))
        ));
    }
    assert!(polygon_offset(&SQUARE[..2], 1.0, 2.0, &mut out).is_err());
    let crossing = [[0.0, 0.0], [2.0, 2.0], [2.0, 0.0], [0.0, 2.0]];
    assert!(matches!(
        polygon_offset(&crossing, 0.1, 2.0, &mut out),
        Err(PolygonOffsetError::Geometry(_))
    ));
    assert_eq!(
        polygon_offset(&SQUARE, 1.0e308, 2.0, &mut out),
        Err(PolygonOffsetError::Geometry(Error::NotFinite))
    );
    assert_eq!(
        PolygonOffsetError::Vanished.to_string(),
        "the offset polygon vanished"
    );
}

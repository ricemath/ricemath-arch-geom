//! Tests of `grid_volume` and `truncated_prism_volume`: the replay of every row of
//! `tests/data/grid_volume.tsv` and `_f32.tsv` (routes O and X), and route P properties.

mod common;

use ricemath_arch_geom::volume::{average_end_area_volume, grid_volume, truncated_prism_volume};
use ricemath_arch_geom::{Error, Float};

const F64_ROWS: &str = include_str!("data/grid_volume.tsv");
const F32_ROWS: &str = include_str!("data/grid_volume_f32.tsv");

/// One row of a data file: `args` are the comma list of the column `args`.
struct Row {
    function: String,
    label: String,
    args: Vec<f64>,
    error: String,
    o: f64,
    k: f64,
    scale: f64,
    x: Option<f64>,
}

/// Parses a data file (the columns of `tests/fixtures/cases.tsv`).
fn parse(text: &str) -> Vec<Row> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let head = lines.next().expect("column line");
    assert!(head.starts_with("function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx"));
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 10, "bad row {l:?}");
            let n = |s: &str| s.parse::<f64>().expect("number");
            Row {
                function: f[0].to_string(),
                label: f[2].to_string(),
                args: f[3].split(',').map(n).collect(),
                error: f[5].to_string(),
                o: n(f[6]),
                scale: n(f[7]),
                k: n(f[8]),
                x: (f[9] != "-").then(|| n(f[9])),
            }
        })
        .collect()
}

/// Runs the function of the row in the type; the vector is empty for no value.
fn run<T: Float>(r: &Row) -> Result<T, Error> {
    let a = |i: usize| T::from_f64(r.args.get(i).copied().unwrap_or(f64::NAN));
    if r.function == "grid_volume" {
        let h: Vec<T> = r.args.iter().skip(4).map(|v| T::from_f64(*v)).collect();
        let columns = r
            .args
            .first()
            .expect("columns")
            .to_string()
            .parse()
            .expect("integer columns");
        grid_volume(&h, columns, a(1), a(2), a(3))
    } else {
        truncated_prism_volume(
            &[[a(0), a(1)], [a(2), a(3)], [a(4), a(5)]],
            [a(6), a(7), a(8)],
        )
    }
}

/// Checks every row of a file in the type: error rows, route O and route X.
fn check<T: Float>(text: &str) -> (usize, usize) {
    let eps = T::EPSILON.to_f64();
    let (mut rows, mut errors) = (0, 0);
    for r in parse(text) {
        rows += 1;
        let got = run::<T>(&r);
        if r.error != "-" {
            errors += 1;
            let ok = match (&got, r.error.strip_prefix("InvalidInput:")) {
                (Err(Error::InvalidInput { name, .. }), Some(w)) => *name == w,
                (Err(Error::NotFinite), None) => r.error == "NotFinite",
                _ => false,
            };
            assert!(ok, "{}: wanted {}, got {got:?}", r.label, r.error);
            continue;
        }
        let y = got
            .unwrap_or_else(|e| panic!("{}: {e:?}", r.label))
            .to_f64();
        let bound = r.k * eps * r.scale;
        assert!(
            (y - r.o).abs() <= bound,
            "{}: route O {y:e} vs {:e}",
            r.label,
            r.o
        );
        if let Some(x) = r.x {
            assert!(
                (y - x).abs() <= bound + (x - r.o).abs(),
                "{}: route X",
                r.label
            );
        }
    }
    (rows, errors)
}

/// The rows of both files pass, with the stated counts; `common::replay` still runs for the
/// shared helper (one function of `tests/fixtures`).
#[test]
fn grid_rows_f64_and_f32() {
    assert_eq!(check::<f64>(F64_ROWS), (22, 8));
    assert_eq!(check::<f32>(F32_ROWS), (22, 8 + 2));
    let a = common::replay::<f64, _>("average_end_area_volume", "-", |c| {
        Ok(vec![average_end_area_volume(c.arg(0), c.arg(1), c.arg(2))?])
    });
    assert!(a.rows > 0);
}

/// Constant height `h` gives `(h - datum)` times the plan area.
#[test]
fn constant_height_is_a_slab() {
    let v = grid_volume(&[5.0_f64; 12], 4, 2.0, 0.5, 2.0).unwrap();
    assert!((v - 3.0 * (3.0 * 2.0 * 2.0 * 0.5)).abs() <= 8.0 * f64::EPSILON * v);
}

/// A plane is exact: the volume is the mean height over the datum times the area.
#[test]
fn plane_is_exact() {
    let (dx, dy) = (0.5_f64, 0.25_f64);
    let h: Vec<f64> = (0..4)
        .flat_map(|i| (0..5).map(move |j| 1.0 + 0.5 * f64::from(j) * 0.5 + 0.25 * f64::from(i)))
        .collect();
    let v = grid_volume(&h, 5, dx, dy, 0.0).unwrap();
    let mean = 1.0 + 0.5 * 0.5 * 2.0 + 0.25 * 1.5;
    let want = mean * (4.0 * dx) * (3.0 * dy);
    assert!(
        (v - want).abs() <= 16.0 * f64::EPSILON * want,
        "{v} vs {want}"
    );
}

/// A planar 2 x 2 grid equals the two prisms of its triangles.
#[test]
fn planar_cell_is_two_prisms() {
    let (dx, dy) = (2.0_f64, 3.0_f64);
    let h = [1.0_f64, 2.0, 4.0, 5.0];
    let v = grid_volume(&h, 2, dx, dy, 0.0).unwrap();
    let a =
        truncated_prism_volume(&[[0.0, 0.0], [dx, 0.0], [0.0, dy]], [h[0], h[1], h[2]]).unwrap();
    let b = truncated_prism_volume(&[[dx, 0.0], [dx, dy], [0.0, dy]], [h[1], h[3], h[2]]).unwrap();
    assert!(
        (v - (a + b)).abs() <= 16.0 * f64::EPSILON * v,
        "{v} vs {}",
        a + b
    );
}

/// Raising the datum by `d` lowers the volume by `d` times the plan area.
#[test]
fn datum_shift() {
    let h = [1.0_f64, 2.0, 3.5, 4.0, 2.5, 6.0];
    let (dx, dy, d) = (1.5_f64, 2.0_f64, 0.75_f64);
    let v0 = grid_volume(&h, 3, dx, dy, 0.0).unwrap();
    let v1 = grid_volume(&h, 3, dx, dy, d).unwrap();
    let area = 2.0 * dx * dy;
    assert!(
        (v0 - v1 - d * area).abs() <= 16.0 * f64::EPSILON * v0,
        "{v0} {v1}"
    );
}

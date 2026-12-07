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
fn replay<T: Float>(text: &str) {
    replay_outputs::<T>(text, |_, got, _| got);
}

fn replay_outputs<T: Float>(text: &str, output: impl Fn(usize, f64, f64) -> f64) {
    replay_routes::<T>(text, output, |_, got, _| got);
}

fn replay_routes<T: Float>(
    text: &str,
    output: impl Fn(usize, f64, f64) -> f64,
    x_output: impl Fn(usize, f64, f64) -> f64,
) {
    let mut rows = 0;
    let mut errors = 0;
    let mut xs = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let [_, _, _, args, index, error, oracle, scale, k, x] = fields.as_slice() else {
            panic!("bad row {line}");
        };
        let rings: Vec<Vec<[T; 2]>> = args
            .split(';')
            .map(|r| {
                let values: Vec<T> = r
                    .split(',')
                    .filter(|v| !v.is_empty())
                    .map(|v| T::from_f64(v.parse().unwrap()))
                    .collect();
                values
                    .chunks_exact(2)
                    .map(|v| {
                        let [a, b] = v else { panic!("bad vertex") };
                        [*a, *b]
                    })
                    .collect()
            })
            .collect();
        let (outer, holes) = rings.split_first().unwrap();
        let holes: Vec<_> = holes.iter().map(Vec::as_slice).collect();
        let result = polygon_with_holes_props(outer, &holes);
        if *error != "-" {
            errors += 1;
            match result {
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(*error, format!("InvalidInput:{name}"));
                }
                Err(Error::NotFinite) => assert_eq!(*error, "NotFinite"),
                other => panic!("{line}: unexpected {other:?}"),
            }
            continue;
        }
        rows += 1;
        let p = result.unwrap();
        let values = [p.area, p.signed_area, p.perimeter, p.cx, p.cy];
        let got = values
            .get(index.parse::<usize>().unwrap())
            .unwrap()
            .to_f64();
        let want: f64 = oracle.parse().unwrap();
        let bound = k.parse::<f64>().unwrap() * T::EPSILON.to_f64() * scale.parse::<f64>().unwrap();
        let got = output(index.parse().unwrap(), got, bound);
        assert!(within_bound(got, want, bound), "{line}: got {got}");
        if *x != "-" {
            xs += 1;
            let coarse: f64 = x.parse().unwrap();
            let x_bound = route_x_bound(bound, want, coarse);
            let got = x_output(index.parse().unwrap(), got, x_bound);
            assert!(within_bound(got, coarse, x_bound), "{line}: X got {got}");
        }
    }
    assert_eq!((rows, errors, xs), (25, 7, 25), "row inventory");
}
#[test]
fn generated_rows_f64_and_f32() {
    replay::<f64>(include_str!("data/polygon_holes.tsv"));
    replay::<f32>(include_str!("data/polygon_holes_f32.tsv"));
}
fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 16.0 * f64::EPSILON * b.abs().max(1.0));
}
#[test]
fn area_shift_order_and_orientation_properties() {
    let outer = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
    let h1 = [[1.0, 1.0], [3.0, 1.0], [1.0, 4.0]];
    let h2 = [[6.0, 6.0], [8.0, 6.0], [6.0, 9.0]];
    let a = polygon_with_holes_props(&outer, &[&h1, &h2]).unwrap();
    close(
        a.area,
        polygon_props(&outer).unwrap().area
            - polygon_props(&h1).unwrap().area
            - polygon_props(&h2).unwrap().area,
    );
    let b = polygon_with_holes_props(&outer, &[&h2, &h1]).unwrap();
    close(a.area, b.area);
    close(a.cx, b.cx);
    close(a.cy, b.cy);
    close(a.perimeter, b.perimeter);
    let shift = |[x, y]: [f64; 2]| [x + 3e9, y - 3e9];
    let b = polygon_with_holes_props(&outer.map(shift), &[&h1.map(shift), &h2.map(shift)]).unwrap();
    close(a.area, b.area);
    close(a.perimeter, b.perimeter);
    close(a.cx + 3e9, b.cx);
    close(a.cy - 3e9, b.cy);
    let flat = [[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]];
    assert!(matches!(
        polygon_with_holes_props(&flat, &[]),
        Err(Error::InvalidInput { name: "outer", .. })
    ));
    assert!(matches!(
        polygon_with_holes_props(&h1, &[&outer]),
        Err(Error::InvalidInput { name: "holes", .. })
    ));
}
// Route X includes only the row bound and the measured oracle discrepancy.
fn route_x_bound(bound: f64, oracle: f64, coarse: f64) -> f64 {
    bound + (coarse - oracle).abs()
}

fn within_bound(got: f64, want: f64, bound: f64) -> bool {
    (got - want).abs() <= bound
}

fn reject<T: Float>(text: &str) {
    let mut checked = [0; 5];
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        if f[5] != "-" {
            continue;
        }
        let index: usize = f[4].parse().unwrap();
        checked[index] += 1;
        let scale: f64 = f[7].parse().unwrap();
        let bound = f[8].parse::<f64>().unwrap() * T::EPSILON.to_f64() * scale;
        let oracle: f64 = f[6].parse().unwrap();
        let coarse: f64 = f[9].parse().unwrap();
        for (column, tolerance) in [(6, bound), (9, route_x_bound(bound, oracle, coarse))] {
            let want: f64 = f[column].parse().unwrap();
            let documented = if column == 9 {
                bound + (want - oracle).abs()
            } else {
                bound
            };
            let accepts = |got| within_bound(got, want, tolerance);
            assert!(
                !accepts(want + 2.0 * documented),
                "{line}: documented bound"
            );
            assert!(accepts(want), "{line}");
            assert!(accepts(want + 0.5 * tolerance), "{line}");
            assert!(!accepts(want + 2.0 * tolerance), "{line}");
            assert!(!accepts(want - 2.0 * tolerance), "{line}");
            assert!(!accepts(f64::NAN), "{line}");
            assert!(!accepts(f64::INFINITY), "{line}");
        }
    }
    assert_eq!(checked, [5; 5]);
}

#[test]
fn perturbed_outputs_leave_the_row_bound() {
    reject::<f64>(include_str!("data/polygon_holes.tsv"));
    reject::<f32>(include_str!("data/polygon_holes_f32.tsv"));
}

// Given generated polygons, when any returned field leaves its row bound, then
// the complete replay rejects it before its final row inventory assertion.
#[test]
fn perturbed_fields_fail_the_polygon_replay_assertion() {
    fn run<T: Float>(text: &str) {
        replay::<T>(text);
        for field in 0..5 {
            for direction in [-1.0, 1.0] {
                let failure = std::panic::catch_unwind(|| {
                    replay_outputs::<T>(text, |index, got, bound| {
                        if index == field {
                            got + direction * 4.0 * bound
                        } else {
                            got
                        }
                    });
                })
                .unwrap_err();
                let message = failure.downcast_ref::<String>().unwrap();
                assert!(message.contains(": got "), "{message}");
            }
        }
    }
    run::<f64>(include_str!("data/polygon_holes.tsv"));
    run::<f32>(include_str!("data/polygon_holes_f32.tsv"));
}

// Given unchanged inputs and oracles, when only the X output moves outside its
// documented row bound, then replay rejects every field in both precisions.
#[test]
fn perturbed_x_outputs_fail_the_polygon_replay_assertion() {
    fn run<T: Float>(text: &str) {
        replay::<T>(text);
        for field in 0..5 {
            for direction in [-1.0, 1.0] {
                let failure = std::panic::catch_unwind(|| {
                    replay_routes::<T>(
                        text,
                        |_, got, _| got,
                        |index, got, bound| {
                            if index == field {
                                got + direction * 4.0 * bound
                            } else {
                                got
                            }
                        },
                    );
                })
                .unwrap_err();
                let message = failure.downcast_ref::<String>().unwrap();
                assert!(message.contains(": X got "), "{message}");
            }
        }
    }
    run::<f64>(include_str!("data/polygon_holes.tsv"));
    run::<f32>(include_str!("data/polygon_holes_f32.tsv"));
}

// Given generated polygon rows, when either successful or error row counts are
// off by one, then replay rejects the inventory after checking the retained rows.
#[test]
fn off_by_one_row_counts_fail_polygon_replay() {
    fn run<T: Float>(text: &str) {
        replay::<T>(text);
        for error_row in [false, true] {
            let lines: Vec<_> = text.lines().collect();
            let index = lines
                .iter()
                .position(|line| {
                    let fields: Vec<_> = line.split('\t').collect();
                    !line.starts_with('#')
                        && fields.len() == 10
                        && fields[0] != "function"
                        && (fields[5] != "-") == error_row
                })
                .unwrap();
            for duplicate in [false, true] {
                let mut changed = lines.clone();
                if duplicate {
                    changed.insert(index, lines[index]);
                } else {
                    changed.remove(index);
                }
                let failure = std::panic::catch_unwind(|| replay::<T>(&changed.join("\n")))
                    .expect_err("accepted an off-by-one row count");
                let message = failure.downcast_ref::<String>().unwrap();
                assert!(message.contains("row inventory"), "{message}");
            }
        }
    }
    run::<f64>(include_str!("data/polygon_holes.tsv"));
    run::<f32>(include_str!("data/polygon_holes_f32.tsv"));
}

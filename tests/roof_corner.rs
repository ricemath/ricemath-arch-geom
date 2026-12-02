//! Corner roof geometry: oracle rows, independent route X, and symmetry properties.

mod common;

use common::Case;
use ricemath_arch_geom::roof::{HipValley, hip_valley, hip_valley_at_corner};
use ricemath_arch_geom::{Error, Float};

fn fields<T: Float>(h: HipValley<T>) -> Vec<T> {
    vec![h.plan_length, h.length, h.pitch, h.plan_angle, h.dihedral]
}

fn hips<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(fields(hip_valley(c.arg(0), c.arg(1), c.arg(2))?))
}

fn replay_corner<T: Float>(text: &str) {
    let mut rows = text.lines().filter(|line| !line.starts_with('#'));
    assert_eq!(
        rows.next().unwrap(),
        "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx"
    );
    let (mut values, mut errors) = (0, 0);
    for line in rows {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 10);
        assert_eq!((f[0], f[1]), ("hip_valley_at_corner", "-"));
        let args: Vec<_> = f[3]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        assert_eq!(args.len(), 4);
        let got = hip_valley_at_corner(args[0], args[1], args[2], args[3]);
        if f[5] != "-" {
            let error = got.unwrap_err();
            if let Some(want) = f[5].strip_prefix("InvalidInput:") {
                assert!(matches!(error, Error::InvalidInput { name, .. } if name == want));
            } else {
                assert_eq!(f[5], "NotFinite");
                assert_eq!(error, Error::NotFinite);
            }
            errors += 1;
            continue;
        }
        let y = fields(got.unwrap())[f[4].parse::<usize>().unwrap()].to_f64();
        let (o, scale, k, x): (f64, f64, f64, f64) = (
            f[6].parse().unwrap(),
            f[7].parse().unwrap(),
            f[8].parse().unwrap(),
            f[9].parse().unwrap(),
        );
        assert!(o.is_finite() && x.is_finite() && scale > 0.0 && k >= 16.0);
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!((y - o).abs() <= bound, "O: {line}, got {y}");
        assert!((y - x).abs() <= bound + (x - o).abs(), "X: {line}, got {y}");
        values += 1;
    }
    assert_eq!((values, errors), (40, 6));
}

#[test]
fn corner_rows_and_existing_hip_replay() {
    common::replay::<f64, _>("hip_valley", "-", hips);
    common::replay::<f32, _>("hip_valley", "-", hips);
    replay_corner::<f64>(include_str!("data/roof_corner.tsv"));
    replay_corner::<f32>(include_str!("data/roof_corner_f32.tsv"));
}

fn properties<T: Float>() {
    let eps = T::EPSILON.to_f64();
    for corner in [0.001, 0.5, 1.0, 2.0, 2.8, core::f64::consts::PI - 0.001] {
        let c = T::from_f64(corner);
        let equal = hip_valley_at_corner(T::TWO, T::ONE, T::ONE, c).unwrap();
        let tol = 64.0 * eps / c.sin().to_f64().abs();
        assert!((equal.plan_angle.to_f64() - c.to_f64() / 2.0).abs() <= tol);
        let a = hip_valley_at_corner(T::TWO, T::HALF, T::ONE, c).unwrap();
        let b = hip_valley_at_corner(T::TWO, T::ONE, T::HALF, c).unwrap();
        assert!((a.plan_angle + b.plan_angle - c).abs().to_f64() <= tol);
        for (x, y) in fields(a).into_iter().zip(fields(b)).take(3) {
            assert!((x - y).abs().to_f64() <= tol * x.abs().to_f64());
        }
    }
    let a = fields(hip_valley(T::TWO, T::HALF, T::ONE).unwrap());
    let b = fields(hip_valley_at_corner(T::TWO, T::HALF, T::ONE, T::FRAC_PI_2).unwrap());
    for (x, y) in a.into_iter().zip(b) {
        assert!((x - y).abs().to_f64() <= 16.0 * eps * x.abs().to_f64());
    }
    for corner in [T::NAN, T::INFINITY, -T::ONE, T::ZERO, T::PI] {
        assert!(matches!(
            hip_valley_at_corner(T::ONE, T::ONE, T::ONE, corner),
            Err(Error::InvalidInput { name: "corner", .. })
        ));
    }
    for bad in [T::NAN, T::INFINITY, -T::ONE, T::ZERO] {
        for (args, want) in [
            ([bad, bad, bad], "rise"),
            ([T::ONE, bad, bad], "pitch_a"),
            ([T::ONE, T::ONE, bad], "pitch_b"),
        ] {
            assert!(
                matches!(hip_valley_at_corner(args[0], args[1], args[2], T::NAN),
                Err(Error::InvalidInput { name, .. }) if name == want)
            );
        }
    }
}

#[test]
fn right_corner_bisection_mirror_and_input_errors() {
    properties::<f64>();
    properties::<f32>();
}

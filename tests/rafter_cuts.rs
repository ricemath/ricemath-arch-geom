//! Rafter cut angles: replay of oracle rows (O, X) and geometric properties (P) for both float types.
use ricemath_arch_geom::{Error, Float, RafterCuts, rafter_cuts};

fn replay<T: Float>(text: &str) {
    let mut rows = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(rows.next().unwrap().split('\t').count(), 10);
    let mut checked = 0;
    for line in rows {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!((f.len(), f[0], f[1]), (10, "rafter_cuts", "-"), "{line}");
        let a: Vec<T> = f[3]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let got = rafter_cuts(a[0], a[1]);
        if f[5] == "-" {
            let n: Vec<f64> = f[6..].iter().map(|v| v.parse().unwrap()).collect();
            let c = got.unwrap();
            let y = [c.backing_a, c.backing_b, c.side_cut_a, c.side_cut_b]
                [f[4].parse::<usize>().unwrap()];
            let bound = n[2] * T::EPSILON.to_f64() * n[1];
            assert!(
                (y.to_f64() - n[0]).abs() <= bound,
                "O: {line}; got {}",
                y.to_f64()
            );
            assert!(
                (y.to_f64() - n[3]).abs() <= bound + (n[3] - n[0]).abs(),
                "X: {line}"
            );
            checked += 1;
        } else {
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if Some(name) == f[5].strip_prefix("InvalidInput:")),
                "{line}"
            );
        }
    }
    assert_eq!(checked, 96);
}

fn properties<T: Float>() {
    let tol = 64.0 * T::EPSILON.to_f64();
    for (pa, pb) in [(0.5, 0.5), (0.3, 1.7), (4.0, 0.05), (1.0, 1.0)] {
        let c = rafter_cuts(T::from_f64(pa), T::from_f64(pb)).unwrap();
        let s = rafter_cuts(T::from_f64(pb), T::from_f64(pa)).unwrap();
        let swap = RafterCuts {
            backing_a: s.backing_b,
            backing_b: s.backing_a,
            side_cut_a: s.side_cut_b,
            side_cut_b: s.side_cut_a,
        };
        for (x, y) in [
            (c.backing_a, swap.backing_a),
            (c.side_cut_b, swap.side_cut_b),
        ] {
            assert!((x - y).abs().to_f64() <= tol);
        }
        for v in [c.backing_a, c.backing_b, c.side_cut_a, c.side_cut_b] {
            assert!(v.to_f64() > 0.0 && v.to_f64() < core::f64::consts::FRAC_PI_2);
        }
        if (pa - pb).abs() < 1e-12 {
            assert!((c.backing_a - c.backing_b).abs().to_f64() <= tol);
        }
    }
    // Pitch 1 and 1: n0 = (-1,-1,2), nA = (0,-1,1): cos = 3 / (sqrt 6 * sqrt 2).
    let c = rafter_cuts(T::ONE, T::ONE).unwrap();
    assert!((c.backing_a.to_f64() - (3.0 / 12.0_f64.sqrt()).acos()).abs() <= tol);
    for bad in [T::NAN, T::INFINITY, T::ZERO, -T::ONE] {
        assert!(matches!(
            rafter_cuts(bad, T::ONE),
            Err(Error::InvalidInput {
                name: "pitch_a",
                ..
            })
        ));
        assert!(matches!(
            rafter_cuts(bad, bad),
            Err(Error::InvalidInput {
                name: "pitch_a",
                ..
            })
        ));
        assert!(matches!(
            rafter_cuts(T::ONE, bad),
            Err(Error::InvalidInput {
                name: "pitch_b",
                ..
            })
        ));
    }
}

#[test]
fn rafter_cuts_rows_and_properties() {
    replay::<f64>(include_str!("data/rust/rafter_cuts.tsv"));
    replay::<f32>(include_str!("data/rust/rafter_cuts_f32.tsv"));
    properties::<f64>();
    properties::<f32>();
}

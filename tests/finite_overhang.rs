//! Finite overhang oracle replay and geometric properties for both float types.
mod common;
use ricemath_arch_geom::shade::{FiniteOverhang, finite_overhang_shade, overhang_shade};
use ricemath_arch_geom::{Error, Float};
fn existing<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
    let (p, g, h, v) = (c.arg(0), c.arg(1), c.arg(2), c.arg(3));
    Ok(vec![overhang_shade(p, g, h, v)?])
}
fn shade<T: Float>(a: &[T]) -> Result<T, Error> {
    let plate = FiniteOverhang {
        projection: a[0],
        gap: a[3],
        left: a[4],
        right: a[5],
    };
    finite_overhang_shade(&plate, a[1], a[2], a[6], a[7])
}
fn replay<T: Float>(text: &str) {
    let mut rows = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(rows.next().unwrap().split('\t').count(), 10);
    let mut counts = (0, 0);
    for line in rows {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 10);
        assert_eq!((f[0], f[1], f[4]), ("finite_overhang_shade", "-", "0"));
        let a: Vec<_> = f[3]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let got = shade(&a);
        if f[5] == "-" {
            let nums: Vec<f64> = f[6..].iter().map(|v| v.parse().unwrap()).collect();
            let (o, scale, k, x) = (nums[0], nums[1], nums[2], nums[3]);
            let y = got.unwrap().to_f64();
            let bound = k * T::EPSILON.to_f64() * scale;
            assert!(o.is_finite() && x.is_finite() && scale > 0.0 && k >= 16.0);
            assert!((y - o).abs() <= bound, "O: {line}; got {y}");
            assert!((y - x).abs() <= bound + (x - o).abs(), "X: {line}; got {y}");
            counts.0 += 1;
        } else {
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if Some(name) == f[5].strip_prefix("InvalidInput:")),
                "{line}"
            );
            counts.1 += 1;
        }
    }
    assert_eq!(counts, (30, 10));
}
fn properties<T: Float>() {
    let tol = 64.0 * T::EPSILON.to_f64();
    for angle in [-1.4, -0.2, 0.0, 0.7, 1.4] {
        let mut a = [1.0, 2.0, 3.0, 0.2, 0.3, 0.7, 1.0, angle].map(T::from_f64);
        let y = shade(&a).unwrap().to_f64();
        a.swap(4, 5);
        a[7] = -a[7];
        assert!((shade(&a).unwrap().to_f64() - y).abs() <= tol);
        a[0] = T::TWO;
        let larger = shade(&a).unwrap().to_f64();
        assert!(larger + tol >= y && (0.0..=1.0).contains(&larger));
        a[4] = T::from_f64(1e6);
        a[5] = a[4];
        let infinite = overhang_shade(a[0], a[3], a[2], a[6]).unwrap();
        assert!((shade(&a).unwrap() - infinite).abs().to_f64() <= tol);
    }
    for i in 0..8 {
        for bad in [T::NAN, T::INFINITY] {
            let mut a = [T::ONE; 8];
            a[i] = bad;
            assert!(matches!(shade(&a), Err(Error::InvalidInput { .. })));
            a[0] = -T::ONE;
            assert!(matches!(
                shade(&a),
                Err(Error::InvalidInput {
                    name: "projection",
                    ..
                })
            ));
        }
    }
}
#[test]
fn finite_overhang_rows_and_properties() {
    common::replay::<f64, _>("overhang_shade", "-", existing);
    common::replay::<f32, _>("overhang_shade", "-", existing);
    replay::<f64>(include_str!("data/finite_overhang.tsv"));
    replay::<f32>(include_str!("data/finite_overhang_f32.tsv"));
    properties::<f64>();
    properties::<f32>();
}

//! Hip roof framing list: replay of oracle rows (O, X) and properties (P) for both float types.
use ricemath_arch_geom::framing::{RafterGroup, RafterKind, hip_roof_framing};
use ricemath_arch_geom::{Error, Float, hip_valley, rafter_length};

fn run<T: Float>(a: &[T]) -> Result<Vec<T>, Error> {
    let blank = RafterGroup {
        kind: RafterKind::Common,
        count: 0,
        length: T::ZERO,
    };
    let mut out = vec![blank; 64];
    let n = hip_roof_framing(a[0], a[1], a[2], a[3], &mut out)?;
    let mut flat = vec![T::from_u32(u32::try_from(n).unwrap())];
    for g in &out[..n] {
        let kind = match g.kind {
            RafterKind::Common => 0,
            RafterKind::Hip => 1,
            _ => 2,
        };
        flat.extend([T::from_u32(kind), T::from_u32(g.count), g.length]);
    }
    Ok(flat)
}

fn replay<T: Float>(text: &str) {
    let mut rows = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(rows.next().unwrap().split('\t').count(), 10);
    for line in rows {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(
            (f.len(), f[0], f[1]),
            (10, "hip_roof_framing", "-"),
            "{line}"
        );
        let a: Vec<T> = f[3]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let got = run(&a);
        if f[5] == "-" {
            let n: Vec<f64> = f[6..].iter().map(|v| v.parse().unwrap()).collect();
            let y = got.unwrap()[f[4].parse::<usize>().unwrap()].to_f64();
            let bound = n[2] * T::EPSILON.to_f64() * n[1];
            assert!((y - n[0]).abs() <= bound, "O: {line}; got {y}");
            assert!((y - n[3]).abs() <= bound + (n[3] - n[0]).abs(), "X: {line}");
        } else {
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if Some(name) == f[5].strip_prefix("InvalidInput:")),
                "{line}"
            );
        }
    }
}

fn properties<T: Float>() {
    let tol = 64.0 * T::EPSILON.to_f64();
    let (l, w, p, s) = (10.0, 6.0, 0.75, 2.0).map_all::<T>();
    // Lengths agree with the present functions: common = rafter_length(w/2, p); hip = hip_valley.
    let v = run(&[l, w, p, s]).unwrap();
    let common = rafter_length(w * T::HALF, p).unwrap();
    assert!((v[3] - common).abs().to_f64() <= tol * 8.0);
    let hip = hip_valley(p * w * T::HALF, p, p).unwrap().length;
    assert!(
        (v[6] - hip).abs().to_f64() <= tol * 8.0,
        "hip {} vs {}",
        v[6].to_f64(),
        hip.to_f64()
    );
    // Square plan: no commons. Jacks: 8 per step.
    let square = run(&[w, w, p, T::from_f64(1.7)]).unwrap();
    assert_eq!(square[2].to_f64(), 0.0);
    assert_eq!(square[0].to_f64(), 3.0);
    assert_eq!((square[7].to_f64(), square[8].to_f64()), (2.0, 8.0));
    // Small buffer: the error holds the needed length and nothing is written.
    let blank = RafterGroup {
        kind: RafterKind::Hip,
        count: 7,
        length: T::ONE,
    };
    let mut out = [blank; 2];
    assert_eq!(
        hip_roof_framing(l, w, p, s, &mut out),
        Err(Error::BufferTooSmall { needed: 3 })
    );
    assert_eq!(out, [blank; 2]);
    assert_eq!(
        hip_roof_framing(l, w, p, s, &mut []),
        Err(Error::BufferTooSmall { needed: 3 })
    );
    // An argument with a limit: each bad value names its argument.
    for (i, name) in ["length", "width", "pitch", "spacing"].iter().enumerate() {
        for bad in [T::NAN, T::INFINITY, T::ZERO, -T::ONE] {
            let mut a = [l, w, p, s];
            a[i] = bad;
            assert!(matches!(run(&a), Err(Error::InvalidInput { name: n, .. }) if n == *name));
        }
    }
}

trait MapAll {
    fn map_all<T: Float>(self) -> (T, T, T, T);
}
impl MapAll for (f64, f64, f64, f64) {
    fn map_all<T: Float>(self) -> (T, T, T, T) {
        (
            T::from_f64(self.0),
            T::from_f64(self.1),
            T::from_f64(self.2),
            T::from_f64(self.3),
        )
    }
}

#[test]
fn framing_rows_and_properties() {
    replay::<f64>(include_str!("data/rust/framing.tsv"));
    replay::<f32>(include_str!("data/rust/framing_f32.tsv"));
    properties::<f64>();
    properties::<f32>();
}

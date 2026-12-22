//! Window shade with fins and window grid: replay of oracle rows (O, X) and properties (P).
use ricemath_arch_geom::shade::{FiniteOverhang, finite_overhang_shade};
use ricemath_arch_geom::shade_window::{WindowGrid, overhang_fins_shade, window_grid_shade};
use ricemath_arch_geom::{Error, Float};

fn plate<T: Float>(a: &[T]) -> FiniteOverhang<T> {
    FiniteOverhang {
        projection: a[0],
        gap: a[1],
        left: a[2],
        right: a[3],
    }
}

fn single<T: Float>(a: &[T]) -> Result<Vec<T>, Error> {
    Ok(vec![
        overhang_fins_shade(&plate(a), a[4], a[5], a[6], a[11], a[12])? * a[5] * a[6],
    ])
}

fn count<T: Float>(x: T) -> u32 {
    format!("{}", x.to_f64()).parse().unwrap()
}

fn grid_of<T: Float>(a: &[T]) -> WindowGrid<T> {
    WindowGrid {
        window_width: a[5],
        window_height: a[6],
        spacing_x: a[7],
        spacing_y: a[8],
        columns: count(a[9]),
        rows: count(a[10]),
    }
}

fn grid<T: Float>(a: &[T]) -> Result<Vec<T>, Error> {
    let g = grid_of(a);
    let mut out = vec![T::ZERO; (g.columns * g.rows) as usize];
    let total = window_grid_shade(&plate(a), a[4], &g, a[11], a[12], &mut out)?;
    out.push(total);
    Ok(out)
}

fn rename(name: &str, single: bool) -> String {
    match (single, name) {
        (true, "window_width") => "width".into(),
        (true, "window_height") => "height".into(),
        _ => name.into(),
    }
}

fn replay<T: Float>(text: &str) {
    let mut rows = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(rows.next().unwrap().split('\t').count(), 10);
    let mut geometric = 0;
    for line in rows {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 10, "{line}");
        let a: Vec<T> = f[3]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let is_single = f[0] == "overhang_fins_shade";
        let got = if is_single { single(&a) } else { grid(&a) };
        if f[5] == "-" {
            let n: Vec<f64> = f[6..].iter().map(|v| v.parse().unwrap()).collect();
            let y = got.unwrap()[f[4].parse::<usize>().unwrap()].to_f64();
            let bound = n[2] * T::EPSILON.to_f64() * n[1];
            assert!((y - n[0]).abs() <= bound, "O: {line}; got {y}");
            assert!((y - n[3]).abs() <= bound + (n[3] - n[0]).abs(), "X: {line}");
            geometric += 1;
        } else {
            let want = rename(f[5].strip_prefix("InvalidInput:").unwrap(), is_single);
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                "{line}"
            );
        }
    }
    assert!(geometric >= 80);
}

fn properties<T: Float>() {
    let tol = 64.0 * T::EPSILON.to_f64();
    let a = [
        1.0, 0.2, 0.3, 0.6, 0.0, 2.0, 3.0, 0.0, 0.0, 1.0, 1.0, 1.0, 0.4,
    ]
    .map(T::from_f64);
    // No fins: the result equals the finite overhang function.
    for ha in [-1.2, -0.3, 0.0, 0.5, 1.3] {
        let mut b = a;
        b[12] = T::from_f64(ha);
        let none = overhang_fins_shade(&plate(&b), T::ZERO, b[5], b[6], b[11], b[12]).unwrap();
        let old = finite_overhang_shade(&plate(&b), b[5], b[6], b[11], b[12]).unwrap();
        assert!((none - old).abs().to_f64() <= tol, "ha {ha}");
        // Fins only add shade, never more than the whole window.
        let fins = overhang_fins_shade(&plate(&b), T::ONE, b[5], b[6], b[11], b[12]).unwrap();
        assert!(fins.to_f64() + tol >= none.to_f64() && fins.to_f64() <= 1.0 + tol);
    }
    // Fin only (plate too short to reach the window): strip width / window width.
    let mut b = a;
    b[11] = T::ZERO;
    b[12] = T::from_f64(core::f64::consts::FRAC_PI_4);
    let s = overhang_fins_shade(&plate(&b), T::HALF, b[5], b[6], b[11], b[12]).unwrap();
    assert!((s.to_f64() - 0.25).abs() <= 8.0 * tol);
    // Grid of one window equals the single window; the total is the sum.
    let g = grid(&a).unwrap();
    let s = single(&a).unwrap();
    assert!((g[0] - s[0]).abs().to_f64() <= tol * 8.0 && (g[1] - g[0]).abs().to_f64() <= tol * 8.0);
    // Buffer too small: error with the needed length, buffer unchanged.
    let mut b = a;
    b[9] = T::from_f64(3.0);
    b[10] = T::TWO;
    let mut out = [T::ONE; 5];
    let res = window_grid_shade(&plate(&b), b[4], &grid_of(&b), b[11], b[12], &mut out);
    assert_eq!(res, Err(Error::BufferTooSmall { needed: 6 }));
    assert_eq!(out, [T::ONE; 5]);
    // Limits: one invalid value for each argument that has one.
    for i in [0, 2, 3, 4, 5, 6, 7, 8, 11, 12] {
        let mut bads = vec![T::NAN, T::INFINITY];
        if i < 11 {
            bads.push(-T::ONE); // a negative length
        } else {
            bads.push(T::from_f64(1.6)); // an angle past pi/2
        }
        for bad in bads {
            let mut c = a;
            c[i] = bad;
            assert!(
                matches!(grid(&c), Err(Error::InvalidInput { .. })),
                "arg {i}"
            );
        }
    }
    let mut zero_rows = a;
    zero_rows[10] = T::ZERO;
    assert!(matches!(
        grid(&zero_rows),
        Err(Error::InvalidInput { name: "rows", .. })
    ));
}

#[test]
fn shade_window_rows_and_properties() {
    replay::<f64>(include_str!("data/rust/shade_window.tsv"));
    replay::<f32>(include_str!("data/rust/shade_window_f32.tsv"));
    properties::<f64>();
    properties::<f32>();
}

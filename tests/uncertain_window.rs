//! Smoke and derivative checks for the window shading `_u` forms.
use ricemath_arch_geom::shade::*;
use ricemath_arch_geom::uncertain::Measured;
#[test]
fn smoke() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = finite_overhang_shade_u(
        m(1.0, 0.01),
        m(0.1, 0.01),
        m(0.2, 0.01),
        m(0.2, 0.01),
        m(1.0, 0.01),
        m(1.0, 0.01),
        m(0.8, 0.01),
        m(0.3, 0.01),
    )
    .unwrap();
    println!("{:?}", r);
    let p =
        finite_overhang_shade_propagate([1.0, 0.1, 0.2, 0.2, 1.0, 1.0, 0.8, 0.3], [0.01; 8], None)
            .unwrap();
    let f = |x: [f64; 8]| {
        finite_overhang_shade(
            &FiniteOverhang {
                projection: x[0],
                gap: x[1],
                left: x[2],
                right: x[3],
            },
            x[4],
            x[5],
            x[6],
            x[7],
        )
        .unwrap()
    };
    let base = [1.0, 0.1, 0.2, 0.2, 1.0, 1.0, 0.8, 0.3];
    for i in 0..8 {
        let mut a = base;
        let mut b = base;
        a[i] += 1e-6;
        b[i] -= 1e-6;
        let fd = (f(a) - f(b)) / 2e-6;
        println!("{i} {fd} {}", p.gradient[i]);
        assert!((fd - p.gradient[i]).abs() < 1e-6);
    }
    assert_eq!(r.value.to_bits(), f(base).to_bits());
}

#[test]
fn fins_gradient_matches_differences() {
    use ricemath_arch_geom::shade_window::{
        overhang_fins_shade, overhang_fins_shade_propagate, overhang_fins_shade_u,
    };
    let base = [1.0_f64, 0.1, 0.2, 0.2, 0.3, 1.0, 1.0, 0.8, 0.3];
    let f = |x: [f64; 9]| {
        let plate = FiniteOverhang {
            projection: x[0],
            gap: x[1],
            left: x[2],
            right: x[3],
        };
        overhang_fins_shade(&plate, x[4], x[5], x[6], x[7], x[8]).unwrap()
    };
    let p = overhang_fins_shade_propagate(base, [1e-9; 9], None).unwrap();
    for i in 0..9 {
        let (mut a, mut b) = (base, base);
        a[i] += 1e-6;
        b[i] -= 1e-6;
        let fd = (f(a) - f(b)) / 2e-6;
        assert!(
            (fd - p.gradient[i]).abs() < 1e-6,
            "input {i}: {fd} {}",
            p.gradient[i]
        );
    }
    let m = |i: usize| Measured::new(base[i], 0.0).unwrap();
    let r = overhang_fins_shade_u(m(0), m(1), m(2), m(3), m(4), m(5), m(6), m(7), m(8)).unwrap();
    assert_eq!(r.value.to_bits(), f(base).to_bits());
    assert_eq!(r.std_dev, 0.0);
}

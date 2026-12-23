//! Checks of the window shading `_u` forms: value bits, gradients, and a corner against Monte Carlo.
use ricemath_arch_geom::shade::{
    FiniteOverhang, finite_overhang_shade, finite_overhang_shade_propagate, finite_overhang_shade_u,
};
use ricemath_arch_geom::shade_window::{
    overhang_fins_shade, overhang_fins_shade_propagate, overhang_fins_shade_u,
};
use ricemath_arch_geom::uncertain::Measured;

const PLATE: [f64; 8] = [1.0, 0.1, 0.2, 0.2, 1.0, 1.0, 0.8, 0.3];
const FINS: [f64; 9] = [1.0, 0.1, 0.2, 0.2, 0.3, 1.0, 1.0, 0.8, 0.3];

fn plate(x: [f64; 8]) -> f64 {
    let o = FiniteOverhang {
        projection: x[0],
        gap: x[1],
        left: x[2],
        right: x[3],
    };
    finite_overhang_shade(&o, x[4], x[5], x[6], x[7]).unwrap()
}

fn fins(x: [f64; 9]) -> f64 {
    let o = FiniteOverhang {
        projection: x[0],
        gap: x[1],
        left: x[2],
        right: x[3],
    };
    overhang_fins_shade(&o, x[4], x[5], x[6], x[7], x[8]).unwrap()
}

#[test]
fn plate_gradient_matches_differences_and_bits() {
    let p = finite_overhang_shade_propagate(PLATE, [1e-9; 8], None).unwrap();
    for i in 0..8 {
        let (mut a, mut b) = (PLATE, PLATE);
        a[i] += 1e-6;
        b[i] -= 1e-6;
        let fd = (plate(a) - plate(b)) / 2e-6;
        assert!((fd - p.gradient[i]).abs() < 1e-6, "input {i}");
    }
    let m = |i: usize| Measured::new(PLATE[i], 0.0).unwrap();
    let r = finite_overhang_shade_u(m(0), m(1), m(2), m(3), m(4), m(5), m(6), m(7)).unwrap();
    assert_eq!(r.value.to_bits(), plate(PLATE).to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn fins_gradient_matches_differences_and_bits() {
    let p = overhang_fins_shade_propagate(FINS, [1e-9; 9], None).unwrap();
    for i in 0..9 {
        let (mut a, mut b) = (FINS, FINS);
        a[i] += 1e-6;
        b[i] -= 1e-6;
        let fd = (fins(a) - fins(b)) / 2e-6;
        assert!((fd - p.gradient[i]).abs() < 1e-6, "input {i}");
    }
    let m = |i: usize| Measured::new(FINS[i], 0.0).unwrap();
    let r = overhang_fins_shade_u(m(0), m(1), m(2), m(3), m(4), m(5), m(6), m(7), m(8)).unwrap();
    assert_eq!(r.value.to_bits(), fins(FINS).to_bits());
    assert_eq!(r.std_dev, 0.0);
}

/// A fixed-seed generator of standard normal numbers (sum of 12 uniforms).
struct Lcg(u64);
impl Lcg {
    fn unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        f64::from(u32::try_from(self.0 >> 32).unwrap()) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        (0..12).map(|_| self.unit()).sum::<f64>() - 6.0
    }
}

#[test]
fn corner_std_dev_is_not_below_monte_carlo() {
    // The plate reaches the window top at gap = projection * tan(vertical): a corner.
    let mut x = PLATE;
    x[1] = x[0] * x[6].tan() + 0.005;
    let sd = [0.01, 0.01, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let m = |i: usize| Measured::new(x[i], sd[i]).unwrap();
    let r = finite_overhang_shade_u(m(0), m(1), m(2), m(3), m(4), m(5), m(6), m(7)).unwrap();
    assert!(r.warning.is_some());
    let mut rng = Lcg(12345);
    let draws: Vec<f64> = (0..20000)
        .map(|_| {
            let mut y = x;
            y[0] += sd[0] * rng.normal();
            y[1] += sd[1] * rng.normal();
            plate(y)
        })
        .collect();
    let mean = draws.iter().sum::<f64>() / 20000.0;
    let var = draws.iter().map(|d| (d - mean).powi(2)).sum::<f64>() / 20000.0;
    assert!(
        r.std_dev >= 0.99 * var.sqrt(),
        "{} {}",
        r.std_dev,
        var.sqrt()
    );
}

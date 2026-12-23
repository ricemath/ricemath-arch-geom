//! Fixed-seed Monte Carlo check of the propagated `std_dev` for five functions.

use ricemath_arch_geom::pitch::{
    pitch_angle_propagate, pitch_from_angle_propagate, rafter_length_propagate,
    slope_factor_propagate,
};
use ricemath_arch_geom::{pitch_angle, pitch_from_angle, rafter_length, slope_factor};

struct Rng(u64);

impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(self.0 >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    }

    fn normal(&mut self) -> f64 {
        let (a, b) = (self.unit(), self.unit());
        (-2.0 * a.ln()).sqrt() * (core::f64::consts::TAU * b).cos()
    }
}

const N: u32 = 40_000;

/// Sample standard deviation of `f` over `N` draws of inputs with correlation `rho`.
fn monte_carlo(x: [f64; 2], u: [f64; 2], rho: f64, f: impl Fn(f64, f64) -> f64) -> f64 {
    let mut rng = Rng(12345);
    let (mut sum, mut sum2) = (0.0, 0.0);
    for _ in 0..N {
        let (z1, z2) = (rng.normal(), rng.normal());
        let w = rho * z1 + (1.0 - rho * rho).sqrt() * z2;
        let y = f(x[0] + u[0] * z1, x[1] + u[1] * w);
        sum += y;
        sum2 += y * y;
    }
    let mean = sum / f64::from(N);
    (sum2 / f64::from(N) - mean * mean).sqrt()
}

fn agree(propagated: f64, sampled: f64) {
    assert!(
        (propagated - sampled).abs() <= 0.03 * propagated,
        "propagated {propagated}, Monte Carlo {sampled}"
    );
}

#[test]
fn propagated_std_dev_matches_monte_carlo() {
    let x = [12.0, 0.75];
    let u = [0.05, 0.01];
    let p = rafter_length_propagate(x, u, None).unwrap();
    agree(
        p.output.std_dev,
        monte_carlo(x, u, 0.0, |a, b| rafter_length(a, b).unwrap()),
    );
    let p = slope_factor_propagate([0.75], [0.01], None).unwrap();
    agree(
        p.output.std_dev,
        monte_carlo([0.75, 0.0], [0.01, 0.0], 0.0, |a, _| {
            slope_factor(a).unwrap()
        }),
    );
    let p = pitch_from_angle_propagate([0.5], [0.01], None).unwrap();
    agree(
        p.output.std_dev,
        monte_carlo([0.5, 0.0], [0.01, 0.0], 0.0, |a, _| {
            pitch_from_angle(a).unwrap()
        }),
    );
    let p = pitch_angle_propagate([3.0, 4.0], [0.05, 0.05], None).unwrap();
    agree(
        p.output.std_dev,
        monte_carlo([3.0, 4.0], [0.05, 0.05], 0.0, |a, b| {
            pitch_angle(a, b).unwrap()
        }),
    );
    // Correlated inputs: rise and run linked with r = 0.8.
    let r = [[1.0, 0.8], [0.8, 1.0]];
    let p = pitch_angle_propagate([3.0, 4.0], [0.05, 0.05], Some(r)).unwrap();
    agree(
        p.output.std_dev,
        monte_carlo([3.0, 4.0], [0.05, 0.05], 0.8, |a, b| {
            pitch_angle(a, b).unwrap()
        }),
    );
}

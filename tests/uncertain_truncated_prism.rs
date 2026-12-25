//! `truncated_prism_volume_propagate` and `_u`: correlation, orientation seam, exact inputs, errors.

use ricemath_arch_geom::uncertain::{Measured, UncertainError};
use ricemath_arch_geom::volume::truncated_prism_volume;
use ricemath_arch_geom::volume::{truncated_prism_volume_propagate, truncated_prism_volume_u};

const V: [f64; 9] = [0.5, 0.25, 4.0, 0.5, 1.0, 3.0, 1.0, 2.0, 3.5];

#[test]
fn nominal_equals_plain_call_and_gradient_matches_difference() {
    let p = truncated_prism_volume_propagate(V, [0.01; 9], None).unwrap();
    let plain = truncated_prism_volume(
        &[[V[0], V[1]], [V[2], V[3]], [V[4], V[5]]],
        [V[6], V[7], V[8]],
    )
    .unwrap();
    assert_eq!(p.output.value, plain);
    for i in 0..9 {
        let f = |d: f64| {
            let mut w = V;
            w[i] += d;
            truncated_prism_volume(
                &[[w[0], w[1]], [w[2], w[3]], [w[4], w[5]]],
                [w[6], w[7], w[8]],
            )
            .unwrap()
        };
        let h = 1e-6;
        let fd = (f(h) - f(-h)) / (2.0 * h);
        assert!(
            (fd - p.gradient[i]).abs() < 1e-7,
            "input {i}: {fd} vs {}",
            p.gradient[i]
        );
    }
}

#[test]
fn correlated_heights_change_the_spread() {
    let plain = truncated_prism_volume_propagate(V, [0.05; 9], None).unwrap();
    let mut c = [[0.0; 9]; 9];
    for (i, row) in c.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    for (i, j) in [(6, 7), (7, 6), (6, 8), (8, 6), (7, 8), (8, 7)] {
        c[i][j] = 1.0;
    }
    let all = truncated_prism_volume_propagate(V, [0.05; 9], Some(c)).unwrap();
    // Fully correlated equal heights add as 3 * 0.05 * area / 3 against sqrt(3) independent.
    assert!(all.output.std_dev > plain.output.std_dev);
}

#[test]
fn orientation_seam_is_symmetric() {
    // Swapping two corners reverses D, not the volume or its spread.
    let w = [V[0], V[1], V[4], V[5], V[2], V[3], V[6], V[7], V[8]];
    let a = truncated_prism_volume_propagate(V, [0.01; 9], None).unwrap();
    let b = truncated_prism_volume_propagate(w, [0.01; 9], None).unwrap();
    assert!((a.output.value - b.output.value).abs() < 1e-12);
    assert!(a.output.std_dev > 0.0);
}

#[test]
fn exact_inputs_and_u_form_agree() {
    let m = |v: f64| Measured::new(v, 0.01).unwrap();
    let u = truncated_prism_volume_u(
        [m(V[0]), m(V[1])],
        [m(V[2]), m(V[3])],
        [m(V[4]), m(V[5])],
        [m(V[6]), m(V[7]), m(V[8])],
    )
    .unwrap();
    let p = truncated_prism_volume_propagate(V, [0.01; 9], None).unwrap();
    assert_eq!(u.value, p.output.value);
    assert_eq!(u.std_dev, p.output.std_dev);
    let z = truncated_prism_volume_propagate(V, [0.0; 9], None).unwrap();
    assert_eq!(z.output.std_dev, 0.0);
}

#[test]
fn zero_area_triangle_is_the_plain_error() {
    let line = [0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 1.0, 1.0, 1.0];
    let r = truncated_prism_volume_propagate(line, [0.01; 9], None);
    assert!(matches!(r, Err(UncertainError::Plain(_))), "{r:?}");
}

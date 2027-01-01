//! Independent weighted-grid derivatives and nominal bit identity for measured inputs.

mod common;

use ricemath_arch_geom::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_arch_geom::volume::{grid_volume, grid_volume_u};

#[test]
fn weighted_sum_has_the_analytic_standard_deviation() {
    // Given independent heights and spacings, when propagated, then the analytic variance agrees.
    let heights = [3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0];
    let measured = heights.map(|v| Measured::new(v, 0.2).unwrap());
    let dx = Measured::new(2.0, 0.03).unwrap();
    let dy = Measured::new(5.0, 0.04).unwrap();
    let datum = Measured::new(1.0, 0.1).unwrap();
    let got = grid_volume_u(&measured, 3, dx, dy, datum, &mut [0.0; 12]).unwrap();
    let plain = grid_volume(&heights, 3, 2.0_f64, 5.0, 1.0).unwrap();
    assert_eq!(got.value.to_bits(), plain.to_bits());
    // The 3x3 weights are 1,2,1 / 2,4,2 / 1,2,1: sum squares = 36, sum = 16.
    let variance = 36.0 * (2.5_f64 * 0.2).powi(2)
        + (plain / 2.0 * 0.03).powi(2)
        + (plain / 5.0 * 0.04).powi(2)
        + (40.0_f64 * 0.1).powi(2);
    assert!((got.std_dev / variance.sqrt() - 1.0).abs() < 1e-6);
    assert!(got.warning.is_none());
}

#[test]
fn exact_inputs_keep_f32_bits_and_zero_spread() {
    let heights = [3.2_f32, -4.1, 5.7, 6.8, 2.1, 4.2];
    let got = grid_volume_u(
        &heights.map(Measured::exact),
        3,
        Measured::exact(0.7),
        Measured::exact(1.3),
        Measured::exact(0.2),
        &mut [0.0; 6],
    )
    .unwrap();
    let plain = grid_volume(&heights, 3, 0.7, 1.3, 0.2).unwrap();
    assert_eq!(got.value.to_bits(), plain.to_bits());
    assert_eq!(got.std_dev, 0.0);
}

#[test]
fn domain_errors_work_size_and_near_limit_are_reported() {
    let h = [Measured::exact(3.0_f64); 4];
    let e = Measured::exact;
    assert!(matches!(
        grid_volume_u(&h, 2, e(1.0), e(1.0), e(0.0), &mut [0.0; 3]),
        Err(UncertainError::Plain(_))
    ));
    for columns in [0, 1, 3, 5] {
        assert!(matches!(
            grid_volume_u(&h, columns, e(1.0), e(1.0), e(0.0), &mut [0.0; 4]),
            Err(UncertainError::Plain(_))
        ));
    }
    assert!(matches!(
        grid_volume_u(&h, 2, e(0.0), e(1.0), e(0.0), &mut [0.0; 4]),
        Err(UncertainError::Plain(_))
    ));
    let got = grid_volume_u(
        &h,
        2,
        Measured::new(1.0, 0.6).unwrap(),
        e(1.0),
        e(0.0),
        &mut [0.0; 4],
    )
    .unwrap();
    assert_eq!(got.warning.unwrap().kind, WarningKind::NearLimit);
}

#[test]
fn each_grid_height_uses_its_own_weight() {
    // Given one uncertain node, when propagated, then corner/edge/interior weights agree.
    for (index, weight) in [1.0, 2.0, 1.0, 2.0, 4.0, 2.0, 1.0, 2.0, 1.0]
        .into_iter()
        .enumerate()
    {
        let mut h = [Measured::exact(2.0_f64); 9];
        h[index] = Measured::new(2.0, 0.3).unwrap();
        let got = grid_volume_u(
            &h,
            3,
            Measured::exact(2.0),
            Measured::exact(6.0),
            Measured::exact(0.0),
            &mut [0.0; 9],
        )
        .unwrap();
        assert!((got.std_dev - 3.0 * weight * 0.3).abs() < 1e-12);
    }
}

#[test]
fn unrepresentable_uncertainty_is_unavailable() {
    let h = [Measured::new(1.0_f64, f64::MAX).unwrap(); 4];
    assert!(matches!(
        grid_volume_u(
            &h,
            2,
            Measured::exact(4.0),
            Measured::exact(4.0),
            Measured::exact(0.0),
            &mut [0.0; 4]
        ),
        Err(UncertainError::Unavailable(_))
    ));
}

fn polygon_nominal<T: ricemath_arch_geom::Float>(
    c: &common::Case,
) -> Result<Vec<T>, ricemath_arch_geom::Error> {
    let vertices: Vec<[T; 2]> = (3..c.arg_count())
        .step_by(2)
        .map(|i| [c.arg(i), c.arg(i + 1)])
        .collect();
    Ok(vec![
        ricemath_arch_geom::polygon::polygon_volume_under_plane(
            &vertices,
            c.arg(0),
            c.arg(1),
            c.arg(2),
        )?,
    ])
}

#[test]
fn polygon_plain_results_still_match_reference_routes() {
    // Given the list-input omission, when replayed, then the plain polygon result is unchanged.
    assert!(common::replay::<f64, _>("polygon_volume_under_plane", "-", polygon_nominal).rows > 0);
    assert!(common::replay::<f32, _>("polygon_volume_under_plane", "-", polygon_nominal).rows > 0);
}

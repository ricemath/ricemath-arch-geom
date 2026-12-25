//! Replays `tests/data/uncertain_reference.tsv` (made by `tools/oracle/uncertain_reference.py`).

use ricemath_arch_geom::pitch::{
    pitch_angle_propagate, rafter_length_propagate, slope_factor_propagate,
};
use ricemath_arch_geom::volume::{
    average_end_area_volume_propagate, cone_frustum_volume_propagate, frustum_volume_propagate,
    prismoidal_volume_propagate, spherical_cap_volume_propagate, truncated_prism_volume_propagate,
};

fn list(text: &str) -> Vec<f64> {
    text.split(',').map(|v| v.parse().unwrap()).collect()
}

fn close(got: f64, want: f64) {
    let tol = 1e-9 * want.abs().max(1e-300);
    assert!((got - want).abs() <= tol, "got {got}, want {want}");
}

#[test]
fn reference_table_agrees_at_1e_9() {
    let text = [
        include_str!("data/uncertain_reference.tsv"),
        include_str!("data/uncertain_reference_arrays.tsv"),
    ]
    .concat();
    let mut rows = 0;
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let (x, u) = (list(f[1]), list(f[2]));
        let (value, sd, grad) = (
            f[3].parse::<f64>().unwrap(),
            f[4].parse::<f64>().unwrap(),
            list(f[5]),
        );
        let (got_value, got_sd, got_grad) = match f[0] {
            "pitch_angle" => {
                let p = pitch_angle_propagate([x[0], x[1]], [u[0], u[1]], None).unwrap();
                (p.output.value, p.output.std_dev, p.gradient.to_vec())
            }
            "slope_factor" => {
                let p = slope_factor_propagate([x[0]], [u[0]], None).unwrap();
                (p.output.value, p.output.std_dev, p.gradient.to_vec())
            }
            "rafter_length" => {
                let p = rafter_length_propagate([x[0], x[1]], [u[0], u[1]], None).unwrap();
                (p.output.value, p.output.std_dev, p.gradient.to_vec())
            }
            "prismoidal_volume" => {
                let p = prismoidal_volume_propagate(
                    [x[0], x[1], x[2], x[3]],
                    [u[0], u[1], u[2], u[3]],
                    None,
                )
                .unwrap();
                (p.output.value, p.output.std_dev, p.gradient.to_vec())
            }
            "average_end_area_volume" => {
                let p =
                    average_end_area_volume_propagate([x[0], x[1], x[2]], [u[0], u[1], u[2]], None)
                        .unwrap();
                (p.output.value, p.output.std_dev, p.gradient.to_vec())
            }
            "frustum_volume" => {
                let p =
                    frustum_volume_propagate([x[0], x[1], x[2]], [u[0], u[1], u[2]], None).unwrap();
                (p.output.value, p.output.std_dev, p.gradient.to_vec())
            }
            "cone_frustum_volume" => {
                let p = cone_frustum_volume_propagate([x[0], x[1], x[2]], [u[0], u[1], u[2]], None)
                    .unwrap();
                (p.output.value, p.output.std_dev, p.gradient.to_vec())
            }
            "spherical_cap_volume" => {
                let p = spherical_cap_volume_propagate([x[0], x[1]], [u[0], u[1]], None).unwrap();
                (p.output.value, p.output.std_dev, p.gradient.to_vec())
            }
            "truncated_prism_volume" => {
                let xs: [f64; 9] = x.clone().try_into().unwrap();
                let us: [f64; 9] = u.clone().try_into().unwrap();
                let p = truncated_prism_volume_propagate(xs, us, None).unwrap();
                (p.output.value, p.output.std_dev, p.gradient.to_vec())
            }
            other => panic!("unknown function {other}"),
        };
        close(got_value, value);
        close(got_sd, sd);
        assert_eq!(got_grad.len(), grad.len());
        for (g, w) in got_grad.iter().zip(&grad) {
            close(*g, *w);
        }
        rows += 1;
    }
    assert_eq!(rows, 13);
}

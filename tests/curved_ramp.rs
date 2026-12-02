//! Curved ramp oracle rows, resultant slope rows, and geometric properties.
mod common;
use ricemath_arch_geom::ramp::{CurvedRampSlopes, curved_ramp_slopes, resultant_slope};
use ricemath_arch_geom::{Error, Float};

fn error_name(error: Error) -> &'static str {
    match error {
        Error::InvalidInput { name, .. } => name,
        Error::NotFinite => "NotFinite",
        other => panic!("unexpected error {other}"),
    }
}
fn replay_data<T: Float>(data: &str, kind: &str) {
    let mut lines = data.lines().filter(|line| !line.starts_with('#'));
    assert_eq!(lines.next().unwrap().split('\t').count(), 10);
    let mut counts = (0, 0);
    for line in lines {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 10);
        if f[0] != kind {
            continue;
        }
        let args: Vec<T> = f[3]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let got = if kind == "curved_ramp_slopes" {
            let result = curved_ramp_slopes(args[0], args[1], args[2], args[3]);
            result.map(|r: CurvedRampSlopes<T>| vec![r.inner, r.centre, r.outer, r.centre_length])
        } else {
            resultant_slope(args[0], args[1]).map(|v| vec![v])
        };
        if f[5] != "-" {
            assert_eq!(
                error_name(got.unwrap_err()),
                f[5].strip_prefix("InvalidInput:").unwrap_or(f[5])
            );
            counts.1 += 1;
            continue;
        }
        let value = got.unwrap()[f[4].parse::<usize>().unwrap()].to_f64();
        let (o, scale, k, x) = (
            f[6].parse::<f64>().unwrap(),
            f[7].parse::<f64>().unwrap(),
            f[8].parse::<f64>().unwrap(),
            f[9].parse::<f64>().unwrap(),
        );
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!((value - o).abs() <= bound, "O: {line}: {value}");
        assert!(
            (value - x).abs() <= bound + (x - o).abs(),
            "X: {line}: {value}"
        );
        counts.0 += 1;
    }
    if kind == "curved_ramp_slopes" {
        assert!(counts.0 > 0 && counts.1 > 0);
    } else {
        assert!(counts.0 > 0);
    }
}
#[test]
fn curved_ramp_rows_and_seed_replay() {
    common::replay::<f64, _>("ramp_layout", "-", |c| {
        let r = ricemath_arch_geom::ramp::ramp_layout(c.arg(0), c.arg(1), c.arg(2), c.arg(3))?;
        Ok(vec![
            Float::from_u32(r.runs),
            r.run_rise,
            r.run_length,
            r.slope_length,
            r.total_length,
            r.angle,
        ])
    });
    replay_data::<f64>(include_str!("data/curved_ramp.tsv"), "curved_ramp_slopes");
    replay_data::<f32>(
        include_str!("data/curved_ramp_f32.tsv"),
        "curved_ramp_slopes",
    );
    replay_data::<f64>(include_str!("data/curved_ramp.tsv"), "resultant_slope");
    replay_data::<f32>(include_str!("data/curved_ramp_f32.tsv"), "resultant_slope");
}
#[test]
fn curved_slope_and_resultant_properties_and_errors() {
    for (rise, turn, radius, width) in [
        (3.0_f64, 1.2, 5.0, 2.0),
        (1.0, 0.5, 2.0, 0.5),
        (8.0, 3.0, 10.0, 6.0),
    ] {
        let s = curved_ramp_slopes(rise, turn, radius, width).unwrap();
        assert!(s.inner > s.centre && s.centre > s.outer);
        assert!((s.centre - (rise / turn) / radius).abs() <= 8.0 * f64::EPSILON * s.centre);
    }
    assert_eq!(
        resultant_slope(-2.0_f64, 0.0).unwrap().to_bits(),
        2.0_f64.to_bits()
    );
    let a = resultant_slope(3.0_f64, 4.0).unwrap();
    let b = resultant_slope(4.0_f64, 3.0).unwrap();
    assert_eq!(a.to_bits(), b.to_bits());
    assert!(a >= 4.0);
    for (args, want) in [
        ([f64::NAN, 1.0, 1.0, 1.0], "rise"),
        ([1.0, 0.0, 1.0, 1.0], "turn"),
        ([1.0, 1.0, 0.0, 1.0], "centre_radius"),
        ([1.0, 1.0, 1.0, 0.0], "width"),
        ([1.0, 1.0, 1.0, 2.0], "width"),
    ] {
        assert_eq!(
            error_name(curved_ramp_slopes(args[0], args[1], args[2], args[3]).unwrap_err()),
            want
        );
    }
    assert_eq!(
        resultant_slope(f64::INFINITY, 0.0),
        Err(Error::InvalidInput {
            name: "running",
            reason: "must be finite"
        })
    );
}

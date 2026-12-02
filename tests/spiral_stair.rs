//! Spiral stair layout: oracle rows, independent route X, and properties.
use ricemath_arch_geom::stair::{SpiralStairLayout, spiral_stair_layout, stair_layout};
use ricemath_arch_geom::{Error, Float};

fn fields<T: Float>(s: SpiralStairLayout<T>) -> Vec<T> {
    vec![
        T::from_f64(f64::from(s.risers)),
        s.riser,
        T::from_f64(f64::from(s.treads)),
        s.tread_angle,
        s.walkline_tread,
        s.walkline_angle,
        s.rise_per_turn,
    ]
}

fn error_name(error: Error) -> &'static str {
    match error {
        Error::InvalidInput { name, .. } => name,
        Error::NotFinite => "NotFinite",
        other => panic!("unexpected error {other}"),
    }
}

fn replay_spiral<T: Float>(text: &str) {
    let mut rows = text.lines().filter(|line| !line.starts_with('#'));
    assert_eq!(rows.next().unwrap().split('\t').count(), 10);
    let (mut values, mut errors) = (0, 0);
    for line in rows {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 10);
        assert_eq!((f[0], f[1]), ("spiral_stair_layout", "-"));
        let args: Vec<_> = f[3]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        assert_eq!(args.len(), 4);
        let got = spiral_stair_layout(args[0], args[1], args[2], args[3]);
        if f[5] != "-" {
            let want = f[5].strip_prefix("InvalidInput:").unwrap_or(f[5]);
            assert_eq!(error_name(got.unwrap_err()), want);
            errors += 1;
            continue;
        }
        let y = fields(got.unwrap())[f[4].parse::<usize>().unwrap()].to_f64();
        let nums: Vec<f64> = f[6..].iter().map(|v| v.parse().unwrap()).collect();
        let (o, scale, k, x) = (nums[0], nums[1], nums[2], nums[3]);
        assert!(o.is_finite() && x.is_finite() && scale > 0.0 && k >= 16.0);
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!((y - o).abs() <= bound, "O: {line}, got {y}");
        assert!((y - x).abs() <= bound + (x - o).abs(), "X: {line}, got {y}");
        values += 1;
    }
    assert_eq!((values, errors), (126, 6));
}

#[test]
fn spiral_rows_and_properties() {
    replay_spiral::<f64>(include_str!("data/spiral_stair.tsv"));
    replay_spiral::<f32>(include_str!("data/spiral_stair_f32.tsv"));
    properties::<f64>();
    properties::<f32>();
}

fn properties<T: Float>() {
    let eps = T::EPSILON.to_f64();
    for turn in [T::FRAC_PI_2, T::PI, T::TAU] {
        let s = spiral_stair_layout(T::from_f64(3.0), T::ONE, turn, T::ONE).unwrap();
        let flat = stair_layout(T::from_f64(3.0), T::ONE, T::ONE).unwrap();
        assert_eq!(s.risers, flat.risers);
        let treads = T::from_f64(f64::from(s.treads));
        let spun = (treads * s.tread_angle - turn).abs().to_f64();
        assert!(spun <= 8.0 * eps * turn.to_f64());
        let wide = spiral_stair_layout(T::from_f64(3.0), T::ONE, turn, T::TWO).unwrap();
        let twice = (wide.walkline_tread - T::TWO * s.walkline_tread)
            .abs()
            .to_f64();
        assert!(twice <= 8.0 * eps * wide.walkline_tread.to_f64());
    }
    let s = spiral_stair_layout(T::from_f64(3.0), T::ONE, T::TAU, T::ONE).unwrap();
    let treads = T::from_f64(f64::from(s.treads));
    let scale = (s.riser * treads).to_f64();
    assert!((s.rise_per_turn * T::ONE - s.riser * treads).abs().to_f64() <= 8.0 * eps * scale);
    for turn in [T::NAN, T::INFINITY, -T::ONE, T::ZERO] {
        let error = spiral_stair_layout(T::ONE, T::ONE, turn, T::ONE).unwrap_err();
        assert_eq!(error_name(error), "turn");
    }
    let error = spiral_stair_layout(T::ONE, T::ONE, T::PI, T::ZERO).unwrap_err();
    assert_eq!(error_name(error), "walkline_radius");
    let error = spiral_stair_layout(T::ONE, T::TWO, T::PI, T::ONE).unwrap_err();
    assert_eq!(error_name(error), "max_riser");
}

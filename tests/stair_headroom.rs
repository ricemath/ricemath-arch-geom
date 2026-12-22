//! Stair headroom and landings: oracle rows, independent route X, and properties.
use ricemath_arch_geom::stair_headroom::{
    flight_clear_height, headroom_opening_start, stair_landings, winder_clear_height,
};
use ricemath_arch_geom::{Error, Float};

fn error_name(error: Error) -> &'static str {
    match error {
        Error::InvalidInput { name, .. } => name,
        Error::NotFinite => "NotFinite",
        other => panic!("unexpected error {other}"),
    }
}

fn call<T: Float>(name: &str, a: &[T]) -> Result<Vec<T>, Error> {
    match name {
        "flight_clear_height" => {
            let r = flight_clear_height(a[0], a[1], a[2], a[3])?;
            Ok(vec![r.vertical, r.normal])
        }
        "winder_clear_height" => Ok(vec![winder_clear_height(a[0], a[1], a[2], a[3])?]),
        "headroom_opening_start" => Ok(vec![headroom_opening_start(a[0], a[1], a[2], a[3])?]),
        "stair_landings" => {
            let r = stair_landings(a[0], a[1], a[2], a[3], a[4])?;
            let n = |v: u32| T::from_u32(v);
            Ok(vec![
                n(r.risers),
                n(r.flights),
                n(r.landings),
                n(r.risers_longest),
                n(r.risers_shortest),
                r.riser,
                r.landing_height,
                r.total_run,
            ])
        }
        other => panic!("unknown function {other}"),
    }
}

fn replay_headroom<T: Float>(text: &str) {
    let mut rows = text.lines().filter(|line| !line.starts_with('#'));
    assert_eq!(rows.next().unwrap().split('\t').count(), 10);
    let (mut values, mut errors) = (0, 0);
    for line in rows {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 10);
        assert_eq!(f[1], "-");
        let args: Vec<_> = f[3]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let got = call(f[0], &args);
        if f[5] != "-" {
            let want = f[5].strip_prefix("InvalidInput:").unwrap_or(f[5]);
            assert_eq!(error_name(got.unwrap_err()), want, "{line}");
            errors += 1;
            continue;
        }
        let y = got.unwrap()[f[4].parse::<usize>().unwrap()].to_f64();
        let nums: Vec<f64> = f[6..].iter().map(|v| v.parse().unwrap()).collect();
        let (o, scale, k, x) = (nums[0], nums[1], nums[2], nums[3]);
        assert!(o.is_finite() && x.is_finite() && scale > 0.0 && k >= 16.0);
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!((y - o).abs() <= bound, "O: {line}, got {y}");
        assert!((y - x).abs() <= bound + (x - o).abs(), "X: {line}, got {y}");
        values += 1;
    }
    assert!(values > 300 && errors == 22, "{values} {errors}");
}

#[test]
fn headroom_rows() {
    replay_headroom::<f64>(include_str!("data/stair_headroom.tsv"));
    replay_headroom::<f32>(include_str!("data/stair_headroom_f32.tsv"));
}

#[test]
fn headroom_properties() {
    // the clear height at the first riser is the opening height; at the top it is reduced by the rise
    let c = flight_clear_height(3.0_f64, 4.0, 0.0, 5.0).unwrap();
    assert_eq!((c.vertical, c.normal), (5.0, 4.0));
    assert!(
        (flight_clear_height(3.0_f64, 4.0, 4.0, 5.0)
            .unwrap()
            .vertical
            - 2.0)
            .abs()
            < 1e-12
    );
    // the opening start that keeps a clear height gives back that clear height
    let x = headroom_opening_start(3.0_f64, 4.0, 5.0, 3.5).unwrap();
    assert!((flight_clear_height(3.0_f64, 4.0, x, 5.0).unwrap().vertical - 3.5).abs() < 1e-12);
    // a winder with the opening at the end of the turn loses the whole rise
    assert!((winder_clear_height(1.5_f64, 1.0, 1.5, 4.0).unwrap() - 3.0).abs() < 1e-12);
    // risers split over flights with no loss, landings are one fewer than flights
    let s = stair_landings(2.9_f64, 0.19, 1.5, 0.25, 1.0).unwrap();
    assert_eq!((s.risers, s.flights, s.landings), (16, 2, 1));
    assert_eq!((s.risers_longest, s.risers_shortest), (8, 8));
    assert!((s.total_run - (14.0 * 0.25 + 1.0)).abs() < 1e-12);
    let odd = stair_landings(2.9_f64, 0.2, 1.1, 0.25, 0.0).unwrap();
    assert_eq!(
        (
            odd.risers,
            odd.flights,
            odd.risers_longest,
            odd.risers_shortest
        ),
        (15, 3, 5, 5)
    );
    let uneven = stair_landings(3.0_f64, 0.25, 1.5, 0.25, 1.0).unwrap();
    assert_eq!(uneven.risers_longest + uneven.risers_shortest, 12);
    let single = stair_landings(1.0_f64, 0.25, 5.0, 0.25, 1.0).unwrap();
    assert_eq!(
        (single.flights, single.landings, single.landing_height),
        (1, 0, 1.0)
    );
}

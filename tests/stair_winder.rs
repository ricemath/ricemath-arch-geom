//! Winder tread geometry: oracle rows, independent route X, and properties.
use ricemath_arch_geom::stair_winder::winder_tread;
use ricemath_arch_geom::{Error, Float};

fn error_name(error: Error) -> &'static str {
    match error {
        Error::InvalidInput { name, .. } => name,
        Error::NotFinite => "NotFinite",
        other => panic!("unexpected error {other}"),
    }
}

fn replay_winder<T: Float>(text: &str) {
    let mut rows = text.lines().filter(|line| !line.starts_with('#'));
    assert_eq!(rows.next().unwrap().split('\t').count(), 10);
    let (mut values, mut errors) = (0, 0);
    for line in rows {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 10);
        assert_eq!((f[0], f[1]), ("winder_tread", "-"));
        let args: Vec<_> = f[3]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        assert_eq!(args.len(), 4);
        let got = winder_tread(args[0], args[1], args[2], args[3]);
        if f[5] != "-" {
            let want = f[5].strip_prefix("InvalidInput:").unwrap_or(f[5]);
            assert_eq!(error_name(got.unwrap_err()), want, "{line}");
            errors += 1;
            continue;
        }
        let r = got.unwrap();
        let fields = [r.narrow_width, r.walkline_width, r.wide_width, r.area];
        let y = fields[f[4].parse::<usize>().unwrap()].to_f64();
        let nums: Vec<f64> = f[6..].iter().map(|v| v.parse().unwrap()).collect();
        let (o, scale, k, x) = (nums[0], nums[1], nums[2], nums[3]);
        assert!(o.is_finite() && x.is_finite() && scale > 0.0 && k >= 16.0);
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!((y - o).abs() <= bound, "O: {line}, got {y}");
        assert!((y - x).abs() <= bound + (x - o).abs(), "X: {line}, got {y}");
        values += 1;
    }
    assert!(values > 100 && errors == 7, "{values} {errors}");
}

#[test]
fn winder_rows() {
    replay_winder::<f64>(include_str!("data/stair_winder.tsv"));
    replay_winder::<f32>(include_str!("data/stair_winder_f32.tsv"));
}

#[test]
fn winder_properties() {
    let t = winder_tread(core::f64::consts::FRAC_PI_2, 1.0, 3.0, 1.5).unwrap();
    assert!((t.narrow_width - 2.0).abs() < 1e-12);
    assert!((t.walkline_width - 5.0).abs() < 1e-12);
    assert!((t.wide_width - 8.0).abs() < 1e-12);
    // widths are linear in the distance from the pivot, so the walking line is a mean
    let mid = winder_tread(0.7_f64, 0.4, 1.0, 0.5).unwrap();
    assert!((mid.walkline_width - 0.5 * (mid.narrow_width + mid.wide_width)).abs() < 1e-12);
    // trapezoid area: mean width times the width of the stair
    let mean = 0.5 * (mid.narrow_width + mid.wide_width);
    assert!((mid.area - mean * 1.0).abs() < 1e-12);
    // a zero inner distance is a point at the pivot
    assert_eq!(
        winder_tread(1.0_f64, 0.0, 1.0, 0.5).unwrap().narrow_width,
        0.0
    );
}

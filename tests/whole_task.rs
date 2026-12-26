//! Whole-task records: worked examples, equality with the direct calls, and bad inputs.
use ricemath_arch_geom::stair_headroom::headroom_opening_start;
use ricemath_arch_geom::uncertain::Measured;
use ricemath_arch_geom::whole_task::{RoofKind, roof_areas, roof_areas_u, stair_design};
use ricemath_arch_geom::{
    Error, StairLimits, gable_end_area, roof_surface_area, slope_factor, stair_check, stair_layout,
};

fn limits() -> StairLimits<f64> {
    StairLimits {
        riser_min: 150.0,
        riser_max: 190.0,
        tread_min: 250.0,
        tread_max: 320.0,
        step_sum_min: 590.0,
        step_sum_max: 650.0,
    }
}

fn near(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "{a} vs {b}");
}

fn name(e: Error) -> &'static str {
    match e {
        Error::InvalidInput { name, .. } => name,
        Error::NotFinite => "NotFinite",
        other => panic!("unexpected {other}"),
    }
}

#[test]
fn stair_worked_examples() {
    let d = stair_design(2800.0, 175.0, 280.0, &limits(), 2500.0, 2000.0).unwrap();
    assert_eq!((d.layout.risers, d.layout.treads), (16, 15));
    near(d.layout.riser, 175.0);
    near(d.layout.total_run, 4200.0);
    near(d.layout.angle, 0.558_599_315_344);
    near(d.layout.nosing_line, 4_952.840_094_33);
    near(d.layout.step_sum, 630.0);
    near(d.opening_start.unwrap(), 750.0);
    assert!(d.all_ok);
    let d = stair_design(3000.0, 190.0, 250.0, &limits(), 2700.0, 2000.0).unwrap();
    assert_eq!(d.layout.risers, 16);
    near(d.layout.riser, 187.5);
    near(d.layout.total_run, 3750.0);
    near(d.layout.angle, 0.643_501_108_793);
    near(d.layout.nosing_line, 4687.5);
    near(d.layout.step_sum, 625.0);
    near(d.opening_start.unwrap(), 875.0);
}

#[test]
fn stair_equals_direct_calls() {
    let d = stair_design(2800.0, 175.0, 280.0, &limits(), 2500.0, 2000.0).unwrap();
    let l = stair_layout(2800.0, 175.0, 280.0).unwrap();
    assert_eq!(d.layout, l);
    assert_eq!(d.check, stair_check(l.riser, 280.0, &limits()).unwrap());
    let s = headroom_opening_start(2800.0, l.total_run, 2500.0, 2000.0).unwrap();
    assert_eq!(d.opening_start.unwrap().to_bits(), s.to_bits());
}

#[test]
fn stair_one_riser_has_no_opening_start() {
    let d = stair_design(100.0, 175.0, 280.0, &limits(), 2500.0, 2000.0).unwrap();
    assert_eq!(d.layout.treads, 0);
    assert_eq!(d.opening_start, None);
}

#[test]
fn stair_bad_inputs() {
    let l = limits();
    let bad = [f64::NAN, f64::INFINITY, 0.0, -1.0];
    for b in bad {
        assert_eq!(
            name(stair_design(b, 175.0, 280.0, &l, 2500.0, 2000.0).unwrap_err()),
            "total_rise"
        );
        assert_eq!(
            name(stair_design(2800.0, b, 280.0, &l, 2500.0, 2000.0).unwrap_err()),
            "max_riser"
        );
        assert_eq!(
            name(stair_design(2800.0, 175.0, b, &l, 2500.0, 2000.0).unwrap_err()),
            "tread"
        );
        assert_eq!(
            name(stair_design(2800.0, 175.0, 280.0, &l, b, 2000.0).unwrap_err()),
            "opening_height"
        );
        assert_eq!(
            name(stair_design(2800.0, 175.0, 280.0, &l, 2500.0, b).unwrap_err()),
            "min_clear"
        );
    }
    let mut bl = limits();
    bl.riser_max = f64::NAN;
    assert_eq!(
        name(stair_design(2800.0, 175.0, 280.0, &bl, 2500.0, 2000.0).unwrap_err()),
        "riser_max"
    );
    assert_eq!(
        name(stair_design(2800.0, 175.0, 280.0, &l, 1000.0, 2000.0).unwrap_err()),
        "min_clear"
    );
}

#[test]
fn roof_worked_examples() {
    let g = roof_areas(RoofKind::Gable, 10.0_f64, 8.0, 0.5, 0.5).unwrap();
    near(g.plan_area, 99.0);
    near(g.roof_area, 110.685_364_886);
    near(g.eave_length, 22.0);
    near(g.ridge_length, 11.0);
    near(g.rake_length, 20.124_611_797_5);
    near(g.hip_length, 0.0);
    near(g.gable_wall_area, 16.0);
    near(g.rise, 2.25);
    near(g.rafter_length, 5.031_152_949_37);
    let h = roof_areas(RoofKind::Hip, 12.0_f64, 8.0, 0.75, 0.5).unwrap();
    near(h.plan_area, 117.0);
    near(h.roof_area, 146.25);
    near(h.eave_length, 44.0);
    near(h.ridge_length, 4.0);
    near(h.rake_length, 0.0);
    near(h.hip_length, 28.814_059_068_4);
    near(h.gable_wall_area, 0.0);
    near(h.rise, 3.375);
    near(h.rafter_length, 5.625);
}

#[test]
fn gable_end_area_is_one_wall() {
    near(gable_end_area(8.0_f64, 0.5).unwrap(), 8.0);
}

#[test]
fn roof_equals_direct_calls() {
    let g = roof_areas(RoofKind::Gable, 10.0_f64, 8.0, 0.5, 0.5).unwrap();
    let f = slope_factor(0.5_f64).unwrap();
    assert_eq!(
        g.roof_area.to_bits(),
        roof_surface_area(99.0_f64, 0.5).unwrap().to_bits()
    );
    assert_eq!(
        g.gable_wall_area.to_bits(),
        (2.0 * gable_end_area(8.0_f64, 0.5).unwrap()).to_bits()
    );
    assert_eq!(g.rafter_length.to_bits(), (4.5 * f).to_bits());
}

#[test]
fn roof_bad_inputs() {
    for kind in [RoofKind::Gable, RoofKind::Hip] {
        for b in [f64::NAN, f64::INFINITY, 0.0, -1.0] {
            assert_eq!(
                name(roof_areas(kind, b, 8.0, 0.5, 0.5).unwrap_err()),
                "length"
            );
            assert_eq!(
                name(roof_areas(kind, 10.0, b, 0.5, 0.5).unwrap_err()),
                "width"
            );
            assert_eq!(
                name(roof_areas(kind, 10.0, 8.0, b, 0.5).unwrap_err()),
                "pitch"
            );
        }
        for b in [f64::NAN, f64::INFINITY, -1.0] {
            assert_eq!(
                name(roof_areas(kind, 10.0, 8.0, 0.5, b).unwrap_err()),
                "overhang"
            );
        }
        assert!(roof_areas(kind, 10.0, 8.0, 0.5, 0.0).is_ok());
    }
    assert_eq!(
        name(roof_areas(RoofKind::Hip, 7.0, 8.0, 0.5, 0.5).unwrap_err()),
        "length"
    );
    assert!(roof_areas(RoofKind::Gable, 7.0, 8.0, 0.5, 0.5).is_ok());
    assert!(roof_areas(RoofKind::Gable, 1e308, 1e308, 0.5, 0.0).is_err());
}

#[test]
fn roof_u_nominal_and_derivative() {
    let m = |v: f64| Measured::new(v, 0.01).unwrap();
    let u = roof_areas_u(RoofKind::Hip, m(12.0), m(8.0), m(0.75), m(0.5)).unwrap();
    let p = roof_areas(RoofKind::Hip, 12.0_f64, 8.0, 0.75, 0.5).unwrap();
    assert_eq!(u.roof_area.unwrap().value.to_bits(), p.roof_area.to_bits());
    // plan_area = (length + 2o)(width + 2o): variance from the four inputs, o shared.
    let (l, w) = (13.0_f64, 9.0_f64);
    let var =
        (w * 0.01_f64).powi(2) + (l * 0.01_f64).powi(2) + ((2.0 * w + 2.0 * l) * 0.01_f64).powi(2);
    near(u.plan_area.unwrap().std_dev, var.sqrt());
}

fn fields_of(name: &str, a: &[f64]) -> Result<Vec<f64>, Error> {
    if name == "stair_design" {
        let l = StairLimits {
            riser_min: a[3],
            riser_max: a[4],
            tread_min: a[5],
            tread_max: a[6],
            step_sum_min: a[7],
            step_sum_max: a[8],
        };
        let d = stair_design(a[0], a[1], a[2], &l, a[9], a[10])?;
        let g = d.layout;
        Ok(vec![
            f64::from(g.risers),
            g.riser,
            f64::from(g.treads),
            g.total_run,
            g.angle,
            g.nosing_line,
            g.step_sum,
            f64::from(u8::from(d.all_ok)),
            d.opening_start.unwrap_or(0.0),
        ])
    } else {
        let kind = if a[0] == 0.0 {
            RoofKind::Gable
        } else {
            RoofKind::Hip
        };
        let r = roof_areas(kind, a[1], a[2], a[3], a[4])?;
        Ok(vec![
            r.plan_area,
            r.roof_area,
            r.eave_length,
            r.ridge_length,
            r.rake_length,
            r.hip_length,
            r.gable_wall_area,
            r.rise,
            r.rafter_length,
        ])
    }
}

#[test]
fn oracle_rows_replay() {
    let text = include_str!("data/whole_task.tsv");
    let mut checked = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        let args: Vec<f64> = c[3].split(',').map(|v| v.parse().unwrap()).collect();
        let result = fields_of(c[0], &args);
        if let Some(arg) = c[5].strip_prefix("InvalidInput:") {
            assert_eq!(name(result.unwrap_err()), arg, "{line}");
            continue;
        }
        let index: usize = c[4].parse().unwrap();
        let (o, scale, k): (f64, f64, f64) = (
            c[6].parse().unwrap(),
            c[7].parse().unwrap(),
            c[8].parse().unwrap(),
        );
        let y = result.unwrap()[index];
        assert!((y - o).abs() <= k * f64::EPSILON * scale, "{line}: {y}");
        checked += 1;
    }
    assert!(checked > 60);
}

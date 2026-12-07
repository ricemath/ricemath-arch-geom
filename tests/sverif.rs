//! Independent release verification and recorded counterexamples.
mod common;
use ricemath_arch_geom::{Error, Float, pitch_angle, slope_factor};

#[test]
fn original_pitch_routes_remain_green() {
    fn run<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
        Ok(vec![pitch_angle(c.arg(0), c.arg(1))?])
    }
    common::replay::<f64, _>("pitch_angle", "-", run);
    common::replay::<f32, _>("pitch_angle", "-", run);
}

#[test]
fn signed_zero_and_error_variants() {
    assert_eq!(slope_factor(-0.0_f64), Ok(1.0));
    assert_eq!(slope_factor(-0.0_f32), Ok(1.0));
    assert!(matches!(
        pitch_angle(f64::NAN, 0.0),
        Err(Error::InvalidInput { name: "rise", .. })
    ));
    assert!(matches!(
        ricemath_arch_geom::rafter_length(f32::MAX, 2.0),
        Err(Error::NotFinite)
    ));
}

#[test]
fn fresh_points_are_present() {
    let data = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    ))
    .unwrap();
    assert!(data.starts_with("# generator: tools/sverif/fresh_points.py"));
    assert!(data.lines().count() > 100);
}

#[rustfmt::skip]
fn evaluate<T: Float>(name: &str, a: &[T]) -> Result<Vec<T>, Error> { use ricemath_arch_geom::{arc, polygon, ramp, roof, shade, stair, volume}; macro_rules! scalar { ($f:path, $($i:literal),+) => { Ok(vec![$f($(a[$i]),+)?]) }; } macro_rules <<cut 88 chars by kit>>
    match name {
        "pitch_angle" => scalar!(pitch_angle, 0, 1),
        "pitch_from_angle" => scalar!(ricemath_arch_geom::pitch_from_angle, 0),
        "slope_factor" => scalar!(slope_factor, 0),
        "rafter_length" => scalar!(ricemath_arch_geom::rafter_length, 0, 1),
        "prismoidal_volume" => scalar!(volume::prismoidal_volume, 0, 1, 2, 3),
        "average_end_area_volume" => scalar!(volume::average_end_area_volume, 0, 1, 2),
        "frustum_volume" => scalar!(volume::frustum_volume, 0, 1, 2),
        "cone_frustum_volume" => scalar!(volume::cone_frustum_volume, 0, 1, 2),
        "spherical_cap_volume" => scalar!(volume::spherical_cap_volume, 0, 1),
        "roof_surface_area" => scalar!(roof::roof_surface_area, 0, 1),
        "gable_end_area" => scalar!(roof::gable_end_area, 0, 1),
        "resultant_slope" => scalar!(ramp::resultant_slope, 0, 1),
        "overhang_shade" => scalar!(shade::overhang_shade, 0, 1, 2, 3),
        "overhang_projection" => scalar!(shade::overhang_projection, 0, 1, 2, 3),
        "fin_shade" => scalar!(shade::fin_shade, 0, 1, 2, 3),
        "arc_from_chord_rise" => { record!(arc::arc_from_chord_rise(a[0],a[1]); radius, angle, chord, rise, arc_length, area) } "arc_from_radius_angle" => { record!(arc::arc_from_radius_angle(a[0],a[1]); radius, angle, chord, rise, arc_leng <<cut 563 chars by kit>>
        "polygon_with_holes_props" => { let rings: Vec<_> = a.chunks_exact(8).map(|r| r.chunks_exact(2).map(|v| [v[0],v[1]]).collect::<Vec<_>>()).collect(); record!(polygon::polygon_with_holes_props(&rings[0], &[rings[1].as_slice()]); area, <<cut 35 chars by kit>>
        "grid_volume" => Ok(vec![volume::grid_volume( &a[4..], a[0].to_count().unwrap() as usize, a[1], a[2], a[3], )?]),
        "truncated_prism_volume" => Ok(vec![volume::truncated_prism_volume( &[[a[0], a[1]], [a[2], a[3]], [a[4], a[5]]], [a[6], a[7], a[8]], )?]),
        "polygon_props" | "polygon_volume_under_plane" => { let start = usize::from(name == "polygon_volume_under_plane") * 3; let points: Vec<_> = a[start..].chunks_exact(2).map(|v| [v[0], v[1]]).collect(); if start == 0 { record!(polygon: <<cut 1399 chars by kit>>

fn fresh<T: Float>(kind: &str) {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    ))
    .unwrap();
    let mut counts = std::collections::BTreeMap::new();
    for line in text.lines().filter(|l| l.starts_with(kind)) {
        let f: Vec<_> = line.split('\t').collect();
        if f[3] == "0" {
            *counts.entry(f[1]).or_insert(0) += 1;
        }
        let a: Vec<_> = f[2]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let values = evaluate(f[1], &a).unwrap_or_else(|e| panic!("{line}: {e:?}"));
        let y = values[f[3].parse::<usize>().unwrap()].to_f64();
        let x: f64 = f[5].parse().unwrap();
        let bound =
            f[6].parse::<f64>().unwrap() * T::EPSILON.to_f64() * f[7].parse::<f64>().unwrap();
        let bound = bound + f[8].parse::<f64>().unwrap();
        assert!(
            accepts(f[1], f[3].parse().unwrap(), y, x, bound),
            "{line}: actual {y:.17e}, bound {bound:e}"
        );
    }
    assert_eq!(counts.len(), 32);
    assert!(counts.values().all(|n| *n == 3));
}
#[test]
fn fresh_route_x_both_types() {
    fresh::<f64>("f64");
    fresh::<f32>("f32");
}

fn discrete(name: &str, index: usize) -> bool {
    match name {
        "stair_layout" | "spiral_stair_layout" => index == 0 || index == 2,
        "ramp_layout" => index == 0,
        "shadow_angles" => index == 2,
        "ramp_check" | "stair_check" => true,
        _ => false,
    }
}

// Replay and rejection evidence use the same decision for each generated row.
fn accepts(name: &str, index: usize, got: f64, want: f64, bound: f64) -> bool {
    if discrete(name, index) {
        (got - want).abs() <= 0.0
    } else {
        (got - want).abs() <= bound
    }
}

fn reject<T: Float>(kind: &str) {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    ))
    .unwrap();
    let (mut discrete_rows, mut bounded_rows) = (0, 0);
    for line in text.lines().filter(|l| l.starts_with(kind)) {
        let f: Vec<_> = line.split('\t').collect();
        let index = f[3].parse::<usize>().unwrap();
        let a: Vec<_> = f[2]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let y = evaluate(f[1], &a).unwrap()[index].to_f64();
        let x: f64 = f[5].parse().unwrap();
        let bound =
            f[6].parse::<f64>().unwrap() * T::EPSILON.to_f64() * f[7].parse::<f64>().unwrap()
                + f[8].parse::<f64>().unwrap();
        let accepts = |got: f64| accepts(f[1], index, got, x, bound);
        assert!(accepts(y), "{line}");
        if discrete(f[1], index) {
            discrete_rows += 1;
            assert_eq!(y, x, "{line}: discrete result must be exact");
            assert_eq!(y, y.round(), "{line}: count or flag must be integral");
            for delta in [1.0, -1.0, 0.5, -0.5, f64::EPSILON * x.abs().max(1.0)] {
                assert!(
                    !accepts(x + delta),
                    "{line}: accepted discrete perturbation {delta}"
                );
            }
        } else {
            bounded_rows += 1;
            assert!(!accepts(x + 2.0 * bound), "{line}");
            assert!(!accepts(x - 2.0 * bound), "{line}");
            assert!(accepts(x + 0.5 * bound), "{line}");
            assert!(!accepts(f64::NAN), "{line}");
            assert!(!accepts(f64::INFINITY), "{line}");
        }
    }
    assert!(discrete_rows > 0 && bounded_rows > 0);
}

#[test]
fn perturbed_discrete_and_bounded_rows_are_rejected() {
    reject::<f64>("f64");
    reject::<f32>("f32");
}

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 1986 bytes)

#[test]
fn documented_scope_and_provenance_agree() {
    let root = env!("CARGO_MANIFEST_DIR");
    let read = |p: &str| std::fs::read_to_string(format!("{root}/{p}")).unwrap();
    let plan = read("PLAN.md");
    let later = plan.split("## Later (not 0.1)").nth(1).unwrap();
    let later = later.split("\n## ").next().unwrap();
    for done in ["polygons with holes", "finite overhangs", "earthwork grids"] {
        assert!(!later.contains(done), "{done} is implemented, not later");
    }
    let provenance = read("PROVENANCE.md");
    let generator = read("tools/oracle/gen_grid_volume.py");
    assert!(generator.contains("scipy.integrate import trapezoid"));
    assert!(provenance.contains("scipy.integrate.trapezoid"));
    assert!(read("src/lib.rs").contains("Evaluation policy (D45)"));
}

type Keys = std::collections::BTreeSet<(String, Vec<u64>)>;

fn rows(kind: &str) -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    ))
    .unwrap();
    text.lines()
        .filter(|l| l.starts_with(kind))
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

fn rounded<T: Float>(args: &str) -> Vec<u64> {
    args.split(',')
        .map(|v| T::from_f64(v.parse().unwrap()).to_f64().to_bits())
        .collect()
}

#[test]
fn fresh_inputs_are_distinct_per_function_both_types() {
    fn run<T: Float>(kind: &str) {
        let mut seen = Keys::new();
        let mut counts = std::collections::BTreeMap::new();
        for f in rows(kind).iter().filter(|f| f[3] == "0") {
            assert!(seen.insert((f[1].clone(), rounded::<T>(&f[2]))), "{}", f[1]);
            *counts.entry(f[1].clone()).or_insert(0) += 1;
        }
        assert_eq!(counts.len(), 32);
        assert!(counts.values().all(|n| (3..=6).contains(n)));
    }
    run::<f64>("f64");
    run::<f32>("f32");
}

#[test]
fn fresh_inputs_are_not_in_any_fixture_both_types() {
    fn run<T: Float>(kind: &str) {
        let mut old = Keys::new();
        for dir in ["fixtures", "data"] {
            let path = format!("{}/tests/{dir}", env!("CARGO_MANIFEST_DIR"));
            let Ok(entries) = std::fs::read_dir(path) else {
                continue;
            };
            for e in entries
                .flatten()
                .filter(|e| e.path().extension().is_some_and(|x| x == "tsv"))
            {
                for line in std::fs::read_to_string(e.path()).unwrap().lines() {
                    let f: Vec<_> = line.split('\t').collect();
                    if line.starts_with('#') || f.len() != 10 || f[0] == "function" {
                        continue;
                    }
                    let args = f[3].replace(';', ",");
                    let parts: Vec<_> = args.split(',').filter(|v| !v.is_empty()).collect();
                    if !parts.is_empty() && parts.iter().all(|v| v.parse::<f64>().is_ok()) {
                        old.insert((f[0].to_string(), rounded::<T>(&parts.join(","))));
                    }
                }
            }
        }
        for f in rows(kind).iter().filter(|f| f[3] == "0") {
            assert!(
                !old.contains(&(f[1].clone(), rounded::<T>(&f[2]))),
                "reused: {}",
                f[1]
            );
        }
    }
    run::<f64>("f64");
    run::<f32>("f32");
}

#[test]
fn boundary_errors_name_the_argument_both_types() {
    fn run<T: Float>() {
        let nan = T::from_f64(f64::NAN);
        let one = T::from_f64(1.0);
        assert!(matches!(
            pitch_angle(nan, one),
            Err(Error::InvalidInput { name: "rise", .. })
        ));
        assert!(matches!(
            pitch_angle(one, nan),
            Err(Error::InvalidInput { name: "run", .. })
        ));
        assert!(slope_factor(nan).is_err());
        assert!(slope_factor(T::from_f64(f64::INFINITY)).is_err());
        assert_eq!(pitch_angle(T::from_f64(0.0), one).unwrap().to_f64(), 0.0);
    }
    run::<f64>();
    run::<f32>();
}

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 1986 bytes)

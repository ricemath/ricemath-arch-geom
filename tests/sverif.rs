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
fn evaluate<T: Float>(name: &str, a: &[T]) -> Result<Vec<T>, Error> { use ricemath_arch_geom::{arc, polygon, ramp, roof, shade, stair, volume}; macro_rules! scalar { ($f:path, $($i:literal),+) => { Ok(vec![$f($(a[$i]),+)?]) }; } macro_rules! record { ($v:expr; $($field:ident),+) => {{ let v = $v?; Ok(vec![$(v.$field),+]) }}; }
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
        "arc_from_chord_rise" => { record!(arc::arc_from_chord_rise(a[0],a[1]); radius, angle, chord, rise, arc_length, area) } "arc_from_radius_angle" => { record!(arc::arc_from_radius_angle(a[0],a[1]); radius, angle, chord, rise, arc_length, area) } "hip_valley" => { record!(roof::hip_valley(a[0],a[1],a[2]); plan_length, length, pitch, plan_angle, dihedral) } "hip_valley_at_corner" => { record!(roof::hip_valley_at_corner(a[0],a[1],a[2],a[3]); plan_length, length, pitch, plan_angle, dihedral) } "curved_ramp_slopes" => { record!(ramp::curved_ramp_slopes(a[0],a[1],a[2],a[3]); inner, centre, outer, centre_length) } "finite_overhang_shade" => { let plate = shade::FiniteOverhang {projection:a[0],gap:a[3],left:a[4],right:a[5]}; Ok(vec![shade::finite_overhang_shade(&plate,a[1],a[2],a[6],a[7])?]) },
        "polygon_with_holes_props" => { let rings: Vec<_> = a.chunks_exact(8).map(|r| r.chunks_exact(2).map(|v| [v[0],v[1]]).collect::<Vec<_>>()).collect(); record!(polygon::polygon_with_holes_props(&rings[0], &[rings[1].as_slice()]); area, signed_area, perimeter, cx, cy) },
        "grid_volume" => Ok(vec![volume::grid_volume( &a[4..], a[0].to_count().unwrap() as usize, a[1], a[2], a[3], )?]),
        "truncated_prism_volume" => Ok(vec![volume::truncated_prism_volume( &[[a[0], a[1]], [a[2], a[3]], [a[4], a[5]]], [a[6], a[7], a[8]], )?]),
        "polygon_props" | "polygon_volume_under_plane" => { let start = usize::from(name == "polygon_volume_under_plane") * 3; let points: Vec<_> = a[start..].chunks_exact(2).map(|v| [v[0], v[1]]).collect(); if start == 0 { record!(polygon::polygon_props(&points); area, signed_area, perimeter, cx, cy) } else { Ok(vec![polygon::polygon_volume_under_plane( &points, a[0], a[1], a[2], )?]) } } "shadow_angles" => { let v = shade::shadow_angles(a[0], a[1], a[2])?; Ok(vec![ v.horizontal, v.vertical, T::from_u32(u32::from(v.facing)), ]) } "stair_layout" => { let v = stair::stair_layout(a[0], a[1], a[2])?; Ok(vec![ T::from_u32(v.risers), v.riser, T::from_u32(v.treads), v.total_run, v.angle, v.nosing_line, v.step_sum, ]) } "spiral_stair_layout" => { let v = stair::spiral_stair_layout(a[0], a[1], a[2], a[3])?; Ok(vec![ T::from_u32(v.risers), v.riser, T::from_u32(v.treads), v.tread_angle, v.walkline_tread, v.walkline_angle, v.rise_per_turn, ]) } "ramp_layout" => { let v = ramp::ramp_layout(a[0], a[1], a[2], a[3])?; Ok(vec![ T::from_u32(v.runs), v.run_rise, v.run_length, v.slope_length, v.total_length, v.angle, ]) } "ramp_check" => { let v = ramp::ramp_check(a[0], a[1], a[2], a[3])?; Ok([v.slope_ok, v.rise_ok, v.all_ok()] .map(|b| T::from_u32(u32::from(b))) .to_vec()) } "stair_check" => { let limits = stair::StairLimits { riser_min: a[2], riser_max: a[3], tread_min: a[4], tread_max: a[5], step_sum_min: a[6], step_sum_max: a[7], }; let v = stair::stair_check(a[0], a[1], &limits)?; Ok([v.riser_ok, v.tread_ok, v.step_sum_ok, v.all_ok()] .map(|b| T::from_u32(u32::from(b))) .to_vec()) } _ => panic!("unknown function {name}"), } }

fn fresh<T: Float>(kind: &str) {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    ))
    .unwrap();
    let mut counts = std::collections::BTreeMap::new();
    let mut coverage = std::collections::BTreeMap::new();
    for line in text.lines().filter(|l| l.starts_with(kind)) {
        let f: Vec<_> = line.split('\t').collect();
        if f[3] == "0" {
            *counts.entry(f[1]).or_insert(0) += 1;
        }
        let width = check_fresh_row::<T>(&f);
        let fields = coverage.entry(f[1]).or_insert_with(|| vec![0; width]);
        fields[f[3].parse::<usize>().unwrap()] += 1;
    }
    assert_eq!(counts.len(), 32);
    assert!(counts.values().all(|n| *n == 3));
    for (name, fields) in coverage {
        assert!(fields.iter().all(|n| *n == 3), "{name}: {fields:?}");
    }
}
// Parse and evaluate the same row in replay and oracle-mutation evidence.
fn check_fresh_row<T: Float>(f: &[&str]) -> usize {
    let line = f.join("\t");
    let a: Vec<_> = f[2]
        .split(',')
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect();
    let values = evaluate(f[1], &a).unwrap_or_else(|e| panic!("{line}: {e:?}"));
    let y = values[f[3].parse::<usize>().unwrap()].to_f64();
    let o: f64 = f[4].parse().expect("fresh rows require a numeric O oracle");
    assert!(o.is_finite(), "{line}: O must be finite");
    let x: f64 = f[5].parse().unwrap();
    let bound = f[6].parse::<f64>().unwrap() * T::EPSILON.to_f64() * f[7].parse::<f64>().unwrap();
    assert!(
        accepts(f[1], f[3].parse().unwrap(), y, o, bound),
        "{line}: O actual {y:.17e}, oracle {o:.17e}, bound {bound:e}"
    );
    let bound = bound + f[8].parse::<f64>().unwrap();
    assert!(
        accepts(f[1], f[3].parse().unwrap(), y, x, bound),
        "{line}: actual {y:.17e}, bound {bound:e}"
    );
    values.len()
}
#[test]
fn fresh_routes_o_and_x_both_types() {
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

// Given each generated output field, when its X oracle is perturbed beyond the row
// bound (or by a fractional count/flag), then the replay assertion must fail.
#[test]
fn perturbed_oracles_fail_the_fresh_replay_assertion() {
    fn run<T: Float>(kind: &str) {
        let mut seen = std::collections::BTreeSet::new();
        for row in rows(kind) {
            if !seen.insert((row[1].clone(), row[3].clone())) {
                continue;
            }
            let index = row[3].parse().unwrap();
            let want: f64 = row[5].parse().unwrap();
            let bound = row[6].parse::<f64>().unwrap()
                * T::EPSILON.to_f64()
                * row[7].parse::<f64>().unwrap()
                + row[8].parse::<f64>().unwrap();
            for direction in [-1.0, 1.0] {
                let mut changed = row.clone();
                let delta = if discrete(&row[1], index) {
                    0.5
                } else {
                    4.0 * bound
                };
                changed[5] = (want + direction * delta).to_string();
                let fields: Vec<_> = changed.iter().map(String::as_str).collect();
                assert!(
                    std::panic::catch_unwind(|| check_fresh_row::<T>(&fields)).is_err(),
                    "{kind} {} field {index}: accepted changed X oracle",
                    row[1]
                );
            }
        }
        assert!(!seen.is_empty());
    }
    run::<f64>("f64");
    run::<f32>("f32");
}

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
    // PROVENANCE.md is joined from PROVENANCE.d/ and is not in git.
    let shown = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "PROVENANCE.md"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        shown.status.success(),
        "tools/parts.py --show PROVENANCE.md failed"
    );
    let provenance = String::from_utf8(shown.stdout).unwrap();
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

fn original_case<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
    let args: Vec<_> = (0..c.arg_count()).map(|i| c.arg(i)).collect();
    evaluate(&c.function, &args)
}

// Given original count rows (including large counts), when one count changes by
// one or a representable fraction, then common replay reports that field as failed.
#[test]
fn common_replay_rejects_inexact_counts() {
    fn run<T: Float>() {
        for (name, index) in [("stair_layout", 0), ("stair_layout", 2), ("ramp_layout", 0)] {
            common::replay::<T, _>(name, "-", original_case);
            for large_only in [true, false] {
                if large_only && name == "ramp_layout" {
                    continue;
                }
                for direction in [-1.0, 1.0] {
                    for fractional in [false, true] {
                        let mut changed = 0;
                        let failure =
                            std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
                                common::replay::<T, _>(name, "-", |c| {
                                    let mut values = original_case::<T>(c)?;
                                    if c.index == index && (!large_only || c.o > 1e6) {
                                        let delta = if fractional {
                                            T::EPSILON.to_f64() * c.o.abs().max(1.0)
                                        } else {
                                            1.0
                                        };
                                        values[index] = T::from_f64(c.o + direction * delta);
                                        changed += 1;
                                    }
                                    Ok(values)
                                });
                            }));
                        assert!(changed > 0, "{name} field {index}: no mutation");
                        let failure = failure.expect_err("accepted an inexact count");
                        let message = failure.downcast_ref::<String>().unwrap();
                        assert!(message.contains("failed rows"), "{message}");
                        assert!(
                            message.contains(&format!("index={index}: route O:")),
                            "{message}"
                        );
                        assert!(
                            message.contains(&format!("index={index}: route X:")),
                            "{message}"
                        );
                    }
                }
            }
        }
    }
    run::<f32>();
    run::<f64>();
}

// Given original flag rows, when a flag is flipped or changed by a representable
// fraction, then common replay rejects it, with unchanged results as controls.
#[test]
fn common_replay_rejects_flipped_and_fractional_flags() {
    fn run<T: Float>() {
        for (name, width) in [("stair_check", 4), ("ramp_check", 3), ("shadow_angles", 3)] {
            common::replay::<T, _>(name, "-", original_case);
            for index in 0..width {
                if name == "shadow_angles" && index != 2 {
                    continue;
                }
                for flip in [false, true] {
                    let mut changed = 0;
                    let failure = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
                        common::replay::<T, _>(name, "-", |c| {
                            let mut values = original_case::<T>(c)?;
                            if c.index == index {
                                values[index] = T::from_f64(if flip {
                                    1.0 - c.o
                                } else {
                                    c.o + T::EPSILON.to_f64()
                                });
                                changed += 1;
                            }
                            Ok(values)
                        });
                    }));
                    assert!(changed > 0, "{name} field {index}: no mutation");
                    let failure = failure.expect_err("accepted an inexact flag");
                    let message = failure.downcast_ref::<String>().unwrap();
                    assert!(
                        message.contains(&format!("index={index}: route O:")),
                        "{message}"
                    );
                    assert!(
                        message.contains(&format!("index={index}: route X:")),
                        "{message}"
                    );
                }
            }
        }
    }
    run::<f64>();
    run::<f32>();
}

// Given fresh rows with O, when O is moved beyond its bound, replay must fail.
#[test]
fn perturbed_o_oracles_fail_the_fresh_replay_assertion() {
    fn run<T: Float>(kind: &str) {
        for mut row in rows(kind) {
            let want: f64 = row[4].parse().expect("fresh rows require O");
            let index = row[3].parse().unwrap();
            let bound = row[6].parse::<f64>().unwrap()
                * T::EPSILON.to_f64()
                * row[7].parse::<f64>().unwrap();
            row[4] = (want
                + if discrete(&row[1], index) {
                    0.5
                } else {
                    4.0 * bound
                })
            .to_string();
            let fields: Vec<_> = row.iter().map(String::as_str).collect();
            assert!(std::panic::catch_unwind(|| check_fresh_row::<T>(&fields)).is_err());
        }
    }
    run::<f64>("f64");
    run::<f32>("f32");
}

/// One public item with its joined doc text.
struct DocItem {
    file: String,
    decl: String,
    doc: String,
}

/// Public items of a source text: a `pub` declaration with the doc lines above it.
/// Text from `#[cfg(test)]` on is skipped.
fn public_items(file: &str, text: &str) -> Vec<DocItem> {
    let mut items = Vec::new();
    let mut doc = String::new();
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with("#[cfg(test)]") {
            break;
        }
        if let Some(d) = t.strip_prefix("///") {
            doc.push_str(d);
            doc.push('\n');
        } else if !(t.starts_with("#[") || t.starts_with("//")) {
            let public =
                t.starts_with("pub ") && !t.starts_with("pub(") && !t.starts_with("pub use");
            let method = t.starts_with("fn ") && !doc.is_empty();
            if public || method {
                items.push(DocItem {
                    file: file.into(),
                    decl: t.into(),
                    doc: doc.clone(),
                });
            }
            doc.clear();
        }
    }
    items
}

/// Names of the contract lines that the doc text lacks.
fn doc_gaps(doc: &str) -> Vec<&'static str> {
    let d = doc.to_lowercase();
    let has = |keys: &[&str]| keys.iter().any(|k| d.contains(k));
    let mut gaps = Vec::new();
    if !has(&["unit", "radian", "dimensionless", "metre"]) {
        gaps.push("units");
    }
    if !has(&[
        "range",
        "finite",
        "positive",
        "`[",
        "non-negative",
        "nonnegative",
    ]) {
        gaps.push("range");
    }
    if !has(&["```", "example"]) {
        gaps.push("example");
    }
    if !has(&["citation", "read: none", "cited"]) {
        gaps.push("citation status");
    }
    if !has(&["f32", "evaluation policy", "caller's type"]) {
        gaps.push("f32 policy");
    }
    gaps
}

fn source_items() -> Vec<DocItem> {
    let root = env!("CARGO_MANIFEST_DIR");
    let mut all = Vec::new();
    for entry in std::fs::read_dir(format!("{root}/src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&path).unwrap();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            all.extend(public_items(&name, &text));
        }
    }
    all
}

#[test]
fn every_public_item_states_the_documentation_contract() {
    use core::fmt::Write;
    let items = source_items();
    assert!(items.len() > 100, "scanner found {} items", items.len());
    let mut report = String::new();
    let mut open = 0_usize;
    for i in &items {
        let gaps = doc_gaps(&i.doc);
        if !gaps.is_empty() {
            open += 1;
            writeln!(report, "{}: {} lacks {gaps:?}", i.file, i.decl).unwrap();
        }
    }
    assert_eq!(
        open,
        0,
        "{open} of {} public items lack a contract line\n{report}",
        items.len()
    );
}

#[test]
fn doc_check_fails_when_one_line_is_removed() {
    let full = "Unit: radians.\nRange: finite.\nExample: see tests.\nCitation: none.\nEvaluated in f32 and f64.\n";
    assert_eq!(doc_gaps(full), Vec::<&str>::new());
    let want = ["units", "range", "example", "citation status", "f32 policy"];
    for (n, name) in want.iter().enumerate() {
        let kept: Vec<&str> = full
            .lines()
            .enumerate()
            .filter(|(k, _)| *k != n)
            .map(|(_, l)| l)
            .collect();
        let cut = kept.join("\n");
        assert_eq!(doc_gaps(&cut), vec![*name], "removing line {n}");
    }
}

// D3 matrix: every argument of every function, both types, NaN and infinity.
fn first_args<T: Float>(name: &str) -> Vec<T> {
    let all = rows("f64");
    let row = all.iter().find(|r| r[1] == name).unwrap();
    row[2]
        .split(',')
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}

fn names_of() -> Vec<String> {
    let mut names: Vec<String> = rows("f64").iter().map(|r| r[1].clone()).collect();
    names.dedup();
    names
}

fn poisoned_name<T: Float>(name: &str, base: &[T], at: &[usize], bad: f64) -> &'static str {
    let mut a = base.to_vec();
    for &i in at {
        a[i] = T::from_f64(bad);
    }
    match evaluate(name, &a) {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{name} {at:?} {bad}: expected InvalidInput, got {other:?}"),
    }
}

#[test]
fn d3_every_argument_rejects_non_finite_in_order_both_types() {
    fn run<T: Float>() {
        let names = names_of();
        assert_eq!(names.len(), 32);
        for name in names {
            let base = first_args::<T>(&name);
            assert!(evaluate(&name, &base).is_ok(), "{name}");
            let last = base.len() - 1;
            // grid_volume reads its first value as a count.
            let start = usize::from(name == "grid_volume");
            for i in start..base.len() {
                for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                    let one = poisoned_name(&name, &base, &[i], bad);
                    // An earlier bad argument is reported before a later one.
                    // These take their slice first, after the scalars in the row.
                    if i < last
                        && !matches!(name.as_str(), "grid_volume" | "polygon_volume_under_plane")
                    {
                        assert_eq!(one, poisoned_name(&name, &base, &[i, last], bad), "{name}");
                    }
                }
            }
        }
    }
    run::<f64>();
    run::<f32>();
}

#[test]
fn d4_vertex_slices_reject_short_and_zero_area_both_types() {
    fn run<T: Float>() {
        let p = |x: f64, y: f64| [T::from_f64(x), T::from_f64(y)];
        let short = [p(0.0, 0.0), p(1.0, 0.0)];
        assert!(ricemath_arch_geom::polygon::polygon_props(&short).is_err());
        let line = [p(0.0, 0.0), p(1.0, 1.0), p(2.0, 2.0)];
        assert!(ricemath_arch_geom::polygon::polygon_props(&line).is_err());
        let ok = [p(0.0, 0.0), p(1.0, 0.0), p(0.0, 1.0)];
        assert!(ricemath_arch_geom::polygon::polygon_props(&ok).is_ok());
        let one = T::ONE;
        let zero = T::from_f64(0.0);
        assert!(ricemath_arch_geom::stair::stair_layout(zero, one, one).is_err());
        assert!(ricemath_arch_geom::stair::stair_layout(T::from_f64(-1.0), one, one).is_err());
        assert!(ricemath_arch_geom::rafter_length(zero, zero).is_err());
    }
    run::<f64>();
    run::<f32>();
}

#[test]
fn d5_flags_and_counts_are_exact_in_every_item_both_types() {
    fn run<T: Float>() {
        for name in ["ramp_check", "stair_check"] {
            let v = evaluate(name, &first_args::<T>(name)).unwrap();
            let (flags, all) = v.split_at(v.len() - 1);
            assert!(flags.iter().all(|f| f.to_f64().to_bits() == 0 || f.to_f64().to_bits() == 1.0_f64.to_bits()));
            let want = flags
                .iter()
                .all(|f| f.to_f64().to_bits() == 1.0_f64.to_bits());
            assert_eq!(
                all[0].to_f64().to_bits() == 1.0_f64.to_bits(),
                want,
                "{name}"
            );
        }
        for (name, count_fields) in [
            ("stair_layout", &[0usize, 2][..]),
            ("spiral_stair_layout", &[0, 2]),
            ("ramp_layout", &[0]),
        ] {
            let v = evaluate(name, &first_args::<T>(name)).unwrap();
            for &i in count_fields {
                let n = v[i].to_f64();
                assert!(
                    n >= 0.0 && n.to_bits() == n.floor().to_bits(),
                    "{name}[{i}] = {n}"
                );
            }
        }
    }
    run::<f64>();
    run::<f32>();
}

#[test]
fn spiral_stair_replay_covers_every_field_both_types() {
    fn run<T: Float>() {
        for r in rows("f64").iter().filter(|r| r[1] == "spiral_stair_layout") {
            let fields: Vec<&str> = r.iter().map(String::as_str).collect();
            assert_eq!(check_fresh_row::<T>(&fields), 7);
        }
    }
    for kind in ["f64", "f32"] {
        let mut seen = [0usize; 7];
        for r in rows(kind).iter().filter(|r| r[1] == "spiral_stair_layout") {
            seen[r[3].parse::<usize>().unwrap()] += 1;
        }
        assert!(seen.iter().all(|n| *n > 0), "{kind}: {seen:?}");
    }
    run::<f64>();
    run::<f32>();
}

// D3.1-D3.22 extreme values: each argument of each function takes zero, signed zero,
// a negative value, the smallest subnormal and the largest finite value, in both types.
// The result is InvalidInput, NotFinite, or finite output; never a NaN or infinity.
#[test]
fn d3_extreme_values_give_error_or_finite_result_both_types() {
    fn run<T: Float>() {
        let extremes = [0.0, -0.0, -1.0, f64::from_bits(1), f64::MAX];
        for name in names_of() {
            let base = first_args::<T>(&name);
            let start = usize::from(name == "grid_volume");
            for i in start..base.len() {
                for v in extremes {
                    let mut a = base.clone();
                    // The value is rounded to the target type; f32 saturates or underflows.
                    a[i] = T::from_f64(v);
                    match evaluate(&name, &a) {
                        Ok(out) => {
                            assert!(out.iter().all(|x| x.to_f64().is_finite()), "{name} {i} {v}")
                        }
                        Err(Error::InvalidInput { .. } | Error::NotFinite { .. }) => {}
                        Err(e) => panic!("{name} {i} {v}: unexpected {e:?}"),
                    }
                }
            }
        }
    }
    run::<f64>();
    run::<f32>();
}

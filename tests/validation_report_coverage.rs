//! Every documented function is in `docs/validation-report.json` or in `NOT_IN_REPORT` with a
//! reason, and the number of functions that the README gives is the number in the report.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Functions with a section in `docs/pages/functions.md` that have no reference rows of their own.
/// A name here must not be in the report. Do not call these checked against reference values.
const NOT_IN_REPORT: [(&str, &str); 8] = [
    (
        "batch_kernel",
        "names the active batch method; no geometry, no reference rows",
    ),
    (
        "prismoidal_volume_batch",
        "lane loop of prismoidal_volume; checked against the scalar function, not reference rows",
    ),
    (
        "average_end_area_volume_batch",
        "lane loop of average_end_area_volume; checked against the scalar function",
    ),
    (
        "frustum_volume_batch",
        "lane loop of frustum_volume; checked against the scalar function",
    ),
    (
        "cone_frustum_volume_batch",
        "lane loop of cone_frustum_volume; checked against the scalar function",
    ),
    (
        "spherical_cap_volume_batch",
        "lane loop of spherical_cap_volume; checked against the scalar function",
    ),
    (
        "stair_design",
        "record of stair_layout, stair_check and headroom_opening_start; checked against the direct calls and worked examples",
    ),
    (
        "roof_areas",
        "record built from slope_factor, roof_surface_area and gable_end_area; checked against the direct calls and worked examples",
    ),
];

fn root(path: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// The function names of the report.
fn reported() -> BTreeSet<String> {
    root("docs/validation-report.json")
        .lines()
        .map(|l| {
            let rest = l
                .strip_prefix("{\"function\":\"")
                .unwrap_or_else(|| panic!("bad report line {l}"));
            rest.split('"').next().unwrap().to_string()
        })
        .collect()
}

/// The functions with a `###` section in the function page (methods such as `Float::abs` are no
/// functions of the report).
fn documented() -> Vec<String> {
    root("docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|n| n.trim_matches('`').to_string())
        .filter(|n| !n.contains("::"))
        .collect()
}

fn missing(
    documented: &[String],
    report: &BTreeSet<String>,
    not_in_report: &[(&str, &str)],
) -> Vec<String> {
    let mut bad = Vec::new();
    for name in documented {
        let listed = not_in_report.iter().find(|(n, _)| n == name);
        match (report.contains(name), listed) {
            (false, None) => bad.push(format!("{name}: not in the report, not in NOT_IN_REPORT")),
            (true, Some(_)) => bad.push(format!("{name}: in the report and in NOT_IN_REPORT")),
            (false, Some((_, ""))) => {
                bad.push(format!("{name}: NOT_IN_REPORT has no reason"));
            }
            _ => {}
        }
    }
    for (name, _) in not_in_report {
        if !documented.iter().any(|d| d == name) {
            bad.push(format!("{name}: in NOT_IN_REPORT but not documented"));
        }
    }
    bad
}

#[test]
fn every_documented_function_is_in_the_report_or_listed() {
    let bad = missing(&documented(), &reported(), &NOT_IN_REPORT);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn the_check_finds_a_missing_and_a_double_name() {
    let docs = vec!["alpha".to_string(), "beta".to_string(), "gamma".to_string()];
    let report: BTreeSet<String> = ["alpha".to_string(), "beta".to_string()].into();
    let bad = missing(&docs, &report, &[("beta", "reason")]);
    assert_eq!(bad.len(), 2, "{bad:?}");
    assert!(bad[0].starts_with("beta"));
    assert!(bad[1].starts_with("gamma"));
    assert!(
        missing(&docs, &report, &[("gamma", "")])
            .iter()
            .any(|b| b.contains("no reason"))
    );
}

#[test]
fn the_readme_gives_the_number_of_functions_of_the_report() {
    let n = reported().len();
    let readme = root("README.md");
    assert!(
        readme.contains(&format!("covers {n} functions")),
        "README.md must say \"covers {n} functions\""
    );
}

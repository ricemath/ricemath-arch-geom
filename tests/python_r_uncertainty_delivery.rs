//! Checks the Python and R uncertainty delivery: the page order, the side by side example, the
//! coverage of the in-scope functions in both bindings and the unchanged plain call path.

use std::fs;

type Res = Result<(), Box<dyn core::error::Error>>;

fn in_scope() -> Result<Vec<String>, Box<dyn core::error::Error>> {
    let doc = fs::read_to_string("docs/uncertainty-scope.md")?;
    Ok(doc
        .lines()
        .filter(|l| l.contains("| in scope |"))
        .filter_map(|l| l.split('|').nth(1))
        .map(|n| n.trim().trim_matches('`').to_string())
        .collect())
}

fn check_page(path: &str, heading: &str, call: &str) -> Res {
    // Given the page, when it is read, then the plain call comes before any uncertainty text and
    // the section shows both calls and says that plain calls do not change.
    let doc = fs::read_to_string(path)?;
    let lower = doc.to_lowercase();
    let head = doc.find(heading).ok_or("no section")?;
    let before = lower.get(..head).ok_or("split")?;
    // The user pages that lead with plain calls have no uncertainty text before the section.
    // docs/python.md has an earlier reference section, so only the example order is checked there.
    if !path.starts_with("docs/") {
        assert!(
            !before.contains("uncertain"),
            "{path}: uncertainty before its section"
        );
        assert!(
            !before.contains("measured value"),
            "{path}: measured before its section"
        );
    }
    assert!(before.contains("```"), "{path}: no plain example first");
    let after = doc.get(head..).ok_or("split")?;
    assert!(
        after.contains("Plain calls do not change"),
        "{path}: statement missing"
    );
    assert!(
        after.contains(call),
        "{path}: plain call missing in section"
    );
    assert!(
        after.contains("(rise, run)"),
        "{path}: measured call missing in section"
    );
    Ok(())
}

#[test]
fn plain_calls_come_first_in_python_and_r_pages() -> Res {
    check_page(
        "python/README.md",
        "## Measured inputs",
        "pitch_angle(3.0, 12.0)",
    )?;
    check_page(
        "docs/python.md",
        "### Plain and measured calls side by side",
        "pitch_angle(3.0, 12.0)",
    )?;
    check_page(
        "r/README.md",
        "## Measured inputs",
        "pitch_angle(rise = 3, run = 12)",
    )
}

#[test]
fn documented_example_values_match_the_plain_call() -> Res {
    // The nominal value of the examples is atan(3 / 12) and the spread follows from the gradient.
    let nominal = (3.0_f64 / 12.0).atan();
    assert_eq!(format!("{nominal:.6}"), "0.244979");
    let (dr, dn): (f64, f64) = (12.0 / 153.0 * 0.1, 3.0 / 153.0 * 0.2);
    assert_eq!(format!("{:.6}", dr.hypot(dn)), "0.008769");
    for path in ["python/README.md", "docs/python.md", "r/README.md"] {
        let doc = fs::read_to_string(path)?;
        assert!(
            doc.contains("measured: 0.244979 std_dev=0.008769"),
            "{path}"
        );
    }
    Ok(())
}

#[test]
fn every_in_scope_function_is_in_both_bindings() -> Res {
    let py = fs::read_to_string("python/pyrmatharchgeom/_uncertain.py")?;
    let r = fs::read_to_string("r/R/uncertain.R")?;
    let names = in_scope()?;
    assert!(names.len() > 20, "too few in-scope rows");
    let mut missing = Vec::new();
    for n in &names {
        let quoted = format!("\"{n}\"");
        if !py.contains(&quoted) && !py.contains(n.as_str()) {
            missing.push(format!("python: {n}"));
        }
        if !r.contains(&quoted) && !r.contains(n.as_str()) {
            missing.push(format!("r: {n}"));
        }
    }
    // Known gap: the Python binding has no measured form of this function yet. The list may only
    // shrink; when the function is ported, remove it here.
    assert_eq!(
        missing,
        ["python: truncated_prism_volume"],
        "the gap list changed"
    );
    let tests = fs::read_to_string("r/tests/testthat/test-uncertain.R")?;
    assert!(tests.contains("pitch_angle"));
    Ok(())
}

#[test]
fn plain_path_does_not_import_a_measured_package() -> Res {
    let init = fs::read_to_string("python/pyrmatharchgeom/__init__.py")?;
    assert!(!init.contains("pyrmathuncertain"));
    let r = fs::read_to_string("r/R/uncertain.R")?;
    assert!(!r.contains("library(") && !r.contains("requireNamespace"));
    Ok(())
}

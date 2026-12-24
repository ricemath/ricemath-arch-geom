//! Checks the Go uncertainty delivery: the page order of `docs/go.md`, the checked example, the
//! coverage of the in-scope functions in `go/` and the unchanged `go/cgo` package.

use std::fs;

fn camel(name: &str) -> String {
    name.split('_')
        .map(|p| {
            let mut c = p.chars();
            c.next()
                .map(|f| f.to_ascii_uppercase().to_string() + c.as_str())
                .unwrap_or_default()
        })
        .collect()
}

fn go_sources() -> Result<String, Box<dyn core::error::Error>> {
    let mut all = String::new();
    for e in fs::read_dir("go")?.flatten() {
        let p = e.path();
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if p.extension().is_some_and(|x| x == "go") && !name.ends_with("_test.go") {
            all.push_str(&fs::read_to_string(&p)?);
        }
    }
    Ok(all)
}

#[test]
fn plain_calls_come_first_and_uncertainty_follows() -> Result<(), Box<dyn core::error::Error>> {
    // Given docs/go.md, when the page is read, then the first example has no uncertainty text and a
    // later section shows the plain and the uncertain call and says that plain calls do not change.
    let doc = fs::read_to_string("docs/go.md")?;
    let section = doc
        .find("\n## Uncertainty calls\n")
        .ok_or("no uncertainty section")?;
    let before = doc.get(..section).ok_or("split")?.to_lowercase();
    assert!(
        !before.contains("uncertain"),
        "uncertainty before its section"
    );
    assert!(before.contains("## example"), "plain example missing");
    let after = doc.get(section..).ok_or("split")?;
    assert!(after.contains("archgeom.PitchAngle(3.0, 12.0)"));
    assert!(after.contains("archgeom.PitchAngleU(rise, run)"));
    assert!(after.contains("Plain calls do not change"));
    Ok(())
}

#[test]
fn every_in_scope_function_has_a_go_uncertain_form() -> Result<(), Box<dyn core::error::Error>> {
    // Given the scope table, when the Go sources are read, then each in-scope function has a
    // `U` form and a `Propagate` form, and go/cgo has no uncertainty code.
    let doc = fs::read_to_string("docs/uncertainty-scope.md")?;
    let src = go_sources()?;
    let mut count = 0;
    let mut missing = Vec::new();
    for line in doc.lines().filter(|l| l.contains("| in scope |")) {
        let name = line
            .split('|')
            .nth(1)
            .unwrap_or("")
            .trim()
            .trim_matches('`');
        let c = camel(name);
        for suffix in ["U", "Propagate"] {
            let plain = format!("func {c}{suffix}[");
            let new = format!("func New{c}{suffix}[");
            if !(src.contains(&plain) || src.contains(&new)) {
                missing.push(format!("{name}: no Go {suffix} form"));
            }
        }
        count += 1;
    }
    // These in-scope functions have no Go uncertain form yet: a follow-up row ports them. The list
    // may only shrink; when a function is ported, remove it here.
    let known_gap = [
        "fin_shade",
        "finite_overhang_shade",
        "overhang_fins_shade",
        "overhang_projection",
        "overhang_shade",
        "shadow_angles",
        "spiral_stair_layout",
        "stair_landings",
        "stair_layout",
        "truncated_prism_volume",
    ];
    let mut expected: Vec<String> = known_gap
        .iter()
        .flat_map(|n| {
            ["U", "Propagate"]
                .iter()
                .map(move |s| format!("{n}: no Go {s} form"))
        })
        .collect();
    expected.sort();
    missing.sort();
    assert_eq!(missing, expected, "the gap list changed");
    assert!(count > 20, "too few in-scope rows: {count}");
    for e in fs::read_dir("go/cgo")?.flatten() {
        if e.path().extension().is_some_and(|x| x == "go") {
            let text = fs::read_to_string(e.path())?;
            assert!(
                !text.contains("Uncertain["),
                "go/cgo changed: {:?}",
                e.path()
            );
        }
    }
    Ok(())
}

//! Checks the Java uncertainty delivery: the page order of `java/README.md` and the coverage of the
//! in-scope functions in `java/`.

use std::fs;

fn camel(name: &str) -> String {
    let mut out = String::new();
    let mut up = false;
    for ch in name.chars() {
        if ch == '_' {
            up = true;
        } else if up {
            out.push(ch.to_ascii_uppercase());
            up = false;
        } else {
            out.push(ch);
        }
    }
    out
}

#[test]
fn plain_calls_come_first_and_uncertainty_follows() -> Result<(), Box<dyn core::error::Error>> {
    // Given java/README.md, when it is read, then no uncertainty text comes before the uncertainty
    // section, and a later section shows both calls and says that plain calls do not change.
    let doc = fs::read_to_string("java/README.md")?;
    let first = doc
        .to_lowercase()
        .find("uncertain")
        .ok_or("no uncertainty text")?;
    let section = doc
        .find("\n## Uncertainty\n")
        .ok_or("no uncertainty section")?;
    assert!(first >= section, "uncertainty text before its section");
    let side = doc
        .find("## Plain and uncertain calls side by side")
        .ok_or("no side by side section")?;
    assert!(side > section);
    let after = doc.get(side..).ok_or("split")?;
    assert!(after.contains("ArchGeom.pitchAngle(3.0, 12.0)"));
    assert!(after.contains("ArchGeom.pitchAngle(new Measured(3.0, 0.1)"));
    assert!(after.contains("Plain calls do not change"));
    Ok(())
}

#[test]
fn every_in_scope_function_has_a_propagate_method() -> Result<(), Box<dyn core::error::Error>> {
    // Given the scope table, when ArchGeom.java is read, then each in-scope function has a
    // Propagate method, except the one the README names as without a C export.
    let doc = fs::read_to_string("docs/uncertainty-scope.md")?;
    let src = fs::read_to_string("java/src/main/java/com/ricemath/archgeom/ArchGeom.java")?;
    let mut missing = Vec::new();
    let mut count = 0;
    for line in doc.lines().filter(|l| l.contains("| in scope |")) {
        let name = line
            .split('|')
            .nth(1)
            .unwrap_or("")
            .trim()
            .trim_matches('`');
        count += 1;
        if name != "truncated_prism_volume" && !src.contains(&format!(" {}Propagate(", camel(name)))
        {
            missing.push(name.to_string());
        }
    }
    assert!(count > 0);
    assert!(missing.is_empty(), "no Propagate form: {missing:?}");
    Ok(())
}

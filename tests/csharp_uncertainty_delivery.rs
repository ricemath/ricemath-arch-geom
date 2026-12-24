//! Checks the C# uncertainty delivery: the page order of `csharp/README.md` and the coverage of the
//! in-scope functions in `csharp/src/Uncertain.g.cs`.

use std::fs;

fn pascal(name: &str) -> String {
    name.split('_')
        .map(|p| {
            let mut c = p.chars();
            c.next()
                .map(|f| f.to_ascii_uppercase().to_string() + c.as_str())
                .unwrap_or_default()
        })
        .collect()
}

#[test]
fn plain_calls_come_first_and_uncertainty_follows() -> Result<(), Box<dyn core::error::Error>> {
    // Given csharp/README.md, when it is read, then no uncertainty text comes before the uncertainty
    // section, and the section shows both calls and says that plain calls do not change.
    let doc = fs::read_to_string("csharp/README.md")?;
    let first = doc
        .to_lowercase()
        .find("uncertain")
        .ok_or("no uncertainty text")?;
    let section = doc
        .find("\n## Uncertainty\n")
        .ok_or("no uncertainty section")?;
    assert!(first > section, "uncertainty text before its section");
    let side = doc
        .find("### Plain and uncertain calls side by side")
        .ok_or("no side by side section")?;
    assert!(side > section);
    let after = doc.get(side..).ok_or("split")?;
    assert!(after.contains("ArchGeom.RafterLength(12.0, 0.5)"));
    assert!(after.contains("ArchGeom.RafterLength(new Measured(12.0, 0.1)"));
    assert!(doc.contains("Plain calls do not change"));
    Ok(())
}

#[test]
fn every_in_scope_function_has_an_overload_and_a_propagate_method()
-> Result<(), Box<dyn core::error::Error>> {
    // Given the scope table, when Uncertain.g.cs is read, then each in-scope function has both
    // forms, except the one that has no C export.
    let doc = fs::read_to_string("docs/uncertainty-scope.md")?;
    let src = fs::read_to_string("csharp/src/Uncertain.g.cs")?;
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
        let p = pascal(name);
        if name != "truncated_prism_volume"
            && !(src.contains(&format!("PropagationResult {p}(Measured "))
                && src.contains(&format!("PropagationResult {p}Propagate(")))
        {
            missing.push(name.to_string());
        }
    }
    assert!(count > 30);
    assert!(missing.is_empty(), "no uncertain form: {missing:?}");
    Ok(())
}

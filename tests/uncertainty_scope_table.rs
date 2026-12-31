//! Checks `docs/uncertainty-scope.md` against the public functions of `src/`.

use std::fs;
use std::path::Path;

fn names_in(dir: &Path, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let path = e.path();
        // Generated forms inherit the documentation and coverage of their plain function.
        if path.file_name().is_some_and(|name| name == "generated") {
            continue;
        }
        if path.is_dir() {
            names_in(&path, out);
        } else if path.extension().is_some_and(|x| x == "rs")
            && path.file_name().is_some_and(|n| n != "uncertain.rs")
        {
            let text = fs::read_to_string(&path).unwrap_or_default();
            for line in text.lines() {
                if let Some(rest) = line.trim_start().strip_prefix("pub fn ") {
                    let name: String = rest
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect();
                    out.push(name);
                }
            }
        }
    }
}

#[test]
fn every_public_function_is_in_the_scope_table() -> Result<(), Box<dyn core::error::Error>> {
    // Given the scope document, when compared with src/, then each function has a row that says
    // in scope, or not in scope with a reason.
    let doc = fs::read_to_string("docs/uncertainty-scope.md")?;
    let mut names = Vec::new();
    names_in(Path::new("src"), &mut names);
    assert!(names.len() > 40, "too few functions found: {}", names.len());
    for name in names {
        // A `_u`, `_u_f32` or `_propagate` form takes the row of its plain function.
        let name = ["_u_f32", "_propagate", "_u"]
            .iter()
            .find_map(|s| name.strip_suffix(s).filter(|p| !p.is_empty()))
            .map_or(name.clone(), str::to_string);
        let prefix = format!("| `{name}` | ");
        let row = doc.lines().find(|l| l.starts_with(&prefix));
        let Some(row) = row else {
            panic!("{name} has no row in docs/uncertainty-scope.md")
        };
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        let scope = cells.get(2).copied().unwrap_or("");
        let text = cells.get(3).copied().unwrap_or("");
        assert!(
            scope == "in scope" || scope == "not in scope",
            "{name}: scope cell"
        );
        assert!(!text.is_empty(), "{name}: limits or reason is empty");
    }
    Ok(())
}

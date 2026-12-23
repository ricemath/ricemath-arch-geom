//! README.md is the crate page on crates.io: it starts with a description for Rust users and holds
//! no text about the work on the repository.

const README: &str = include_str!("../README.md");

fn position(heading: &str) -> usize {
    README
        .lines()
        .position(|line| line == heading)
        .unwrap_or_else(|| panic!("README has no heading {heading}"))
}

#[test]
fn readme_starts_with_the_crate_name_languages_and_description() {
    // Given README.md, when reading its start, then title, Languages line and description come before Install.
    let mut lines = README.lines().filter(|line| !line.trim().is_empty());
    assert_eq!(lines.next(), Some("# ricemath-arch-geom"));
    assert!(lines.next().unwrap().starts_with("**Languages:**"));
    let description = lines.next().unwrap();
    assert!(!description.starts_with('#'), "{description}");
    assert!(README.find("**Languages:**").unwrap() < README.find("\n## Install\n").unwrap());
}

#[test]
fn readme_headings_are_in_order() {
    // Given README.md, when finding the main headings, then they are in the planned order.
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for heading in order {
        let at = position(heading);
        assert!(at > last, "{heading} is out of order");
        last = at;
    }
    assert!(README.contains("cargo add ricemath-arch-geom"));
    assert!(!README.lines().any(|line| line == "## Other languages"));
}

#[test]
fn readme_has_release_notes_with_dates_and_the_footer() {
    // Given README.md, when searching, then it has dated release notes, the footer and the licence.
    assert!(README.contains("**0.1.2 (2026-12-14)**"));
    assert!(README.contains("**0.1.1 (2026-12-08)**"));
    assert!(README.contains("**0.1.0 (2026-12-07)**"));
    assert!(README.contains("justanyone.com"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice"));
    assert!(README.contains("MIT licence"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

#[test]
fn readme_has_no_repository_work_text() {
    // Given README.md, when searching for repository work text, then none of it occurs.
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
        "not yet published",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

#[test]
fn readme_has_a_full_section_for_each_public_function() {
    // Given the source files, when reading README.md, then each public function has all its parts.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut names = Vec::new();
    for module in [
        "arc", "pitch", "polygon", "ramp", "roof", "shade", "stair", "volume",
    ] {
        let source = std::fs::read_to_string(root.join(format!("src/{module}.rs"))).unwrap();
        for line in source.lines() {
            if let Some(rest) = line.strip_prefix("pub fn ") {
                let name = rest.split(['<', '(']).next().unwrap().to_string();
                // The README shows the plain calls first; uncertain forms have their own page section.
                if name.ends_with("_u") || name.ends_with("_u_f32") || name.ends_with("_propagate")
                {
                    continue;
                }
                names.push(name);
            }
        }
    }
    assert!(names.len() >= 30);
    for name in names {
        let heading = format!("### `{name}`");
        let start = README
            .find(&format!("\n{heading}\n"))
            .unwrap_or_else(|| panic!("no section for {name}"));
        let rest = &README[start + 1..];
        let end = rest[heading.len()..]
            .find("\n### ")
            .map_or(rest.len(), |at| at + heading.len());
        let section = &rest[..end];
        for label in [
            "In plain words",
            "Call",
            "Inputs",
            "Result",
            "Errors",
            "Example",
            "Method",
        ] {
            assert!(
                section.contains(&format!("- **{label}:**")),
                "{name}: no {label}"
            );
        }
    }
}

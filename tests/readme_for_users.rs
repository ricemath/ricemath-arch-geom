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
fn readme_starts_with_the_crate_name() {
    // Given README.md, when reading the first line, then it is the crate name heading.
    assert_eq!(README.lines().next(), Some("# ricemath-arch-geom"));
}

#[test]
fn readme_has_an_introduction_before_install() {
    // Given README.md, when reading after the title, then a paragraph comes before any heading.
    let first = README
        .lines()
        .skip(1)
        .find(|line| !line.trim().is_empty())
        .unwrap();
    assert!(!first.starts_with('#'), "no introduction: {first}");
    assert!(first.contains("calculates"), "{first}");
}

#[test]
fn readme_headings_are_in_order() {
    // Given README.md, when finding the main headings, then Install, Example and Citations are in order.
    let install = position("## Install");
    let example = position("## Example");
    let citations = position("## Citations and licence");
    assert!(install < example && example < citations);
    assert!(README.contains("cargo add ricemath-arch-geom"));
    let cargo_line = README.find("cargo add ricemath-arch-geom").unwrap();
    let example_text = README.find("\n## Example\n").unwrap();
    assert!(cargo_line < example_text);
    if README.lines().any(|line| line == "## Other languages") {
        assert!(example < position("## Other languages"));
    }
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
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

#[test]
fn readme_has_one_header_per_language() {
    // Given README.md, when reading Other languages, then each language has a header, status and link.
    let start = README.find("\n## Other languages\n").unwrap();
    let section = &README[start..];
    let end = section[1..]
        .find("\n## ")
        .map_or(section.len(), |at| at + 1);
    let section = &section[..end];
    let languages = [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ];
    let mut last = 0;
    for (header, document) in languages {
        let at = section
            .lines()
            .position(|line| line == header)
            .unwrap_or_else(|| panic!("no header {header}"));
        assert!(at > last, "{header} is out of order");
        last = at;
        let block: String = section
            .lines()
            .skip(at + 1)
            .take_while(|line| !line.starts_with('#'))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            block.contains("Status: complete, not yet published.")
                || block.contains("Status: partial."),
            "{header} has no status"
        );
        assert!(
            block.contains(&format!("]({document})")),
            "{header} has no link"
        );
    }
}

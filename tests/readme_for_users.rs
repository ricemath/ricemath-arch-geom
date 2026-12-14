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
fn readme_has_languages_line_and_plain_description_before_install() {
    // Given README.md, when reading after the title, then the Languages line and a description come before Install.
    let languages = README.find("**Languages:**").expect("no Languages line");
    let description = README.find("calculates").expect("no description");
    let install = README.find("\n## Install\n").unwrap();
    assert!(languages < description && description < install);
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
    // Given README.md, when searching, then release notes have dates and the footer is at the end.
    assert!(README.contains("Rust 0.1.1 — 2026-12-08"));
    assert!(README.contains("Rust 0.1.0 — 2026-12-07"));
    assert!(README.find("0.1.1 — ").unwrap() < README.find("0.1.0 — ").unwrap());
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    assert!(!README.contains("progress"));
}

#[test]
fn readme_links_are_absolute_or_inside_the_page() {
    // Given README.md, when reading each link, then it is absolute or a # link.
    for suffix in README.split("](").skip(1) {
        let target = suffix.split(')').next().unwrap();
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "relative link {target}"
        );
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
        "not yet published",
        "Other languages",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

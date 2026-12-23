//! The overview page `docs/pages/functions.md`: scenarios of `tests/features/arch_geom_overview.feature`.

use ricemath_arch_geom::{rafter_length, stair_layout};
use std::fs;

fn page() -> String {
    fs::read_to_string("docs/pages/functions.md").unwrap()
}

fn section<'a>(text: &'a str, head: &str) -> &'a str {
    let start = text.find(head).unwrap() + head.len();
    let rest = &text[start..];
    let end = rest.find("\n## ").unwrap_or(rest.len());
    &rest[..end]
}

#[test]
fn explain_the_library_purpose() {
    let text = page();
    let plain = section(&text, "## In plain words\n");
    let opening = plain.split("\n\n").next().unwrap();
    let sentences = opening.lines().filter(|l| !l.is_empty()).count();
    assert!((1..=3).contains(&sentences));
    assert!(plain.find("### What you can do").unwrap() > opening.len());
}

#[test]
fn show_concrete_tasks_and_users() {
    let text = page();
    let tasks = section(&text, "### What you can do with it\n");
    let tasks = tasks.split("\n### ").next().unwrap();
    let n = tasks
        .lines()
        .filter(|l| l.starts_with("- ") && l.contains("](#"))
        .count();
    assert!((3..=8).contains(&n));
    for l in tasks.lines().filter(|l| l.starts_with("- ")) {
        let name = l.split("](#").nth(1).unwrap().split(')').next().unwrap();
        assert!(text.contains(&format!("\n### {name}\n")), "{name}");
    }
    let users = section(&text, "### Who uses it\n");
    let users = users.split("\n### ").next().unwrap();
    assert!((2..=5).contains(&users.lines().filter(|l| l.starts_with("- ")).count()));
}

#[test]
fn explain_topics_with_a_worked_example() {
    let text = page();
    let topics = section(&text, "### Main topics\n");
    let topics = topics.split("\n### ").next().unwrap();
    for l in topics.lines().filter(|l| l.starts_with("- ")) {
        assert!(l.contains("](https://en.wikipedia.org/wiki/"), "{l}");
    }
    assert!(text.contains("`rafter_length(4.0, 0.75)` and it gives 5."));
    assert_eq!(rafter_length(4.0_f64, 0.75).unwrap(), 5.0);
    let s = stair_layout(3.0_f64, 0.25, 0.25).unwrap();
    assert_eq!(s.risers, 12);
    assert_eq!(s.riser, 0.25);
}

#[test]
fn define_unfamiliar_terms() {
    let text = page();
    let words = section(&text, "## Words to know\n");
    let linked = words
        .lines()
        .filter(|l| l.contains("](https://en.wikipedia.org/wiki/"))
        .count();
    assert!(linked >= 20);
}

#[test]
fn map_related_calls() {
    let text = page();
    let words = text.find("## Words to know").unwrap();
    let fit = text.find("## How the parts fit together").unwrap();
    assert!(fit > words);
    assert!(!text[words + 1..fit].contains("\n## "));
}

#[test]
fn provide_safe_accessible_drawings() {
    let text = page();
    let mut count = 0;
    for entry in fs::read_dir("docs/images").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "svg") {
            continue;
        }
        count += 1;
        let svg = fs::read_to_string(&path).unwrap();
        assert!(svg.len() <= 40 * 1024);
        assert!(svg.contains("<title") && svg.contains("<desc"));
        for bad in [
            "<script",
            " onload",
            " onclick",
            " onmouseover",
            "href",
            "http://",
            "https://",
            "@font-face",
            "<image",
            "url(",
        ] {
            let svg = svg.replace("xmlns=\"http://www.w3.org/2000/svg\"", "");
            assert!(!svg.contains(bad), "{bad}");
        }
        let name = path.file_name().unwrap().to_str().unwrap();
        assert!(text.contains(&format!("](../images/{name})")));
        assert!(svg.contains("illustration, not to scale"));
    }
    assert!((1..=4).contains(&count));
}

#[test]
fn preserve_documented_facts() {
    let text = page();
    assert!(text.contains("**Example:** `stair_landings(3.0, 0.25, 1.5, 0.25, 1.0)` gives 12 risers, 2 flights and 1 landing."));
    assert!(text.contains("*Roof triangle: illustration, not to scale."));
}

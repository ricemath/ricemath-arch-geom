//! Tests of `tools/bibliography.py --check`: each failure is proved on a small sample tree.
//! Each test builds its own folder under the target folder, writes the sample, runs the tool.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SRC: &str = "/// Alpha.\npub fn alpha() {}\n";
const WORKS: &str =
    "[brent1973]\nkind = \"paper\"\nauthors = [\"Brent\"]\ntitle = \"A title\"\nchecked = \"no\"\n";
const METHOD: &str = "# Methods\n\n## alpha\n\nDerivation: from the stated equations.\n";

fn tool() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py")
}

fn sample(name: &str, functions: &str, gaps: &str, first: &str, src: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bib_{name}"));
    let _ = fs::remove_dir_all(&dir);
    for sub in [
        "src",
        "docs/bibliography",
        "docs/methods",
        "docs/pages",
        "spec",
    ] {
        fs::create_dir_all(dir.join(sub)).unwrap();
    }
    fs::write(dir.join("src/m.rs"), src).unwrap();
    fs::write(dir.join("docs/bibliography/works.toml"), WORKS).unwrap();
    fs::write(dir.join("docs/bibliography/functions.toml"), functions).unwrap();
    fs::write(dir.join("docs/bibliography/first-gaps.txt"), first).unwrap();
    fs::write(dir.join("docs/missing-citations.txt"), gaps).unwrap();
    fs::write(dir.join("docs/methods/m.md"), METHOD).unwrap();
    dir
}

fn run(dir: &Path, flag: &str) -> (bool, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(tool())
        .args([flag, "--modules", "m", "--root"])
        .arg(dir)
        .output()
        .expect("python3 runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned() + &String::from_utf8_lossy(&out.stdout),
    )
}

fn fails_with(dir: &Path, text: &str) {
    let (ok, out) = run(dir, "--check");
    assert!(!ok, "check must fail: {out}");
    assert!(out.contains(text), "message must contain {text:?}: {out}");
}

const DERIVED: &str = "[\"alpha\"]\nkind = \"derived\"\nmethod = \"docs/methods/m.md#alpha\"\n";

#[test]
fn a_good_sample_passes_after_write() {
    let dir = sample("good", DERIVED, "", "", SRC);
    assert!(run(&dir, "--write").0);
    let (ok, out) = run(&dir, "--check");
    assert!(ok, "{out}");
    assert!(
        fs::read_to_string(dir.join("src/m.rs"))
            .unwrap()
            .contains("# References")
    );
}

#[test]
fn a_function_with_no_entry_fails_and_is_named() {
    let dir = sample("noentry", "", "", "", SRC);
    fails_with(&dir, "alpha: public function with no entry");
}

#[test]
fn an_incomplete_function_must_be_in_the_gap_list() {
    let f = "[\"alpha\"]\nkind = \"derived\"\nmethod = \"docs/methods/m.md#alpha\"\n";
    let dir = sample("incomplete", f, "", "", SRC);
    fs::write(dir.join("docs/methods/m.md"), "## alpha\n\ntext only\n").unwrap();
    fails_with(&dir, "alpha: incomplete");
}

#[test]
fn a_complete_function_in_the_gap_list_fails() {
    let dir = sample("complete_gap", DERIVED, "alpha\twhy\n", "alpha\n", SRC);
    fails_with(&dir, "alpha: complete, remove it");
}

#[test]
fn a_gap_name_not_in_first_gaps_fails() {
    let dir = sample("newgap", DERIVED, "alpha\twhy\n", "", SRC);
    fs::write(dir.join("docs/methods/m.md"), "## alpha\n\ntext only\n").unwrap();
    fails_with(
        &dir,
        "alpha: in docs/missing-citations.txt but not in first-gaps.txt",
    );
}

#[test]
fn a_name_that_is_not_in_src_fails() {
    let f = format!(
        "{DERIVED}\n[\"beta\"]\nkind = \"derived\"\nmethod = \"docs/methods/m.md#alpha\"\n"
    );
    let dir = sample("nosrc", &f, "", "", SRC);
    fails_with(&dir, "beta: the function does not exist in src/");
}

#[test]
fn a_ref_that_names_no_work_fails() {
    let f = "[\"alpha\"]\nkind = \"textbook\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [{ work = \"nobody\", locator = \"p. 1\", read = \"direct\", role = \"formula\" }]\n";
    let dir = sample("nowork", f, "", "", SRC);
    fails_with(&dir, "which is not in works.toml");
}

#[test]
fn a_via_ref_with_no_via_fails() {
    let f = "[\"alpha\"]\nkind = \"textbook\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [{ work = \"brent1973\", locator = \"p. 1\", read = \"via\", role = \"formula\" }]\n";
    let dir = sample("novia", f, "", "", SRC);
    fails_with(&dir, "read via needs `via`");
}

#[test]
fn a_direct_ref_with_no_locator_fails() {
    let f = "[\"alpha\"]\nkind = \"textbook\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [{ work = \"brent1973\", locator = \"missing\", read = \"direct\", role = \"formula\" }]\n";
    let dir = sample("noloc", f, "", "", SRC);
    fails_with(&dir, "needs a locator that was read");
}

#[test]
fn a_missing_heading_fails() {
    let f = "[\"alpha\"]\nkind = \"derived\"\nmethod = \"docs/methods/m.md#gamma\"\n";
    let dir = sample("noheading", f, "", "", SRC);
    fails_with(&dir, "the heading '#gamma' is missing");
}

#[test]
fn a_stale_written_file_fails() {
    let dir = sample("stale", DERIVED, "", "", SRC);
    assert!(run(&dir, "--write").0);
    fs::write(dir.join("src/m.rs"), SRC).unwrap();
    fails_with(&dir, "m.rs: differs from what --write gives");
}

#[test]
fn a_stale_made_file_is_not_compared() {
    let dir = sample("stalemade", DERIVED, "", "", SRC);
    assert!(run(&dir, "--write").0);
    fs::write(dir.join("docs/bibliography/works.bib"), "old\n").unwrap();
    let (ok, text) = run(&dir, "--check");
    assert!(ok, "{text}");
}

#[test]
fn a_same_as_entry_with_a_complete_base_is_complete() {
    let f = format!("{DERIVED}\n[\"alpha_u\"]\nkind = \"same-as\"\nof = \"alpha\"\n");
    let src = format!("{SRC}/// Alpha u.\npub fn alpha_u() {{}}\n");
    let dir = sample("sameas", &f, "", "", &src);
    assert!(run(&dir, "--write").0);
    let (ok, out) = run(&dir, "--check");
    assert!(ok, "{out}");
}

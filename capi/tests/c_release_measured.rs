//! The C release archive carries both headers, and the page of the measured calls is first-class:
//! plain guide first, the measured example matches its printed output.
#![cfg(test)]

use std::path::PathBuf;
use std::process::Command;

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

const WORKFLOW: &str = include_str!("../../.github/workflows/c-release.yml");
const DOC: &str = include_str!("../../docs/c-api.md");

#[cfg(all(unix, not(target_env = "musl")))]
fn run_measured_example() -> Option<String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let lib = tmp
        .join("..")
        .join(profile)
        .join("libricemath_arch_geom_capi.a");
    if !lib.is_file() {
        let mut build = Command::new(env!("CARGO"));
        build.args(["build", "--offline", "-p", "ricemath-arch-geom-capi"]);
        if !cfg!(debug_assertions) {
            build.arg("--release");
        }
        assert!(build.current_dir(&root).status().expect("cargo").success());
    }
    if !tool_present::tool_present("cc", "--version") {
        return None;
    }
    let exe = tmp.join("example_measured_c");
    let cc = Command::new("cc")
        .current_dir(&root)
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .args(["-I", "capi/include", "capi/examples/example_measured.c"])
        .arg(&lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .expect("cc");
    assert!(
        cc.status.success(),
        "{}",
        String::from_utf8_lossy(&cc.stderr)
    );
    let run = Command::new(&exe).output().expect("run");
    assert!(run.status.success());
    Some(String::from_utf8_lossy(&run.stdout).into_owned())
}

#[cfg(all(unix, not(target_env = "musl")))]
fn expected_block() -> String {
    let marker = "<!-- expected output of capi/examples/example_measured.c -->\n```text\n";
    let rest = DOC.split(marker).nth(1).unwrap_or("");
    rest.split("```").next().unwrap_or("").to_string()
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn measured_example_matches_page() {
    if let Some(out) = run_measured_example() {
        assert_eq!(out, expected_block());
    }
}

#[test]
fn archive_carries_both_headers() {
    assert!(WORKFLOW.contains("LIB_UNCERTAIN_HEADER: ricemath_arch_geom_uncertain.h"));
    assert!(WORKFLOW.contains("cp capi/include/\"$LIB_UNCERTAIN_HEADER\""));
    assert!(WORKFLOW.contains("grep -q \"include/$LIB_UNCERTAIN_HEADER\""));
}

#[test]
fn plain_guide_stays_first() {
    let plain = DOC.find("## Uncertainty calls").expect("plain end");
    let measured = DOC.find("## Numbers with an uncertainty").expect("section");
    let last = DOC
        .find("### Lower-level propagation interface")
        .expect("last");
    assert!(plain < measured && measured < last);
    let tail = &DOC[measured..];
    assert!(tail.contains("rm_arch_geom_rafter_length_u"));
    assert!(tail.contains("rm_archgeom_rafter_length"));
    assert!(tail.contains("rm_arch_geom_note_text"));
    assert!(
        DOC[last..]
            .find("\n## ")
            .is_some_and(|i| DOC[last + i..].starts_with("\n## Technical notes"))
    );
}

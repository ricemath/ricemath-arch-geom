//! The C release workflow keeps pinned actions, five targets, checksums and a tag-only release.
#![cfg(test)]

const WORKFLOW: &str = include_str!("../../.github/workflows/c-release.yml");
const DOC: &str = include_str!("../../docs/c-api.md");

fn check(workflow: &str) -> Result<(), String> {
    for need in ["'v*'", "'c-v*'", "workflow_dispatch:", "SHA256SUMS.txt"] {
        if !workflow.contains(need) {
            return Err(format!("missing {need}"));
        }
    }
    for target in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        if !workflow.contains(target) {
            return Err(format!("missing target {target}"));
        }
    }
    for line in workflow.lines().filter(|l| l.contains("uses:")) {
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
        let sha = spec.split('@').nth(1).unwrap_or("");
        let sha = sha.split_whitespace().next().unwrap_or("");
        if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("unpinned action: {line}"));
        }
    }
    let release = workflow
        .split("\n  release:\n")
        .nth(1)
        .ok_or("no release job")?;
    let cond = release
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("release has no if")?;
    if !cond.contains("github.event_name == 'push'") || cond.contains("workflow_dispatch") {
        return Err("release is not push only".into());
    }
    Ok(())
}

#[test]
fn workflow_checks_name_and_runs_relocated() {
    for need in [
        "Check the name of the staged shared library",
        "otool -D",
        "readelf -d",
        "Run the staged library from a folder with no build folder",
        "moved-release-",
    ] {
        assert!(WORKFLOW.contains(need), "missing {need}");
    }
}

#[test]
fn workflow_passes() {
    assert_eq!(check(WORKFLOW), Ok(()));
}

#[test]
fn removed_pin_fails() {
    let bad = WORKFLOW.replacen(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
        1,
    );
    assert!(check(&bad).is_err());
}

#[test]
fn dispatch_release_fails() {
    let bad = WORKFLOW.replacen(
        "github.event_name == 'push'",
        "github.event_name == 'workflow_dispatch'",
        1,
    );
    assert!(check(&bad).is_err());
}

#[test]
fn docs_have_section() {
    assert!(DOC.contains("## Prebuilt archives"));
    assert!(DOC.contains("https://github.com/ricemath/ricemath-arch-geom/releases"));
    assert!(DOC.contains("ricemath-arch-geom-capi-<version>-<target>"));
    assert!(DOC.contains("sha256sum -c SHA256SUMS.txt"));
}

fn matrix_entries() -> Vec<String> {
    let matrix = WORKFLOW
        .split("        include:\n")
        .nth(1)
        .and_then(|rest| rest.split("    runs-on:").next())
        .unwrap_or("");
    matrix
        .split("          - target: ")
        .skip(1)
        .map(str::to_owned)
        .collect()
}

#[test]
fn matrix_has_ten_entries() {
    let entries = matrix_entries();
    assert_eq!(entries.len(), 10);
    let count = |level: &str| {
        entries
            .iter()
            .filter(|e| e.contains(&format!("level: {level}\n")))
            .count()
    };
    assert_eq!(count("baseline"), 6);
    assert_eq!(count("x86-64-v3"), 2);
    assert_eq!(count("x86-64-v4"), 2);
    let arm = entries
        .iter()
        .find(|e| e.starts_with("aarch64-pc-windows-msvc"))
        .expect("arm64 windows entry");
    assert!(arm.contains("os: windows-11-arm") && arm.contains("shared: dll"));
    for level in ["x86-64-v3", "x86-64-v4"] {
        for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
            assert!(
                entries
                    .iter()
                    .any(|e| e.starts_with(target) && e.contains(&format!("level: {level}\n"))),
                "{target} {level}"
            );
        }
    }
}

#[test]
fn level_builds_turn_fma_off_and_never_use_native() {
    assert!(WORKFLOW.contains("RUSTFLAGS=-C target-cpu=$LEVEL -C target-feature=-fma"));
    assert!(!WORKFLOW.contains("target-cpu=native"));
    assert!(WORKFLOW.contains("-${LEVEL}"));
    assert!(WORKFLOW.contains("c-archive-${{ matrix.target }}-${{ matrix.level }}"));
}

#[test]
fn level_builds_are_replayed_or_reported() {
    assert!(WORKFLOW.contains("test_replay.py"));
    assert!(WORKFLOW.contains("RICEMATH_ARCH_GEOM_RESULTS"));
    assert!(WORKFLOW.contains("env -u RUSTFLAGS cargo run --locked"));
    assert!(WORKFLOW.contains("built and not run"));
    assert!(WORKFLOW.contains("tests/c-archives/cpu.rs"));
}

#[test]
fn windows_arm_uses_arm_tools() {
    assert!(WORKFLOW.contains("-arch=$arch -host_arch=$arch"));
    assert!(WORKFLOW.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(!WORKFLOW.contains("-arch=x64"));
}

#[test]
fn release_counts_ten_archives() {
    assert!(WORKFLOW.contains("-eq 10"));
    assert!(!WORKFLOW.contains("-eq 5"));
    assert!(WORKFLOW.contains("archives=(*.tar.gz *.zip)"));
}

#[test]
fn docs_table_lists_normal_archive_first() {
    let table = DOC
        .split("| Archive | Target | Level | Use |")
        .nth(1)
        .expect("table");
    let first = table.lines().nth(2).expect("first row");
    assert!(first.contains("baseline") && first.contains("Normal and recommended"));
    assert_eq!(table.matches("capi-<version>-").count(), 10);
    assert!(DOC.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    assert!(DOC.contains("A program stops on a processor below the level of its archive."));
}

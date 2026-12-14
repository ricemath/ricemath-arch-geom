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

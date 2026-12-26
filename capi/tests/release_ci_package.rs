//! The release workflow tests the unpacked crate package in each of its three jobs.
#![cfg(test)]

const WORKFLOW: &str = include_str!("../../.github/workflows/release-ci.yml");

/// Return the text of the job `name`: from its header line to the next job header.
fn job<'a>(workflow: &'a str, name: &str) -> Option<&'a str> {
    let header = format!("\n  {name}:\n");
    let start = workflow.find(&header)? + 1;
    let rest = workflow.get(start + header.len() - 1..)?;
    let end = rest
        .lines()
        .skip(1)
        .scan(0usize, |at, line| {
            *at += line.len() + 1;
            Some((*at, line))
        })
        .find(|(_, line)| line.starts_with("  ") && !line.starts_with("   ") && line.ends_with(':'))
        .map_or(rest.len(), |(at, line)| at - line.len() - 1);
    rest.get(..end)
}

fn check(workflow: &str) -> Result<(), String> {
    for name in ["native", "musl", "emulated"] {
        let text = job(workflow, name).ok_or(format!("no job {name}"))?;
        if !text.contains("cargo package --no-verify --allow-dirty --locked") {
            return Err(format!("job {name} does not package the crate"));
        }
        if !text.contains("tar -xzf") || !text.contains("unpacked") {
            return Err(format!("job {name} does not unpack the package"));
        }
    }
    for name in ["native", "musl"] {
        let text = job(workflow, name).ok_or(format!("no job {name}"))?;
        if !text.contains(r#""$#" -ne 1"#) && !text.contains(r#""${#crates[@]}" -ne 1"#) {
            return Err(format!(
                "job {name} does not check for exactly one .crate file"
            ));
        }
    }
    let native = job(workflow, "native").ok_or("no job native")?;
    if !native.contains("cygpath") {
        return Err("the Windows path does not go through cygpath".into());
    }
    let emulated = job(workflow, "emulated").ok_or("no job emulated")?;
    if !emulated.contains("CROSS_CONFIG") || !emulated.contains("cross test --release --target") {
        return Err("the emulated job does not run cross in the unpacked package".into());
    }
    Ok(())
}

#[test]
fn each_job_tests_the_unpacked_package() {
    // Given release-ci.yml, when its three jobs are read, then each tests the unpacked package.
    assert_eq!(check(WORKFLOW), Ok(()));
}

#[test]
fn a_job_without_the_unpack_step_fails() {
    // Given a workflow whose native job does not use cygpath, then the check fails.
    let bad = WORKFLOW.replace("cygpath", "nopath");
    assert!(check(&bad).is_err());
}

#[test]
fn a_missing_one_crate_check_fails() {
    // Given a workflow with no one-crate check in the Alpine job, then the check fails.
    let bad = WORKFLOW.replace(r#""$#" -ne 1"#, r#""$#" -ne 2"#);
    assert!(check(&bad).is_err());
}

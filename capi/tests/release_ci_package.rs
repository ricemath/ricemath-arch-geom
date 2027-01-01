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

/// The file stems of the Rust test files directly in capi/tests/.
fn capi_test_stems() -> Vec<String> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests");
    let mut stems: Vec<String> = std::fs::read_dir(dir)
        .expect("capi/tests")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .filter_map(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
        .collect();
    stems.sort();
    stems
}

/// The excepted stems: lines `# capi-test-exception: <stem>: <reason>` with a non-empty reason.
fn capi_exceptions(workflow: &str) -> Vec<String> {
    workflow
        .lines()
        .filter_map(|l| l.trim().strip_prefix("# capi-test-exception:"))
        .filter_map(|rest| rest.split_once(':'))
        .filter(|(_, reason)| !reason.trim().is_empty())
        .map(|(stem, _)| stem.trim().to_owned())
        .collect()
}

/// Whether the job text names the test file `stem` after `--test`, as one word.
fn names_test(text: &str, stem: &str) -> bool {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.windows(2).any(|w| w[0] == "--test" && w[1] == stem)
}

/// Every stem runs in the native and musl jobs, or is named after `--test` in the emulated job,
/// or is excepted by name.
fn check_capi_tests(workflow: &str, stems: &[String]) -> Result<(), String> {
    let exceptions = capi_exceptions(workflow);
    for name in ["native", "musl"] {
        let text = job(workflow, name).ok_or(format!("no job {name}"))?;
        let full_run = text
            .lines()
            .any(|l| l.trim() == r#"cargo test --release --locked -p "$LIB_CAPI_PACKAGE""#);
        if full_run {
            continue;
        }
        for stem in stems {
            if !exceptions.contains(stem) {
                return Err(format!("{stem} is in no run of job {name}"));
            }
        }
    }
    let emulated = job(workflow, "emulated").ok_or("no job emulated")?;
    for stem in stems {
        if !exceptions.contains(stem) && !names_test(emulated, stem) {
            return Err(format!("{stem} is in no run of job emulated"));
        }
    }
    Ok(())
}

#[test]
fn every_capi_test_file_runs_or_is_excepted() {
    // Given capi/tests/*.rs and release-ci.yml, when the jobs are read, then no file is left out.
    assert_eq!(check_capi_tests(WORKFLOW, &capi_test_stems()), Ok(()));
}

#[test]
fn the_emulated_step_names_every_file_it_runs() {
    // Given the emulated job with its cross step, when a named test file is dropped, then the check names it and the job.
    let bad = WORKFLOW.replace(" --test replay ", " ");
    assert_eq!(
        check_capi_tests(&bad, &capi_test_stems()),
        Err("replay is in no run of job emulated".to_owned())
    );
}

#[test]
fn a_new_file_named_in_the_emulated_step_passes() {
    // Given a new capi test file named by the emulated step, then the check accepts it.
    let named = WORKFLOW.replace(
        "--test whole_task_exports ",
        "--test whole_task_exports --test new_unlisted_file ",
    );
    let mut stems = capi_test_stems();
    stems.push("new_unlisted_file".to_owned());
    assert_eq!(check_capi_tests(&named, &stems), Ok(()));
}

#[test]
fn the_old_named_loop_fails_the_check() {
    // Given the old workflow with a loop over five named files, then whole_task_exports is missing.
    let old = WORKFLOW.replace(
        r#"cargo test --release --locked -p "$LIB_CAPI_PACKAGE""#,
        r#"for name in polygon_offset polygon_tools replay stair_framing_exports uncertain_measured; do cargo test --release --locked -p "$LIB_CAPI_PACKAGE" --test "$name"; done"#,
    );
    assert!(check_capi_tests(&old, &capi_test_stems()).is_err());
}

#[test]
fn a_new_test_file_is_not_run_by_the_emulated_job() {
    // Given a new capi test file and the emulated step that names files, then the check fails for the emulated job.
    let mut stems = capi_test_stems();
    stems.push("new_unlisted_file".to_owned());
    assert_eq!(
        check_capi_tests(WORKFLOW, &stems),
        Err("new_unlisted_file is in no run of job emulated".to_owned())
    );
}

#[test]
fn a_new_file_under_the_old_loop_fails_the_check() {
    // Given the old named loop and a new capi test file, then the check fails: no job runs it.
    let old = WORKFLOW.replace(
        r#"cargo test --release --locked -p "$LIB_CAPI_PACKAGE""#,
        "true",
    );
    let mut stems = capi_test_stems();
    stems.push("new_unlisted_file".to_owned());
    assert!(check_capi_tests(&old, &stems).is_err());
}

#[test]
fn an_excepted_file_with_a_reason_passes_the_check() {
    // Given a file named in an exception line with a reason, then the check accepts it.
    let old = WORKFLOW.replace(
        r#"cargo test --release --locked -p "$LIB_CAPI_PACKAGE""#,
        "true",
    );
    let excepted = format!(
        "{old}\n# capi-test-exception: whole_task_exports: needs a tool the job does not have\n"
    );
    let stems: Vec<String> = capi_test_stems()
        .into_iter()
        .filter(|s| s != "whole_task_exports")
        .collect();
    assert_eq!(
        check_capi_tests(&excepted, &stems),
        Err("c_release_measured is in no run of job native".to_owned())
    );
}

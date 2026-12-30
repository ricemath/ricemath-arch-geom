//! Checks of the release workflows. The test reads `.github/workflows/` at run time. When that
//! folder is absent (the unpacked crate file), it prints a message and passes.

use std::path::PathBuf;
use std::process::Command;

fn workflows() -> Option<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        eprintln!("no .github/workflows folder here: skipped");
        None
    }
}

fn read(dir: &std::path::Path, name: &str) -> String {
    std::fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// The jobs of a workflow as (name, text): a job starts at a two-space key under `jobs:`.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if !line.starts_with(' ') && !line.is_empty() {
            in_jobs = false;
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn lib_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let b = text.as_bytes();
    let mut i = 0;
    while let Some(p) = text[i..].find("LIB_") {
        let s = i + p;
        let mut e = s + 4;
        while e < b.len() && (b[e].is_ascii_uppercase() || b[e].is_ascii_digit() || b[e] == b'_') {
            e += 1;
        }
        if s == 0 || !(b[s - 1].is_ascii_alphanumeric() || b[s - 1] == b'_') {
            names.push(text[s..e].to_string());
        }
        i = e;
    }
    names
}

/// Names that are used but not defined as `NAME:` in an env block.
fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut bad: Vec<String> = lib_names(text)
        .into_iter()
        .filter(|n| {
            !text
                .lines()
                .any(|l| l.trim_start().starts_with(&format!("{n}:")))
        })
        .collect();
    bad.sort();
    bad.dedup();
    bad
}

fn workflow_files(dir: &std::path::Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| {
            std::path::Path::new(n)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("yml"))
        })
        .collect();
    v.sort();
    v
}

#[test]
fn undefined_lib_name_is_found_and_named() {
    let bad = undefined_lib_names("env:\n  LIB_A: x\njobs:\n  run: echo \"$LIB_A $LIB_B\"\n");
    assert_eq!(bad, vec!["LIB_B".to_string()]);
}

#[test]
fn every_lib_name_is_defined() {
    let Some(dir) = workflows() else { return };
    for f in workflow_files(&dir) {
        let bad = undefined_lib_names(&read(&dir, &f));
        assert!(bad.is_empty(), "{f}: undefined names {bad:?}");
    }
}

#[test]
fn installers_come_before_their_use() {
    let Some(dir) = workflows() else { return };
    for f in workflow_files(&dir) {
        for (job, body) in jobs(&read(&dir, &f)) {
            if body.contains("pytest") {
                assert!(
                    body.contains("pip install") && body.contains("pytest"),
                    "{f} job {job}: pytest is not installed"
                );
            }
            if body.contains("cpanm") {
                assert!(
                    body.contains("PERL5LIB=") && body.contains("GITHUB_ENV"),
                    "{f} job {job}: cpanm without PERL5LIB in GITHUB_ENV"
                );
                assert!(
                    body.contains("install -y cpanminus"),
                    "{f} job {job}: cpanm not installed"
                );
            }
            let uses_java = body.lines().any(|l| {
                let t = l.trim_start();
                !t.starts_with('#')
                    && (t.contains("javac ")
                        || t.contains("mvn ")
                        || t.contains("java --")
                        || t.contains("java -"))
            });
            if uses_java {
                assert!(
                    body.contains("actions/setup-java@"),
                    "{f} job {job}: no setup-java"
                );
                assert!(
                    !body.contains("JAVA_HOME_"),
                    "{f} job {job}: machine Java names"
                );
            }
        }
    }
}

#[test]
fn cpan_version_step_accepts_matching_tags_only() {
    let Some(dir) = workflows() else { return };
    let text = read(&dir, "cpan.yml");
    let start = text.find("Check the tag version against").expect("step");
    let rest = &text[start..];
    let run = rest.find("run: |\n").expect("run") + "run: |\n".len();
    let mut script = String::new();
    for line in rest[run..].lines() {
        if let Some(l) = line.strip_prefix("          ") {
            script.push_str(l);
            script.push('\n');
        } else if line.trim().is_empty() {
            script.push('\n');
        } else {
            break;
        }
    }
    if Command::new("bash").arg("--version").output().is_err() {
        eprintln!("no bash: skipped");
        return;
    }
    let work = std::env::temp_dir().join(format!("cpan_step_{}", std::process::id()));
    std::fs::create_dir_all(&work).unwrap();
    std::fs::write(work.join("Math-RiceMath-ArchGeom-v0.2.0.tar.gz"), b"").unwrap();
    let run_with = |tag: &str| {
        let env_file = work.join("env.txt");
        let _ = std::fs::remove_file(&env_file);
        let st = Command::new("bash")
            .arg("-c")
            .arg(&script)
            .current_dir(&work)
            .env("TAG", tag)
            .env("GITHUB_ENV", &env_file)
            .output()
            .unwrap();
        (
            st.status.success(),
            std::fs::read_to_string(&env_file).unwrap_or_default(),
        )
    };
    for tag in ["v0.2.0", "perl-v0.2.0"] {
        let (ok, env) = run_with(tag);
        assert!(ok, "tag {tag} must pass");
        assert!(env.contains("VERSION=v0.2.0"), "env: {env}");
    }
    assert!(!run_with("v0.2.1").0, "tag v0.2.1 must fail");
    let _ = std::fs::remove_dir_all(&work);
}

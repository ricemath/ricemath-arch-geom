//! COBOL -U calls: scope coverage, plain compatibility, reference replay, diagnostics, page order.
//! Each test compiles the COBOL sources with cobc against the static C library.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

type Res<T> = Result<T, Box<dyn core::error::Error>>;

fn library() -> Res<PathBuf> {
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
        assert!(build.status()?.success(), "capi build");
    }
    Ok(lib)
}

/// Compile one COBOL program against the C library and run it; returns its output.
fn run(name: &str, source: &str) -> Res<String> {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("cobol_{name}"));
    fs::create_dir_all(&dir)?;
    let exe = dir.join("program");
    let built = Command::new("cobc")
        .args(["-x", "-free", "-I", "cobol/copy", source])
        .arg(library()?)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()?;
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let ran = Command::new(&exe).output()?;
    assert!(
        ran.status.success(),
        "{}{}",
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr)
    );
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

fn expected_block(page: &str, example: &str) -> Res<String> {
    let marker = format!("<!-- expected output of {example} -->\n```text\n");
    let rest = page.split(&marker).nth(1).ok_or("marker")?;
    Ok(rest.split("```").next().ok_or("end")?.to_string())
}

#[test]
fn every_in_scope_function_has_a_u_entry() -> Res<()> {
    // Given the scope table, when the copybooks are read, then each in-scope function that has a C
    // _propagate export has a -U record and paragraph that pass arrays by reference.
    let scope = fs::read_to_string("docs/uncertainty-scope.md")?;
    let header = fs::read_to_string("capi/include/ricemath_arch_geom_uncertain.h")?;
    let data = fs::read_to_string("cobol/copy/rm-archgeom-measured.cpy")?;
    let calls = fs::read_to_string("cobol/copy/rm-archgeom-measured-calls.cpy")?;
    let mut covered = 0;
    for line in scope.lines().filter(|l| l.contains("| in scope |")) {
        let name = line.split('`').nth(1).ok_or("name")?;
        if !header.contains(&format!("rm_arch_geom_{name}_propagate(")) {
            assert_eq!(name, "truncated_prism_volume");
            continue;
        }
        covered += 1;
        let u = format!("{}-U", name.replace('_', "-").to_uppercase());
        assert!(
            data.contains(&format!("       01 {u}.\n")),
            "{name}: no record"
        );
        assert!(
            calls.contains(&format!("       RUN-{u}.\n")),
            "{name}: no paragraph"
        );
        assert!(calls.contains(&format!("\"rm_arch_geom_{name}_propagate\" USING")));
        assert!(calls.contains(&format!("BY REFERENCE {u}-OUT(1)")));
    }
    assert_eq!(covered, 32);
    Ok(())
}

#[test]
fn generated_files_are_current() -> Res<()> {
    let out = Command::new("python3")
        .args(["-I", "cobol/gen_measured.py", "--check"])
        .output()?;
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(())
}

#[test]
fn measured_example_matches_page() -> Res<()> {
    let out = run("example", "cobol/examples/measured.cob")?;
    let page = fs::read_to_string("cobol/USAGE.md")?;
    assert_eq!(out, expected_block(&page, "cobol/examples/measured.cob")?);
    Ok(())
}

#[test]
fn reference_table_agrees_in_cobol() -> Res<()> {
    let out = run("reference", "cobol/test/measured_reference.cob")?;
    assert!(out.contains("reference rows ok: 11"), "{out}");
    Ok(())
}

#[test]
fn diagnostics_notes_and_correlation() -> Res<()> {
    let out = run("measured", "cobol/test/measured.cob")?;
    assert!(out.contains("measured checks ok"), "{out}");
    Ok(())
}

#[test]
fn page_shows_plain_usage_before_uncertainty() -> Res<()> {
    let page = fs::read_to_string("cobol/USAGE.md")?;
    let section = page
        .find("\n## Uncertainty calls\n")
        .ok_or("no uncertainty section")?;
    let before = page.get(..section).ok_or("split")?.to_lowercase();
    assert!(
        !before.contains("uncertain"),
        "uncertainty before its section"
    );
    assert!(before.contains("rm_archgeom_winder_tread"));
    let after = page.get(section..).ok_or("split")?;
    assert!(after.contains("rm_archgeom_pitch_angle") && after.contains("RUN-PITCH-ANGLE-U"));
    assert!(after.contains("Plain calls do not change"));
    assert!(after.contains("near_limit") && after.contains("unavailable"));
    Ok(())
}

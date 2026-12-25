//! Fortran measured generics: scope coverage, plain calls, reference replay, diagnostics, page order.
//! Each test compiles the Fortran sources with gfortran against the static C library.

use std::fs;
use std::path::PathBuf;
#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
mod tool_present;

type Res<T> = Result<T, Box<dyn core::error::Error>>;

#[cfg(all(unix, not(target_env = "musl")))]
const FLAGS: [&str; 4] = ["-std=f2018", "-Wall", "-Wextra", "-Werror"];

#[cfg(all(unix, not(target_env = "musl")))]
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

/// Compile the plain module, the measured module (if `measured`) and `extra`; run with `args`.
#[cfg(all(unix, not(target_env = "musl")))]
fn run(name: &str, measured: bool, extra: &[&str], args: &[&str]) -> Res<String> {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("fortran_{name}"));
    fs::create_dir_all(&dir)?;
    let exe = dir.join("program");
    let mut cmd = Command::new("gfortran");
    cmd.args(FLAGS).arg("-J").arg(&dir);
    cmd.arg("fortran/src/ricemath_archgeom.f90");
    if measured {
        cmd.arg("fortran/src/ricemath_archgeom_measured.f90");
    }
    cmd.args(extra).arg(library()?);
    cmd.args(["-ldl", "-lpthread", "-lm", "-o"]).arg(&exe);
    let built = cmd.output()?;
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let ran = Command::new(&exe).args(args).output()?;
    assert!(
        ran.status.success(),
        "{}{}",
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr)
    );
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

#[cfg(all(unix, not(target_env = "musl")))]
fn expected_block(page: &str, example: &str) -> Res<String> {
    let marker = format!("<!-- expected output of {example} -->\n```text\n");
    let rest = page.split(&marker).nth(1).ok_or("marker")?;
    Ok(rest.split("```").next().ok_or("end")?.to_string())
}

#[test]
fn every_in_scope_function_has_a_same_name_generic() -> Res<()> {
    // Given the scope table, when the Fortran modules are read, then each in-scope function that
    // has a C _propagate export has a same-name generic, and its plain specific procedure stays.
    let scope = fs::read_to_string("docs/uncertainty-scope.md")?;
    let header = fs::read_to_string("capi/include/ricemath_arch_geom_uncertain.h")?;
    let plain = fs::read_to_string("fortran/src/ricemath_archgeom.f90")?;
    let measured = fs::read_to_string("fortran/src/ricemath_archgeom_measured.f90")?;
    let mut covered = 0;
    for line in scope.lines().filter(|l| l.contains("| in scope |")) {
        let name = line.split('`').nth(1).ok_or("name")?;
        if !header.contains(&format!("rm_arch_geom_{name}_propagate("))
            || name == "truncated_prism_volume"
        {
            // The plain call takes arrays of numbers, so the Fortran generic has no same-name form.
            assert_eq!(name, "truncated_prism_volume");
            continue;
        }
        covered += 1;
        assert!(
            measured.contains(&format!("interface rm_archgeom_{name}\n")),
            "{name}: no generic"
        );
        assert!(
            plain.contains(&format!("end function rm_archgeom_{name}\n")),
            "{name}: plain procedure missing"
        );
        assert!(measured.contains(&format!("name=\"rm_arch_geom_{name}_propagate\"")));
    }
    assert_eq!(covered, 32);
    Ok(())
}

#[cfg(unix)]
#[test]
fn generated_files_are_current() -> Res<()> {
    if !tool_present::tool_present("python3", "--version") {
        return Ok(());
    }
    let out = Command::new("python3")
        .args(["-I", "fortran/gen_measured.py", "--check"])
        .output()?;
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(())
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn plain_example_compiles_unchanged() -> Res<()> {
    if !tool_present::tool_present("gfortran", "--version") {
        return Ok(());
    }
    // Given the plain example, when it is built with the plain module alone, then the output is the
    // one in the page.
    let out = run("plain", false, &["fortran/example/rafter.f90"], &[])?;
    let page = fs::read_to_string("fortran/README.md")?;
    assert_eq!(out, expected_block(&page, "fortran/example/rafter.f90")?);
    Ok(())
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn measured_example_matches_page() -> Res<()> {
    if !tool_present::tool_present("gfortran", "--version") {
        return Ok(());
    }
    let out = run("example", true, &["fortran/example/measured.f90"], &[])?;
    let page = fs::read_to_string("fortran/README.md")?;
    assert_eq!(out, expected_block(&page, "fortran/example/measured.f90")?);
    Ok(())
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn reference_table_agrees_in_fortran() -> Res<()> {
    if !tool_present::tool_present("gfortran", "--version") {
        return Ok(());
    }
    let out = run(
        "reference",
        true,
        &["fortran/test/reference.f90"],
        &["tests/data/uncertain_reference.tsv"],
    )?;
    assert!(out.contains("reference rows ok: 11"), "{out}");
    Ok(())
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn diagnostics_notes_and_correlation() -> Res<()> {
    if !tool_present::tool_present("gfortran", "--version") {
        return Ok(());
    }
    let out = run("measured", true, &["fortran/test/measured.f90"], &[])?;
    assert!(out.contains("measured checks ok"), "{out}");
    Ok(())
}

#[test]
fn page_shows_plain_example_before_uncertainty() -> Res<()> {
    let page = fs::read_to_string("fortran/README.md")?;
    let section = page
        .find("\n## Uncertainty calls\n")
        .ok_or("no uncertainty section")?;
    let before = page.get(..section).ok_or("split")?.to_lowercase();
    assert!(
        !before.contains("uncertain"),
        "uncertainty before its section"
    );
    assert!(before.contains("## one complete example"));
    let after = page.get(section..).ok_or("split")?;
    assert!(after.contains("rm_archgeom_pitch_angle(3.0_c_double"));
    assert!(after.contains("rm_measured("));
    assert!(after.contains("Plain calls do not change"));
    assert!(after.contains("near_limit") && after.contains("unavailable"));
    Ok(())
}

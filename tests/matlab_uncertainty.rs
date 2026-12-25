//! MATLAB uncertain scalar structs: generated coverage of the scoped functions, the usage page and
//! the Octave replay of the reference file. The Octave step skips when `octave` is not installed.

use std::fs;
use std::path::PathBuf;
#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
mod tool_present;

type Res<T> = Result<T, Box<dyn core::error::Error>>;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn scoped_functions() -> Res<Vec<String>> {
    let scope = fs::read_to_string(root().join("docs/uncertainty-scope.md"))?;
    Ok(scope
        .lines()
        .filter(|l| l.starts_with("| `") && l.contains("| in scope |"))
        .filter_map(|l| l.split('`').nth(1).map(str::to_owned))
        .collect())
}

#[cfg(unix)]
#[test]
fn generated_files_are_current() -> Res<()> {
    if !tool_present::tool_present("python3", "--version") {
        return Ok(());
    }
    let out = Command::new("python3")
        .args(["-I", "tools/matlab/gen_mex.py", "--check"])
        .current_dir(root())
        .output()?;
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    Ok(())
}

#[test]
fn every_scoped_function_has_an_uncertain_thunk() -> Res<()> {
    let table = fs::read_to_string(root().join("matlab/generated/ricemath_archgeom_mex_table.h"))?;
    // Every scoped function has a thunk; truncated_prism_volume takes the arrays of the plain call.
    let missing: Vec<String> = scoped_functions()?
        .into_iter()
        .filter(|name| !table.contains(&format!("rm_mex_u_{name}(")))
        .collect();
    assert!(missing.is_empty(), "no uncertain thunk for {missing:?}");
    Ok(())
}

#[test]
fn usage_page_order() -> Res<()> {
    let page = fs::read_to_string(root().join("docs/matlab.md"))?;
    let quick = page.find("## Quick start").ok_or("no quick start")?;
    let uncertain = page
        .find("## Uncertain inputs")
        .ok_or("no uncertain section")?;
    let intro = &page[..quick];
    assert!(!intro.contains("std_dev") && !intro.contains("uncertain"));
    let section = &page[uncertain..];
    let end = section[3..].find("\n## ").ok_or("no end")?;
    let section = &section[..end];
    let plain = section.find("% Plain call").ok_or("no plain call")?;
    let measured = section.find("struct('value'").ok_or("no measured call")?;
    assert!(plain < measured);
    for text in [
        "Plain calls do not change",
        "Inputs are independent",
        "r.gradient",
        "stored as a `double`",
        "ricemath:archgeom:near_limit",
    ] {
        assert!(section.contains(text), "{text}");
    }
    Ok(())
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn octave_replays_the_reference() -> Res<()> {
    if !tool_present::tool_present("mkoctfile", "--version") {
        return Ok(());
    }
    let lib = root().join("target/release/libricemath_arch_geom_capi.a");
    if !lib.is_file() {
        return Ok(());
    }
    if !tool_present::tool_present("octave", "--version") {
        return Ok(());
    }
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("matlab_uncertainty");
    fs::create_dir_all(&dir)?;
    let mex = dir.join("ricemath_archgeom_mex");
    let built = Command::new("mkoctfile")
        .args(["--mex", "-std=c99", "-Wall", "-Wextra", "-Werror"])
        .args([
            "-Icapi/include",
            "-Imatlab/generated",
            "matlab/src/mex_core.c",
        ])
        .arg(&lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&mex)
        .current_dir(root())
        .output()?;
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let eval = format!(
        "addpath('matlab/src','matlab/generated','matlab/tests','{}'); test_uncertain(); disp('PASS')",
        dir.display()
    );
    let run = Command::new("octave")
        .args(["--no-gui", "--quiet", "--eval", &eval])
        .current_dir(root())
        .output()?;
    let text = String::from_utf8_lossy(&run.stdout);
    assert!(
        run.status.success() && text.contains("PASS"),
        "{text}{}",
        String::from_utf8_lossy(&run.stderr)
    );
    Ok(())
}

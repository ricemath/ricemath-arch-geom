//! Installs the R package into a temporary library and runs the testthat file of the uncertain
//! scalar inputs. The test skips when R or the built C library is missing.

use std::fs;
use std::path::PathBuf;
#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
mod tool_present;

#[cfg(all(unix, not(target_env = "musl")))]
fn run(cmd: &mut Command) -> Result<(), Box<dyn core::error::Error>> {
    let out = cmd.output()?;
    if out.status.success() {
        return Ok(());
    }
    Err(format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
    .into())
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn r_uncertain_tests_pass() -> Result<(), Box<dyn core::error::Error>> {
    // Given the R package and the built C library, when testthat runs test-uncertain.R, then
    // every scenario passes.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let lib = root.join("target").join("release");
    let built = fs::read_dir(&lib).is_ok_and(|d| {
        d.flatten().any(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with("libricemath_arch_geom_capi")
        })
    });
    if !built || !tool_present::tool_present("Rscript", "--version") {
        return Ok(());
    }
    let tmp = std::env::temp_dir().join(format!("archgeom-r-{}", std::process::id()));
    let copy = tmp.join("r");
    let library = tmp.join("lib");
    fs::create_dir_all(&library)?;
    run(Command::new("cp").arg("-r").arg(root.join("r")).arg(&copy))?;
    let description = fs::read_to_string(copy.join("DESCRIPTION"))?
        .replace("\"cph\"))", "\"cph\"), email = \"maintainer@example.org\")");
    fs::write(copy.join("DESCRIPTION"), description)?;
    run(Command::new("R")
        .args(["CMD", "INSTALL", "--no-test-load", "-l"])
        .arg(&library)
        .arg(&copy)
        .env("RICEMATH_CAPI_INCLUDE", root.join("capi").join("include"))
        .env("RICEMATH_CAPI_LIB", &lib))?;
    let script = format!(
        ".libPaths(c('{}', .libPaths())); library(testthat); library(archgeom); \
         r <- as.data.frame(test_file('r/tests/testthat/test-uncertain.R', reporter = 'silent')); \
         if (sum(r$failed) + sum(r$error) > 0) quit(status = 1)",
        library.display()
    );
    let result = run(Command::new("Rscript")
        .args(["-e", &script])
        .current_dir(&root)
        .env("ARCHGEOM_REPO", &root)
        .env("LD_LIBRARY_PATH", &lib));
    let _ = fs::remove_dir_all(&tmp);
    result
}

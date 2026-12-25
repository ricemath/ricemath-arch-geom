//! Builds and runs `capi/tests/uncertain_measured.c` (C99) against the static library, and checks
//! that the header declares both measured precisions for every in-scope function.
use std::path::PathBuf;
#[cfg(all(unix, not(target_env = "musl")))]
use std::process::Command;

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[cfg(all(unix, not(target_env = "musl")))]
fn target_dir() -> PathBuf {
    let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    tmp.join("..").join(profile)
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn c99_caller_checks_measured_calls() {
    let profile = target_dir();
    let lib = profile.join("libricemath_arch_geom_capi.a");
    if !lib.is_file() {
        let mut build = Command::new(env!("CARGO"));
        build.args(["build", "--offline", "-p", "ricemath-arch-geom-capi"]);
        if !cfg!(debug_assertions) {
            build.arg("--release");
        }
        assert!(build.current_dir(root()).status().expect("cargo").success());
    }
    if !tool_present::tool_present("cc", "--version") {
        return;
    }
    let exe = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("uncertain_measured_c");
    let cc = Command::new("cc")
        .current_dir(root())
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .args(["-I", "capi/include", "-I", "capi/tests"])
        .arg("capi/tests/uncertain_measured.c")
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
    let run = Command::new(&exe)
        .current_dir(root())
        .arg("tests/data/uncertain_reference.tsv")
        .output()
        .expect("run");
    let text = String::from_utf8_lossy(&run.stdout);
    assert!(run.status.success(), "{text}");
    assert!(text.contains("uncertain measured C ok"), "{text}");
}

/// `truncated_prism_volume` has no propagation form in the core crate yet, so it has no
/// measured call. Every other in-scope function has both.
#[test]
fn header_has_both_precisions_for_every_in_scope_function() {
    let scope = std::fs::read_to_string(root().join("docs/uncertainty-scope.md")).expect("scope");
    let header =
        std::fs::read_to_string(root().join("capi/include/ricemath_arch_geom_uncertain.h"))
            .expect("header");
    let mut seen = 0;
    for line in scope.lines().filter(|l| l.contains("| in scope |")) {
        let name = line.split('`').nth(1).expect("name");
        if name == "truncated_prism_volume" {
            continue;
        }
        for symbol in [
            format!("rm_arch_geom_{name}_u("),
            format!("rm_arch_geom_{name}_f32_u("),
        ] {
            assert!(header.contains(&symbol), "{symbol}");
        }
        seen += 1;
    }
    assert_eq!(seen, 32);
}

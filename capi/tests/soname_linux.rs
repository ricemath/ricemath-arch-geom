//! On Linux the shared C library has the SONAME `libricemath_arch_geom_capi.so`, and a program
//! linked with its full path records only the short name as NEEDED.
#![cfg(all(test, target_os = "linux"))]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_arch_geom_capi.so";

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn find_shared() -> PathBuf {
    let root = manifest().join("..").join("target");
    for profile in ["debug", "release"] {
        let p = root.join(profile).join(SHORT);
        if p.is_file() {
            return p;
        }
    }
    let started = Command::new(env!("CARGO"))
        .args(["build", "--offline", "-p", "ricemath-arch-geom-capi"])
        .current_dir(manifest().join(".."))
        .status();
    assert!(started.is_ok(), "cargo build starts");
    let Ok(status) = started else {
        return root.join("debug").join(SHORT);
    };
    assert!(status.success(), "cargo build of the C library failed");
    let p = root.join("debug").join(SHORT);
    assert!(p.is_file(), "shared library not found at {}", p.display());
    p
}

fn readelf_dynamic(path: &Path) -> String {
    let started = Command::new("readelf").arg("-d").arg(path).output();
    assert!(started.is_ok(), "readelf runs");
    let Ok(out) = started else {
        return String::new();
    };
    assert!(out.status.success(), "readelf -d failed");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn needed(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| {
            let start = l.find('[')? + 1;
            let end = l.rfind(']')?;
            Some(l[start..end].to_string())
        })
        .collect()
}

#[test]
fn soname_is_short_name() {
    let lib = find_shared();
    let dynamic = readelf_dynamic(&lib);
    let line = dynamic
        .lines()
        .find(|l| l.contains("(SONAME)"))
        .unwrap_or_default();
    assert!(
        line.contains(&format!("Library soname: [{SHORT}]")),
        "SONAME line is: {line:?}"
    );
}

#[test]
fn program_linked_by_full_path_needs_short_name() {
    let lib = find_shared();
    let dir = std::env::temp_dir().join(format!("soname-linux-{}", std::process::id()));
    assert!(std::fs::create_dir_all(&dir).is_ok(), "temp folder");
    let exe = dir.join("smoke");
    let started = Command::new("cc")
        .args(["-std=c99", "-I"])
        .arg(manifest().join("include"))
        .arg(manifest().join("tests").join("smoke.c"))
        .arg(&lib)
        .args(["-lm", "-o"])
        .arg(&exe)
        .status();
    assert!(started.is_ok(), "cc runs");
    let Ok(status) = started else {
        return;
    };
    assert!(status.success(), "linking with the full path failed");
    let names = needed(&readelf_dynamic(&exe));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        names.iter().any(|n| n == SHORT),
        "NEEDED list lacks {SHORT}: {names:?}"
    );
    assert!(
        names.iter().all(|n| !n.contains('/')),
        "NEEDED list has a path: {names:?}"
    );
}

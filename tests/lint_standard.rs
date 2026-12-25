//! Gate regression checks for lint standard v1 and its rejection cases.

mod common;

#[test]
fn float_conversions_need_no_lint_exceptions() {
    let source = include_str!("../src/float.rs");
    assert!(!source.contains(concat!("#[ex", "pect(")));
}

#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
mod tool_present;
use common::Case;
use ricemath_arch_geom::{Error, Float, ramp_check};

fn check<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let result = ramp_check::<T>(c.arg(0), c.arg(1), c.arg(2), c.arg(3))?;
    Ok(vec![
        T::from_u32(u32::from(result.slope_ok)),
        T::from_u32(u32::from(result.rise_ok)),
        T::from_u32(u32::from(result.all_ok())),
    ])
}

#[test]
fn lint_changes_preserve_fixture_replay() {
    let stats = common::replay::<f64, _>("ramp_check", "-", check);
    assert!(stats.rows > 0);
}

#[cfg(unix)]
#[test]
fn lint_standard_and_direct_and_conditional_rejection_cases_pass() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    for args in [Vec::<&str>::new(), vec!["--self-test"]] {
        let output = Command::new("python3")
            .arg("-I")
            .arg("tools/lint/check_lints.py")
            .args(args)
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

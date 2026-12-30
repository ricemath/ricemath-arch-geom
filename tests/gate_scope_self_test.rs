//! Runs the self-test of `tools/gate_scope.py`, the program that leaves out the gate steps of the
//! languages that a review change does not touch. The crate package has no tools/ folder, so the
//! test passes with a message when python3 or the program is not there.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        println!("skip: tools/gate_scope.py is not in this package");
        return;
    }
    let output = match Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .current_dir(root)
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            println!("skip: python3 is not available: {error}");
            return;
        }
    };
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "gate_scope self-test failed:\n{stdout}"
    );
    assert!(
        stdout.contains("gate_scope self-test: ok"),
        "unexpected output: {stdout}"
    );
}

//! Gate regression checks for public function documentation.

use std::process::Command;

#[test]
fn public_function_docs_and_rejection_cases_pass() {
    for args in [Vec::<&str>::new(), vec!["--self-test"]] {
        let output = Command::new("python3")
            .arg("-I")
            .arg("tools/lint/check_fn_docs.py")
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

//! Find the Python interpreter for the tests of the repository tools.

use std::process::Command;

/// Return the command of a Python 3 that runs, or print why the test skips.
pub(crate) fn python() -> Option<&'static str> {
    let found = ["python3", "python"].into_iter().find(|name| {
        Command::new(name)
            .args(["-c", "import sys; sys.exit(sys.version_info[0] != 3)"])
            .output()
            .is_ok_and(|output| output.status.success())
    });
    if found.is_none() {
        eprintln!("skipped: Python 3 is missing, and this test checks a repository tool");
    }
    found
}

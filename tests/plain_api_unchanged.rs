//! Pins the plain API: each public signature, each C header function and the result bits of each
//! public scalar function stay as in `tests/data/plain_api.txt`. A new function is allowed.
//! The test never writes the data; see `tests/plain_api_write.rs`.

mod plain_api_support;

// not here: error_kind: C boundary helper that maps a code to a number; it has no float argument
// not here: error_kind_name: C boundary helper that gives a text; it has no float argument
// not here: version: C boundary helper that gives a text; it has no float argument

#[test]
fn libm_version_is_exact() -> Result<(), Box<dyn core::error::Error>> {
    // Given Cargo.toml, when it is read, then libm is pinned to the one version of all ricemath libraries.
    let text = std::fs::read_to_string("Cargo.toml")?;
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with("libm"))
        .unwrap_or("");
    assert!(line.contains("\"=0.2.16\""), "libm is not pinned: {line}");
    assert!(
        !text.contains("force-soft-floats"),
        "force-soft-floats is on"
    );
    Ok(())
}

#[test]
fn pinned_signatures_and_results_are_unchanged() -> Result<(), Box<dyn core::error::Error>> {
    // Given the pinned data, when the sources are read again, then every pinned line is still there.
    let data = std::fs::read_to_string("tests/data/plain_api.txt")?;
    let now: std::collections::HashSet<String> = plain_api_support::render()
        .lines()
        .map(str::to_string)
        .collect();
    let mut bad = Vec::new();
    let mut count = 0;
    for line in data
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        count += 1;
        if !now.contains(line) {
            let mut f = line.split('|');
            let kind = f.next().unwrap_or("");
            let name = if kind == "sig" || kind == "val" {
                f.nth(1).unwrap_or("")
            } else {
                f.next().unwrap_or("")
            };
            bad.push(format!("{kind} {name}: {line}"));
        }
    }
    assert!(count > 100, "pinned data is too short: {count}");
    assert!(bad.is_empty(), "changed or missing:\n{}", bad.join("\n"));
    Ok(())
}

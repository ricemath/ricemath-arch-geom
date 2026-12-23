//! Pins the plain API: each public signature, each C header function and the result bits of each
//! public scalar function stay as in `tests/data/plain_api.txt`. A new function is allowed.
//! The test never writes the data; see `tests/plain_api_write.rs`.

mod plain_api_support;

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

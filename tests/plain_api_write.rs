//! Writes `tests/data/plain_api.txt`. Run it only when a change of the plain API is wanted:
//! `cargo test --offline --locked -j 2 --test plain_api_write -- --ignored`.

mod plain_api_support;

#[test]
#[ignore = "writes tests/data/plain_api.txt; run on purpose"]
fn write_plain_api_data() -> Result<(), Box<dyn core::error::Error>> {
    // Given the sources, when run, then the data file holds the current pins.
    std::fs::write("tests/data/plain_api.txt", plain_api_support::render())?;
    Ok(())
}

//! Dependency-free batch timings and checks for the published benchmark document.

#[test]
fn benchmark_document_has_all_measurements_and_repeat_command() -> Result<(), Box<dyn std::error::Error>> {
    // Given the document, when parsed, then every function/type/size has three measurements.
    let doc = std::fs::read_to_string("docs/benchmarks.md")?;
    assert!(doc.contains("cargo test --offline --locked -j 2 --release --bench batch --features simd -- --ignored --nocapture"));
    assert!(doc.contains("| Function | Type | Elements | Scalar loop | Scalar batch | SIMD batch |"));
    let rows: Vec<_> = doc.lines().filter(|line| line.starts_with("| `")).collect();
    assert_eq!(rows.len(), 30);
    for function in ["prismoidal_volume", "average_end_area_volume", "frustum_volume", "cone_frustum_volume", "spherical_cap_volume"] {
        for precision in ["f32", "f64"] {
            for count in ["64", "1000", "100000"] {
                let prefix = format!("| `{function}` | {precision} | {count} |");
                let matching: Vec<_> = rows.iter().filter(|row| row.starts_with(&prefix)).collect();
                assert_eq!(matching.len(), 1, "{prefix}");
                for row in matching {
                    let cells: Vec<_> = row.split('|').map(str::trim).collect();
                    assert_eq!(cells.len(), 8);
                    for cell in cells.iter().skip(4).take(3) {
                        let value: f64 = cell.parse()?;
                        assert!(value.is_finite() && value > 0.0);
                    }
                }
            }
        }
    }
    Ok(())
}

#[test]
fn readme_explains_simd_and_equal_bits() -> Result<(), Box<dyn std::error::Error>> {
    // Given the README, when read, then it shows feature selection and the result guarantee.
    let readme = std::fs::read_to_string("README.md")?;
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("same bits as the scalar function"));
    assert!(readme.contains("[docs/benchmarks.md](docs/benchmarks.md)"));
    Ok(())
}

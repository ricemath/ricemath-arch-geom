//! Dependency-free batch timings and checks for the published benchmark document.

#[test]
fn benchmark_document_has_all_measurements_and_repeat_command()
-> Result<(), Box<dyn core::error::Error>> {
    // Given the document, when parsed, then every function/type/size has three measurements.
    let doc = std::fs::read_to_string("docs/benchmarks.md")?;
    assert!(doc.contains("cargo test --offline --locked -j 2 --release --bench batch --features simd -- --ignored --nocapture"));
    assert!(
        doc.contains("| Function | Type | Elements | Scalar loop | Scalar batch | SIMD batch |")
    );
    let rows: Vec<_> = doc.lines().filter(|line| line.starts_with("| `")).collect();
    assert_eq!(rows.len(), 30);
    for function in [
        "prismoidal_volume",
        "average_end_area_volume",
        "frustum_volume",
        "cone_frustum_volume",
        "spherical_cap_volume",
    ] {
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
fn readme_explains_simd_and_equal_bits() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README, when read, then it shows feature selection and the result guarantee.
    let readme = std::fs::read_to_string("README.md")?;
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("same bits as the scalar function"));
    assert!(readme.contains("[docs/benchmarks.md](docs/benchmarks.md)"));
    Ok(())
}

#[cfg(feature = "simd")]
mod timing {
    use core::hint::black_box;
    use core::time::Duration;
    use ricemath_arch_geom::{BatchError, Error, Float, batch, batch_kernel};
    use std::io::{self, Write};
    use std::time::Instant;

    fn elapsed(mut run: impl FnMut(), repeats: u32, count: u32) -> f64 {
        run();
        let mut samples = [Duration::ZERO; 5];
        for sample in &mut samples {
            let start = Instant::now();
            for _ in 0..repeats {
                run();
            }
            *sample = start.elapsed();
        }
        samples.sort_unstable();
        samples.get(2).copied().unwrap_or_default().as_secs_f64() * 1e9
            / f64::from(repeats)
            / f64::from(count)
    }

    fn measure<T: Float, const N: usize>(
        name: &str,
        precision: &str,
        scalar: impl Fn([T; N]) -> Result<T, Error>,
        batch: impl Fn(&[Vec<T>; N], &mut [Result<T, Error>]) -> Result<(), BatchError>,
    ) -> Result<(), Box<dyn core::error::Error>> {
        for count in [64_u32, 1000, 100_000] {
            let inputs: [Vec<T>; N] = core::array::from_fn(|_| {
                (0..count)
                    .map(|i| T::from_f64(1.0 + f64::from(i % 97) / 128.0))
                    .collect()
            });
            let mut output = vec![Ok(T::ZERO); usize::try_from(count)?];
            let repeats = (2_000_000 / count).max(2);
            let scalar_loop = elapsed(
                || {
                    let mut lanes = black_box(&inputs).each_ref().map(|v| v.iter());
                    for out in &mut output {
                        *out = scalar(
                            lanes
                                .each_mut()
                                .map(|lane| lane.next().copied().unwrap_or(T::ZERO)),
                        );
                    }
                    black_box(&output);
                },
                repeats,
                count,
            );
            let reference: Vec<_> = output
                .iter()
                .map(|v| v.map(|x| x.to_f64().to_bits()))
                .collect();
            let mut times = [0.0; 2];
            for (force, time) in [true, false].into_iter().zip(&mut times) {
                batch::force_scalar(force);
                // Validate outside the timed section; each repetition reuses the same slices.
                batch(&inputs, &mut output)?;
                assert_eq!(
                    output
                        .iter()
                        .map(|v| v.map(|x| x.to_f64().to_bits()))
                        .collect::<Vec<_>>(),
                    reference
                );
                *time = elapsed(
                    || {
                        assert!(batch(black_box(&inputs), &mut output).is_ok());
                        black_box(&output);
                    },
                    repeats,
                    count,
                );
            }
            let [scalar_batch, simd_batch] = times;
            writeln!(
                io::stdout().lock(),
                "| `{name}` | {precision} | {count} | {scalar_loop:.3} | {scalar_batch:.3} | {simd_batch:.3} |"
            )?;
        }
        Ok(())
    }

    macro_rules! measures {
        ($ty:ty; $($scalar:ident, $batch:ident, [$($arg:ident),+]);+ $(;)?) => {
            $(measure::<$ty, { [$(stringify!($arg)),+].len() }>(
                stringify!($scalar), stringify!($ty),
                |[$($arg),+]| ricemath_arch_geom::$scalar($($arg),+),
                |[$($arg),+], output| ricemath_arch_geom::$batch($($arg),+, output),
            )?;)+
        };
    }

    #[test]
    #[ignore = "manual release measurement; run the command in docs/benchmarks.md"]
    fn measure_all_batches() -> Result<(), Box<dyn core::error::Error>> {
        batch::force_scalar(false);
        let kernel = batch_kernel();
        assert_ne!(
            kernel, "scalar",
            "this measurement requires an AVX2 or NEON processor"
        );
        writeln!(
            io::stdout().lock(),
            "Kernel: {kernel}\n| Function | Type | Elements | Scalar loop | Scalar batch | SIMD batch |\n|---|---|---|---|---|---|"
        )?;
        measures!(f32;
            prismoidal_volume, prismoidal_volume_batch, [a, b, c, d];
            average_end_area_volume, average_end_area_volume_batch, [a, b, c];
            frustum_volume, frustum_volume_batch, [a, b, c];
            cone_frustum_volume, cone_frustum_volume_batch, [a, b, c];
            spherical_cap_volume, spherical_cap_volume_batch, [a, b];
        );
        measures!(f64;
            prismoidal_volume, prismoidal_volume_batch, [a, b, c, d];
            average_end_area_volume, average_end_area_volume_batch, [a, b, c];
            frustum_volume, frustum_volume_batch, [a, b, c];
            cone_frustum_volume, cone_frustum_volume_batch, [a, b, c];
            spherical_cap_volume, spherical_cap_volume_batch, [a, b];
        );
        Ok(())
    }
}

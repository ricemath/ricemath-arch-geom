//! Dependency-free time per call of three plain scalar functions (`f64`), for `docs/benchmarks.md`.
//! Run: `cargo test --offline --locked -j 2 --release --bench plain_calls -- --ignored --nocapture`.

use core::hint::black_box;
use ricemath_arch_geom::{pitch_angle, rafter_length, roof_surface_area};
use std::time::Instant;

const CALLS: u32 = 2_000_000;
const SAMPLES: usize = 5;

/// Median nanoseconds per call of `f`, after one warm-up sample.
fn median_ns(f: impl Fn(f64) -> f64) -> f64 {
    let mut times = Vec::with_capacity(SAMPLES);
    for sample in 0..=SAMPLES {
        let start = Instant::now();
        let mut sum = 0.0;
        for i in 0..CALLS {
            // Inputs cycle from 1 to 1.75 in steps of 1/128.
            let x = 1.0 + f64::from(i % 96) / 128.0;
            sum += f(black_box(x));
        }
        black_box(sum);
        if sample > 0 {
            times.push(start.elapsed().as_secs_f64() * 1e9 / f64::from(CALLS));
        }
    }
    times.sort_by(f64::total_cmp);
    times.get(SAMPLES / 2).copied().unwrap_or(f64::NAN)
}

#[test]
#[ignore = "timing run; use the command in the file header"]
fn time_plain_calls() {
    // Given valid inputs, when timed, then each function reports a finite positive time per call.
    let rows = [
        (
            "pitch_angle",
            median_ns(|x| pitch_angle(x, 2.0 * x).unwrap_or(f64::NAN)),
        ),
        (
            "rafter_length",
            median_ns(|x| rafter_length(10.0 * x, 0.5 * x).unwrap_or(f64::NAN)),
        ),
        (
            "roof_surface_area",
            median_ns(|x| roof_surface_area(50.0 * x, 0.5 * x).unwrap_or(f64::NAN)),
        ),
    ];
    for (name, ns) in rows {
        println!("| `{name}` | {ns:.2} |");
        assert!(ns.is_finite() && ns > 0.0, "{name}");
    }
}

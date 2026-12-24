//! The example blocks of the page on numbers with an uncertainty: each printed result equals the text on the page.

use ricemath_arch_geom::rafter_length;
use ricemath_arch_geom::{pitch::rafter_length_u, uncertain::Measured};

fn page() -> &'static str {
    include_str!("../docs/guide/numbers-with-an-uncertainty.md")
}

/// The text blocks of the page, in order.
fn text_blocks() -> Vec<String> {
    let mut blocks = Vec::new();
    let mut open: Option<Vec<&str>> = None;
    for line in page().lines() {
        if line == "```text" {
            open = Some(Vec::new());
        } else if line == "```" {
            if let Some(lines) = open.take() {
                blocks.push(lines.join("\n"));
            }
        } else if let Some(lines) = open.as_mut() {
            lines.push(line);
        }
    }
    blocks
}

fn plain_example() -> String {
    let rafter = rafter_length(12.0_f64, 0.5).unwrap();
    format!("rafter length: {rafter:.4}")
}

fn uncertain_example() -> String {
    let run = Measured::new(12.0_f64, 0.1).unwrap();
    let pitch = Measured::new(0.5_f64, 0.01).unwrap();
    let rafter = rafter_length_u(run, pitch).unwrap();
    format!(
        "rafter length: {:.4} +/- {:.4}",
        rafter.value, rafter.std_dev
    )
}

fn warning_example() -> String {
    let run = Measured::new(0.1_f64, 0.06).unwrap();
    let pitch = Measured::exact(0.5_f64);
    let rafter = rafter_length_u(run, pitch).unwrap();
    format!("{rafter}")
}

#[test]
fn page_examples_print_the_text_on_the_page() {
    // Given each example on the page, when it runs, then its output equals the block after it.
    let blocks = text_blocks();
    assert_eq!(
        blocks,
        [plain_example(), uncertain_example(), warning_example()]
    );
}

#[test]
fn uncertain_value_has_the_bits_of_the_plain_value() {
    // Given the same inputs, when both calls run, then the nominal values are equal.
    let plain = rafter_length(12.0_f64, 0.5).unwrap();
    let run = Measured::new(12.0_f64, 0.1).unwrap();
    let pitch = Measured::new(0.5_f64, 0.01).unwrap();
    let rafter = rafter_length_u(run, pitch).unwrap();
    assert_eq!(rafter.value.to_bits(), plain.to_bits());
    assert!(rafter.warning.is_none());
}

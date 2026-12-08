//! Evidence for the equivalent mutations listed in `docs/mutants/6-float-shade.md`.
//! These tests check the bits at the places where OR and XOR, or a strict and a
//! non-strict comparison, could differ. No test can kill an equivalent mutant.

use ricemath_arch_geom::Float;
use ricemath_arch_geom::polygon::polygon_with_holes_props;

/// Every `f32` value goes through `f64` and back with the same bits: the sign word,
/// the subnormal arm and the normal arm keep each bit (`f64::from` is exact).
fn round_trip_bits(bits: u32) {
    let x = f32::from_bits(bits);
    let back = <f32 as Float>::from_f64(f64::from(x));
    assert_eq!(back.to_bits(), bits, "bits {bits:#010x}");
}

#[test]
fn f32_round_trip_keeps_sign_and_hidden_bit_cases() {
    // Smallest and largest subnormals, the first normals, a binade edge and the largest
    // finite value, each with both signs.
    let edges = [
        0x0000_0001_u32,
        0x0000_0002,
        0x0040_0000,
        0x007f_ffff,
        0x0080_0000,
        0x0080_0001,
        0x00ff_ffff,
        0x0100_0000,
        0x3f80_0000,
        0x3fff_ffff,
        0x7f7f_ffff,
        0x7f80_0000,
    ];
    for bits in edges {
        round_trip_bits(bits);
        round_trip_bits(bits | 0x8000_0000);
    }
    // A stride over the whole positive and negative range.
    let mut bits = 1_u32;
    while bits < 0x7f80_0000 {
        round_trip_bits(bits);
        round_trip_bits(bits | 0x8000_0000);
        bits += 0x0001_0003;
    }
}

#[test]
fn f32_midpoints_round_to_even_in_both_arms() {
    // The exact midpoint of two neighbours rounds to the one with an even last bit.
    for lower in [
        0x0000_0001_u32,
        0x0000_0002,
        0x007f_fffe,
        0x3f80_0000,
        0x3f80_0001,
    ] {
        let a = f64::from(f32::from_bits(lower));
        let b = f64::from(f32::from_bits(lower + 1));
        let mid = f64::midpoint(a, b);
        let even = if lower & 1 == 0 { lower } else { lower + 1 };
        assert_eq!(<f32 as Float>::from_f64(mid).to_bits(), even);
        assert_eq!(<f32 as Float>::from_f64(-mid).to_bits(), even | 0x8000_0000);
    }
}

#[test]
fn f32_nan_keeps_sign_and_stays_nan() {
    for bits in [
        0x7ff8_0000_0000_0000_u64,
        0x7ff0_0000_0000_0001,
        0x7fff_ffff_ffff_ffff,
    ] {
        for sign in [0_u64, 1 << 63] {
            let r = <f32 as Float>::from_f64(f64::from_bits(bits | sign));
            assert!(r.is_nan());
            assert_eq!(r.is_sign_negative(), sign != 0);
        }
    }
}

#[test]
fn counts_at_powers_of_two_are_exact() {
    let mut n = 1_u32;
    while n <= 16_777_216 {
        let v = f64::from(n);
        assert_eq!(v.to_count(), Some(n));
        assert_eq!(v.to_count().map(|c| c - 1), (v - 1.0).to_count());
        n *= 2;
    }
    assert_eq!(0.0_f64.to_count(), Some(0));
}

#[test]
fn zero_area_outer_with_hole_is_an_error() {
    // A flat outer ring has a zero cross sum, so the net area check fails before the
    // sign of the area is chosen.
    let outer = [[0.0_f64, 0.0], [1.0, 0.0], [2.0, 0.0]];
    let hole = [[0.1_f64, 0.0], [0.2, 0.0], [0.3, 0.0]];
    assert!(polygon_with_holes_props(&outer, &[&hole[..]]).is_err());
    assert!(polygon_with_holes_props(&outer, &[]).is_err());
}

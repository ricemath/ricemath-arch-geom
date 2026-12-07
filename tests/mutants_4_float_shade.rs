//! Bit-level evidence for the equivalent float and shade mutations of
//! `docs/mutants/4-float-shade.md`. The expected bits come from the IEEE 754
//! binary32 layout (sign bit 31, exponent bits 23 to 30, quiet bit 22).

use ricemath_arch_geom::Float;
use ricemath_arch_geom::shade::overhang_shade;

fn narrow(bits: u64) -> u32 {
    <f32 as Float>::from_f64(f64::from_bits(bits)).to_bits()
}

#[test]
fn nan_narrowing_keeps_sign_payload_and_quiet_bit() {
    // Given NaN inputs, the exponent, quiet bit and the top payload bits are disjoint.
    assert_eq!(narrow(0x7ff8_0000_0000_0000), 0x7fc0_0000);
    assert_eq!(narrow(0xfff8_0000_0000_0000), 0xffc0_0000);
    // A signaling NaN with only low payload bits becomes a quiet NaN.
    assert_eq!(narrow(0x7ff0_0000_0000_0001), 0x7fc0_0000);
    // Payload bit 29 of the binary64 fraction moves to bit 0 of the binary32 fraction.
    assert_eq!(narrow(0x7ff8_0000_2000_0000), 0x7fc0_0001);
    assert_eq!(narrow(0x7ff0_0000_2000_0000), 0x7fc0_0001);
    // A full payload keeps every fitting bit set.
    assert_eq!(narrow(0x7fff_ffff_ffff_ffff), 0x7fff_ffff);
}

#[test]
fn negative_narrowing_sets_only_the_sign_bit() {
    // Given negative values in every magnitude arm, the sign is ORed onto bit 31.
    assert_eq!(narrow((-0.0_f64).to_bits()), 0x8000_0000);
    assert_eq!(narrow(f64::NEG_INFINITY.to_bits()), 0xff80_0000);
    // -2^-149 is the negative smallest binary32 subnormal.
    assert_eq!(narrow(0xb6a0_0000_0000_0000), 0x8000_0001);
    // -2^-126 is the negative smallest binary32 normal.
    assert_eq!(narrow(0xb810_0000_0000_0000), 0x8080_0000);
    // -(2 - 2^-23) * 2^127 is the negative largest binary32 value.
    assert_eq!(narrow(0xc7ef_ffff_e000_0000), 0xff7f_ffff);
    // -2^128 overflows to negative infinity.
    assert_eq!(narrow(0xc7f0_0000_0000_0000), 0xff80_0000);
}

#[test]
fn counts_keep_the_hidden_bit_at_binade_edges() {
    // Given whole numbers at each power of two and one below it, the count is exact.
    let mut p: u32 = 1;
    while p <= 16_777_216 {
        assert_eq!(f64::from(p).to_count(), Some(p));
        assert_eq!(f64::from(p - 1).to_count(), Some(p - 1));
        assert_eq!(f32::from_u32(p).to_count(), Some(p));
        p *= 2;
    }
}

fn saturates_exactly_at_one<T: Float>() {
    // Given projection * tan(angle) - gap equal to height, the fraction is exactly one.
    let angle = T::HALF;
    let reach = angle.tan();
    let full = overhang_shade(T::ONE, T::ZERO, reach, angle).unwrap();
    assert_eq!(full.to_f64().to_bits(), 1.0_f64.to_bits());
    let over = overhang_shade(T::TWO, T::ZERO, reach, angle).unwrap();
    assert_eq!(over.to_f64().to_bits(), 1.0_f64.to_bits());
}

#[test]
fn clamp_at_one_gives_the_bits_of_one() {
    saturates_exactly_at_one::<f32>();
    saturates_exactly_at_one::<f64>();
}

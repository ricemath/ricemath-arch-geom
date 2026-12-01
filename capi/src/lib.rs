//! Stateless C interface for architectural geometry.
#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(test)]
mod tests {
    use super::*;

    // Given invalid geometry, when called through C, then the output is untouched.
    #[test]
    fn invalid_pitch_preserves_output() {
        let mut out = 42.0;
        // SAFETY: out points to a live, aligned f64 with exclusive access.
        assert_eq!(unsafe { rm_archgeom_pitch_angle(-1.0, 1.0, &raw mut out) }, 257);
        assert_eq!(out.to_bits(), 42.0_f64.to_bits());
    }
}

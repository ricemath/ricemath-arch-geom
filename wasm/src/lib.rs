//! Numbered architectural geometry calls for WebAssembly.
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bad_call_clears_output() {
        let mut out = vec![42.0];
        assert!(call::<f64>(999, &[], &mut out).is_err());
        assert!(out.is_empty());
        assert!(call::<f32>(0, &[1.0], &mut out).is_err());
        assert!(out.is_empty());
    }
}

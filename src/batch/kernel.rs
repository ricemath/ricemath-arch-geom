//! Scalar lane execution in bounded stack chunks.
use super::BatchError;
use crate::{Error, Float};

pub(super) fn run<T: Float, const N: usize>(
    inputs: [(&'static str, &[T]); N],
    output: &mut [Result<T, Error>],
    op: &str,
    scalar: impl Fn([T; N]) -> Result<T, Error>,
) -> Result<(), BatchError> {
    let expected = output.len();
    if let Some((name, input)) = inputs.into_iter().find(|(_, v)| v.len() != expected) {
        return Err(BatchError {
            name,
            expected,
            actual: input.len(),
        });
    }
    #[cfg(feature = "simd")]
    if crate::simd::run(op, &inputs.map(|(_, input)| input), output, &scalar) {
        return Ok(());
    }
    let _ = op;
    let mut inputs = inputs.map(|(_, input)| input.iter());
    for chunk in output.chunks_mut(64) {
        for out in chunk {
            let values = inputs
                .each_mut()
                .map(|i| i.next().copied().unwrap_or(T::ZERO));
            *out = scalar(values);
        }
    }
    Ok(())
}

// One argument list defines both length-check order and scalar argument order.
macro_rules! apply {
    ($output:expr, $scalar:ident, [$($arg:ident),+]) => {
        $crate::batch::kernel::run(
            [$( (stringify!($arg), $arg) ),+], $output, stringify!($scalar),
            |[$($arg),+]| $crate::$scalar($($arg),+),
        )
    };
}
pub(super) use apply;

//! Scalar lane execution in bounded stack chunks.
use super::BatchError;
use crate::{Error, Float};

pub(super) fn run<T: Float, const N: usize>(
    inputs: [(&'static str, &[T]); N],
    output: &mut [Result<T, Error>],
    scalar: impl Fn([T; N]) -> Result<T, Error>,
) -> Result<(), BatchError> {
    for (name, input) in inputs {
        if input.len() != output.len() {
            return Err(BatchError {
                name,
                expected: output.len(),
                actual: input.len(),
            });
        }
    }
    let mut inputs = inputs.map(|(_, input)| input.iter());
    let mut lanes = [Ok(T::ZERO); 64];
    for chunk in output.chunks_mut(64) {
        for lane in lanes.iter_mut().take(chunk.len()) {
            let values = inputs
                .each_mut()
                .map(|input| input.next().copied().unwrap_or(T::ZERO));
            *lane = scalar(values);
        }
        for (out, lane) in chunk.iter_mut().zip(lanes) {
            *out = lane;
        }
    }
    Ok(())
}

// One argument list defines both length-check order and scalar argument order.
macro_rules! apply {
    ($output:expr, $scalar:ident, [$($arg:ident),+]) => {
        $crate::batch::kernel::run(
            [$( (stringify!($arg), $arg) ),+], $output,
            |[$($arg),+]| $crate::$scalar($($arg),+),
        )
    };
}
pub(super) use apply;

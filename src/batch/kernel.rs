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
            let values = core::array::from_fn(|i| {
                inputs
                    .get_mut(i)
                    .and_then(Iterator::next)
                    .copied()
                    .unwrap_or(T::ZERO)
            });
            *lane = scalar(values);
        }
        for (out, lane) in chunk.iter_mut().zip(lanes) {
            *out = lane;
        }
    }
    Ok(())
}

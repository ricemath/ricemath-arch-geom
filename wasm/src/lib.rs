//! Numbered architectural geometry calls for WebAssembly.
use core::ffi::CStr;
use std::cell::RefCell;
use ricemath_arch_geom::{Float, Error, pitch, arc, polygon, ramp, roof, shade, stair, volume};
use ricemath_arch_geom_capi as capi;
/// Malformed numbered call.
pub const RM_ARCHGEOM_WASM_BAD_CALL: i32 = 100;
const MAX_VALUES: usize = 16_777_216;
/// A malformed call or a core geometry error with C argument attribution.
#[derive(Debug)]
pub enum Fault {
    /// Invalid function number or argument encoding.
    BadCall(&'static str),
    /// Core failure, using the C library's code and detail conversion.
    Core(capi::Fault),
}
fn count(v: f64) -> Result<usize, Fault> {
    v.to_count().and_then(|n| usize::try_from(n).ok()).ok_or(Fault::BadCall("invalid count"))
}
fn vertices<T: Float>(values: &[T]) -> Result<Vec<[T; 2]>, Fault> {
    if values.len() % 2 != 0 { return Err(Fault::BadCall("incomplete vertex")); }
    Ok(values.chunks_exact(2).filter_map(|v| match v { [x, y] => Some([*x, *y]), _ => None }).collect())
}
fn rings<T: Float>(mut values: &[T]) -> Result<Vec<Vec<[T; 2]>>, Fault> {
    let mut result = Vec::new();
    while let Some((n, rest)) = values.split_first() {
        let len = count(n.to_f64())?.checked_mul(2).ok_or(Fault::BadCall("ring too long"))?;
        let (ring, tail) = rest.split_at_checked(len).ok_or(Fault::BadCall("short ring"))?;
        result.push(vertices(ring)?);
        values = tail;
    }
    Ok(result)
}
fn flag(v: bool) -> f64 { f64::from(u32::from(v)) }
#[rustfmt::skip]
macro_rules! functions {
    ($( $id:literal, $name:ident, $pattern:pat, $params:expr, $body:expr; )*) => {
        /// Function numbers follow C computing export order, then core module order.
        pub const FUNCTION_NAMES: [&CStr; 32] = [$(functions!(@name $name)),*];
        /// Calls the core, rounding floating arguments to T and widening results to f64.
        /// # Errors
        /// Returns `BadCall` for malformed lists and `Core` for rejected geometry.
        pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
            out.clear();
            if args.len() > MAX_VALUES { return Err(Fault::BadCall("too many arguments")); }
            let values: Vec<T> = args.iter().copied().map(T::from_f64).collect();
            let result: Result<Vec<f64>, Fault> = match (function, values.as_slice()) {
                $(($id, $pattern) => { let result: Result<Vec<f64>, Error> = (|| $body)(); result.map_err(|e| Fault::Core(capi::fault_of(&e, $params))) },)*
                _ => Err(Fault::BadCall("unknown function or wrong argument count")),
            };
            out.extend(result?);
            Ok(())
        }
    };
    (@name $name:ident) => { const { match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) { Ok(v) => v, Err(_) => c"" } } };
}

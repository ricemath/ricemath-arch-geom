//! Numbered uncertainty calls: the C `_propagate` exports behind one pair of WebAssembly exports.
//! The arguments are `value, std_dev` pairs in the order of the plain call. The result is, for each
//! output, `value, std_dev, note`, then the gradient of each output (one number for each input).
use super::{RM_ARCHGEOM_WASM_BAD_CALL, STATE, empty_detail};
use ricemath_arch_geom::Float;
use ricemath_arch_geom_capi as capi;

type Call<T> = unsafe extern "C" fn(
    *const capi::RmMeasured<T>,
    *const T,
    *mut capi::RmMeasuredOut<T>,
    *mut T,
    *mut capi::RmArchgeomErrorDetail,
) -> i32;

/// Runs one C propagate export with identity correlation; writes the packed result on success.
fn propagate<T: Float, const N: usize, const K: usize>(
    args: &[f64],
    out: &mut Vec<f64>,
    detail: &mut capi::RmArchgeomErrorDetail,
    call: Call<T>,
) -> Result<(), &'static str> {
    if args.len() != 2 * N {
        return Err("wrong argument count");
    }
    let inputs: Vec<capi::RmMeasured<T>> = args
        .chunks_exact(2)
        .filter_map(|c| match c {
            [v, s] => Some(capi::RmMeasured {
                value: T::from_f64(*v),
                std_dev: T::from_f64(*s),
            }),
            _ => None,
        })
        .collect();
    let mut rows = vec![
        capi::RmMeasuredOut {
            value: T::ZERO,
            std_dev: T::ZERO,
            note: 0
        };
        K
    ];
    let mut gradient = vec![T::ZERO; K * N];
    // SAFETY: `inputs` holds N entries, `rows` K outputs and `gradient` K * N numbers; a null
    // correlation means identity; `detail` is a live exclusive record.
    let status = unsafe {
        call(
            inputs.as_ptr(),
            core::ptr::null(),
            rows.as_mut_ptr(),
            gradient.as_mut_ptr(),
            detail,
        )
    };
    if status != 0 {
        return Err("");
    }
    for r in &rows {
        out.extend([r.value.to_f64(), r.std_dev.to_f64(), f64::from(r.note)]);
    }
    out.extend(gradient.iter().map(|g| g.to_f64()));
    Ok(())
}

macro_rules! table {
    ($($id:literal, $n:literal, $k:literal, $name:ident;)*) => {
        paste_free! { $($id, $n, $k, $name;)* }
    };
}
macro_rules! paste_free {
    ($($id:literal, $n:literal, $k:literal, $name:ident;)*) => {
        /// Function numbers (those of the plain calls) that have an uncertainty form.
        pub const UNCERTAIN_IDS: [u32; 0 $(+ { let _ = $id; 1 })*] = [$($id),*];
        fn dispatch(function: u32, narrow: bool, args: &[f64], out: &mut Vec<f64>, d: &mut capi::RmArchgeomErrorDetail) -> Result<(), &'static str> {
            match function {
                $($id => if narrow {
                    propagate::<f32, $n, $k>(args, out, d, paste_name!($name, f32))
                } else {
                    propagate::<f64, $n, $k>(args, out, d, paste_name!($name, f64))
                },)*
                _ => Err("unknown function or no uncertainty form"),
            }
        }
    };
}

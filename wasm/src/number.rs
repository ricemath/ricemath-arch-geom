//! Exact inputs use three 64-bit slots: numerator, denominator, and integer flag.
use super::{Fault, STATE, address, call, core_fault, empty_detail};
use ricemath_arch_geom::{Error, ExactNumber, Fraction};

fn invalid() -> Error {
    Error::InvalidInput {
        name: "args",
        reason: "invalid exact input encoding",
    }
}

fn integer(value: f64) -> i64 {
    i64::from_ne_bytes(value.to_bits().to_ne_bytes())
}

pub(super) fn pair(slots: &[f64]) -> Result<(i64, i64), Error> {
    match slots {
        [num, den, _] => Ok((integer(*num), integer(*den))),
        _ => Err(invalid()),
    }
}

fn rounded(slots: &[f64]) -> Result<f64, Error> {
    let (num, den) = pair(slots)?;
    let value = match slots {
        [_, _, flag] if integer(*flag) == 1 && den == 1 => num.to_f64(),
        [_, _, flag] if integer(*flag) == 0 => (num, den).to_f64(),
        _ => None,
    };
    value.ok_or(invalid())
}

fn exact_slots(value: Fraction) -> Vec<f64> {
    [value.numer(), value.denom()]
        .iter()
        .flat_map(|v| {
            let bytes = v.to_le_bytes();
            bytes
                .chunks_exact(8)
                .filter_map(|chunk| {
                    <[u8; 8]>::try_from(chunk)
                        .ok()
                        .map(|word| f64::from_bits(u64::from_le_bytes(word)))
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

fn compute(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if args.len() % 3 != 0 {
        return Err(Fault::BadCall("incomplete exact input"));
    }
    let inputs: Vec<_> = args.chunks_exact(3).collect();
    let result =
        super::forms::exact(function, &inputs).map_err(|e| core_fault(&e, &[&["args"]]))?;
    if let Some(value) = result {
        out.extend(exact_slots(value));
        return Ok(());
    }
    let values = inputs
        .iter()
        .map(|slots| rounded(slots))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| core_fault(&e, &[&["args"]]))?;
    call::<f64>(function, &values, out)
}

pub(super) fn run(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        s.out.clear();
        let result = if s.valid {
            compute(function, &s.args, &mut s.out)
        } else {
            Err(Fault::BadCall("too many arguments"))
        };
        s.detail = match result {
            Ok(()) => empty_detail(),
            Err(Fault::Core(fault)) => fault.detail(),
            Err(Fault::BadCall(_)) => {
                let mut detail = empty_detail();
                detail.code = super::RM_ARCHGEOM_WASM_BAD_CALL;
                detail
            }
        };
        s.detail.code
    })
}

// SAFETY: the address refers to owned storage with the same lifetime as the other ABI buffers.
#[unsafe(no_mangle)]
pub extern "C" fn rm_archgeom_wasm_call_ratio(function: u32) -> i32 {
    run(function)
}

// Keep all exact result bits in memory; JavaScript reads them as integers, never as floats.
// SAFETY: the host reads the current owned result buffer before its next call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_archgeom_wasm_ratio_result_ptr() -> u32 {
    STATE.with_borrow(|s| address(s.out.as_ptr()))
}

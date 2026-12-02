//! C fixture replay and concurrent calls preserve core bits and caller-owned details.
#![cfg(test)]
use core::ptr;
use ricemath_arch_geom::{Error, Float, arc, pitch, polygon, ramp, roof, shade, stair, volume};
use ricemath_arch_geom_capi as c;

const F64: &str = include_str!("../../tests/fixtures/cases.tsv");
const F32: &str = include_str!("../../tests/fixtures/cases_f32.tsv");
trait Bits {
    fn bits(&self) -> Vec<u64>;
}
trait Marker {
    fn marker() -> Self;
}
macro_rules! scalar {
    ($t:ty, $v:ident, $bits:expr, $marker:expr) => {
        impl Bits for $t {
            fn bits(&self) -> Vec<u64> { let $v = *self; vec![$bits] }
        }
        impl Marker for $t { fn marker() -> Self { $marker } }
    };
}
scalar!(f64, v, v.to_bits(), 7.0);
scalar!(f32, v, u64::from(v.to_bits()), 7.0);
scalar!(u32, v, u64::from(v), 7);
scalar!(i32, v, u64::try_from(v).unwrap(), 7);
scalar!(bool, v, u64::from(v), true);
macro_rules! record {
    ($ty:ty, [$($field:ident),*] $(, $method:ident)?) => {
        impl Bits for $ty {
            fn bits(&self) -> Vec<u64> {
                [$(self.$field.bits(),)* $(self.$method().bits(),)?].concat()
            }
        }
    };
}
macro_rules! pair {
    ($core:ty, $c:ty, [$($field:ident),*]) => {
        record!($core, [$($field),*]);
        record!($c, [$($field),*]);
        impl Marker for $c {
            fn marker() -> Self { Self { $($field: Marker::marker(),)* } }
        }
    };
}
macro_rules! records {
    ($t:ty) => {
        pair!(roof::HipValley<$t>, c::RmArchgeomHipValleyResult<$t>, [plan_length, length, pitch, plan_angle, dihedral]);
        pair!(arc::ArcSegment<$t>, c::RmArchgeomArcSegment<$t>, [radius, angle, chord, rise, arc_length, area]);
        pair!(stair::StairLayout<$t>, c::RmArchgeomStairLayoutResult<$t>, [risers, riser, treads, total_run, angle, nosing_line, step_sum]);
        pair!(ramp::RampLayout<$t>, c::RmArchgeomRampLayoutResult<$t>, [runs, run_rise, run_length, slope_length, total_length, angle]);
        pair!(polygon::PolygonProps<$t>, c::RmArchgeomPolygonPropsResult<$t>, [area, signed_area, perimeter, cx, cy]);
        pair!(shade::ShadowAngles<$t>, c::RmArchgeomShadowAnglesResult<$t>, [horizontal, vertical, facing]);
    };
}
records!(f64);
records!(f32);
record!(stair::StairCheck, [riser_ok, tread_ok, step_sum_ok], all_ok);
record!(ramp::RampCheck, [slope_ok, rise_ok], all_ok);
macro_rules! checks {
    ($ty:ty, [$($field:ident),*]) => {
        record!($ty, [$($field),*]);
        impl Marker for $ty {
            fn marker() -> Self { Self { $($field: 7,)* } }
        }
    };
}
checks!(c::RmArchgeomStairCheckResult, [riser_ok, tread_ok, step_sum_ok, all_ok]);
checks!(c::RmArchgeomRampCheckResult, [slope_ok, rise_ok, all_ok]);
fn detail(marker: bool) -> c::RmArchgeomErrorDetail {
    c::RmArchgeomErrorDetail {
        code: if marker { -1 } else { 0 }, set: if marker { 31 } else { 0 },
        expected: if marker { 7 } else { 0 }, found: if marker { 7 } else { 0 },
        index: if marker { 7 } else { 0 }, expected_value: if marker { 7.0 } else { 0.0 },
        found_value: if marker { 7.0 } else { 0.0 },
        field: [i8::from(marker); 32], reason: [i8::from(marker); 128],
    }
}
#[derive(Debug, PartialEq)]
struct Call {
    code: i32,
    bits: Vec<u64>,
    detail: c::RmArchgeomErrorDetail,
}
#[derive(Debug)]
struct Evaluation {
    call: Call,
    valid: bool,
    kind: usize,
}
fn evaluate<C: Bits, O: Bits + Marker>(
    core: Result<C, Error>, positions: &[(&str, usize)], error: &str,
    mut invoke: impl FnMut(&mut O, *mut c::RmArchgeomErrorDetail) -> i32,
) -> Evaluation {
    let mut out = O::marker();
    let marker = out.bits();
    let mut d = detail(true);
    let code = invoke(&mut out, &mut d);
    let bits = out.bits();
    let (expected, expected_bits, expected_detail, kind) = match core {
        Ok(v) => (0, v.bits(), detail(false), 0),
        Err(e) => {
            let (expected, kind) = match e {
                Error::InvalidInput { name, .. } => {
                    let p = positions.iter().find(|(n, _)| *n == name)
                        .unwrap_or_else(|| panic!("missing error position for {name}"));
                    (1 + 256 * (i32::try_from(p.1).unwrap() + 1), 1)
                }
                Error::NotFinite => (2, 2),
                _ => panic!("unknown core error {e:?}"),
            };
            let mut params = vec![Vec::new(); positions.iter().map(|p| p.1).max().unwrap_or(0) + 1];
            for &(name, p) in positions { params[p].push(name); }
            let params: Vec<&[&str]> = params.iter().map(Vec::as_slice).collect();
            let expected_detail = c::fault_of(&e, &params).detail();
            let mut fresh = O::marker();
            let null_code = invoke(&mut fresh, ptr::null_mut());
            return Evaluation {
                valid: error != "-" && code == expected && bits == marker
                    && d == expected_detail && null_code == expected && fresh.bits() == marker,
                call: Call { code, bits, detail: d }, kind,
            };
        }
    };
    Evaluation {
        valid: error == "-" && code == expected && bits == expected_bits && d == expected_detail,
        call: Call { code, bits, detail: d }, kind,
    }
}

// Each entry supplies the core path and both C names once; positions are C argument positions.
macro_rules! table {
    ($call:ident, $t:ty, $a:ident, $v:ident, $flat:ident, $lim:ident) => {

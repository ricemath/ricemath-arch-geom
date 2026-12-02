//! Stateless C interface for architectural geometry; lengths use one caller-selected unit.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
use ricemath_arch_geom::{Error, arc, pitch, roof, volume};
// Core functions return errors. A static library is the last Rust artifact of a firmware
// image and must hold the panic handler.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
/// Success.
pub const RM_ARCHGEOM_OK: i32 = 0;
/// An input is invalid (`Error::InvalidInput`).
pub const RM_ARCHGEOM_INVALID_INPUT: i32 = 1;
/// A result is not finite (`Error::NotFinite`).
pub const RM_ARCHGEOM_NOT_FINITE: i32 = 2;
/// A pointer is null.
pub const RM_ARCHGEOM_NULL_POINTER: i32 = 3;
/// A panic was caught.
pub const RM_ARCHGEOM_PANIC: i32 = 4;
/// An error variant unknown to this version.
pub const RM_ARCHGEOM_UNKNOWN_ERROR: i32 = 5;
/// The expected count is present.
pub const RM_ARCHGEOM_DETAIL_EXPECTED: u32 = 1;
/// The found count is present.
pub const RM_ARCHGEOM_DETAIL_FOUND: u32 = 2;
/// The index is present.
pub const RM_ARCHGEOM_DETAIL_INDEX: u32 = 4;
/// The expected value is present.
pub const RM_ARCHGEOM_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The found value is present.
pub const RM_ARCHGEOM_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned error details shared by both precisions; unused fields are zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmArchgeomErrorDetail {
    /// Full error code, including the C argument position.
    pub code: i32,
    /// Bits identifying supplied numeric fields.
    pub set: u32,
    /// Expected count, when present.
    pub expected: u64,
    /// Found count, when present.
    pub found: u64,
    /// Index, when present.
    pub index: u64,
    /// Expected numeric value, when present.
    pub expected_value: f64,
    /// Found numeric value, when present.
    pub found_value: f64,
    /// Null-terminated UTF-8 core field name.
    pub field: [c_char; 32],
    /// Null-terminated UTF-8 reason.
    pub reason: [c_char; 128],
}
/// Compact failure information held only for the current call.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}
impl Fault {
    /// Converts this failure to zero-filled caller details with bounded UTF-8 text.
    #[must_use]
    pub fn detail(&self) -> RmArchgeomErrorDetail {
        let mut d = RmArchgeomErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        copy_text(self.field, &mut d.field);
        copy_text(self.reason, &mut d.reason);
        d
    }
}
fn copy_text(text: &str, dst: &mut [c_char]) {
    let mut end = text.len().min(dst.len().saturating_sub(1));
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    for (out, byte) in dst.iter_mut().zip(text.bytes().take(end)) {
        *out = c_char::from_ne_bytes([byte]);
    }
}
/// Gives a compact fault, retaining the core field name and reason when available.
#[must_use]
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, params),
        field,
        reason,
    }
}
/// Returns the low-byte error kind of a full code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_archgeom_error_kind(code: i32) -> i32 {
    code & 255
}
/// Returns a static, null-terminated name for the kind of a full code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_archgeom_error_kind_name(code: i32) -> *const c_char {
    match rm_archgeom_error_kind(code) {
        RM_ARCHGEOM_OK => c"ok",
        RM_ARCHGEOM_INVALID_INPUT => c"invalid_input",
        RM_ARCHGEOM_NOT_FINITE => c"not_finite",
        RM_ARCHGEOM_NULL_POINTER => c"null_pointer",
        RM_ARCHGEOM_PANIC => c"panic",
        RM_ARCHGEOM_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Returns the core version as a static, null-terminated string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_archgeom_version() -> *const c_char {
    static VERSION: [c_char; ricemath_arch_geom::VERSION.len() + 1] = const {
        let mut bytes = [0; ricemath_arch_geom::VERSION.len() + 1];
        let mut out = bytes.as_mut_slice();
        let mut input = ricemath_arch_geom::VERSION.as_bytes();
        while let (Some((dst, tail)), Some((src, rest))) =
            (out.split_first_mut(), input.split_first())
        {
            *dst = c_char::from_ne_bytes([*src]);
            out = tail;
            input = rest;
        }
        bytes
    };
    VERSION.as_ptr()
}
fn at(kind: i32, position: Option<usize>) -> i32 {
    position
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(kind))
        .unwrap_or(kind)
}
/// Encodes an error as kind + 256 * (position + 1), or kind alone without a position.
/// Each parameter lists the core input names that belong to it; the first match wins.
#[must_use]
pub fn error_code(e: &Error, params: &[&[&str]]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => at(
            RM_ARCHGEOM_INVALID_INPUT,
            params.iter().position(|names| names.contains(name)),
        ),
        Error::NotFinite => RM_ARCHGEOM_NOT_FINITE,
        _ => RM_ARCHGEOM_UNKNOWN_ERROR,
    }
}
fn guard(f: impl FnOnce() -> Result<(), Fault>) -> Result<(), Fault> {
    #[cfg(feature = "std")]
    {
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).unwrap_or(Err(Fault {
            code: RM_ARCHGEOM_PANIC,
            field: "",
            reason: "the library had an internal error",
        }))
    }
    #[cfg(not(feature = "std"))]
    {
        f()
    }
}
fn run(
    nulls: &[bool],
    params: &[&[&'static str]],
    f: impl FnOnce() -> Result<(), Error>,
) -> Result<(), Fault> {
    if let Some(p) = nulls.iter().position(|&null| null) {
        return Err(Fault {
            code: at(RM_ARCHGEOM_NULL_POINTER, Some(p)),
            field: params
                .get(p)
                .and_then(|names| names.first())
                .copied()
                .unwrap_or(""),
            reason: "the pointer is null",
        });
    }
    guard(|| f().map_err(|e| fault_of(&e, params)))
}
fn finish(result: Result<(), Fault>, detail: *mut RmArchgeomErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault {
        code: 0,
        field: "",
        reason: "",
    });
    if !detail.is_null() {
        // SAFETY: the C caller guarantees aligned, exclusive writable detail storage.
        unsafe {
            detail.write(fault.detail());
        }
    }
    fault.code
}
unsafe fn put<V: Into<O>, O>(out: *mut O, result: Result<V, Error>) -> Result<(), Error> {
    let value = result?.into();
    // SAFETY: the caller provides a non-null, aligned, writable output pointer.
    unsafe {
        out.write(value);
    }
    Ok(())
}
/// C layout of a hip or valley, with lengths in the caller's unit and angles in radians.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmArchgeomHipValleyResult<T> {
    /// Plan length, in length units.
    pub plan_length: T,
    /// Sloping length, in length units.
    pub length: T,
    /// Rise per unit run, dimensionless.
    pub pitch: T,
    /// Plan angle, in radians.
    pub plan_angle: T,
    /// Dihedral angle, in radians.
    pub dihedral: T,
}
impl<T> From<roof::HipValley<T>> for RmArchgeomHipValleyResult<T> {
    fn from(v: roof::HipValley<T>) -> Self {
        Self {
            plan_length: v.plan_length,
            length: v.length,
            pitch: v.pitch,
            plan_angle: v.plan_angle,
            dihedral: v.dihedral,
        }
    }
}
/// C layout of an arc, with lengths in the caller's unit and area in its square.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmArchgeomArcSegment<T> {
    /// Circle radius, in length units.
    pub radius: T,
    /// Central angle, in radians.
    pub angle: T,
    /// Chord, in length units.
    pub chord: T,
    /// Rise, in length units.
    pub rise: T,
    /// Arc length, in length units.
    pub arc_length: T,
    /// Segment area, in squared length units.
    pub area: T,
}
impl<T> From<arc::ArcSegment<T>> for RmArchgeomArcSegment<T> {
    fn from(v: arc::ArcSegment<T>) -> Self {
        Self {
            radius: v.radius,
            angle: v.angle,
            chord: v.chord,
            rise: v.rise,
            arc_length: v.arc_length,
            area: v.area,
        }
    }
}
#[rustfmt::skip]
macro_rules! abi {
    (val, $t:ty) => { $t };
    (out, $t:ty) => { *mut $t };
    (out_hip, $t:ty) => { *mut RmArchgeomHipValleyResult<$t> };
    (out_arc, $t:ty) => { *mut RmArchgeomArcSegment<$t> };
}
#[rustfmt::skip]
macro_rules! null {
    (val, $a:ident) => { false };
    (len, $a:ident) => { false };
    ($kind:ident, $a:ident) => { $a.is_null() };
}
#[rustfmt::skip]
macro_rules! names {
    ($kind:ident, $a:ident) => { &[stringify!($a)] };
}
macro_rules! export {
    ($doc:literal, $name:ident, $name_f32:ident, ($($a:ident: $kind:ident),*), $body:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Each non-null output pointer must be aligned and writable for one result,
        /// with exclusive access during the call. Null pointers return an error.
        /// `detail` is null, or aligned and valid for a write of one struct,
        /// and it does not overlap another argument. One struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($a: abi!($kind, f64),)* detail: *mut RmArchgeomErrorDetail) -> i32 {
            finish(run(&[$(null!($kind, $a)),*], &[$(names!($kind, $a)),*], || {
                // SAFETY: run rejects nulls; the caller guarantees alignment and writable storage.
                unsafe { $body }
            }), detail)
        }
        #[doc = $doc]
        ///
        /// # Safety
        /// Each non-null output pointer must be aligned and writable for one result,
        /// with exclusive access during the call. Null pointers return an error.
        /// `detail` is null, or aligned and valid for a write of one struct,
        /// and it does not overlap another argument. One struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name_f32($($a: abi!($kind, f32),)* detail: *mut RmArchgeomErrorDetail) -> i32 {
            finish(run(&[$(null!($kind, $a)),*], &[$(names!($kind, $a)),*], || {
                // SAFETY: run rejects nulls; the caller guarantees alignment and writable storage.
                unsafe { $body }
            }), detail)
        }
    };
}
export!("The angle of a slope, in radians.", rm_archgeom_pitch_angle, rm_archgeom_pitch_angle_f32, (rise: val, run: val, out: out), put(out, pitch::pitch_angle(rise, run)));
export!("The pitch from an angle in radians, as rise per unit run.", rm_archgeom_pitch_from_angle, rm_archgeom_pitch_from_angle_f32, (angle: val, out: out), put(out, pitch::pitch_from_angle(angle)));
export!("The dimensionless slope factor.", rm_archgeom_slope_factor, rm_archgeom_slope_factor_f32, (pitch: val, out: out), put(out, pitch::slope_factor(pitch)));
export!("The rafter length, in length units.", rm_archgeom_rafter_length, rm_archgeom_rafter_length_f32, (run: val, pitch: val, out: out), put(out, pitch::rafter_length(run, pitch)));
export!("The hip or valley geometry, in length units and radians.", rm_archgeom_hip_valley, rm_archgeom_hip_valley_f32, (rise: val, pitch_a: val, pitch_b: val, out: out_hip), put(out, roof::hip_valley(rise, pitch_a, pitch_b)));
export!("The roof area, in squared length units.", rm_archgeom_roof_surface_area, rm_archgeom_roof_surface_area_f32, (plan_area: val, pitch: val, out: out), put(out, roof::roof_surface_area(plan_area, pitch)));
export!("The gable area, in squared length units.", rm_archgeom_gable_end_area, rm_archgeom_gable_end_area_f32, (span: val, pitch: val, out: out), put(out, roof::gable_end_area(span, pitch)));
export!("The prismoidal volume, in cubed length units.", rm_archgeom_prismoidal_volume, rm_archgeom_prismoidal_volume_f32, (a1: val, am: val, a2: val, length: val, out: out), put(out, volume::prismoidal_volume(a1, am, a2, length)));
export!("The average end area volume, in cubed length units.", rm_archgeom_average_end_area_volume, rm_archgeom_average_end_area_volume_f32, (a1: val, a2: val, length: val, out: out), put(out, volume::average_end_area_volume(a1, a2, length)));
export!("The frustum volume, in cubed length units.", rm_archgeom_frustum_volume, rm_archgeom_frustum_volume_f32, (a1: val, a2: val, height: val, out: out), put(out, volume::frustum_volume(a1, a2, height)));
export!("The cone frustum volume, in cubed length units.", rm_archgeom_cone_frustum_volume, rm_archgeom_cone_frustum_volume_f32, (r1: val, r2: val, height: val, out: out), put(out, volume::cone_frustum_volume(r1, r2, height)));
export!("The spherical cap volume, in cubed length units.", rm_archgeom_spherical_cap_volume, rm_archgeom_spherical_cap_volume_f32, (radius: val, height: val, out: out), put(out, volume::spherical_cap_volume(radius, height)));
export!("The arc geometry, in length units, radians and squared length units.", rm_archgeom_arc_from_chord_rise, rm_archgeom_arc_from_chord_rise_f32, (chord: val, rise: val, out: out_arc), put(out, arc::arc_from_chord_rise(chord, rise)));
export!("The arc geometry, in length units, radians and squared length units.", rm_archgeom_arc_from_radius_angle, rm_archgeom_arc_from_radius_angle_f32, (radius: val, angle: val, out: out_arc), put(out, arc::arc_from_radius_angle(radius, angle)));
#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{MaybeUninit, offset_of, size_of};
    // Given valid inputs, when either ABI precision runs, then every result bit matches core.
    macro_rules! parity {
        ($test:ident, $wide:ident, $narrow:ident, $module:ident::$core:ident, ($($arg:expr),*), ($($field:ident),*)) => {
            #[test]
            fn $test() {
                macro_rules! check {
                    ($ty:ty, $fun:ident) => {
                        let mut out = MaybeUninit::uninit();
                        // SAFETY: storage is aligned and writable for a single result.
                        assert_eq!(unsafe { $fun($($arg,)* out.as_mut_ptr(), core::ptr::null_mut()) }, RM_ARCHGEOM_OK);
                        // SAFETY: success initialized the complete result.
                        let actual = unsafe { out.assume_init() };
                        let expected = $module::$core::<$ty>($($arg),*).unwrap();
                        assert_eq!([$(actual.$field.to_bits()),*], [$(expected.$field.to_bits()),*]);
                    };
                }
                check!(f64, $wide);
                check!(f32, $narrow);
            }
        };
        ($test:ident, $wide:ident, $narrow:ident, $module:ident::$core:ident, ($($arg:expr),*)) => {
            #[test]
            fn $test() {
                let mut wide = 0.0_f64;
                let mut narrow = 0.0_f32;
                // SAFETY: wide points to live, aligned, exclusively writable storage.
                assert_eq!(unsafe { $wide($($arg,)* &raw mut wide, core::ptr::null_mut()) }, 0);
                // SAFETY: narrow points to live, aligned, exclusively writable storage.
                assert_eq!(unsafe { $narrow($($arg,)* &raw mut narrow, core::ptr::null_mut()) }, 0);
                assert_eq!(wide.to_bits(), $module::$core::<f64>($($arg),*).unwrap().to_bits());
                assert_eq!(narrow.to_bits(), $module::$core::<f32>($($arg),*).unwrap().to_bits());
            }
        };
    }
    #[rustfmt::skip]
    macro_rules! cases { () => {
        parity!(pitch_angle, rm_archgeom_pitch_angle, rm_archgeom_pitch_angle_f32, pitch::pitch_angle, (1.0, 2.0));
        parity!(pitch_from_angle, rm_archgeom_pitch_from_angle, rm_archgeom_pitch_from_angle_f32, pitch::pitch_from_angle, (0.4));
        parity!(slope_factor, rm_archgeom_slope_factor, rm_archgeom_slope_factor_f32, pitch::slope_factor, (0.5));
        parity!(rafter_length, rm_archgeom_rafter_length, rm_archgeom_rafter_length_f32, pitch::rafter_length, (2.0, 0.5));
        parity!(hip_valley, rm_archgeom_hip_valley, rm_archgeom_hip_valley_f32, roof::hip_valley, (2.0, 0.5, 0.75), (plan_length, length, pitch, plan_angle, dihedral));
        parity!(roof_surface_area, rm_archgeom_roof_surface_area, rm_archgeom_roof_surface_area_f32, roof::roof_surface_area, (3.0, 0.5));
        parity!(gable_end_area, rm_archgeom_gable_end_area, rm_archgeom_gable_end_area_f32, roof::gable_end_area, (3.0, 0.5));
        parity!(prismoidal_volume, rm_archgeom_prismoidal_volume, rm_archgeom_prismoidal_volume_f32, volume::prismoidal_volume, (1.0, 2.0, 3.0, 4.0));
        parity!(average_end_area_volume, rm_archgeom_average_end_area_volume, rm_archgeom_average_end_area_volume_f32, volume::average_end_area_volume, (1.0, 2.0, 3.0));
        parity!(frustum_volume, rm_archgeom_frustum_volume, rm_archgeom_frustum_volume_f32, volume::frustum_volume, (1.0, 2.0, 3.0));
        parity!(cone_frustum_volume, rm_archgeom_cone_frustum_volume, rm_archgeom_cone_frustum_volume_f32, volume::cone_frustum_volume, (1.0, 2.0, 3.0));
        parity!(spherical_cap_volume, rm_archgeom_spherical_cap_volume, rm_archgeom_spherical_cap_volume_f32, volume::spherical_cap_volume, (2.0, 1.0));
        parity!(arc_from_chord_rise, rm_archgeom_arc_from_chord_rise, rm_archgeom_arc_from_chord_rise_f32, arc::arc_from_chord_rise, (4.0, 0.3), (radius, angle, chord, rise, arc_length, area));
        parity!(arc_from_radius_angle, rm_archgeom_arc_from_radius_angle, rm_archgeom_arc_from_radius_angle_f32, arc::arc_from_radius_angle, (2.0, 0.3), (radius, angle, chord, rise, arc_length, area));
    }; }
    cases!();
    // Given failures, when called, then codes identify parameters and storage stays untouched.
    #[test]
    fn errors_preserve_outputs() {
        let mut out = 42.0_f64;
        for (actual, expected) in [
            (
                // SAFETY: output is live, aligned and writable, or null and rejected.
                unsafe { rm_archgeom_pitch_angle(-1.0, 1.0, &raw mut out, core::ptr::null_mut()) },
                257,
            ),
            (
                // SAFETY: output is live, aligned and writable, or null and rejected.
                unsafe {
                    rm_archgeom_spherical_cap_volume(1.0, 3.0, &raw mut out, core::ptr::null_mut())
                },
                513,
            ),
            (
                // SAFETY: output is live, aligned and writable, or null and rejected.
                unsafe {
                    rm_archgeom_gable_end_area(1e200, 1.0, &raw mut out, core::ptr::null_mut())
                },
                2,
            ),
            (
                // SAFETY: output is live, aligned and writable, or null and rejected.
                unsafe {
                    rm_archgeom_hip_valley(
                        -1.0,
                        0.0,
                        0.0,
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                    )
                },
                1027,
            ),
        ] {
            assert_eq!(actual, expected);
        }
        assert_eq!(out.to_bits(), 42.0_f64.to_bits());
        let mut narrow = 42.0_f32;
        // SAFETY: narrow is live, aligned and exclusively writable.
        assert_eq!(
            // SAFETY: narrow is live, aligned and exclusively writable.
            unsafe {
                rm_archgeom_pitch_angle_f32(-1.0, 1.0, &raw mut narrow, core::ptr::null_mut())
            },
            257
        );
        assert_eq!(narrow.to_bits(), 42.0_f32.to_bits());
    }
    // Given errors and parameter aliases, when encoded, then the first match wins.
    #[test]
    fn stateless_codes_and_null_order() {
        let e = Error::InvalidInput {
            name: "alias",
            reason: "private",
        };
        assert_eq!(error_code(&e, &[&["x", "alias"], &["alias"]]), 257);
        assert_eq!(error_code(&e, &[&["x"]]), 1);
        assert_eq!(error_code(&Error::NotFinite, &[]), 2);
        assert_eq!(at(3, Some(usize::MAX)), 3);
        assert_eq!(
            finish(
                run(&[false, true, true], &[], || panic!("must not run")),
                core::ptr::null_mut()
            ),
            515
        );
        assert_eq!(finish(run(&[], &[], || Ok(())), core::ptr::null_mut()), 0);
        #[cfg(feature = "std")]
        assert_eq!(
            finish(run(&[], &[], || panic!("caught")), core::ptr::null_mut()),
            4
        );
    }
    // Given repr(C) structs, when measured, then sizes and offsets match consecutive scalars.
    #[test]
    fn layout() {
        macro_rules! check {
            ($ty:ty, $scalar:ty, $size:expr, $($field:ident),*) => {
                assert_eq!(size_of::<$ty>(), $size);
                let offsets = [$(offset_of!($ty, $field)),*];
                for (i, offset) in offsets.into_iter().enumerate() {
                    assert_eq!(offset, i * size_of::<$scalar>());
                }
            };
        }
        check!(
            RmArchgeomHipValleyResult<f64>,
            f64,
            40,
            plan_length,
            length,
            pitch,
            plan_angle,
            dihedral
        );
        check!(
            RmArchgeomHipValleyResult<f32>,
            f32,
            20,
            plan_length,
            length,
            pitch,
            plan_angle,
            dihedral
        );
        check!(
            RmArchgeomArcSegment<f64>,
            f64,
            48,
            radius,
            angle,
            chord,
            rise,
            arc_length,
            area
        );
        check!(
            RmArchgeomArcSegment<f32>,
            f32,
            24,
            radius,
            angle,
            chord,
            rise,
            arc_length,
            area
        );
    }
    fn dirty_detail() -> RmArchgeomErrorDetail {
        RmArchgeomErrorDetail {
            code: 99,
            set: 31,
            expected: 1,
            found: 2,
            index: 3,
            expected_value: 4.0,
            found_value: 5.0,
            field: [7; 32],
            reason: [7; 128],
        }
    }
    fn check_detail(d: &RmArchgeomErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(
            (d.code, d.set, d.expected, d.found, d.index),
            (code, 0, 0, 0, 0)
        );
        assert_eq!(
            (d.expected_value.to_bits(), d.found_value.to_bits()),
            (0, 0)
        );
        for (actual, text) in [(d.field.as_slice(), field), (d.reason.as_slice(), reason)] {
            let expected = text.bytes().chain(core::iter::repeat(0));
            for (a, b) in actual.iter().zip(expected) {
                assert_eq!(a.to_ne_bytes(), [b]);
            }
        }
    }
    // Given caller storage, when either precision fails or succeeds, then details are replaced.
    #[test]
    fn caller_owned_details() {
        macro_rules! check {
            ($pitch:ident, $cap:ident, $hip:ident, $gable:ident, $huge:expr) => {{
                let mut out = 42.0;
                let mut d = dirty_detail();
                for null_detail in [false, true] {
                    let ptr = if null_detail {
                        core::ptr::null_mut()
                    } else {
                        &raw mut d
                    };
                    // SAFETY: output and optional detail are separate aligned writable objects.
                    assert_eq!(unsafe { $pitch(-1.0, 1.0, &raw mut out, ptr) }, 257);
                    if !null_detail {
                        check_detail(&d, 257, "rise", "must be finite and not negative");
                    }
                    d = dirty_detail();
                    // SAFETY: output and optional detail are separate aligned writable objects.
                    assert_eq!(unsafe { $cap(1.0, 3.0, &raw mut out, ptr) }, 513);
                    if !null_detail {
                        check_detail(&d, 513, "height", "must be in [0, 2 radius]");
                    }
                    d = dirty_detail();
                    // SAFETY: null output is rejected; optional detail is writable and aligned.
                    assert_eq!(
                        unsafe { $hip(1.0, 1.0, 1.0, core::ptr::null_mut(), ptr) },
                        1027
                    );
                    if !null_detail {
                        check_detail(&d, 1027, "out", "the pointer is null");
                    }
                    d = dirty_detail();
                    // SAFETY: output and optional detail are separate aligned writable objects.
                    assert_eq!(unsafe { $gable($huge, 1.0, &raw mut out, ptr) }, 2);
                    if !null_detail {
                        check_detail(&d, 2, "", "");
                    }
                    assert_eq!(out, 42.0);
                }
                // SAFETY: output and detail are separate aligned writable objects.
                assert_eq!(unsafe { $pitch(6.0, 12.0, &raw mut out, &raw mut d) }, 0);
                check_detail(&d, 0, "", "");
            }};
        }
        check!(
            rm_archgeom_pitch_angle,
            rm_archgeom_spherical_cap_volume,
            rm_archgeom_hip_valley,
            rm_archgeom_gable_end_area,
            1e200
        );
        check!(
            rm_archgeom_pitch_angle_f32,
            rm_archgeom_spherical_cap_volume_f32,
            rm_archgeom_hip_valley_f32,
            rm_archgeom_gable_end_area_f32,
            1e30
        );
    }
    // Given the detail ABI, when measured, then all offsets and the size are fixed.
    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<RmArchgeomErrorDetail>(), 208);
        macro_rules! offsets { ($($f:ident),*) => { [$(offset_of!(RmArchgeomErrorDetail, $f)),*] }; }
        assert_eq!(
            offsets!(
                code,
                set,
                expected,
                found,
                index,
                expected_value,
                found_value,
                field,
                reason
            ),
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
        assert_eq!(
            [
                RM_ARCHGEOM_DETAIL_EXPECTED,
                RM_ARCHGEOM_DETAIL_FOUND,
                RM_ARCHGEOM_DETAIL_INDEX,
                RM_ARCHGEOM_DETAIL_EXPECTED_VALUE,
                RM_ARCHGEOM_DETAIL_FOUND_VALUE
            ],
            [1, 2, 4, 8, 16]
        );
    }
    // Given aliases and long UTF-8, when converted, then core names and complete characters remain.
    #[test]
    fn fault_text() {
        let e = Error::InvalidInput {
            name: "alias",
            reason: "private",
        };
        check_detail(
            &fault_of(&e, &[&["x", "alias"], &["alias"]]).detail(),
            257,
            "alias",
            "private",
        );
        check_detail(&fault_of(&e, &[&["x"]]).detail(), 1, "alias", "private");
        check_detail(&fault_of(&Error::NotFinite, &[]).detail(), 2, "", "");
        for (text, expected) in [
            (
                "1234567890123456789012345678901",
                "1234567890123456789012345678901",
            ),
            (
                "12345678901234567890123456789012",
                "1234567890123456789012345678901",
            ),
            (
                "1234567890123456789012345678901234567890",
                "1234567890123456789012345678901",
            ),
            (
                "123456789012345678901234567890é",
                "123456789012345678901234567890",
            ),
        ] {
            let d = Fault {
                code: 1,
                field: text,
                reason: "",
            }
            .detail();
            check_detail(&d, 1, expected, "");
            let bytes = d.field.map(|v| v.to_ne_bytes().into_iter().next().unwrap());
            assert!(core::str::from_utf8(&bytes).is_ok());
            assert_eq!(bytes.last(), Some(&0));
        }
    }
    // Given a panic, when caught, then finish writes a caller-owned internal-error detail.
    #[cfg(feature = "std")]
    #[test]
    fn panic_detail() {
        let mut d = dirty_detail();
        assert_eq!(finish(run(&[], &[], || panic!("caught")), &raw mut d), 4);
        check_detail(&d, 4, "", "the library had an internal error");
    }
    // Given four concurrent calls, when each fails, then each caller retains its own detail.
    #[cfg(feature = "std")]
    #[test]
    fn independent_threads() {
        let handles = [0, 1, 2, 3].map(|i| {
            std::thread::spawn(move || {
                let mut d = dirty_detail();
                let mut out = 42.0;
                // SAFETY: each thread owns separate aligned writable output and detail objects.
                let code = unsafe {
                    match i {
                        0 => rm_archgeom_pitch_angle(-1.0, 1.0, &raw mut out, &raw mut d),
                        1 => rm_archgeom_pitch_angle_f32(
                            1.0,
                            -1.0,
                            core::ptr::null_mut(),
                            &raw mut d,
                        ),
                        2 => rm_archgeom_spherical_cap_volume(1.0, 3.0, &raw mut out, &raw mut d),
                        _ => rm_archgeom_gable_end_area_f32(
                            1e30,
                            1.0,
                            core::ptr::null_mut(),
                            &raw mut d,
                        ),
                    }
                };
                (code, d)
            })
        });
        for (handle, (code, field)) in
            handles
                .into_iter()
                .zip([(257, "rise"), (771, "out"), (513, "height"), (771, "out")])
        {
            let (actual, d) = handle.join().unwrap();
            assert_eq!(actual, code);
            assert_eq!(d.code, code);
            for (a, b) in d
                .field
                .iter()
                .zip(field.bytes().chain(core::iter::repeat(0)))
            {
                assert_eq!(a.to_ne_bytes(), [b]);
            }
        }
    }
    // Given full codes, when queried, then kinds, names and version are stable C strings.
    #[test]
    fn fixed_queries() {
        assert_eq!(rm_archgeom_error_kind(769), 1);
        for (code, expected) in [
            (0, "ok"),
            (769, "invalid_input"),
            (2, "not_finite"),
            (3, "null_pointer"),
            (4, "panic"),
            (5, "unknown_error"),
            (99, "unknown"),
        ] {
            // SAFETY: the query returns a static terminated C string.
            let name = unsafe { core::ffi::CStr::from_ptr(rm_archgeom_error_kind_name(code)) };
            assert_eq!(name.to_bytes(), expected.as_bytes());
        }
        // SAFETY: the query returns a static terminated C string.
        let version = unsafe { core::ffi::CStr::from_ptr(rm_archgeom_version()) };
        assert_eq!(version.to_bytes(), ricemath_arch_geom::VERSION.as_bytes());
    }
}

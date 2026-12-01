//! Stateless C interface for architectural geometry; lengths use one caller-selected unit.
#![cfg_attr(not(feature = "std"), no_std)]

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

fn guard(f: impl FnOnce() -> i32) -> i32 {
    #[cfg(feature = "std")]
    {
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).unwrap_or(RM_ARCHGEOM_PANIC)
    }
    #[cfg(not(feature = "std"))]
    {
        f()
    }
}

fn run(nulls: &[bool], params: &[&[&str]], f: impl FnOnce() -> Result<(), Error>) -> i32 {
    if let Some(p) = nulls.iter().position(|&null| null) {
        return at(RM_ARCHGEOM_NULL_POINTER, Some(p));
    }
    guard(|| f().map_or_else(|e| error_code(&e, params), |()| RM_ARCHGEOM_OK))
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
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($a: abi!($kind, f64)),*) -> i32 {
            run(&[$(null!($kind, $a)),*], &[$(names!($kind, $a)),*], || {
                // SAFETY: run rejects nulls; the caller guarantees alignment and writable storage.
                unsafe { $body }
            })
        }
        #[doc = $doc]
        ///
        /// # Safety
        /// Each non-null output pointer must be aligned and writable for one result,
        /// with exclusive access during the call. Null pointers return an error.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name_f32($($a: abi!($kind, f32)),*) -> i32 {
            run(&[$(null!($kind, $a)),*], &[$(names!($kind, $a)),*], || {
                // SAFETY: run rejects nulls; the caller guarantees alignment and writable storage.
                unsafe { $body }
            })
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
        ($test:ident, $wide:ident, $narrow:ident, $core:path, ($($arg:expr),*), ($($field:ident),*)) => {
            #[test]
            fn $test() {
                macro_rules! check {
                    ($ty:ty, $fun:ident) => {
                        let mut out = MaybeUninit::uninit();
                        // SAFETY: storage is aligned and writable for a single result.
                        assert_eq!(unsafe { $fun($($arg,)* out.as_mut_ptr()) }, RM_ARCHGEOM_OK);
                        // SAFETY: success initialized the complete result.
                        let actual = unsafe { out.assume_init() };
                        let expected = $core($($arg as $ty),*).unwrap();
                        assert_eq!([$(actual.$field.to_bits()),*], [$(expected.$field.to_bits()),*]);
                    };
                }
                check!(f64, $wide);
                check!(f32, $narrow);
            }
        };
        ($test:ident, $wide:ident, $narrow:ident, $core:path, ($($arg:expr),*)) => {
            #[test]
            fn $test() {
                let mut wide = 0.0_f64;
                let mut narrow = 0.0_f32;
                // SAFETY: wide points to live, aligned, exclusively writable storage.
                assert_eq!(unsafe { $wide($($arg,)* &raw mut wide) }, 0);
                // SAFETY: narrow points to live, aligned, exclusively writable storage.
                assert_eq!(unsafe { $narrow($($arg,)* &raw mut narrow) }, 0);
                assert_eq!(wide.to_bits(), $core($($arg as f64),*).unwrap().to_bits());
                assert_eq!(narrow.to_bits(), $core($($arg as f32),*).unwrap().to_bits());
            }
        };
    }
    parity!(
        pitch_angle,
        rm_archgeom_pitch_angle,
        rm_archgeom_pitch_angle_f32,
        pitch::pitch_angle,
        (1.0, 2.0)
    );
    parity!(
        pitch_from_angle,
        rm_archgeom_pitch_from_angle,
        rm_archgeom_pitch_from_angle_f32,
        pitch::pitch_from_angle,
        (0.4)
    );
    parity!(
        slope_factor,
        rm_archgeom_slope_factor,
        rm_archgeom_slope_factor_f32,
        pitch::slope_factor,
        (0.5)
    );
    parity!(
        rafter_length,
        rm_archgeom_rafter_length,
        rm_archgeom_rafter_length_f32,
        pitch::rafter_length,
        (2.0, 0.5)
    );
    parity!(
        hip_valley,
        rm_archgeom_hip_valley,
        rm_archgeom_hip_valley_f32,
        roof::hip_valley,
        (2.0, 0.5, 0.75),
        (plan_length, length, pitch, plan_angle, dihedral)
    );
    parity!(
        roof_surface_area,
        rm_archgeom_roof_surface_area,
        rm_archgeom_roof_surface_area_f32,
        roof::roof_surface_area,
        (3.0, 0.5)
    );
    parity!(
        gable_end_area,
        rm_archgeom_gable_end_area,
        rm_archgeom_gable_end_area_f32,
        roof::gable_end_area,
        (3.0, 0.5)
    );
    parity!(
        prismoidal_volume,
        rm_archgeom_prismoidal_volume,
        rm_archgeom_prismoidal_volume_f32,
        volume::prismoidal_volume,
        (1.0, 2.0, 3.0, 4.0)
    );
    parity!(
        average_end_area_volume,
        rm_archgeom_average_end_area_volume,
        rm_archgeom_average_end_area_volume_f32,
        volume::average_end_area_volume,
        (1.0, 2.0, 3.0)
    );
    parity!(
        frustum_volume,
        rm_archgeom_frustum_volume,
        rm_archgeom_frustum_volume_f32,
        volume::frustum_volume,
        (1.0, 2.0, 3.0)
    );
    parity!(
        cone_frustum_volume,
        rm_archgeom_cone_frustum_volume,
        rm_archgeom_cone_frustum_volume_f32,
        volume::cone_frustum_volume,
        (1.0, 2.0, 3.0)
    );
    parity!(
        spherical_cap_volume,
        rm_archgeom_spherical_cap_volume,
        rm_archgeom_spherical_cap_volume_f32,
        volume::spherical_cap_volume,
        (2.0, 1.0)
    );
    parity!(
        arc_from_chord_rise,
        rm_archgeom_arc_from_chord_rise,
        rm_archgeom_arc_from_chord_rise_f32,
        arc::arc_from_chord_rise,
        (4.0, 0.3),
        (radius, angle, chord, rise, arc_length, area)
    );
    parity!(
        arc_from_radius_angle,
        rm_archgeom_arc_from_radius_angle,
        rm_archgeom_arc_from_radius_angle_f32,
        arc::arc_from_radius_angle,
        (2.0, 0.3),
        (radius, angle, chord, rise, arc_length, area)
    );

    // Given failures, when called, then codes identify parameters and storage stays untouched.
    #[test]
    fn errors_preserve_outputs() {
        let mut out = 42.0_f64;
        for (actual, expected) in [
            // SAFETY: out is live, aligned and exclusively writable.
            (
                unsafe { rm_archgeom_pitch_angle(-1.0, 1.0, &raw mut out) },
                257,
            ),
            // SAFETY: out is live, aligned and exclusively writable.
            (
                unsafe { rm_archgeom_spherical_cap_volume(1.0, 3.0, &raw mut out) },
                513,
            ),
            // SAFETY: out is live, aligned and exclusively writable.
            (
                unsafe { rm_archgeom_gable_end_area(1e200, 1.0, &raw mut out) },
                2,
            ),
            // SAFETY: null output is explicitly permitted and rejected before invalid inputs.
            (
                unsafe { rm_archgeom_hip_valley(-1.0, 0.0, 0.0, core::ptr::null_mut()) },
                1027,
            ),
        ] {
            assert_eq!(actual, expected);
        }
        assert_eq!(out.to_bits(), 42.0_f64.to_bits());
        let mut narrow = 42.0_f32;
        // SAFETY: narrow is live, aligned and exclusively writable.
        assert_eq!(
            unsafe { rm_archgeom_pitch_angle_f32(-1.0, 1.0, &raw mut narrow) },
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
            run(&[false, true, true], &[], || panic!("must not run")),
            515
        );
        assert_eq!(run(&[], &[], || Ok(())), 0);
        #[cfg(feature = "std")]
        assert_eq!(run(&[], &[], || panic!("caught")), 4);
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
}

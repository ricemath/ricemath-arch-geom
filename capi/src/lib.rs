//! Stateless C interface for architectural geometry; lengths use one caller-selected unit.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
mod forms;
mod uncertain_abi;
pub use forms::*;
use ricemath_arch_geom::{
    Error, arc, framing, pitch, polygon, rafter_cuts, ramp, roof, shade, shade_window, stair,
    stair_headroom, stair_winder, volume, whole_task,
};
pub use uncertain_abi::*;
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
/// Roof kind: two planes, the ridge parallel to `length`.
pub const RM_ARCHGEOM_ROOF_GABLE: i32 = 0;
/// Roof kind: four planes with equal pitch; needs `length` at least `width`.
pub const RM_ARCHGEOM_ROOF_HIP: i32 = 1;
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
    needed: usize,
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
        if self.needed > 0 {
            d.set = RM_ARCHGEOM_DETAIL_EXPECTED;
            d.expected = self.needed as u64;
        }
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
    if let Error::BufferTooSmall { needed } = e {
        // The caller's output length is too short: invalid input at the `out_len` parameter.
        return Fault {
            code: at(
                RM_ARCHGEOM_INVALID_INPUT,
                params.iter().position(|names| names.contains(&"out_len")),
            ),
            field: "out_len",
            reason: "output buffer too small",
            needed: *needed,
        };
    }
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, params),
        field,
        reason,
        needed: 0,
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
        let mut out: &mut [c_char] = &mut bytes;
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
            needed: 0,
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
            needed: 0,
        });
    }
    guard(|| f().map_err(|e| fault_of(&e, params)))
}
fn finish(result: Result<(), Fault>, detail: *mut RmArchgeomErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault {
        code: 0,
        field: "",
        reason: "",
        needed: 0,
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

// C fields follow the core order; conversions preserve values and encode flags as 0 or 1.
macro_rules! c_result {
    ($name:ident $(<$t:ident>)?, $core:ty, $v:ident, $doc:literal, {$($field:ident: $ty:ty => $value:expr, $desc:literal;)*}) => {
        #[doc = $doc]
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name $(<$t>)? {
            $(#[doc = $desc] pub $field: $ty,)*
        }
        impl $(<$t>)? From<$core> for $name $(<$t>)? {
            fn from($v: $core) -> Self { Self { $($field: $value,)* } }
        }
    };
}
c_result!(RmArchgeomStairLayoutResult<T>, stair::StairLayout<T>, v, "C layout of a straight flight; lengths use the caller's unit.", {
    risers: u32 => v.risers, "Number of risers.";
    riser: T => v.riser, "Height of each riser.";
    treads: u32 => v.treads, "Number of treads.";
    total_run: T => v.total_run, "Horizontal length of all treads.";
    angle: T => v.angle, "Pitch line angle, in radians.";
    nosing_line: T => v.nosing_line, "Length along the nosings.";
    step_sum: T => v.step_sum, "Twice the riser plus the tread.";
});
c_result!(RmArchgeomStairCheckResult, stair::StairCheck, v, "C stair checks; each flag is 0 or 1.", {
    riser_ok: i32 => i32::from(v.riser_ok), "Riser is within caller limits.";
    tread_ok: i32 => i32::from(v.tread_ok), "Tread is within caller limits.";
    step_sum_ok: i32 => i32::from(v.step_sum_ok), "Step sum is within caller limits.";
    all_ok: i32 => i32::from(v.all_ok()), "All checks pass.";
});
/// C record of a complete stair; lengths use the caller's unit, angles are radians.
/// `opening_start` is NaN and `has_opening_start` is 0 when the flight has no tread.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmArchgeomStairDesignResult<T> {
    /// Number of risers.
    pub risers: u32,
    /// Height of each riser.
    pub riser: T,
    /// Number of treads.
    pub treads: u32,
    /// Horizontal length of all treads.
    pub total_run: T,
    /// Pitch line angle, in radians.
    pub angle: T,
    /// Length along the nosings.
    pub nosing_line: T,
    /// Twice the riser plus the tread.
    pub step_sum: T,
    /// Riser is within caller limits (0 or 1).
    pub riser_ok: i32,
    /// Tread is within caller limits (0 or 1).
    pub tread_ok: i32,
    /// Step sum is within caller limits (0 or 1).
    pub step_sum_ok: i32,
    /// All three checks pass (0 or 1).
    pub all_ok: i32,
    /// Smallest horizontal distance from the first riser to the opening edge; NaN when absent.
    pub opening_start: T,
    /// 1 when `opening_start` has a value, else 0.
    pub has_opening_start: i32,
}
impl<T: ricemath_arch_geom::Float> From<whole_task::StairDesign<T>>
    for RmArchgeomStairDesignResult<T>
{
    fn from(d: whole_task::StairDesign<T>) -> Self {
        Self {
            risers: d.layout.risers,
            riser: d.layout.riser,
            treads: d.layout.treads,
            total_run: d.layout.total_run,
            angle: d.layout.angle,
            nosing_line: d.layout.nosing_line,
            step_sum: d.layout.step_sum,
            riser_ok: i32::from(d.check.riser_ok),
            tread_ok: i32::from(d.check.tread_ok),
            step_sum_ok: i32::from(d.check.step_sum_ok),
            all_ok: i32::from(d.all_ok),
            opening_start: d.opening_start.unwrap_or(T::NAN),
            has_opening_start: i32::from(d.opening_start.is_some()),
        }
    }
}
c_result!(RmArchgeomRoofAreasResult<T>, whole_task::RoofAreas<T>, v, "C areas and lengths of a rectangle roof; areas use the squared caller unit.", {
    plan_area: T => v.plan_area, "Plan area with the overhang included.";
    roof_area: T => v.roof_area, "Sloped area of all planes.";
    eave_length: T => v.eave_length, "Total length of the eaves.";
    ridge_length: T => v.ridge_length, "Length of the ridge.";
    rake_length: T => v.rake_length, "Total length of the rakes (gable only, else 0).";
    hip_length: T => v.hip_length, "Total length of the four hips (hip only, else 0).";
    gable_wall_area: T => v.gable_wall_area, "Area of the two gable walls (gable only, else 0).";
    rise: T => v.rise, "Height from the eave edge to the ridge.";
    rafter_length: T => v.rafter_length, "Length of a rafter from the eave edge to the ridge.";
});
fn roof_kind_of(kind: i32) -> Result<whole_task::RoofKind, Error> {
    match kind {
        RM_ARCHGEOM_ROOF_GABLE => Ok(whole_task::RoofKind::Gable),
        RM_ARCHGEOM_ROOF_HIP => Ok(whole_task::RoofKind::Hip),
        _ => Err(Error::InvalidInput {
            name: "kind",
            reason: "must be RM_ARCHGEOM_ROOF_GABLE or RM_ARCHGEOM_ROOF_HIP",
        }),
    }
}
c_result!(RmArchgeomRampLayoutResult<T>, ramp::RampLayout<T>, v, "C ramp layout; lengths use the caller's unit.", {
    runs: u32 => v.runs, "Number of equal runs.";
    run_rise: T => v.run_rise, "Rise of one run.";
    run_length: T => v.run_length, "Horizontal length of one run.";
    slope_length: T => v.slope_length, "Length along the slope of one run.";
    total_length: T => v.total_length, "Horizontal length including intermediate landings.";
    angle: T => v.angle, "Slope angle, in radians.";
});
c_result!(RmArchgeomCurvedRampSlopesResult<T>, ramp::CurvedRampSlopes<T>, v, "C slopes of a curved ramp; the length uses the caller's unit.", {
    inner: T => v.inner, "Running slope at the inner edge.";
    centre: T => v.centre, "Running slope at the centreline.";
    outer: T => v.outer, "Running slope at the outer edge.";
    centre_length: T => v.centre_length, "Helix length along the centreline.";
});
c_result!(RmArchgeomRampCheckResult, ramp::RampCheck, v, "C ramp checks; each flag is 0 or 1.", {
    slope_ok: i32 => i32::from(v.slope_ok), "Slope is within the caller limit.";
    rise_ok: i32 => i32::from(v.rise_ok), "Rise is within the caller limit.";
    all_ok: i32 => i32::from(v.all_ok()), "Both checks pass.";
});
c_result!(RmArchgeomPolygonPropsResult<T>, polygon::PolygonProps<T>, v, "C polygon properties in the caller's length and squared length units.", {
    area: T => v.area, "Absolute area.";
    signed_area: T => v.signed_area, "Area positive for counterclockwise vertices.";
    perimeter: T => v.perimeter, "Sum of edge lengths.";
    cx: T => v.cx, "Centroid x coordinate.";
    cy: T => v.cy, "Centroid y coordinate.";
});
c_result!(RmArchgeomShadowAnglesResult<T>, shade::ShadowAngles<T>, v, "C shadow angles in radians and a facing flag of 0 or 1.", {
    horizontal: T => v.horizontal, "Azimuth relative to the wall normal.";
    vertical: T => v.vertical, "Profile angle normal to the wall.";
    facing: i32 => i32::from(v.facing), "Sun is above the horizon and in front of the wall.";
});
/// C input limits in the caller's length unit, with inclusive minima and maxima.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmArchgeomStairLimits<T> {
    /// Smallest riser height.
    pub riser_min: T,
    /// Largest riser height.
    pub riser_max: T,
    /// Smallest tread length.
    pub tread_min: T,
    /// Largest tread length.
    pub tread_max: T,
    /// Smallest twice-riser-plus-tread sum.
    pub step_sum_min: T,
    /// Largest twice-riser-plus-tread sum.
    pub step_sum_max: T,
}
impl<T> From<RmArchgeomStairLimits<T>> for stair::StairLimits<T> {
    fn from(v: RmArchgeomStairLimits<T>) -> Self {
        Self {
            riser_min: v.riser_min,
            riser_max: v.riser_max,
            tread_min: v.tread_min,
            tread_max: v.tread_max,
            step_sum_min: v.step_sum_min,
            step_sum_max: v.step_sum_max,
        }
    }
}
c_result!(RmArchgeomSpiralStairLayoutResult<T>, stair::SpiralStairLayout<T>, v, "C spiral flight geometry; lengths use the caller's unit and angles are radians.", {
    risers: u32 => v.risers, "Number of risers.";
    riser: T => v.riser, "Height of each riser.";
    treads: u32 => v.treads, "Number of treads.";
    tread_angle: T => v.tread_angle, "Angle turned by each tread.";
    walkline_tread: T => v.walkline_tread, "Arc length of one tread.";
    walkline_angle: T => v.walkline_angle, "Walkline pitch angle.";
    rise_per_turn: T => v.rise_per_turn, "Height rise of one full turn.";
});
/// Caller-supplied finite overhang dimensions, all in the same length unit.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmArchgeomFiniteOverhang<T> {
    /// Projection from the wall.
    pub projection: T,
    /// Gap above the window.
    pub gap: T,
    /// Extension to the left.
    pub left: T,
    /// Extension to the right.
    pub right: T,
}
impl<T> From<RmArchgeomFiniteOverhang<T>> for shade::FiniteOverhang<T> {
    fn from(v: RmArchgeomFiniteOverhang<T>) -> Self {
        Self {
            projection: v.projection,
            gap: v.gap,
            left: v.left,
            right: v.right,
        }
    }
}
c_result!(RmArchgeomWinderTreadResult<T>, stair_winder::WinderTread<T>, v, "C winder tread widths and area, in the caller's unit.", {
    narrow_width: T => v.narrow_width, "Width at the inner end.";
    walkline_width: T => v.walkline_width, "Width at the walkline.";
    wide_width: T => v.wide_width, "Width at the outer end.";
    area: T => v.area, "Plan area of the tread.";
});
c_result!(RmArchgeomFlightClearanceResult<T>, stair_headroom::FlightClearance<T>, v, "C clear heights over a flight, in the caller's unit.", {
    vertical: T => v.vertical, "Clear height measured vertically.";
    normal: T => v.normal, "Clear height measured normal to the flight.";
});
c_result!(RmArchgeomLandingLayoutResult<T>, stair_headroom::LandingLayout<T>, v, "C stair layout with landings.", {
    risers: u32 => v.risers, "Number of risers.";
    flights: u32 => v.flights, "Number of flights.";
    landings: u32 => v.landings, "Number of landings.";
    risers_longest: u32 => v.risers_longest, "Risers of the longest flight.";
    risers_shortest: u32 => v.risers_shortest, "Risers of the shortest flight.";
    riser: T => v.riser, "Height of each riser.";
    landing_height: T => v.landing_height, "Height of one landing step.";
    total_run: T => v.total_run, "Horizontal length of treads and landings.";
});
c_result!(RmArchgeomRafterCutsResult<T>, rafter_cuts::RafterCuts<T>, v, "C rafter cut angles, in radians.", {
    backing_a: T => v.backing_a, "Backing angle against the plane of pitch a.";
    backing_b: T => v.backing_b, "Backing angle against the plane of pitch b.";
    side_cut_a: T => v.side_cut_a, "Side cut of a jack rafter in the plane of pitch a.";
    side_cut_b: T => v.side_cut_b, "Side cut of a jack rafter in the plane of pitch b.";
});
/// C layout of a grid of identical windows, in the caller's length unit.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmArchgeomWindowGrid<T> {
    /// Window width.
    pub window_width: T,
    /// Window height.
    pub window_height: T,
    /// Clear width between windows of a row.
    pub spacing_x: T,
    /// Clear height between rows.
    pub spacing_y: T,
    /// Windows in a row.
    pub columns: u32,
    /// Number of rows.
    pub rows: u32,
}
/// One group of rafters of the same length; kind is 0 common, 1 hip, 2 jack.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmArchgeomRafterGroup<T> {
    /// Kind of the rafters: 0 common, 1 hip, 2 jack.
    pub kind: u32,
    /// Number of rafters.
    pub count: u32,
    /// True length of each rafter.
    pub length: T,
}
/// Most groups that the C function lists; a longer list is an invalid `spacing`.
const MAX_GROUPS: usize = 1024;
unsafe fn framing_list<T: ricemath_arch_geom::Float>(
    length: T,
    width: T,
    pitch: T,
    spacing: T,
    out: *mut RmArchgeomRafterGroup<T>,
    out_len: usize,
) -> Result<usize, Error> {
    let blank = framing::RafterGroup {
        kind: framing::RafterKind::Common,
        count: 0,
        length: T::ZERO,
    };
    let mut buffer = [blank; MAX_GROUPS];
    let n = match framing::hip_roof_framing(length, width, pitch, spacing, &mut buffer) {
        Err(Error::BufferTooSmall { .. }) => {
            return Err(Error::InvalidInput {
                name: "spacing",
                reason: "too small: over 1024 groups are needed",
            });
        }
        other => other?,
    };
    if n > out_len {
        return Err(Error::BufferTooSmall { needed: n });
    }
    // SAFETY: the caller supplies out_len writable, aligned groups; n <= out_len.
    let dst = unsafe { core::slice::from_raw_parts_mut(out, n) };
    for (d, s) in dst.iter_mut().zip(buffer.iter()) {
        *d = RmArchgeomRafterGroup {
            kind: match s.kind {
                framing::RafterKind::Common => 0,
                framing::RafterKind::Hip => 1,
                _ => 2,
            },
            count: s.count,
            length: s.length,
        };
    }
    Ok(n)
}
unsafe fn grid_shade<T: ricemath_arch_geom::Float>(
    overhang: *const RmArchgeomFiniteOverhang<T>,
    fin_projection: T,
    grid: *const RmArchgeomWindowGrid<T>,
    vertical_angle: T,
    horizontal_angle: T,
    out: *mut T,
    out_len: usize,
) -> Result<T, Error> {
    // SAFETY: the caller supplies readable overhang and grid structs; run rejected nulls.
    // SAFETY: as above, for the grid.
    let (overhang, grid) = (unsafe { overhang.read() }, unsafe { grid.read() });
    let grid = shade_window::WindowGrid {
        window_width: grid.window_width,
        window_height: grid.window_height,
        spacing_x: grid.spacing_x,
        spacing_y: grid.spacing_y,
        columns: grid.columns,
        rows: grid.rows,
    };
    let cells: &mut [T] = if out_len == 0 {
        &mut []
    } else {
        // SAFETY: the caller supplies out_len writable, aligned numbers; run rejected a null.
        unsafe { core::slice::from_raw_parts_mut(out, out_len) }
    };
    shade_window::window_grid_shade(
        &shade::FiniteOverhang::from(overhang),
        fin_projection,
        &grid,
        vertical_angle,
        horizontal_angle,
        cells,
    )
}
const MAX_HOLES: usize = 64;
unsafe fn slice<'a, T>(p: *const T, n: usize) -> &'a [T] {
    if n == 0 {
        &[]
    } else {
        // SAFETY: the C caller supplies n aligned, initialized elements in one allocation,
        // within isize::MAX bytes, kept readable without mutation for the call.
        unsafe { core::slice::from_raw_parts(p, n) }
    }
}
unsafe fn prism<T: ricemath_arch_geom::Float>(
    vertices: *const T,
    heights: *const T,
) -> Result<T, Error> {
    // SAFETY: the caller supplies six initialized vertex coordinates.
    let vertices = unsafe { vertices.cast::<[[T; 2]; 3]>().read() };
    // SAFETY: the caller supplies three initialized heights.
    let heights = unsafe { heights.cast::<[T; 3]>().read() };
    volume::truncated_prism_volume(&vertices, heights)
}
unsafe fn with_holes<T: ricemath_arch_geom::Float>(
    outer: *const T,
    outer_len: usize,
    holes: *const *const T,
    hole_lens: *const usize,
    hole_count: usize,
) -> Result<polygon::PolygonProps<T>, Error> {
    if hole_count > MAX_HOLES {
        return Err(Error::InvalidInput {
            name: "holes",
            reason: "at most 64 holes",
        });
    }
    let mut rings = [&[][..]; MAX_HOLES];
    // SAFETY: the C caller supplies hole_count initialized ring pointers.
    let pointers = unsafe { slice(holes, hole_count) };
    // SAFETY: the C caller supplies hole_count initialized vertex counts.
    let counts = unsafe { slice(hole_lens, hole_count) };
    for ((ring, &p), &n) in rings.iter_mut().zip(pointers).zip(counts) {
        if p.is_null() {
            return Err(Error::InvalidInput {
                name: "holes",
                reason: "a hole pointer is null",
            });
        }
        // SAFETY: p is non-null and holds 2 * n initialized numbers, as for `vertices`.
        *ring = unsafe { slice(p.cast(), n) };
    }
    // SAFETY: the caller supplies 2 * outer_len initialized numbers; run rejected a null outer.
    let outer = unsafe { slice(outer.cast(), outer_len) };
    polygon::polygon_with_holes_props(outer, rings.get(..hole_count).unwrap_or(&[]))
}
unsafe fn slice_mut<'a, T>(p: *mut T, n: usize) -> &'a mut [T] {
    if n == 0 {
        &mut []
    } else {
        // SAFETY: the C caller supplies n aligned, writable elements in one allocation,
        // exclusive for the call.
        unsafe { core::slice::from_raw_parts_mut(p, n) }
    }
}
// Maps a tools error to a core error; a buffer error leaves the needed length in `count`.
unsafe fn tools_count(
    result: Result<usize, ricemath_arch_geom::PolygonToolsError>,
    count: *mut usize,
) -> Result<(), Error> {
    use ricemath_arch_geom::PolygonToolsError as P;
    match result {
        Ok(n) => {
            // SAFETY: count is non-null, aligned and writable for one value.
            unsafe { count.write(n) };
            Ok(())
        }
        Err(P::Geometry(e)) => Err(e),
        Err(P::BufferTooSmall { name, needed }) => {
            // SAFETY: as above.
            unsafe { count.write(needed) };
            Err(Error::InvalidInput {
                name,
                reason: "the buffer is too small; count holds the needed length",
            })
        }
        Err(_) => Err(Error::InvalidInput {
            name: "vertices",
            reason: "the cut has several components",
        }),
    }
}
unsafe fn triangulate<T: ricemath_arch_geom::Float>(
    vertices: *const T,
    vertices_len: usize,
    output: *mut usize,
    output_len: usize,
    scratch: *mut usize,
    scratch_len: usize,
    count: *mut usize,
) -> Result<(), Error> {
    // SAFETY: the C caller supplies vertices_len x,y pairs.
    let v = unsafe { slice(vertices.cast::<[T; 2]>(), vertices_len) };
    // SAFETY: the C caller supplies writable room for output_len index triples.
    let o = unsafe { slice_mut(output.cast::<[usize; 3]>(), output_len) };
    // SAFETY: the C caller supplies writable room for scratch_len indices.
    let s = unsafe { slice_mut(scratch, scratch_len) };
    // SAFETY: count is non-null and writable.
    unsafe { tools_count(ricemath_arch_geom::polygon_triangulate(v, o, s), count) }
}
unsafe fn offset<T: ricemath_arch_geom::Float>(
    vertices: *const T,
    vertices_len: usize,
    distance: T,
    miter_limit: T,
    output: *mut T,
    output_len: usize,
    count: *mut usize,
) -> Result<(), Error> {
    use ricemath_arch_geom::PolygonOffsetError as P;
    // SAFETY: the caller supplies vertices_len initialized coordinate pairs.
    let v = unsafe { slice(vertices.cast::<[T; 2]>(), vertices_len) };
    // SAFETY: the caller supplies output_len writable pairs, separate from the input.
    let o = unsafe { slice_mut(output.cast::<[T; 2]>(), output_len) };
    let result = match ricemath_arch_geom::polygon_offset(v, distance, miter_limit, o) {
        Ok(n) => Ok(n),
        Err(P::Geometry(e)) => Err(ricemath_arch_geom::PolygonToolsError::Geometry(e)),
        Err(P::BufferTooSmall { needed }) => {
            Err(ricemath_arch_geom::PolygonToolsError::BufferTooSmall {
                name: "output",
                needed,
            })
        }
        Err(e) => {
            return Err(Error::InvalidInput {
                name: "distance",
                reason: match e {
                    P::Vanished => "the offset polygon vanished",
                    _ => "the offset polygon crosses itself or splits",
                },
            });
        }
    };
    // SAFETY: count is non-null, aligned and writable.
    unsafe { tools_count(result, count) }
}
unsafe fn clip_half_plane<T: ricemath_arch_geom::Float>(
    vertices: *const T,
    vertices_len: usize,
    line_start: *const T,
    line_end: *const T,
    output: *mut T,
    output_len: usize,
    count: *mut usize,
) -> Result<(), Error> {
    // SAFETY: the C caller supplies vertices_len x,y pairs.
    let v = unsafe { slice(vertices.cast::<[T; 2]>(), vertices_len) };
    // SAFETY: the line start is two initialized numbers.
    let a = unsafe { line_start.cast::<[T; 2]>().read() };
    // SAFETY: the line end is two initialized numbers.
    let b = unsafe { line_end.cast::<[T; 2]>().read() };
    // SAFETY: the C caller supplies writable room for output_len x,y pairs.
    let o = unsafe { slice_mut(output.cast::<[T; 2]>(), output_len) };
    // SAFETY: count is non-null and writable.
    unsafe {
        tools_count(
            ricemath_arch_geom::polygon_clip_half_plane(v, a, b, o),
            count,
        )
    }
}
unsafe fn clip_convex<T: ricemath_arch_geom::Float>(
    vertices: *const T,
    vertices_len: usize,
    clip: *const T,
    clip_len: usize,
    buffers: [(*mut T, usize); 3],
    count: *mut usize,
) -> Result<(), Error> {
    let [(output, output_len), (scratch_a, a_len), (scratch_b, b_len)] = buffers;
    // SAFETY: the C caller supplies vertices_len x,y pairs.
    let v = unsafe { slice(vertices.cast::<[T; 2]>(), vertices_len) };
    // SAFETY: the C caller supplies clip_len x,y pairs.
    let c = unsafe { slice(clip.cast::<[T; 2]>(), clip_len) };
    // SAFETY: the C caller supplies writable, non-overlapping room for each buffer.
    let o = unsafe { slice_mut(output.cast::<[T; 2]>(), output_len) };
    // SAFETY: as above.
    let a = unsafe { slice_mut(scratch_a.cast::<[T; 2]>(), a_len) };
    // SAFETY: as above.
    let b = unsafe { slice_mut(scratch_b.cast::<[T; 2]>(), b_len) };
    // SAFETY: count is non-null and writable.
    unsafe {
        tools_count(
            ricemath_arch_geom::polygon_clip_convex(v, c, o, a, b),
            count,
        )
    }
}
#[rustfmt::skip]
macro_rules! abi {
    (val, $t:ty) => { $t };
    (len, $t:ty) => { usize };
    (arr, $t:ty) => { *const $t };
    (limits, $t:ty) => { *const RmArchgeomStairLimits<$t> };
    (overhang, $t:ty) => { *const RmArchgeomFiniteOverhang<$t> };
    (out_spiral, $t:ty) => { *mut RmArchgeomSpiralStairLayoutResult<$t> };
    (out_stair, $t:ty) => { *mut RmArchgeomStairLayoutResult<$t> };
    (out_stair_check, $t:ty) => { *mut RmArchgeomStairCheckResult };
    (out_design, $t:ty) => { *mut RmArchgeomStairDesignResult<$t> };
    (out_roof, $t:ty) => { *mut RmArchgeomRoofAreasResult<$t> };
    (roof_kind, $t:ty) => { i32 };
    (out_ramp, $t:ty) => { *mut RmArchgeomRampLayoutResult<$t> };
    (out_ramp_check, $t:ty) => { *mut RmArchgeomRampCheckResult };
    (out_curved, $t:ty) => { *mut RmArchgeomCurvedRampSlopesResult<$t> };
    (rings, $t:ty) => { *const *const $t };
    (lens, $t:ty) => { *const usize };
    (out_polygon, $t:ty) => { *mut RmArchgeomPolygonPropsResult<$t> };
    (out_shadow, $t:ty) => { *mut RmArchgeomShadowAnglesResult<$t> };
    (out, $t:ty) => { *mut $t };
    (out_count, $t:ty) => { *mut usize };
    (out_hip, $t:ty) => { *mut RmArchgeomHipValleyResult<$t> };
    (out_arc, $t:ty) => { *mut RmArchgeomArcSegment<$t> };
    (grid, $t:ty) => { *const RmArchgeomWindowGrid<$t> };
    (groups, $t:ty) => { *mut RmArchgeomRafterGroup<$t> };
    (out_winder, $t:ty) => { *mut RmArchgeomWinderTreadResult<$t> };
    (out_clearance, $t:ty) => { *mut RmArchgeomFlightClearanceResult<$t> };
    (out_landing, $t:ty) => { *mut RmArchgeomLandingLayoutResult<$t> };
    (out_cuts, $t:ty) => { *mut RmArchgeomRafterCutsResult<$t> };
    (out_count, $t:ty) => { *mut usize };
}
#[rustfmt::skip]
macro_rules! null {
    (val, $a:ident) => { false };
    (len, $a:ident) => { false };
    (roof_kind, $a:ident) => { false };
    ($kind:ident, $a:ident) => { $a.is_null() };
}
#[rustfmt::skip]
macro_rules! names {
    (overhang, $a:ident) => { &[stringify!($a), "projection", "gap", "left", "right"] };
    (grid, $a:ident) => { &[stringify!($a), "window_width", "window_height", "spacing_x", "spacing_y", "columns", "rows"] };
    (len, out_len) => { &["out_len"] };
    (limits, $a:ident) => { &[stringify!($a), "riser_min", "riser_max", "tread_min", "tread_max", "step_sum_min", "step_sum_max"] };
    ($kind:ident, $a:ident) => { &[stringify!($a)] };
}
macro_rules! export {
    ($doc:literal, $name:ident, $name_f32:ident, ($($a:ident: $kind:ident),*), $body:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Each non-null output pointer must be aligned and writable for one result,
        /// with exclusive access during the call. Null pointers return an error.
        /// Input `limits`, when present, must be aligned and readable for one struct.
        /// Input `vertices`, when present, holds `2 * vertices_len` initialized numbers
        /// as x,y pairs in one allocation, aligned and within `isize::MAX` bytes.
        /// Input `overhang`, when present, is readable for one struct.
        /// Input `heights` holds `heights_len` numbers for a grid; `columns` is its row width.
        /// For a truncated prism, `vertices` holds exactly six numbers (three x,y pairs)
        /// and `heights` holds exactly three numbers. Every input fits within `isize::MAX` bytes.
        /// Input storage must remain readable without mutation during the call.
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
        /// Input `limits`, when present, must be aligned and readable for one struct.
        /// Input `vertices`, when present, holds `2 * vertices_len` initialized numbers
        /// as x,y pairs in one allocation, aligned and within `isize::MAX` bytes.
        /// Input `overhang`, when present, is readable for one struct.
        /// Input `heights` holds `heights_len` numbers for a grid; `columns` is its row width.
        /// For a truncated prism, `vertices` holds exactly six numbers (three x,y pairs)
        /// and `heights` holds exactly three numbers. Every input fits within `isize::MAX` bytes.
        /// Input storage must remain readable without mutation during the call.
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

export!("A straight stair layout, in length units and radians.", rm_archgeom_stair_layout, rm_archgeom_stair_layout_f32, (total_rise: val, max_riser: val, tread: val, out: out_stair), put(out, stair::stair_layout(total_rise, max_riser, tread)));
export!("Checks a stair against caller-supplied limits.", rm_archgeom_stair_check, rm_archgeom_stair_check_f32, (riser: val, tread: val, limits: limits, out: out_stair_check), put(out, stair::stair_check(riser, tread, &stair::StairLimits::from(limits.read()))));
export!("A complete straight stair: layout, three checks and the opening start; `has_opening_start` is 0 when absent.", rm_archgeom_stair_design, rm_archgeom_stair_design_f32, (total_rise: val, max_riser: val, tread: val, limits: limits, opening_height: val, min_clear: val, out: out_design), put(out, whole_task::stair_design(total_rise, max_riser, tread, &stair::StairLimits::from(limits.read()), opening_height, min_clear)));
export!("Areas and lengths of a rectangle roof; `kind` is `RM_ARCHGEOM_ROOF_GABLE` or `RM_ARCHGEOM_ROOF_HIP`.", rm_archgeom_roof_areas, rm_archgeom_roof_areas_f32, (kind: roof_kind, length: val, width: val, pitch: val, overhang: val, out: out_roof), put(out, roof_kind_of(kind).and_then(|k| whole_task::roof_areas(k, length, width, pitch, overhang))));
export!("A ramp layout, in length units and radians.", rm_archgeom_ramp_layout, rm_archgeom_ramp_layout_f32, (total_rise: val, max_slope: val, max_run_rise: val, landing: val, out: out_ramp), put(out, ramp::ramp_layout(total_rise, max_slope, max_run_rise, landing)));
export!("Checks a ramp against caller-supplied limits.", rm_archgeom_ramp_check, rm_archgeom_ramp_check_f32, (rise: val, run: val, max_slope: val, max_run_rise: val, out: out_ramp_check), put(out, ramp::ramp_check(rise, run, max_slope, max_run_rise)));
export!("Polygon properties; `vertices` holds `2 * vertices_len` numbers as x,y pairs.", rm_archgeom_polygon_props, rm_archgeom_polygon_props_f32, (vertices: arr, vertices_len: len, out: out_polygon), put(out, polygon::polygon_props(slice(vertices.cast(), vertices_len))));
export!("Volume in cubed units; `vertices` holds `2 * vertices_len` numbers as x,y pairs.", rm_archgeom_polygon_volume_under_plane, rm_archgeom_polygon_volume_under_plane_f32, (vertices: arr, vertices_len: len, z0: val, gx: val, gy: val, out: out), put(out, polygon::polygon_volume_under_plane(slice(vertices.cast(), vertices_len), z0, gx, gy)));
export!("Shadow angles in radians relative to the wall normal.", rm_archgeom_shadow_angles, rm_archgeom_shadow_angles_f32, (altitude: val, azimuth: val, wall_azimuth: val, out: out_shadow), put(out, shade::shadow_angles(altitude, azimuth, wall_azimuth)));
export!("Fraction of window height shaded by an overhang.", rm_archgeom_overhang_shade, rm_archgeom_overhang_shade_f32, (projection: val, gap: val, height: val, vertical_angle: val, out: out), put(out, shade::overhang_shade(projection, gap, height, vertical_angle)));
export!("Overhang projection in length units for a shading fraction.", rm_archgeom_overhang_projection, rm_archgeom_overhang_projection_f32, (gap: val, height: val, vertical_angle: val, fraction: val, out: out), put(out, shade::overhang_projection(gap, height, vertical_angle, fraction)));
export!("Fraction of window width shaded by a fin.", rm_archgeom_fin_shade, rm_archgeom_fin_shade_f32, (projection: val, gap: val, width: val, horizontal_angle: val, out: out), put(out, shade::fin_shade(projection, gap, width, horizontal_angle)));
export!("Polygon properties of an outer ring minus holes; `outer` holds `2 * outer_len` numbers, `holes` holds `hole_count` ring pointers and `hole_lens` their vertex counts, at most 64 holes.", rm_archgeom_polygon_with_holes_props, rm_archgeom_polygon_with_holes_props_f32, (outer: arr, outer_len: len, holes: rings, hole_lens: lens, hole_count: len, out: out_polygon), put(out, with_holes(outer, outer_len, holes, hole_lens, hole_count)));
export!("The running slopes and centreline length of a curved ramp.", rm_archgeom_curved_ramp_slopes, rm_archgeom_curved_ramp_slopes_f32, (rise: val, turn: val, centre_radius: val, width: val, out: out_curved), put(out, ramp::curved_ramp_slopes(rise, turn, centre_radius, width)));
export!("The resultant of perpendicular running and cross slopes.", rm_archgeom_resultant_slope, rm_archgeom_resultant_slope_f32, (running: val, cross: val, out: out), put(out, ramp::resultant_slope(running, cross)));
export!("The hip or valley geometry at a corner angle in radians.", rm_archgeom_hip_valley_at_corner, rm_archgeom_hip_valley_at_corner_f32, (rise: val, pitch_a: val, pitch_b: val, corner: val, out: out_hip), put(out, roof::hip_valley_at_corner(rise, pitch_a, pitch_b, corner)));
export!("Shaded window fraction for a finite overhang.", rm_archgeom_finite_overhang_shade, rm_archgeom_finite_overhang_shade_f32, (overhang: overhang, width: val, height: val, vertical_angle: val, horizontal_angle: val, out: out), put(out, shade::finite_overhang_shade(&shade::FiniteOverhang::from(overhang.read()), width, height, vertical_angle, horizontal_angle)));
export!("A spiral stair layout in length units and radians.", rm_archgeom_spiral_stair_layout, rm_archgeom_spiral_stair_layout_f32, (total_rise: val, max_riser: val, turn: val, walkline_radius: val, out: out_spiral), put(out, stair::spiral_stair_layout(total_rise, max_riser, turn, walkline_radius)));
export!("Offsets a simple ring by signed distance in coordinate units, with a positive unitless miter limit; output holds twice `output_len` numbers. Count is vertices written, or vertices needed on a buffer error.", rm_archgeom_polygon_offset, rm_archgeom_polygon_offset_f32, (vertices: arr, vertices_len: len, distance: val, miter_limit: val, output: out, output_len: len, count: out_count), offset(vertices, vertices_len, distance, miter_limit, output, output_len, count));
export!("Triangulates a simple ring; `output` holds `3 * output_len` indices, `scratch` holds `scratch_len` indices, `count` gets the triangle count. On a buffer error `count` gets the needed length.", rm_archgeom_polygon_triangulate, rm_archgeom_polygon_triangulate_f32, (vertices: arr, vertices_len: len, output: out_count, output_len: len, scratch: out_count, scratch_len: len, count: out_count), triangulate(vertices, vertices_len, output, output_len, scratch, scratch_len, count));
export!("Clips a ring to the left of the line from `line_start` to `line_end` (two numbers each); `output` holds `2 * output_len` numbers, `count` gets the vertex count. On a buffer error `count` gets the needed length.", rm_archgeom_polygon_clip_half_plane, rm_archgeom_polygon_clip_half_plane_f32, (vertices: arr, vertices_len: len, line_start: arr, line_end: arr, output: out, output_len: len, count: out_count), clip_half_plane(vertices, vertices_len, line_start, line_end, output, output_len, count));
export!("Clips a ring to a strictly convex ring; each buffer holds twice its length in numbers, `count` gets the vertex count. On a buffer error `count` gets the needed length.", rm_archgeom_polygon_clip_convex, rm_archgeom_polygon_clip_convex_f32, (vertices: arr, vertices_len: len, clip: arr, clip_len: len, output: out, output_len: len, scratch_a: out, scratch_a_len: len, scratch_b: out, scratch_b_len: len, count: out_count), clip_convex(vertices, vertices_len, clip, clip_len, [(output, output_len), (scratch_a, scratch_a_len), (scratch_b, scratch_b_len)], count));
export!("Signed grid volume; heights holds `heights_len` row-major numbers, with columns per row.", rm_archgeom_grid_volume, rm_archgeom_grid_volume_f32, (heights: arr, heights_len: len, columns: len, dx: val, dy: val, datum: val, out: out), put(out, volume::grid_volume(slice(heights, heights_len), columns, dx, dy, datum)));
export!("Signed triangular prism volume; vertices holds three x,y pairs and heights holds three numbers.", rm_archgeom_truncated_prism_volume, rm_archgeom_truncated_prism_volume_f32, (vertices: arr, heights: arr, out: out), put(out, prism(vertices, heights)));
export!("A winder tread: widths at three lines and the plan area, in length units.", rm_archgeom_winder_tread, rm_archgeom_winder_tread_f32, (angle: val, inner_distance: val, stair_width: val, walkline_distance: val, out: out_winder), put(out, stair_winder::winder_tread(angle, inner_distance, stair_width, walkline_distance)));
export!("Clear heights over a straight flight, in length units.", rm_archgeom_flight_clear_height, rm_archgeom_flight_clear_height_f32, (total_rise: val, total_run: val, opening_start: val, opening_height: val, out: out_clearance), put(out, stair_headroom::flight_clear_height(total_rise, total_run, opening_start, opening_height)));
export!("Clear height over a winder, in length units.", rm_archgeom_winder_clear_height, rm_archgeom_winder_clear_height_f32, (turn: val, winder_rise: val, opening_angle: val, opening_height: val, out: out), put(out, stair_headroom::winder_clear_height(turn, winder_rise, opening_angle, opening_height)));
export!("Start of a floor opening that keeps a minimum clear height, in length units.", rm_archgeom_headroom_opening_start, rm_archgeom_headroom_opening_start_f32, (total_rise: val, total_run: val, opening_height: val, min_clear: val, out: out), put(out, stair_headroom::headroom_opening_start(total_rise, total_run, opening_height, min_clear)));
export!("A stair layout with landings, in length units.", rm_archgeom_stair_landings, rm_archgeom_stair_landings_f32, (total_rise: val, max_riser: val, max_flight_rise: val, tread_depth: val, landing_depth: val, out: out_landing), put(out, stair_headroom::stair_landings(total_rise, max_riser, max_flight_rise, tread_depth, landing_depth)));
export!("Backing and side cut angles of a hip or valley rafter, in radians.", rm_archgeom_rafter_cuts, rm_archgeom_rafter_cuts_f32, (pitch_a: val, pitch_b: val, out: out_cuts), put(out, rafter_cuts(pitch_a, pitch_b)));
export!("Rafter groups of a hip roof over a rectangle; `groups` holds `out_len` groups (at most 1024 are listed), written gets the count; kind is 0 common, 1 hip, 2 jack. A short buffer gives invalid input at `out_len` with the needed count in expected.", rm_archgeom_hip_roof_framing, rm_archgeom_hip_roof_framing_f32, (length: val, width: val, pitch: val, spacing: val, groups: groups, out_len: len, written: out_count), put(written, framing_list(length, width, pitch, spacing, groups, out_len)));
export!("Fraction of a window shaded by an overhang and a fin on each side.", rm_archgeom_overhang_fins_shade, rm_archgeom_overhang_fins_shade_f32, (overhang: overhang, fin_projection: val, width: val, height: val, vertical_angle: val, horizontal_angle: val, out: out), put(out, shade_window::overhang_fins_shade(&shade::FiniteOverhang::from(overhang.read()), fin_projection, width, height, vertical_angle, horizontal_angle)));
export!("Shaded areas of a window grid, in squared length units; `cells` holds `out_len` numbers (rows * columns are written, row-major from the top row), out gets the sum. A short buffer gives invalid input at `out_len` with the needed count in expected.", rm_archgeom_window_grid_shade, rm_archgeom_window_grid_shade_f32, (overhang: overhang, fin_projection: val, grid: grid, vertical_angle: val, horizontal_angle: val, cells: out, out_len: len, out: out), put(out, grid_shade(overhang, fin_projection, grid, vertical_angle, horizontal_angle, cells, out_len)));

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{MaybeUninit, offset_of, size_of};
    use core::ptr::null_mut;
    // Given valid inputs, when either ABI precision runs, then every result bit matches core.
    macro_rules! parity {
        ($test:ident, $wide:ident, $narrow:ident, $module:ident::$core:ident, ($($arg:expr),*), ($($field:ident),*)) => {
            #[test]
            fn $test() {
                macro_rules! check {
                    ($ty:ty, $fun:ident) => {
                        let mut out = MaybeUninit::uninit();
                        // SAFETY: storage is aligned and writable for a single result.
                        assert_eq!(unsafe { $fun($($arg,)* out.as_mut_ptr(), null_mut()) }, RM_ARCHGEOM_OK);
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
                assert_eq!(unsafe { $wide($($arg,)* &raw mut wide, null_mut()) }, 0);
                // SAFETY: narrow points to live, aligned, exclusively writable storage.
                assert_eq!(unsafe { $narrow($($arg,)* &raw mut narrow, null_mut()) }, 0);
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
                unsafe { rm_archgeom_pitch_angle(-1.0, 1.0, &raw mut out, null_mut()) },
                257,
            ),
            (
                // SAFETY: output is live, aligned and writable, or null and rejected.
                unsafe { rm_archgeom_spherical_cap_volume(1.0, 3.0, &raw mut out, null_mut()) },
                513,
            ),
            (
                // SAFETY: output is live, aligned and writable, or null and rejected.
                unsafe { rm_archgeom_gable_end_area(1e200, 1.0, &raw mut out, null_mut()) },
                2,
            ),
            (
                // SAFETY: output is live, aligned and writable, or null and rejected.
                unsafe { rm_archgeom_hip_valley(-1.0, 0.0, 0.0, null_mut(), null_mut()) },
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
            unsafe { rm_archgeom_pitch_angle_f32(-1.0, 1.0, &raw mut narrow, null_mut()) },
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
                null_mut()
            ),
            515
        );
        assert_eq!(finish(run(&[], &[], || Ok(())), null_mut()), 0);
        #[cfg(feature = "std")]
        assert_eq!(finish(run(&[], &[], || panic!("caught")), null_mut()), 4);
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
        #[rustfmt::skip]
        macro_rules! dirty { () => { RmArchgeomErrorDetail { code: 99, set: 31,
            expected: 1, found: 2, index: 3, expected_value: 4.0, found_value: 5.0,
            field: [7; 32], reason: [7; 128] } }; }
        dirty!()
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
    #[rustfmt::skip]
    macro_rules! detail_calls {
        ($test:ident, $pitch:ident, $cap:ident, $hip:ident, $gable:ident, $huge:expr) => {
            #[test]
            fn $test() {
                let mut out = 42.0;
                let mut d = dirty_detail();
                for null_detail in [false, true] {
                    let ptr = if null_detail { null_mut() } else { &raw mut d };
                    // SAFETY: output and optional detail are separate aligned writable objects.
                    assert_eq!(unsafe { $pitch(-1.0, 1.0, &raw mut out, ptr) }, 257);
                    if !null_detail { check_detail(&d, 257, "rise", "must be finite and not negative"); }
                    d = dirty_detail();
                    // SAFETY: output and optional detail are separate aligned writable objects.
                    assert_eq!(unsafe { $cap(1.0, 3.0, &raw mut out, ptr) }, 513);
                    if !null_detail { check_detail(&d, 513, "height", "must be in [0, 2 radius]"); }
                    d = dirty_detail();
                    // SAFETY: null output is rejected; optional detail is writable and aligned.
                    assert_eq!(unsafe { $hip(1.0, 1.0, 1.0, null_mut(), ptr) }, 1027);
                    if !null_detail { check_detail(&d, 1027, "out", "the pointer is null"); }
                    d = dirty_detail();
                    // SAFETY: output and optional detail are separate aligned writable objects.
                    assert_eq!(unsafe { $gable($huge, 1.0, &raw mut out, ptr) }, 2);
                    if !null_detail { check_detail(&d, 2, "", ""); }
                    assert_eq!(out, 42.0);
                    if !null_detail {
                        // SAFETY: output and detail are separate aligned writable objects.
                        assert_eq!(unsafe { $pitch(6.0, 12.0, &raw mut out, ptr) }, 0);
                        check_detail(&d, 0, "", "");
                        out = 42.0;
                    }
                }
            }
        };
    }
    detail_calls!(
        caller_details_f64,
        rm_archgeom_pitch_angle,
        rm_archgeom_spherical_cap_volume,
        rm_archgeom_hip_valley,
        rm_archgeom_gable_end_area,
        1e200
    );
    detail_calls!(
        caller_details_f32,
        rm_archgeom_pitch_angle_f32,
        rm_archgeom_spherical_cap_volume_f32,
        rm_archgeom_hip_valley_f32,
        rm_archgeom_gable_end_area_f32,
        1e30
    );
    // Given the detail ABI, when measured, then all offsets and the size are fixed.
    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<RmArchgeomErrorDetail>(), 208);
        #[rustfmt::skip]
        macro_rules! check { () => {
            assert_eq!([offset_of!(RmArchgeomErrorDetail, code), offset_of!(RmArchgeomErrorDetail, set),
                offset_of!(RmArchgeomErrorDetail, expected), offset_of!(RmArchgeomErrorDetail, found),
                offset_of!(RmArchgeomErrorDetail, index), offset_of!(RmArchgeomErrorDetail, expected_value),
                offset_of!(RmArchgeomErrorDetail, found_value), offset_of!(RmArchgeomErrorDetail, field),
                offset_of!(RmArchgeomErrorDetail, reason)], [0, 4, 8, 16, 24, 32, 40, 48, 80]);
            assert_eq!([RM_ARCHGEOM_DETAIL_EXPECTED, RM_ARCHGEOM_DETAIL_FOUND, RM_ARCHGEOM_DETAIL_INDEX,
                RM_ARCHGEOM_DETAIL_EXPECTED_VALUE, RM_ARCHGEOM_DETAIL_FOUND_VALUE], [1, 2, 4, 8, 16]);
        }; }
        check!();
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
        let ascii = "1234567890123456789012345678901";
        for (text, expected) in [
            (ascii, ascii),
            ("12345678901234567890123456789012", ascii),
            ("1234567890123456789012345678901234567890", ascii),
            (
                "123456789012345678901234567890é",
                "123456789012345678901234567890",
            ),
        ] {
            let d = Fault {
                code: 1,
                field: text,
                reason: "",
                needed: 0,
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
        type Call = unsafe extern "C" fn(f64, f64, *mut f64, *mut RmArchgeomErrorDetail) -> i32;
        let functions: [Call; 4] = [
            rm_archgeom_pitch_angle,
            rm_archgeom_pitch_angle,
            rm_archgeom_spherical_cap_volume,
            rm_archgeom_gable_end_area,
        ];
        let mut inputs = [(-1.0, 1.0), (1.0, -1.0), (1.0, 3.0), (1e200, 1.0)].into_iter();
        let handles = functions.map(|call| {
            let (a, b) = inputs.next().unwrap();
            std::thread::spawn(move || {
                let mut d = dirty_detail();
                let mut out = 42.0;
                // SAFETY: each thread owns separate aligned writable output and detail objects.
                let code = unsafe { call(a, b, &raw mut out, &raw mut d) };
                (code, d)
            })
        });
        for (handle, (code, field)) in
            handles
                .into_iter()
                .zip([(257, "rise"), (513, "run"), (513, "height"), (2, "")])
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

    #[rustfmt::skip]
    macro_rules! ok {
        ($fun:ident, ($($arg:expr),*), $core:expr, ($($float:ident),*), ($($count:ident),*)) => {
            let mut out = MaybeUninit::uninit();
            // SAFETY: inputs are live, aligned objects and output is exclusive storage.
            assert_eq!(unsafe { $fun($($arg,)* out.as_mut_ptr(), null_mut()) }, 0);
            // SAFETY: success initialized the result.
            let actual = unsafe { out.assume_init() };
            let expected = $core.unwrap();
            $(assert_eq!(actual.$float.to_bits(), expected.$float.to_bits());)*
            $(assert_eq!(actual.$count, expected.$count);)*
        };
    }
    macro_rules! scalar {
        ($fun:ident, ($($arg:expr),*), $core:expr) => {
            let mut out = 42.0;
            // SAFETY: input arrays are valid and output is aligned exclusive storage.
            assert_eq!(unsafe { $fun($($arg,)* &raw mut out, null_mut()) }, 0);
            assert_eq!(out.to_bits(), $core.unwrap().to_bits());
        };
    }
    macro_rules! bad {
        ($fun:ident, ($($arg:expr),*), $initial:expr, $code:expr) => {
            let mut out = $initial;
            let before = out;
            // SAFETY: arrays/limits are valid; output is aligned exclusive storage.
            assert_eq!(unsafe { $fun($($arg,)* &raw mut out, null_mut()) }, $code);
            assert_eq!(out, before);
        };
    }
    // Given either precision, when new C calls run, then bits, flags and errors match core.
    #[rustfmt::skip]
    macro_rules! remaining_tests {
        ($module:ident, $t:ty, $sl:ident, $sc:ident, $rl:ident, $rc:ident, $pp:ident, $pv:ident, $sa:ident, $os:ident, $op:ident, $fs:ident) => {
            mod $module {
                use super::*;
                use ricemath_arch_geom::{stair, ramp, polygon, shade};
                const LIM: RmArchgeomStairLimits<$t> = RmArchgeomStairLimits {
                    riser_min: 120.0, riser_max: 185.0, tread_min: 255.0,
                    tread_max: 330.0, step_sum_min: 560.0, step_sum_max: 680.0,
                };
                const TRI: [$t; 6] = [0.0, 0.0, 4.0, 0.0, 0.0, 3.0];

                #[test]
                fn parity() {
                    ok!($sl, (2800.0, 175.0, 280.0), stair::stair_layout::<$t>(2800.0, 175.0, 280.0), (riser, total_run, angle, nosing_line, step_sum), (risers, treads));
                    ok!($rl, (3.0, 0.75, 1.0, 2.0), ramp::ramp_layout::<$t>(3.0, 0.75, 1.0, 2.0), (run_rise, run_length, slope_length, total_length, angle), (runs));
                    let vertices: [[$t; 2]; 3] = [[0.0, 0.0], [4.0, 0.0], [0.0, 3.0]];
                    ok!($pp, (TRI.as_ptr(), 3), polygon::polygon_props(&vertices), (area, signed_area, perimeter, cx, cy), ());
                    for altitude in [0.5, -0.5] {
                        let mut out = MaybeUninit::uninit();
                        // SAFETY: output is aligned exclusive storage.
                        assert_eq!(unsafe { $sa(altitude, 1.0, 0.75, out.as_mut_ptr(), null_mut()) }, 0);
                        // SAFETY: success initialized the result.
                        let actual = unsafe { out.assume_init() };
                        let expected = shade::shadow_angles::<$t>(altitude, 1.0, 0.75).unwrap();
                        assert_eq!((actual.horizontal.to_bits(), actual.vertical.to_bits(), actual.facing),
                            (expected.horizontal.to_bits(), expected.vertical.to_bits(), i32::from(expected.facing)));
                    }

                    scalar!($pv, (TRI.as_ptr(), 3, 2.0, 0.5, 0.25), polygon::polygon_volume_under_plane(&vertices, 2.0, 0.5, 0.25));
                    scalar!($os, (1.0, 0.25, 2.0, 0.75), shade::overhang_shade::<$t>(1.0, 0.25, 2.0, 0.75));
                    scalar!($op, (0.25, 2.0, 0.75, 0.5), shade::overhang_projection::<$t>(0.25, 2.0, 0.75, 0.5));
                    scalar!($fs, (1.0, 0.25, 2.0, -0.75), shade::fin_shade::<$t>(1.0, 0.25, 2.0, -0.75));
                    let limits = stair::StairLimits { riser_min: LIM.riser_min, riser_max: LIM.riser_max, tread_min: LIM.tread_min, tread_max: LIM.tread_max, step_sum_min: LIM.step_sum_min, step_sum_max: LIM.step_sum_max };
                    for riser in [175.0, 190.0] {
                        let mut out = MaybeUninit::uninit();
                        // SAFETY: limits and output are separate aligned live objects.
                        assert_eq!(unsafe { $sc(riser, 280.0, core::ptr::from_ref(&LIM), out.as_mut_ptr(), null_mut()) }, 0);
                        // SAFETY: success initialized the result.
                        let actual = unsafe { out.assume_init() };
                        let expected = stair::stair_check(riser, 280.0, &limits).unwrap();
                        assert_eq!([actual.riser_ok, actual.tread_ok, actual.step_sum_ok, actual.all_ok],
                            [i32::from(expected.riser_ok), i32::from(expected.tread_ok), i32::from(expected.step_sum_ok), i32::from(expected.all_ok())]);
                    }
                    let mut out = MaybeUninit::uninit();
                    // SAFETY: output is aligned exclusive storage.
                    assert_eq!(unsafe { $rc(1.0, 12.0, 0.1, 0.75, out.as_mut_ptr(), null_mut()) }, 0);
                    // SAFETY: success initialized the result.
                    let actual = unsafe { out.assume_init() };
                    let expected = ramp::ramp_check::<$t>(1.0, 12.0, 0.1, 0.75).unwrap();
                    assert_eq!([actual.slope_ok, actual.rise_ok, actual.all_ok], [i32::from(expected.slope_ok), i32::from(expected.rise_ok), i32::from(expected.all_ok())]);
                }
                // Given invalid inputs, when called, then full codes return and outputs stay intact.
                #[test]
                fn errors() {

                    let flight = RmArchgeomStairLayoutResult::from(stair::stair_layout::<$t>(1.0, 1.0, 1.0).unwrap());
                    bad!($sl, (1e9, 1.0, 1.0), flight, 513);
                    let check = RmArchgeomStairCheckResult { riser_ok: 7, tread_ok: 7, step_sum_ok: 7, all_ok: 7 };
                    bad!($sc, (0.0, 280.0, core::ptr::from_ref(&LIM)), check, 257);
                    let invalid = RmArchgeomStairLimits { riser_min: 2.0, riser_max: 1.0, tread_min: 2.0, tread_max: 4.0, step_sum_min: 4.0, step_sum_max: 8.0 };
                    bad!($sc, (1.0, 2.0, &raw const invalid), check, 769);
                    let ramp = RmArchgeomRampLayoutResult::from(ramp::ramp_layout::<$t>(1.0, 1.0, 1.0, 0.0).unwrap());
                    bad!($rl, (1.0, 0.1, 1.0, -1.0), ramp, 1025);
                    bad!($rl, (1e9, 0.1, 1.0, 0.0), ramp, 769);
                    bad!($rc, (1.0, 0.0, 0.1, 1.0), RmArchgeomRampCheckResult { slope_ok: 7, rise_ok: 7, all_ok: 7 }, 513);
                    let polygon = RmArchgeomPolygonPropsResult { area: 7.0, signed_area: 7.0, perimeter: 7.0, cx: 7.0, cy: 7.0 };
                    let line: [$t; 6] = [0.0, 0.0, 1.0, 1.0, 2.0, 2.0];
                    bad!($pp, (TRI.as_ptr(), 2), polygon, 257);
                    bad!($pp, (line.as_ptr(), 3), polygon, 257);
                    bad!($pp, (TRI.as_ptr(), 0), polygon, 257);
                    bad!($pv, (TRI.as_ptr(), 3, 2.0, <$t>::NAN, 0.0), 42.0, 1025);
                    bad!($sa, (2.0, 0.0, 0.0), RmArchgeomShadowAnglesResult { horizontal: 7.0, vertical: 7.0, facing: 7 }, 257);
                    bad!($os, (1.0, 0.0, 1.0, -0.1), 42.0, 1025);
                    bad!($op, (0.0, 1.0, 0.5, 2.0), 42.0, 1025);
                    bad!($fs, (1.0, 0.0, 1.0, 2.0), 42.0, 1025);
                    // SAFETY: null arguments are rejected before access; limits is a live object.
                    unsafe {
                        assert_eq!($sc(1.0, 2.0, core::ptr::null(), null_mut(), null_mut()), 771);
                        assert_eq!($sc(1.0, 2.0, core::ptr::from_ref(&LIM), null_mut(), null_mut()), 1027);
                    }
                    for n in [0, 3] { bad!($pp, (core::ptr::null(), n), polygon, 259); }
                    for null_detail in [false, true] {
                        let mut d = dirty_detail();
                        let ptr = if null_detail { null_mut() } else { &raw mut d };
                        let mut out = check;
                        // SAFETY: limits, output and optional detail are separate aligned objects.
                        assert_eq!(unsafe { $sc(1.0, 2.0, &raw const invalid, &raw mut out, ptr) }, 769);
                        if !null_detail { check_detail(&d, 769, "riser_max", "must not be less than the min"); }
                        assert_eq!(out, check);
                        let mut out = polygon;
                        // SAFETY: null vertices is rejected; output and detail are separate objects.
                        assert_eq!(unsafe { $pp(core::ptr::null(), 3, &raw mut out, ptr) }, 259);
                        if !null_detail { check_detail(&d, 259, "vertices", "the pointer is null"); }
                        assert_eq!(out, polygon);
                    }
                }
            }
        };
    }
    remaining_tests!(
        remaining_f64,
        f64,
        rm_archgeom_stair_layout,
        rm_archgeom_stair_check,
        rm_archgeom_ramp_layout,
        rm_archgeom_ramp_check,
        rm_archgeom_polygon_props,
        rm_archgeom_polygon_volume_under_plane,
        rm_archgeom_shadow_angles,
        rm_archgeom_overhang_shade,
        rm_archgeom_overhang_projection,
        rm_archgeom_fin_shade
    );
    remaining_tests!(
        remaining_f32,
        f32,
        rm_archgeom_stair_layout_f32,
        rm_archgeom_stair_check_f32,
        rm_archgeom_ramp_layout_f32,
        rm_archgeom_ramp_check_f32,
        rm_archgeom_polygon_props_f32,
        rm_archgeom_polygon_volume_under_plane_f32,
        rm_archgeom_shadow_angles_f32,
        rm_archgeom_overhang_shade_f32,
        rm_archgeom_overhang_projection_f32,
        rm_archgeom_fin_shade_f32
    );
    // Given C result and input structs, when measured, then every size and offset is fixed.
    #[test]
    fn remaining_layouts() {
        #[rustfmt::skip]
        macro_rules! check { ($ty:ty, $size:expr, $($field:ident => $offset:expr),*) => {
            assert_eq!((size_of::<$ty>(), [$(offset_of!($ty, $field)),*]), ($size, [$($offset),*]));
        }; }
        #[rustfmt::skip]
        macro_rules! layouts { ($t:ty, $s:expr) => {
            check!(RmArchgeomStairLayoutResult<$t>, 7*$s, risers=>0, riser=>$s, treads=>2*$s, total_run=>3*$s, angle=>4*$s, nosing_line=>5*$s, step_sum=>6*$s);
            check!(RmArchgeomStairLimits<$t>, 6*$s, riser_min=>0, riser_max=>$s, tread_min=>2*$s, tread_max=>3*$s, step_sum_min=>4*$s, step_sum_max=>5*$s);
            check!(RmArchgeomRampLayoutResult<$t>, 6*$s, runs=>0, run_rise=>$s, run_length=>2*$s, slope_length=>3*$s, total_length=>4*$s, angle=>5*$s);
            check!(RmArchgeomPolygonPropsResult<$t>, 5*$s, area=>0, signed_area=>$s, perimeter=>2*$s, cx=>3*$s, cy=>4*$s);
            check!(RmArchgeomShadowAnglesResult<$t>, 3*$s, horizontal=>0, vertical=>$s, facing=>2*$s);
        }; }
        layouts!(f64, 8);
        layouts!(f32, 4);
        check!(RmArchgeomStairCheckResult, 16, riser_ok=>0, tread_ok=>4, step_sum_ok=>8, all_ok=>12);
        check!(RmArchgeomRampCheckResult, 12, slope_ok=>0, rise_ok=>4, all_ok=>8);
    }
}

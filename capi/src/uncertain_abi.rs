//! Optional C uncertainty ABI: one `_propagate` export for each in-scope function and precision.
//! Inputs are flattened in the order of the plain call. Counts and flags are copied as exact outputs.
use super::{Fault, RM_ARCHGEOM_NULL_POINTER, RmArchgeomErrorDetail, at, finish, guard};
use core::ffi::c_char;
use ricemath_arch_geom::uncertain::{Propagated, Unavailable, UncertainError};
use ricemath_arch_geom::{
    Error, Float, arc, pitch, rafter_cuts, ramp, roof, shade, shade_window, stair, stair_headroom,
    stair_winder, volume,
};

/// A complete failure: a standard deviation is negative, infinite or NaN.
pub const RM_ARCH_GEOM_BAD_STD_DEV: i32 = 6;
/// A complete failure: the correlation matrix is invalid.
pub const RM_ARCH_GEOM_BAD_CORRELATION: i32 = 7;
/// A complete failure: no output has a usable uncertainty.
pub const RM_ARCH_GEOM_UNAVAILABLE: i32 = 8;
/// Note kind: an input range boundary or a seam is within two standard deviations.
pub const RM_ARCH_GEOM_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: the uncertainty is unavailable and value and `std_dev` are NaN.
pub const RM_ARCH_GEOM_NOTE_UNAVAILABLE: i32 = 2;

/// A nominal input and its standard deviation.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasured<T> {
    /// Nominal value.
    pub value: T,
    /// Standard deviation, zero for an exact input.
    pub std_dev: T,
}
/// A nominal output, its standard deviation and a note.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOut<T> {
    /// Nominal value, the plain result.
    pub value: T,
    /// Propagated standard deviation.
    pub std_dev: T,
    /// 0, or kind + 256 * (input position + 1); see `rm_arch_geom_note_text`.
    pub note: i32,
}

/// Returns a static, null-terminated text for the kind of a note.
#[unsafe(no_mangle)]
pub extern "C" fn rm_arch_geom_note_text(note: i32) -> *const c_char {
    match note & 255 {
        0 => c"nothing to report",
        RM_ARCH_GEOM_NOTE_NEAR_LIMIT => {
            c"near_limit: an input range limit or a seam is within two standard deviations"
        }
        RM_ARCH_GEOM_NOTE_UNAVAILABLE => c"unavailable: no usable uncertainty for this output",
        _ => c"unknown note",
    }
    .as_ptr()
}

enum Slot<T, const N: usize> {
    Real(Result<Propagated<T, N>, Unavailable>),
    Count(u32),
}
fn real<T, const N: usize>(p: Propagated<T, N>) -> Slot<T, N> {
    Slot::Real(Ok(p))
}
fn field<T, const N: usize>(p: Result<Propagated<T, N>, Unavailable>) -> Slot<T, N> {
    Slot::Real(p)
}
fn count<T, const N: usize>(n: u32) -> Slot<T, N> {
    Slot::Count(n)
}
fn note_of<const N: usize>(kind: i32, text: &str, names: &[&str; N], contains: bool) -> i32 {
    let place = names.iter().position(|n| {
        if contains {
            text.contains(n)
        } else {
            *n == text
        }
    });
    at(kind, place)
}
fn fault_of_uncertain<const N: usize>(e: UncertainError, names: &[&'static str; N]) -> Fault {
    let place = |name: &str| names.iter().position(|n| *n == name);
    match e {
        UncertainError::Plain(Error::InvalidInput { name, reason }) => Fault {
            code: at(super::RM_ARCHGEOM_INVALID_INPUT, place(name)),
            field: name,
            reason,
            needed: 0,
        },
        UncertainError::Plain(other) => super::fault_of(&other, &[]),
        UncertainError::BadStdDev { input } => Fault {
            code: at(RM_ARCH_GEOM_BAD_STD_DEV, place(input)),
            field: input,
            reason: "std_dev is negative, infinite or NaN",
            needed: 0,
        },
        UncertainError::BadCorrelation { reason } => Fault {
            code: at(RM_ARCH_GEOM_BAD_CORRELATION, Some(1)),
            field: "correlation",
            reason,
            needed: 0,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_ARCH_GEOM_UNAVAILABLE,
            field: "",
            reason: u.reason,
            needed: 0,
        },
        _ => Fault {
            code: super::RM_ARCHGEOM_UNKNOWN_ERROR,
            field: "",
            reason: "unknown uncertainty error",
            needed: 0,
        },
    }
}

type Call<T, const N: usize, R> =
    fn([T; N], [T; N], Option<[[T; N]; N]>) -> Result<R, UncertainError>;
type Pointers<T> = (
    *const RmMeasured<T>,
    *const T,
    *mut RmMeasuredOut<T>,
    *mut T,
);

/// Reads the inputs, propagates, and writes every output once after complete success.
unsafe fn run<T: Float, const N: usize, const K: usize, R>(
    pointers: Pointers<T>,
    names: [&'static str; N],
    call: Call<T, N, R>,
    extract: fn(R) -> [Slot<T, N>; K],
) -> Result<(), Fault> {
    let (inputs, correlation, out, gradient) = pointers;
    for (p, null) in [(0, inputs.is_null()), (2, out.is_null())] {
        if null {
            return Err(Fault {
                code: at(RM_ARCHGEOM_NULL_POINTER, Some(p)),
                field: if p == 0 { "inputs" } else { "out" },
                reason: "the pointer is null",
                needed: 0,
            });
        }
    }
    guard(|| {
        // SAFETY: the caller guarantees N readable inputs.
        let list: [RmMeasured<T>; N] =
            core::array::from_fn(|i| unsafe { inputs.wrapping_add(i).read() });
        let corr = (!correlation.is_null()).then(|| {
            core::array::from_fn(|i| {
                // SAFETY: the caller guarantees N * N readable numbers, row-major.
                core::array::from_fn(|j| unsafe { correlation.wrapping_add(i * N + j).read() })
            })
        });
        // SAFETY: the caller guarantees the output and gradient storage.
        unsafe { emit(list, corr, &names, call, extract, out, gradient) }
    })
}

/// Propagates, then writes every output (and the gradient when not null) once after success.
unsafe fn emit<T: Float, const N: usize, const K: usize, R>(
    list: [RmMeasured<T>; N],
    corr: Option<[[T; N]; N]>,
    names: &[&'static str; N],
    call: Call<T, N, R>,
    extract: fn(R) -> [Slot<T, N>; K],
    out: *mut RmMeasuredOut<T>,
    gradient: *mut T,
) -> Result<(), Fault> {
    {
        let result = call(list.map(|m| m.value), list.map(|m| m.std_dev), corr)
            .map_err(|e| fault_of_uncertain(e, names))?;
        let nan = T::NAN;
        let rows = extract(result).map(|slot| match slot {
            Slot::Real(Ok(p)) => (
                RmMeasuredOut {
                    value: p.output.value,
                    std_dev: p.output.std_dev,
                    note: p.output.warning.map_or(0, |w| {
                        note_of(RM_ARCH_GEOM_NOTE_NEAR_LIMIT, w.input, names, false)
                    }),
                },
                p.gradient,
            ),
            Slot::Real(Err(u)) => (
                RmMeasuredOut {
                    value: nan,
                    std_dev: nan,
                    note: note_of(RM_ARCH_GEOM_NOTE_UNAVAILABLE, u.reason, names, true),
                },
                [nan; N],
            ),
            Slot::Count(n) => (
                RmMeasuredOut {
                    value: T::from_u32(n),
                    std_dev: T::ZERO,
                    note: 0,
                },
                [T::ZERO; N],
            ),
        });
        for (i, (o, g)) in rows.iter().enumerate() {
            // SAFETY: the caller guarantees K writable outputs.
            unsafe { out.wrapping_add(i).write(*o) };
            if !gradient.is_null() {
                for (j, v) in g.iter().enumerate() {
                    // SAFETY: the caller guarantees K * N writable gradients when not null.
                    unsafe { gradient.wrapping_add(i * N + j).write(*v) };
                }
            }
        }
        Ok(())
    }
}

macro_rules! propagate {
    ($doc:literal, $name:ident, $name_f32:ident, $n:literal, $k:literal, [$($in:literal),*], [$($o:literal),*], $core:path, $ex:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `inputs` holds the inputs in order. `correlation` is null (identity) or the inputs
        /// squared numbers, row-major. `out` holds one entry for each output. `gradient` is
        /// null or holds outputs times inputs numbers, row-major. All must be aligned, valid
        /// and not overlapping. `detail` is null or writable. Nothing is written on failure.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(inputs: *const RmMeasured<f64>, correlation: *const f64, out: *mut RmMeasuredOut<f64>, gradient: *mut f64, detail: *mut RmArchgeomErrorDetail) -> i32 {
            // SAFETY: the caller upholds the contract above.
            finish(unsafe { run::<f64, $n, $k, _>((inputs, correlation, out, gradient), [$($in),*], $core, $ex) }, detail)
        }
        #[doc = $doc]
        ///
        /// # Safety
        /// As the double form, with `f32` numbers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name_f32(inputs: *const RmMeasured<f32>, correlation: *const f32, out: *mut RmMeasuredOut<f32>, gradient: *mut f32, detail: *mut RmArchgeomErrorDetail) -> i32 {
            // SAFETY: the caller upholds the contract above.
            finish(unsafe { run::<f32, $n, $k, _>((inputs, correlation, out, gradient), [$($in),*], $core, $ex) }, detail)
        }
    };
}

propagate! {"Pitch angle with uncertainty.", rm_arch_geom_pitch_angle_propagate, rm_arch_geom_pitch_angle_propagate_f32, 2, 1, ["rise", "run"], ["angle"], pitch::pitch_angle_propagate, |p| [real(p)]}
propagate! {"Pitch from angle with uncertainty.", rm_arch_geom_pitch_from_angle_propagate, rm_arch_geom_pitch_from_angle_propagate_f32, 1, 1, ["angle"], ["pitch"], pitch::pitch_from_angle_propagate, |p| [real(p)]}
propagate! {"Slope factor with uncertainty.", rm_arch_geom_slope_factor_propagate, rm_arch_geom_slope_factor_propagate_f32, 1, 1, ["pitch"], ["slope_factor"], pitch::slope_factor_propagate, |p| [real(p)]}
propagate! {"Rafter length with uncertainty.", rm_arch_geom_rafter_length_propagate, rm_arch_geom_rafter_length_propagate_f32, 2, 1, ["run", "pitch"], ["length"], pitch::rafter_length_propagate, |p| [real(p)]}
propagate! {"Hip or valley with uncertainty.", rm_arch_geom_hip_valley_propagate, rm_arch_geom_hip_valley_propagate_f32, 3, 5, ["rise", "pitch_a", "pitch_b"], ["plan_length", "length", "pitch", "plan_angle", "dihedral"], roof::hip_valley_propagate, |r| [field(r.plan_length), field(r.length), field(r.pitch), field(r.plan_angle), field(r.dihedral)]}
propagate! {"Hip or valley at a corner with uncertainty.", rm_arch_geom_hip_valley_at_corner_propagate, rm_arch_geom_hip_valley_at_corner_propagate_f32, 4, 5, ["rise", "pitch_a", "pitch_b", "corner"], ["plan_length", "length", "pitch", "plan_angle", "dihedral"], roof::hip_valley_at_corner_propagate, |r| [field(r.plan_length), field(r.length), field(r.pitch), field(r.plan_angle), field(r.dihedral)]}
propagate! {"Roof area with uncertainty.", rm_arch_geom_roof_surface_area_propagate, rm_arch_geom_roof_surface_area_propagate_f32, 2, 1, ["plan_area", "pitch"], ["area"], roof::roof_surface_area_propagate, |p| [real(p)]}
propagate! {"Gable area with uncertainty.", rm_arch_geom_gable_end_area_propagate, rm_arch_geom_gable_end_area_propagate_f32, 2, 1, ["span", "pitch"], ["area"], roof::gable_end_area_propagate, |p| [real(p)]}
propagate! {"Prismoidal volume with uncertainty.", rm_arch_geom_prismoidal_volume_propagate, rm_arch_geom_prismoidal_volume_propagate_f32, 4, 1, ["a1", "am", "a2", "length"], ["volume"], volume::prismoidal_volume_propagate, |p| [real(p)]}
propagate! {"Average end area volume with uncertainty.", rm_arch_geom_average_end_area_volume_propagate, rm_arch_geom_average_end_area_volume_propagate_f32, 3, 1, ["a1", "a2", "length"], ["volume"], volume::average_end_area_volume_propagate, |p| [real(p)]}
propagate! {"Frustum volume with uncertainty.", rm_arch_geom_frustum_volume_propagate, rm_arch_geom_frustum_volume_propagate_f32, 3, 1, ["a1", "a2", "height"], ["volume"], volume::frustum_volume_propagate, |p| [real(p)]}
propagate! {"Cone frustum volume with uncertainty.", rm_arch_geom_cone_frustum_volume_propagate, rm_arch_geom_cone_frustum_volume_propagate_f32, 3, 1, ["r1", "r2", "height"], ["volume"], volume::cone_frustum_volume_propagate, |p| [real(p)]}
propagate! {"Truncated prism volume with uncertainty.", rm_arch_geom_truncated_prism_volume_propagate, rm_arch_geom_truncated_prism_volume_propagate_f32, 9, 1, ["x1", "y1", "x2", "y2", "x3", "y3", "h1", "h2", "h3"], ["volume"], volume::truncated_prism_volume_propagate, |p| [real(p)]}
propagate! {"Spherical cap volume with uncertainty.", rm_arch_geom_spherical_cap_volume_propagate, rm_arch_geom_spherical_cap_volume_propagate_f32, 2, 1, ["radius", "height"], ["volume"], volume::spherical_cap_volume_propagate, |p| [real(p)]}
propagate! {"Arc from chord and rise with uncertainty.", rm_arch_geom_arc_from_chord_rise_propagate, rm_arch_geom_arc_from_chord_rise_propagate_f32, 2, 6, ["chord", "rise"], ["radius", "angle", "chord", "rise", "arc_length", "area"], arc::arc_from_chord_rise_propagate, |r| [field(r.radius), field(r.angle), field(r.chord), field(r.rise), field(r.arc_length), field(r.area)]}
propagate! {"Arc from radius and angle with uncertainty.", rm_arch_geom_arc_from_radius_angle_propagate, rm_arch_geom_arc_from_radius_angle_propagate_f32, 2, 6, ["radius", "angle"], ["radius", "angle", "chord", "rise", "arc_length", "area"], arc::arc_from_radius_angle_propagate, |r| [field(r.radius), field(r.angle), field(r.chord), field(r.rise), field(r.arc_length), field(r.area)]}
propagate! {"Stair layout with uncertainty; risers and treads are exact counts.", rm_arch_geom_stair_layout_propagate, rm_arch_geom_stair_layout_propagate_f32, 3, 7, ["total_rise", "max_riser", "tread"], ["risers", "riser", "treads", "total_run", "angle", "nosing_line", "step_sum"], stair::stair_layout_propagate, |r| [count(r.risers), field(r.riser), count(r.treads), field(r.total_run), field(r.angle), field(r.nosing_line), field(r.step_sum)]}
propagate! {"Spiral stair layout with uncertainty; risers and treads are exact counts.", rm_arch_geom_spiral_stair_layout_propagate, rm_arch_geom_spiral_stair_layout_propagate_f32, 4, 7, ["total_rise", "max_riser", "turn", "walkline_radius"], ["risers", "riser", "treads", "tread_angle", "walkline_tread", "walkline_angle", "rise_per_turn"], stair::spiral_stair_layout_propagate, |r| [count(r.risers), field(r.riser), count(r.treads), field(r.tread_angle), field(r.walkline_tread), field(r.walkline_angle), field(r.rise_per_turn)]}
propagate! {"Ramp layout with uncertainty; runs is an exact count.", rm_arch_geom_ramp_layout_propagate, rm_arch_geom_ramp_layout_propagate_f32, 4, 6, ["total_rise", "max_slope", "max_run_rise", "landing"], ["runs", "run_rise", "run_length", "slope_length", "total_length", "angle"], ramp::ramp_layout_propagate, |r| [count(r.runs), field(r.run_rise), field(r.run_length), field(r.slope_length), field(r.total_length), field(r.angle)]}
propagate! {"Curved ramp slopes with uncertainty.", rm_arch_geom_curved_ramp_slopes_propagate, rm_arch_geom_curved_ramp_slopes_propagate_f32, 4, 4, ["rise", "turn", "centre_radius", "width"], ["inner", "centre", "outer", "centre_length"], ramp::curved_ramp_slopes_propagate, |r| [field(r.inner), field(r.centre), field(r.outer), field(r.centre_length)]}
propagate! {"Resultant slope with uncertainty.", rm_arch_geom_resultant_slope_propagate, rm_arch_geom_resultant_slope_propagate_f32, 2, 1, ["running", "cross"], ["slope"], ramp::resultant_slope_propagate, |p| [real(p)]}
propagate! {"Shadow angles with uncertainty; facing is an exact 0 or 1.", rm_arch_geom_shadow_angles_propagate, rm_arch_geom_shadow_angles_propagate_f32, 3, 3, ["altitude", "azimuth", "wall_azimuth"], ["horizontal", "vertical", "facing"], shade::shadow_angles_propagate, |r| [field(r.horizontal), field(r.vertical), count(u32::from(r.facing))]}
propagate! {"Overhang shade fraction with uncertainty.", rm_arch_geom_overhang_shade_propagate, rm_arch_geom_overhang_shade_propagate_f32, 4, 1, ["projection", "gap", "height", "vertical_angle"], ["fraction"], shade::overhang_shade_propagate, |p| [real(p)]}
propagate! {"Overhang projection with uncertainty.", rm_arch_geom_overhang_projection_propagate, rm_arch_geom_overhang_projection_propagate_f32, 4, 1, ["gap", "height", "vertical_angle", "fraction"], ["projection"], shade::overhang_projection_propagate, |p| [real(p)]}
propagate! {"Fin shade fraction with uncertainty.", rm_arch_geom_fin_shade_propagate, rm_arch_geom_fin_shade_propagate_f32, 4, 1, ["projection", "gap", "width", "horizontal_angle"], ["fraction"], shade::fin_shade_propagate, |p| [real(p)]}
propagate! {"Finite overhang shade with uncertainty; the plate fields come first.", rm_arch_geom_finite_overhang_shade_propagate, rm_arch_geom_finite_overhang_shade_propagate_f32, 8, 1, ["projection", "gap", "left", "right", "width", "height", "vertical_angle", "horizontal_angle"], ["fraction"], shade::finite_overhang_shade_propagate, |p| [real(p)]}
propagate! {"Overhang and fins shade with uncertainty; the plate fields come first.", rm_arch_geom_overhang_fins_shade_propagate, rm_arch_geom_overhang_fins_shade_propagate_f32, 9, 1, ["projection", "gap", "left", "right", "fin_projection", "width", "height", "vertical_angle", "horizontal_angle"], ["fraction"], shade_window::overhang_fins_shade_propagate, |p| [real(p)]}
propagate! {"Rafter cuts with uncertainty.", rm_arch_geom_rafter_cuts_propagate, rm_arch_geom_rafter_cuts_propagate_f32, 2, 4, ["pitch_a", "pitch_b"], ["backing_a", "backing_b", "side_cut_a", "side_cut_b"], rafter_cuts::rafter_cuts_propagate, |r| [field(r.backing_a), field(r.backing_b), field(r.side_cut_a), field(r.side_cut_b)]}
propagate! {"Winder tread with uncertainty.", rm_arch_geom_winder_tread_propagate, rm_arch_geom_winder_tread_propagate_f32, 4, 4, ["angle", "inner_distance", "stair_width", "walkline_distance"], ["narrow_width", "walkline_width", "wide_width", "area"], stair_winder::winder_tread_propagate, |r| [field(r.narrow_width), field(r.walkline_width), field(r.wide_width), field(r.area)]}
propagate! {"Flight clear height with uncertainty.", rm_arch_geom_flight_clear_height_propagate, rm_arch_geom_flight_clear_height_propagate_f32, 4, 2, ["total_rise", "total_run", "opening_start", "opening_height"], ["vertical", "normal"], stair_headroom::flight_clear_height_propagate, |r| [field(r.vertical), field(r.normal)]}
propagate! {"Winder clear height with uncertainty.", rm_arch_geom_winder_clear_height_propagate, rm_arch_geom_winder_clear_height_propagate_f32, 4, 1, ["turn", "winder_rise", "opening_angle", "opening_height"], ["clear_height"], stair_headroom::winder_clear_height_propagate, |p| [real(p)]}
propagate! {"Headroom opening start with uncertainty.", rm_arch_geom_headroom_opening_start_propagate, rm_arch_geom_headroom_opening_start_propagate_f32, 4, 1, ["total_rise", "total_run", "opening_height", "min_clear"], ["opening_start"], stair_headroom::headroom_opening_start_propagate, |p| [real(p)]}
propagate! {"Stair landings with uncertainty; risers and flights are exact counts.", rm_arch_geom_stair_landings_propagate, rm_arch_geom_stair_landings_propagate_f32, 5, 5, ["total_rise", "max_riser", "max_flight_rise", "tread_depth", "landing_depth"], ["risers", "flights", "riser", "landing_height", "total_run"], stair_headroom::stair_landings_propagate, |r| [count(r.risers), count(r.flights), field(r.riser), field(r.landing_height), field(r.total_run)]}

/// A finite overhang with measured fields, as the plain `finite_overhang` struct.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOverhang<T> {
    /// Projection from the wall.
    pub projection: RmMeasured<T>,
    /// Gap between the window top and the plate.
    pub gap: RmMeasured<T>,
    /// Extension past the left edge.
    pub left: RmMeasured<T>,
    /// Extension past the right edge.
    pub right: RmMeasured<T>,
}

fn null_fault(field: &'static str, place: usize) -> Fault {
    Fault {
        code: at(RM_ARCHGEOM_NULL_POINTER, Some(place)),
        field,
        reason: "the pointer is null",
        needed: 0,
    }
}

/// Measured call: inputs by value, outputs in `out` (one entry for each field of the result),
/// nothing written on failure. A null pointer reports its zero-based place in the call.
unsafe fn run_u<T: Float, const N: usize, const K: usize, R>(
    list: [RmMeasured<T>; N],
    names: [&'static str; N],
    out: *mut RmMeasuredOut<T>,
    place: usize,
    call: Call<T, N, R>,
    extract: fn(R) -> [Slot<T, N>; K],
) -> Result<(), Fault> {
    if out.is_null() {
        return Err(null_fault("out", place));
    }
    // SAFETY: the caller guarantees K writable outputs; no gradient is written.
    guard(|| unsafe {
        emit(
            list,
            None,
            &names,
            call,
            extract,
            out,
            core::ptr::null_mut(),
        )
    })
}

macro_rules! measured {
    ($doc:literal, $name:ident, $name_f32:ident, $k:literal, [$($p:ident),*], $core:path, $ex:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` holds one entry for each field of the result, in the order of the result
        /// struct. `detail` is null or writable. Nothing is written on failure.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($p: RmMeasured<f64>,)* out: *mut RmMeasuredOut<f64>, detail: *mut RmArchgeomErrorDetail) -> i32 {
            let place = [$(stringify!($p)),*].len();
            // SAFETY: the caller upholds the contract above.
            finish(unsafe { run_u::<f64, { [$(stringify!($p)),*].len() }, $k, _>([$($p),*], [$(stringify!($p)),*], out, place, $core, $ex) }, detail)
        }
        #[doc = $doc]
        ///
        /// # Safety
        /// As the double form, with `f32` numbers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name_f32($($p: RmMeasured<f32>,)* out: *mut RmMeasuredOut<f32>, detail: *mut RmArchgeomErrorDetail) -> i32 {
            let place = [$(stringify!($p)),*].len();
            // SAFETY: the caller upholds the contract above.
            finish(unsafe { run_u::<f32, { [$(stringify!($p)),*].len() }, $k, _>([$($p),*], [$(stringify!($p)),*], out, place, $core, $ex) }, detail)
        }
    };
}

macro_rules! measured_overhang {
    ($doc:literal, $name:ident, $name_f32:ident, $k:literal, [$($p:ident),*], $core:path, $ex:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `overhang` and `out` are aligned and valid; `out` holds one entry for each field
        /// of the result. `detail` is null or writable. Nothing is written on failure.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(overhang: *const RmMeasuredOverhang<f64>, $($p: RmMeasured<f64>,)* out: *mut RmMeasuredOut<f64>, detail: *mut RmArchgeomErrorDetail) -> i32 {
            if overhang.is_null() {
                return finish(Err(null_fault("overhang", 0)), detail);
            }
            // SAFETY: the caller guarantees a valid overhang.
            let o = unsafe { overhang.read() };
            let place = 1 + [$(stringify!($p)),*].len();
            // SAFETY: the caller upholds the contract above.
            finish(unsafe { run_u::<f64, { ["projection", "gap", "left", "right", $(stringify!($p)),*].len() }, $k, _>([o.projection, o.gap, o.left, o.right, $($p),*], ["projection", "gap", "left", "right", $(stringify!($p)),*], out, place, $core, $ex) }, detail)
        }
        #[doc = $doc]
        ///
        /// # Safety
        /// As the double form, with `f32` numbers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name_f32(overhang: *const RmMeasuredOverhang<f32>, $($p: RmMeasured<f32>,)* out: *mut RmMeasuredOut<f32>, detail: *mut RmArchgeomErrorDetail) -> i32 {
            if overhang.is_null() {
                return finish(Err(null_fault("overhang", 0)), detail);
            }
            // SAFETY: the caller guarantees a valid overhang.
            let o = unsafe { overhang.read() };
            let place = 1 + [$(stringify!($p)),*].len();
            // SAFETY: the caller upholds the contract above.
            finish(unsafe { run_u::<f32, { ["projection", "gap", "left", "right", $(stringify!($p)),*].len() }, $k, _>([o.projection, o.gap, o.left, o.right, $($p),*], ["projection", "gap", "left", "right", $(stringify!($p)),*], out, place, $core, $ex) }, detail)
        }
    };
}

measured! {"Pitch angle with uncertainty.", rm_arch_geom_pitch_angle_u, rm_arch_geom_pitch_angle_f32_u, 1, [rise, run], pitch::pitch_angle_propagate, |p| [real(p)]}
measured! {"Pitch from angle with uncertainty.", rm_arch_geom_pitch_from_angle_u, rm_arch_geom_pitch_from_angle_f32_u, 1, [angle], pitch::pitch_from_angle_propagate, |p| [real(p)]}
measured! {"Slope factor with uncertainty.", rm_arch_geom_slope_factor_u, rm_arch_geom_slope_factor_f32_u, 1, [pitch], pitch::slope_factor_propagate, |p| [real(p)]}
measured! {"Rafter length with uncertainty.", rm_arch_geom_rafter_length_u, rm_arch_geom_rafter_length_f32_u, 1, [run, pitch], pitch::rafter_length_propagate, |p| [real(p)]}
measured! {"Hip or valley with uncertainty.", rm_arch_geom_hip_valley_u, rm_arch_geom_hip_valley_f32_u, 5, [rise, pitch_a, pitch_b], roof::hip_valley_propagate, |r| [field(r.plan_length), field(r.length), field(r.pitch), field(r.plan_angle), field(r.dihedral)]}
measured! {"Hip or valley at a corner with uncertainty.", rm_arch_geom_hip_valley_at_corner_u, rm_arch_geom_hip_valley_at_corner_f32_u, 5, [rise, pitch_a, pitch_b, corner], roof::hip_valley_at_corner_propagate, |r| [field(r.plan_length), field(r.length), field(r.pitch), field(r.plan_angle), field(r.dihedral)]}
measured! {"Roof area with uncertainty.", rm_arch_geom_roof_surface_area_u, rm_arch_geom_roof_surface_area_f32_u, 1, [plan_area, pitch], roof::roof_surface_area_propagate, |p| [real(p)]}
measured! {"Gable area with uncertainty.", rm_arch_geom_gable_end_area_u, rm_arch_geom_gable_end_area_f32_u, 1, [span, pitch], roof::gable_end_area_propagate, |p| [real(p)]}
measured! {"Prismoidal volume with uncertainty.", rm_arch_geom_prismoidal_volume_u, rm_arch_geom_prismoidal_volume_f32_u, 1, [a1, am, a2, length], volume::prismoidal_volume_propagate, |p| [real(p)]}
measured! {"Average end area volume with uncertainty.", rm_arch_geom_average_end_area_volume_u, rm_arch_geom_average_end_area_volume_f32_u, 1, [a1, a2, length], volume::average_end_area_volume_propagate, |p| [real(p)]}
measured! {"Frustum volume with uncertainty.", rm_arch_geom_frustum_volume_u, rm_arch_geom_frustum_volume_f32_u, 1, [a1, a2, height], volume::frustum_volume_propagate, |p| [real(p)]}
measured! {"Cone frustum volume with uncertainty.", rm_arch_geom_cone_frustum_volume_u, rm_arch_geom_cone_frustum_volume_f32_u, 1, [r1, r2, height], volume::cone_frustum_volume_propagate, |p| [real(p)]}
measured! {"Truncated prism volume with uncertainty.", rm_arch_geom_truncated_prism_volume_u, rm_arch_geom_truncated_prism_volume_f32_u, 1, [x1, y1, x2, y2, x3, y3, h1, h2, h3], volume::truncated_prism_volume_propagate, |p| [real(p)]}
measured! {"Spherical cap volume with uncertainty.", rm_arch_geom_spherical_cap_volume_u, rm_arch_geom_spherical_cap_volume_f32_u, 1, [radius, height], volume::spherical_cap_volume_propagate, |p| [real(p)]}
measured! {"Arc from chord and rise with uncertainty.", rm_arch_geom_arc_from_chord_rise_u, rm_arch_geom_arc_from_chord_rise_f32_u, 6, [chord, rise], arc::arc_from_chord_rise_propagate, |r| [field(r.radius), field(r.angle), field(r.chord), field(r.rise), field(r.arc_length), field(r.area)]}
measured! {"Arc from radius and angle with uncertainty.", rm_arch_geom_arc_from_radius_angle_u, rm_arch_geom_arc_from_radius_angle_f32_u, 6, [radius, angle], arc::arc_from_radius_angle_propagate, |r| [field(r.radius), field(r.angle), field(r.chord), field(r.rise), field(r.arc_length), field(r.area)]}
measured! {"Stair layout with uncertainty; risers and treads are exact counts.", rm_arch_geom_stair_layout_u, rm_arch_geom_stair_layout_f32_u, 7, [total_rise, max_riser, tread], stair::stair_layout_propagate, |r| [count(r.risers), field(r.riser), count(r.treads), field(r.total_run), field(r.angle), field(r.nosing_line), field(r.step_sum)]}
measured! {"Spiral stair layout with uncertainty; risers and treads are exact counts.", rm_arch_geom_spiral_stair_layout_u, rm_arch_geom_spiral_stair_layout_f32_u, 7, [total_rise, max_riser, turn, walkline_radius], stair::spiral_stair_layout_propagate, |r| [count(r.risers), field(r.riser), count(r.treads), field(r.tread_angle), field(r.walkline_tread), field(r.walkline_angle), field(r.rise_per_turn)]}
measured! {"Ramp layout with uncertainty; runs is an exact count.", rm_arch_geom_ramp_layout_u, rm_arch_geom_ramp_layout_f32_u, 6, [total_rise, max_slope, max_run_rise, landing], ramp::ramp_layout_propagate, |r| [count(r.runs), field(r.run_rise), field(r.run_length), field(r.slope_length), field(r.total_length), field(r.angle)]}
measured! {"Curved ramp slopes with uncertainty.", rm_arch_geom_curved_ramp_slopes_u, rm_arch_geom_curved_ramp_slopes_f32_u, 4, [rise, turn, centre_radius, width], ramp::curved_ramp_slopes_propagate, |r| [field(r.inner), field(r.centre), field(r.outer), field(r.centre_length)]}
measured! {"Resultant slope with uncertainty.", rm_arch_geom_resultant_slope_u, rm_arch_geom_resultant_slope_f32_u, 1, [running, cross], ramp::resultant_slope_propagate, |p| [real(p)]}
measured! {"Shadow angles with uncertainty; facing is an exact 0 or 1.", rm_arch_geom_shadow_angles_u, rm_arch_geom_shadow_angles_f32_u, 3, [altitude, azimuth, wall_azimuth], shade::shadow_angles_propagate, |r| [field(r.horizontal), field(r.vertical), count(u32::from(r.facing))]}
measured! {"Overhang shade fraction with uncertainty.", rm_arch_geom_overhang_shade_u, rm_arch_geom_overhang_shade_f32_u, 1, [projection, gap, height, vertical_angle], shade::overhang_shade_propagate, |p| [real(p)]}
measured! {"Overhang projection with uncertainty.", rm_arch_geom_overhang_projection_u, rm_arch_geom_overhang_projection_f32_u, 1, [gap, height, vertical_angle, fraction], shade::overhang_projection_propagate, |p| [real(p)]}
measured! {"Fin shade fraction with uncertainty.", rm_arch_geom_fin_shade_u, rm_arch_geom_fin_shade_f32_u, 1, [projection, gap, width, horizontal_angle], shade::fin_shade_propagate, |p| [real(p)]}
measured_overhang! {"Finite overhang shade with uncertainty; the plate fields come first.", rm_arch_geom_finite_overhang_shade_u, rm_arch_geom_finite_overhang_shade_f32_u, 1, [width, height, vertical_angle, horizontal_angle], shade::finite_overhang_shade_propagate, |p| [real(p)]}
measured_overhang! {"Overhang and fins shade with uncertainty; the plate fields come first.", rm_arch_geom_overhang_fins_shade_u, rm_arch_geom_overhang_fins_shade_f32_u, 1, [fin_projection, width, height, vertical_angle, horizontal_angle], shade_window::overhang_fins_shade_propagate, |p| [real(p)]}
measured! {"Rafter cuts with uncertainty.", rm_arch_geom_rafter_cuts_u, rm_arch_geom_rafter_cuts_f32_u, 4, [pitch_a, pitch_b], rafter_cuts::rafter_cuts_propagate, |r| [field(r.backing_a), field(r.backing_b), field(r.side_cut_a), field(r.side_cut_b)]}
measured! {"Winder tread with uncertainty.", rm_arch_geom_winder_tread_u, rm_arch_geom_winder_tread_f32_u, 4, [angle, inner_distance, stair_width, walkline_distance], stair_winder::winder_tread_propagate, |r| [field(r.narrow_width), field(r.walkline_width), field(r.wide_width), field(r.area)]}
measured! {"Flight clear height with uncertainty.", rm_arch_geom_flight_clear_height_u, rm_arch_geom_flight_clear_height_f32_u, 2, [total_rise, total_run, opening_start, opening_height], stair_headroom::flight_clear_height_propagate, |r| [field(r.vertical), field(r.normal)]}
measured! {"Winder clear height with uncertainty.", rm_arch_geom_winder_clear_height_u, rm_arch_geom_winder_clear_height_f32_u, 1, [turn, winder_rise, opening_angle, opening_height], stair_headroom::winder_clear_height_propagate, |p| [real(p)]}
measured! {"Headroom opening start with uncertainty.", rm_arch_geom_headroom_opening_start_u, rm_arch_geom_headroom_opening_start_f32_u, 1, [total_rise, total_run, opening_height, min_clear], stair_headroom::headroom_opening_start_propagate, |p| [real(p)]}
measured! {"Stair landings with uncertainty; risers and flights are exact counts.", rm_arch_geom_stair_landings_u, rm_arch_geom_stair_landings_f32_u, 5, [total_rise, max_riser, max_flight_rise, tread_depth, landing_depth], stair_headroom::stair_landings_propagate, |r| [count(r.risers), count(r.flights), field(r.riser), field(r.landing_height), field(r.total_run)]}

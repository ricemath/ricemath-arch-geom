//! Architectural geometry for `f32` and `f64`: pure geometry, no building-code limits.
//!
//! The shared API ([`Float`], [`Error`]) supports these geometry functions:
//! - Roof pitch: [`pitch_angle`], [`pitch_from_angle`], [`slope_factor`], [`rafter_length`].
//! - Stairs: [`stair_layout`], [`stair_check`], [`StairLayout`], [`StairLimits`], [`StairCheck`].
//! - Ramps: [`ramp_layout`], [`ramp_check`], [`RampLayout`], [`RampCheck`].
//! - Polygons: [`polygon_props`], [`polygon_volume_under_plane`], [`PolygonProps`].
//! - Solids: [`prismoidal_volume`], [`average_end_area_volume`], [`frustum_volume`],
//!   [`cone_frustum_volume`], [`spherical_cap_volume`].
//! - Roof planes: [`hip_valley`], [`roof_surface_area`], [`gable_end_area`], [`HipValley`].
//! - Shading: [`shadow_angles`], [`overhang_shade`], [`overhang_projection`], [`fin_shade`],
//!   [`ShadowAngles`].
//! - Framing: [`rafter_cuts()`], [`hip_roof_framing`], [`RafterCuts`], [`RafterGroup`], [`RafterKind`].
//! - Window shade: [`overhang_fins_shade`], [`window_grid_shade`], [`WindowGrid`].
//! - Circular arcs: [`arc_from_chord_rise`], [`arc_from_radius_angle`], [`ArcSegment`].
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The crate is unit-neutral: the caller gives every length in one unit; areas and volumes
//! come in that unit squared and cubed; angles are in radians. It holds no limit, factor or
//! table of a building code or a design standard (owner decision D13): a check compares with
//! the limits that the caller gives. It allocates nothing and is `no_std` without the default
//! feature `std`. Its two dependencies are `libm`, for the elementary functions, and
//! `ricemath-core`, the shared crate for the measured-value types. All transcendental math
//! goes through `libm`, so results are the same bits on every platform.
//!
//! # Evaluation policy (D45) and item checklist
//!
//! Every function is generic over `T: Float` and evaluates in the caller's type `T`: an `f32`
//! call is computed in `f32` operations (through `libm` for transcendental functions), never
//! computed in `f64` and rounded at the end. Its error bound is therefore stated in units of
//! the epsilon of `T` (`f32::EPSILON` about 1.2e-7, `f64::EPSILON` about 2.2e-16). Only
//! `Float::from_f64` and `Float::to_f64` convert between the types, for constants and for
//! callers that choose to convert.
//!
//! Checklist for every public item: its doc names the unit (the caller's length unit, its
//! square or cube, or radians), the accepted range (the `# Errors` section), a compiled
//! example, and its citation status. The citation status of the whole crate is the same: the
//! methods are plain plane and solid geometry written from the mathematics, with no source
//! text read (`read: none` in `spec/*.yaml`, see `PROVENANCE.md`); no locator is given because
//! none was read.
//!
//! ```
//! use ricemath_arch_geom::{pitch_angle, rafter_length, slope_factor};
//! // A 6 in 12 roof over a run of 4.2: the angle, the slope factor and the rafter length.
//! let a = pitch_angle(6.0_f64, 12.0).unwrap();
//! assert!((a.to_degrees() - 26.565_051_177_077_99).abs() < 1e-12);
//! let f = slope_factor(0.5_f64).unwrap();
//! let l = rafter_length(4.2_f64, 0.5).unwrap();
//! assert!((l - 4.2 * f).abs() < 1e-15);
//! ```
//!
//! ```
//! use ricemath_arch_geom::{pitch_angle, stair_layout, ramp_layout, polygon_props,
//!     frustum_volume, hip_valley, shadow_angles, arc_from_chord_rise};
//! assert!(pitch_angle(1.0_f64, 2.0).is_ok());
//! assert!(stair_layout(3.0_f64, 1.0, 2.0).is_ok());
//! assert!(ramp_layout(3.0_f64, 0.5, 1.0, 2.0).is_ok());
//! assert!(polygon_props(&[[0.0_f64, 0.0], [2.0, 0.0], [0.0, 2.0]]).is_ok());
//! assert!(frustum_volume(1.0_f64, 2.0, 3.0).is_ok());
//! assert!(hip_valley(1.0_f64, 0.5, 0.5).is_ok());
//! assert!(shadow_angles(0.5_f64, 0.0, 0.0).is_ok());
//! assert!(arc_from_chord_rise(2.0_f64, 0.5).is_ok());
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

/// Batch volume takeoffs. Units and range: as scalar functions. Example and citation: see
/// [`batch::frustum_volume_batch`]. Evaluated in the caller's type, `f32` or `f64`.
pub mod batch;

mod error;
mod float;
mod number;
#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
pub mod framing;
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
pub mod pitch;
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
pub mod rafter_cuts;
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
pub mod shade_window;

/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
pub mod arc;
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
pub mod polygon;
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
pub mod ramp;
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
pub mod roof;
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
pub mod shade;
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
pub mod stair;
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
pub mod stair_headroom;
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
pub mod stair_winder;
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
pub mod volume;
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
pub mod whole_task;

pub use batch::{
    BatchError, average_end_area_volume_batch, batch_kernel, cone_frustum_volume_batch,
    frustum_volume_batch, prismoidal_volume_batch, spherical_cap_volume_batch,
};
pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};

pub use arc::{
    ArcSegment, arc_from_chord_rise, arc_from_chord_rise_ratio, arc_from_radius_angle,
    arc_from_radius_angle_ratio,
};
pub use framing::{RafterGroup, RafterKind, hip_roof_framing, hip_roof_framing_ratio};
pub use pitch::{
    pitch_angle, pitch_angle_ratio, pitch_from_angle, pitch_from_angle_ratio, rafter_length,
    rafter_length_ratio, slope_factor, slope_factor_ratio,
};
pub use polygon::{
    PolygonProps, polygon_props, polygon_volume_under_plane, polygon_volume_under_plane_ratio,
};
pub use rafter_cuts::{RafterCuts, rafter_cuts, rafter_cuts_ratio};
pub use ramp::{
    RampCheck, RampLayout, ramp_check, ramp_check_ratio, ramp_layout, ramp_layout_ratio,
};
pub use roof::{
    HipValley, gable_end_area, gable_end_area_ratio, hip_valley, hip_valley_ratio,
    roof_surface_area, roof_surface_area_ratio,
};
pub use shade::{
    ShadowAngles, fin_shade, fin_shade_ratio, overhang_projection, overhang_projection_ratio,
    overhang_shade, overhang_shade_ratio, shadow_angles, shadow_angles_ratio,
};
pub use shade_window::{
    WindowGrid, overhang_fins_shade, overhang_fins_shade_ratio, window_grid_shade,
};
pub use stair::{
    StairCheck, StairLayout, StairLimits, stair_check, stair_check_ratio, stair_layout,
    stair_layout_ratio,
};
pub use volume::{
    average_end_area_volume, average_end_area_volume_ratio, cone_frustum_volume,
    cone_frustum_volume_ratio, frustum_volume, frustum_volume_ratio, prismoidal_volume,
    prismoidal_volume_ratio, spherical_cap_volume, spherical_cap_volume_ratio,
};

/// The crate version, from `Cargo.toml`.
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.starts_with("0."));
    }
}

mod polygon_tools;
/// Polygon triangulation with caller buffers; see its function for units and examples.
pub mod polygon_triangulate;
pub use polygon_tools::PolygonToolsError;
pub use polygon_triangulate::polygon_triangulate;
/// Polygon clipping in caller length units; see the functions for ranges and examples.
pub mod polygon_clip;
pub use polygon_clip::{polygon_clip_convex, polygon_clip_half_plane};
/// Mitred polygon offset in caller length units; see the function for ranges and examples.
pub mod polygon_offset;
pub use polygon_offset::{PolygonOffsetError, polygon_offset};

/// Standard deviations, warnings, and uncertainty propagation.
pub mod uncertain;

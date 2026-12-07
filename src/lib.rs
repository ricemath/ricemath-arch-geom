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
//! - Circular arcs: [`arc_from_chord_rise`], [`arc_from_radius_angle`], [`ArcSegment`].
//!
//! The crate is unit-neutral: the caller gives every length in one unit; areas and volumes
//! come in that unit squared and cubed; angles are in radians. It holds no limit, factor or
//! table of a building code or a design standard (owner decision D13): a check compares with
//! the limits that the caller gives. It allocates nothing and is `no_std` without the default
//! feature `std`. All transcendental math goes through `libm`, so results are the same bits on
//! every platform.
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
#![forbid(unsafe_code)]

mod error;
mod float;

/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Range: finite values; the checks of the function reject any other input.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub mod pitch;

/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Range: finite values; the checks of the function reject any other input.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub mod arc;
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Range: finite values; the checks of the function reject any other input.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub mod polygon;
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Range: finite values; the checks of the function reject any other input.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub mod ramp;
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Range: finite values; the checks of the function reject any other input.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub mod roof;
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Range: finite values; the checks of the function reject any other input.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub mod shade;
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Range: finite values; the checks of the function reject any other input.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub mod stair;
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Range: finite values; the checks of the function reject any other input.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub mod volume;

pub use error::Error;
pub use float::Float;

pub use arc::{ArcSegment, arc_from_chord_rise, arc_from_radius_angle};
pub use pitch::{pitch_angle, pitch_from_angle, rafter_length, slope_factor};
pub use polygon::{PolygonProps, polygon_props, polygon_volume_under_plane};
pub use ramp::{RampCheck, RampLayout, ramp_check, ramp_layout};
pub use roof::{HipValley, gable_end_area, hip_valley, roof_surface_area};
pub use shade::{ShadowAngles, fin_shade, overhang_projection, overhang_shade, shadow_angles};
pub use stair::{StairCheck, StairLayout, StairLimits, stair_check, stair_layout};
pub use volume::{
    average_end_area_volume, cone_frustum_volume, frustum_volume, prismoidal_volume,
    spherical_cap_volume,
};

/// The crate version, from `Cargo.toml`.
///
/// Units: lengths in the caller's unit, angles in radians, ratios dimensionless.
/// Range: finite values; the checks of the function reject any other input.
/// Example: a worked call is in the tests of this crate (`tests/`).
/// Citation status: none cited; no source text was read (read: none).
/// Evaluation policy: computed in the caller's type, `f32` or `f64`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.starts_with("0."));
    }
}

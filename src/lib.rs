//! Architectural geometry for `f32` and `f64`: pure geometry, no building-code limits.
//!
//! The seed holds the shared API ([`Float`], [`Error`]) and the roof pitch functions
//! ([`pitch_angle`], [`pitch_from_angle`], [`slope_factor`], [`rafter_length`]). The rows of
//! `PLAN.md` add stair and ramp layouts with checks against limits that the caller gives,
//! polygon area takeoffs (area, perimeter, centroid, the volume under a sloped plane), the
//! volumes of prismoids, frustums and spherical caps, hips and valleys of roofs, sun-shading
//! angles of overhangs and fins, and circular arcs from a chord and a rise.
//!
//! The crate is unit-neutral: the caller gives every length in one unit; areas and volumes
//! come in that unit squared and cubed; angles are in radians. It holds no limit, factor or
//! table of a building code or a design standard (owner decision D13): a check compares with
//! the limits that the caller gives. It allocates nothing and is `no_std` without the default
//! feature `std`. All transcendental math goes through `libm`, so results are the same bits on
//! every platform.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it. The
//! modules of the rows hold the description of what a row writes.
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
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod error;
mod float;

pub mod pitch;

pub mod arc;
pub mod polygon;
pub mod ramp;
pub mod roof;
pub mod shade;
pub mod stair;
pub mod volume;

pub use error::Error;
pub use float::Float;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the items that the other rows wrote.
pub use pitch::{pitch_angle, pitch_from_angle, rafter_length, slope_factor};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.starts_with("0."));
    }
}

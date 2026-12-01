//! Sun-shading geometry: the horizontal and vertical shadow angles of the sun on a wall, and
//! the shaded part of a window under a horizontal overhang or beside a vertical fin.
//!
//! Status: planned. Row `SUN-SHADING` writes this module and its test file `tests/shade.rs`,
//! and sets `status: implemented` in `spec/shade.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature, each field and each field order exactly; the spec file
//! holds the formulas, the input rules, the citations and the routes). The struct has
//! `#[derive(Clone, Copy, Debug, PartialEq)]` and a doc line on each field:
//!
//! ```text
//! pub struct ShadowAngles<T> { pub horizontal: T, pub vertical: T, pub facing: bool }
//! pub fn shadow_angles<T: Float>(altitude: T, azimuth: T, wall_azimuth: T) -> Result<ShadowAngles<T>, Error>
//! pub fn overhang_shade<T: Float>(projection: T, gap: T, height: T, vertical_angle: T) -> Result<T, Error>
//! pub fn overhang_projection<T: Float>(gap: T, height: T, vertical_angle: T, fraction: T) -> Result<T, Error>
//! pub fn fin_shade<T: Float>(projection: T, gap: T, width: T, horizontal_angle: T) -> Result<T, Error>
//! ```
//!
//! The caller gives the sun position (altitude above the horizon and azimuth, for example from
//! a solar position library) and the azimuth of the outward normal of the wall, both azimuths
//! in one convention (for example clockwise from north); all angles are in radians.
//! `horizontal` is the azimuth difference reduced to `(-pi, pi]`; `vertical` (the profile
//! angle) is the angle of the sun ray projected on the vertical plane normal to the wall;
//! `facing` is true when the sun is above the horizon and in front of the wall. A horizontal
//! overhang (infinitely long) projects `projection` from the wall, its edge `gap` above the top
//! of a window of height `height`: the shaded fraction of the window height is
//! `clamp((projection tan(vertical) - gap) / height, 0, 1)`. `overhang_projection` gives the
//! projection that shades the fraction `fraction`. A vertical fin (infinitely tall) on the sun
//! side of a window of width `width`, `gap` from its edge: the shaded fraction of the width is
//! `clamp((projection |tan(horizontal)| - gap) / width, 0, 1)`. Method (the fixtures were
//! measured with this operation order):
//!
//! ```text
//! shadow_angles: d = azimuth - wall_azimuth
//!     two times: if d > PI { d = d - TAU };  two times: if d <= -PI { d = d + TAU }
//!     cd = d.cos();  vertical = altitude.sin().atan2(altitude.cos() * cd)
//!     horizontal = d;  facing = altitude > 0 && cd > 0
//! overhang_shade: v = (projection * vertical_angle.tan() - gap) / height
//!     v = if v > 0 { v } else { 0 };  v = if v < 1 { v } else { 1 }
//! overhang_projection: (gap + fraction * height) / vertical_angle.tan()
//! fin_shade: v = (projection * horizontal_angle.tan().abs() - gap) / width;  the same clamp
//! NotFinite when a result is not finite.
//! ```
//!
//! Inputs, in the order of the arguments: `altitude` finite in `[-FRAC_PI_2, FRAC_PI_2]`;
//! `azimuth`, `wall_azimuth` finite in `[-TAU, TAU]`; `projection`, `height`, `width` finite
//! and greater than 0; `gap` finite and >= 0; `vertical_angle` finite in `[0, FRAC_PI_2)` for
//! `overhang_shade` and in `(0, FRAC_PI_2)` for `overhang_projection`; `fraction` finite in
//! `[0, 1]`; `horizontal_angle` finite with `|horizontal_angle| < FRAC_PI_2`. `InvalidInput`
//! with the argument name.
//!
//! Fixture rows: `shadow_angles` (`args` = `altitude,azimuth,wall_azimuth`; `index` 0
//! `horizontal`, 1 `vertical`, 2 `facing` as 1 or 0), `overhang_shade`, `overhang_projection`,
//! `fin_shade` (`args` in the order of the signature, `index` 0).
//!
//! Use the crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative, finite}`. No slice indexing in `src/` (the lint `indexing_slicing` is an
//! error).

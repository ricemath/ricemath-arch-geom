//! Volumes of prismoids, of earthwork by the average end area, of pyramid and cone frustums,
//! and of spherical caps.
//!
//! Each function checks its inputs in the order of its arguments, then evaluates one product.
//! The operation order is the one the fixture rows were measured with:
//!
//! - `prismoidal_volume`: `(a1 + 4 * am + a2) * (length / 6)`
//! - `average_end_area_volume`: `(a1 + a2) * (1/2) * length`
//! - `frustum_volume`: `(a1 + a2 + sqrt(a1) * sqrt(a2)) * (height / 3)`
//! - `cone_frustum_volume`: `(r1 * r1 + r1 * r2 + r2 * r2) * (height / 3) * pi`
//! - `spherical_cap_volume`: `pi * (height * height) * (radius - height / 3)`
//!
//! Areas and radii are finite and not negative. Lengths and the heights of the solids are
//! finite and greater than 0. The sphere radius is finite and greater than 0. The cap height
//! is finite and lies in `[0, 2 radius]` (equal to the radius is a hemisphere; twice the
//! radius is the sphere). A volume that is not finite in the type is [`crate::Error::NotFinite`].

use crate::error::{Error, check_finite, check_nonnegative, check_positive, finite, invalid};
use crate::float::Float;

/// The prismoidal volume `length * (a1 + 4 * am + a2) / 6`.
///
/// `a1` and `a2` are the areas of the two ends and `am` is the area at mid-length. The value
/// is exact when the cross-section area is a polynomial of degree at most 3 along `length`.
/// The areas are finite and >= 0. `length` is finite and > 0.
/// Operation order: `(a1 + 4 * am + a2) * (length / 6)`.
///
/// # Usage
///
/// Use this when both end areas and the mid-length area are known; use
/// [`average_end_area_volume`] when only the ends are available.
/// `a1`, `am` and `a2` must be finite, nonnegative areas in one squared length unit;
/// `length` must be finite and positive in that length unit. The result is in cubic units.
/// Use the actual middle section, not the average of the ends; keep area units consistent.
/// Prefer `f64` for large inputs: intermediate arithmetic can overflow in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"a1"`, `"am"` or `"a2"` for a nonfinite or negative
/// area, or `"length"` for a nonfinite or nonpositive length. [`Error::NotFinite`]
/// means intermediate or final arithmetic produced a nonfinite volume.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::prismoidal_volume;
/// // A prism of area 4 and length 3: volume 12.
/// let v = prismoidal_volume(4.0_f64, 4.0, 4.0, 3.0).unwrap();
/// assert_eq!(v, 12.0);
/// ```
///
/// # How it fits
///
/// Use [`average_end_area_volume`] when you have no middle
/// area. [`frustum_volume`] and
/// [`cone_frustum_volume`] cover solids with similar parallel ends.
/// For the method, see [prismoid](https://en.wikipedia.org/wiki/Prismoid).
///
/// # See also
///
/// [`average_end_area_volume`] uses only the two end areas.
/// [`frustum_volume`] uses similar, parallel end sections without a middle area.
/// Citation: none cited.
/// # References
///
/// Method: `docs/methods/volume.md#prismoidal_volume`.
///
/// - No source text was read; the method is derived here.
pub fn prismoidal_volume<T: Float>(a1: T, am: T, a2: T, length: T) -> Result<T, Error> {
    check_nonnegative("a1", a1)?;
    check_nonnegative("am", am)?;
    check_nonnegative("a2", a2)?;
    check_positive("length", length)?;
    finite((a1 + T::from_u32(4) * am + a2) * (length / T::from_u32(6)))
}

/// The average-end-area volume `length * (a1 + a2) / 2`.
///
/// `a1` and `a2` are the areas of the two ends. The value is exact when the cross-section
/// area changes linearly along `length` (the earthwork rule). The areas are finite and >= 0.
/// `length` is finite and > 0. Operation order: `(a1 + a2) * (1/2) * length`.
///
/// # Usage
///
/// Use this for linearly varying section area, or an estimate from just two ends;
/// use [`prismoidal_volume`] when a middle section is available.
/// `a1` and `a2` must be finite, nonnegative areas in one squared length unit;
/// `length` must be finite and positive in that length unit. The result is in cubic units.
/// Do not assume exactness for nonlinear area changes or mix area and length units.
/// Prefer `f64` for large inputs: intermediate arithmetic can overflow in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"a1"` or `"a2"` for a nonfinite or negative area,
/// or `"length"` for a nonfinite or nonpositive length. [`Error::NotFinite`] means
/// intermediate or final arithmetic produced a nonfinite volume.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::average_end_area_volume;
/// // Ends 10 and 16 over a length of 20: volume 260.
/// let v = average_end_area_volume(10.0_f64, 16.0, 20.0).unwrap();
/// assert_eq!(v, 260.0);
/// ```
///
/// # How it fits
///
/// [`prismoidal_volume`] is more accurate when you also know the
/// middle area. [`frustum_volume`] is exact for similar ends. For the
/// method, see [arithmetic mean](https://en.wikipedia.org/wiki/Arithmetic_mean).
///
/// # See also
///
/// [`prismoidal_volume`] also uses the middle area for nonlinear section variation.
/// [`frustum_volume`] gives the volume for similar, parallel end sections.
/// Citation: none cited.
/// # References
///
/// Method: `docs/methods/volume.md#average_end_area_volume`.
///
/// - No source text was read; the method is derived here.
pub fn average_end_area_volume<T: Float>(a1: T, a2: T, length: T) -> Result<T, Error> {
    check_nonnegative("a1", a1)?;
    check_nonnegative("a2", a2)?;
    check_positive("length", length)?;
    finite((a1 + a2) * T::HALF * length)
}

/// The volume `height * (a1 + a2 + sqrt(a1 * a2)) / 3` of a frustum with parallel areas `a1`
/// and `a2`.
///
/// The sections are similar. `a2 = 0` is a pyramid. The areas are finite and >= 0. `height`
/// is finite and > 0. The square roots are taken separately, so a large `a1 * a2` does not
/// overflow before the root. Operation order: `(a1 + a2 + sqrt(a1) * sqrt(a2)) * (height / 3)`.
///
/// # Usage
///
/// Use this for similar, parallel end sections; use [`cone_frustum_volume`] when
/// circular ends are given by radii. `a1` and `a2` must be finite, nonnegative areas
/// in one squared length unit; `height` must be finite and positive in that length unit.
/// The result is in cubic units. A zero end area gives a pyramid; height is the
/// perpendicular separation, not the slant length. Keep area and length units consistent.
/// Prefer `f64` for large inputs: intermediate arithmetic can overflow in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"a1"` or `"a2"` for a nonfinite or negative area,
/// or `"height"` for a nonfinite or nonpositive height. [`Error::NotFinite`] means
/// intermediate or final arithmetic produced a nonfinite volume.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::frustum_volume;
/// // Areas 16 and 4, height 3: volume 28.
/// let v = frustum_volume(16.0_f64, 4.0, 3.0).unwrap();
/// assert_eq!(v, 28.0);
/// ```
///
/// # How it fits
///
/// For round ends use [`cone_frustum_volume`], which takes radii.
/// Use [`prismoidal_volume`] when the ends differ in shape.
/// [`average_end_area_volume`] gives a quick estimate. For the
/// method, see [frustum](https://en.wikipedia.org/wiki/Frustum).
///
/// # See also
///
/// [`cone_frustum_volume`] accepts circular end radii instead of areas.
/// [`prismoidal_volume`] accepts a measured middle area.
/// Citation: none cited.
/// # References
///
/// Method: `docs/methods/volume.md#frustum_volume`.
///
/// - No source text was read; the method is derived here.
pub fn frustum_volume<T: Float>(a1: T, a2: T, height: T) -> Result<T, Error> {
    check_nonnegative("a1", a1)?;
    check_nonnegative("a2", a2)?;
    check_positive("height", height)?;
    finite((a1 + a2 + a1.sqrt() * a2.sqrt()) * (height / T::from_u32(3)))
}

/// The volume `pi * height * (r1 * r1 + r1 * r2 + r2 * r2) / 3` of a cone frustum.
///
/// `r1` and `r2` are the radii of the two circular ends. `r2 = 0` is a cone. The radii are
/// finite and >= 0. `height` is finite and > 0.
/// Operation order: `(r1 * r1 + r1 * r2 + r2 * r2) * (height / 3) * pi`.
///
/// # Usage
///
/// Use this for circular ends given by radii; use [`frustum_volume`] for end areas.
/// `r1` and `r2` must be finite, nonnegative radii; `height` must be finite and positive.
/// All three are lengths in one unit; the result is in that unit cubed.
/// A zero end radius gives a cone. Supply radii, not diameters, and perpendicular height,
/// not slant length. Prefer `f64` for large inputs: squaring radii can overflow in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"r1"` or `"r2"` for a nonfinite or negative radius,
/// or `"height"` for a nonfinite or nonpositive height. [`Error::NotFinite`] means
/// intermediate or final arithmetic produced a nonfinite volume.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::cone_frustum_volume;
/// // A cone of radius 2 and height 6: volume 8 * pi.
/// let v = cone_frustum_volume(2.0_f64, 0.0, 6.0).unwrap();
/// let expected = 8.0 * core::f64::consts::PI;
/// assert!((v - expected).abs() <= 4.0 * f64::EPSILON * expected);
/// ```
///
/// # How it fits
///
/// For ends that are not circles use [`frustum_volume`], which takes
/// areas. [`prismoidal_volume`] also uses a middle area. For the
/// method, see [cone](https://en.wikipedia.org/wiki/Cone).
///
/// # See also
///
/// [`frustum_volume`] accepts end areas for similar sections.
/// [`spherical_cap_volume`] handles a curved spherical surface.
/// Citation: none cited.
/// # References
///
/// Method: `docs/methods/volume.md#cone_frustum_volume`.
///
/// - No source text was read; the method is derived here.
pub fn cone_frustum_volume<T: Float>(r1: T, r2: T, height: T) -> Result<T, Error> {
    check_nonnegative("r1", r1)?;
    check_nonnegative("r2", r2)?;
    check_positive("height", height)?;
    finite((r1 * r1 + r1 * r2 + r2 * r2) * (height / T::from_u32(3)) * T::PI)
}

/// The volume `pi * height * height * (3 * radius - height) / 3` of a spherical cap.
///
/// `radius` is the radius of the sphere and `height` is the height of the cap. `height = radius`
/// is a hemisphere and `height = 2 * radius` is the whole sphere. `radius` is finite and > 0.
/// `height` is finite and in `[0, 2 radius]`.
/// Operation order: `pi * (height * height) * (radius - height / 3)`.
///
/// # Usage
///
/// Use this for a portion of a sphere cut by a plane; use [`cone_frustum_volume`]
/// for a solid with straight sides. `radius` must be finite and positive; `height`
/// must be finite and in `[0, 2 * radius]`. Both use one length unit; volume is in cubic units.
/// Measure cap height from the cutting plane to the sphere surface, not from its centre.
/// Zero height gives zero volume; the radius belongs to the sphere, not the cut circle.
/// Prefer `f64` for large inputs: squaring height can overflow in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"radius"` for a nonfinite or nonpositive sphere
/// radius, or `"height"` for a nonfinite height or one outside `[0, 2 * radius]`.
/// [`Error::NotFinite`] means intermediate or final arithmetic produced a nonfinite volume.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::spherical_cap_volume;
/// // A hemisphere of radius 1: volume 2 * pi / 3.
/// let v = spherical_cap_volume(1.0_f64, 1.0).unwrap();
/// let expected = 2.0 * core::f64::consts::PI / 3.0;
/// assert!((v - expected).abs() <= 4.0 * f64::EPSILON * expected);
/// ```
///
/// # How it fits
///
/// The other solid functions take areas or two radii. This one takes one radius and a height.
/// In a side view, [`arc_from_chord_rise`](crate::arc_from_chord_rise) finds the radius of a
/// cap that you measure by its width and height. For the method, see [spherical
/// cap](https://en.wikipedia.org/wiki/Spherical_cap).
///
/// # See also
///
/// [`cone_frustum_volume`] handles straight-sided circular frustums.
/// [`frustum_volume`] accepts areas of similar, parallel end sections.
/// Citation: none cited.
/// # References
///
/// Method: `docs/methods/volume.md#spherical_cap_volume`.
///
/// - No source text was read; the method is derived here.
pub fn spherical_cap_volume<T: Float>(radius: T, height: T) -> Result<T, Error> {
    check_positive("radius", radius)?;
    check_finite("height", height)?;
    if height < T::ZERO || height > T::TWO * radius {
        return Err(invalid("height", "must be in [0, 2 radius]"));
    }
    finite(T::PI * (height * height) * (radius - height / T::from_u32(3)))
}

/// The volume between a bilinear height grid and the plane `z = datum`, by the four-point rule.
///
/// `heights` holds the grid row by row, `columns` values per row, on a grid of spacing `dx`
/// (along a row) and `dy` (between rows). The volume is `dx * dy / 4 * sum w * (h - datum)`
/// with `w = 1` at the corners, `2` on the edges and `4` inside. Volume below `datum` is
/// negative.
/// Operation order: the weighted sum of one grid row (weights 1, 2, ..., 2, 1 of the columns),
/// then the weighted sum of the row sums (weights 1, 2, ..., 2, 1), then
/// `* ((dx * dy) * 0.25)`.
///
/// # Usage
///
/// Use this for the cut and fill of a surveyed grid against a level datum. `heights` needs at
/// least 2 rows and 2 columns; its length must be a multiple of `columns`. `dx` and `dy` are
/// finite and positive in one length unit; heights and `datum` use one length unit. The result
/// is in cubic units. Prefer `f64` for large grids: the sums can overflow in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"heights"` for a nonfinite value, fewer than 2 rows or a
/// length that is not a multiple of `columns`, `"columns"` for a value below 2, `"dx"` or
/// `"dy"` for a nonfinite or nonpositive spacing, or `"datum"` for a nonfinite datum.
/// [`Error::NotFinite`] means intermediate or final arithmetic produced a nonfinite volume.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::volume::grid_volume;
/// // A level 2 x 2 grid of height 3 over a datum of 1, cell 2 x 5: volume 2 * 10.
/// let v = grid_volume(&[3.0_f64; 4], 2, 2.0, 5.0, 1.0).unwrap();
/// assert_eq!(v, 20.0);
/// ```
///
/// # How it fits
///
/// Use [`polygon_volume_under_plane`](crate::polygon_volume_under_plane) when the ground is one
/// tilted plane. Use [`truncated_prism_volume`] for a triangle
/// with heights at its corners. For the method, see [trapezoidal
/// rule](https://en.wikipedia.org/wiki/Trapezoidal_rule).
///
/// # See also
///
/// [`truncated_prism_volume`] gives the volume under one triangle.
/// [`average_end_area_volume`] handles earthwork along a line.
/// Citation: none cited.
/// # References
///
/// Method: `docs/methods/volume.md#grid_volume`.
///
/// - No source text was read; the method is derived here.
pub fn grid_volume<T: Float>(
    heights: &[T],
    columns: usize,
    dx: T,
    dy: T,
    datum: T,
) -> Result<T, Error> {
    if heights.iter().any(|h| !h.is_finite()) {
        return Err(invalid("heights", "must be finite"));
    }
    if columns < 2 {
        return Err(invalid("columns", "must be at least 2"));
    }
    if heights.len() % columns != 0 || heights.len() / columns < 2 {
        return Err(invalid(
            "heights",
            "must be at least 2 rows of `columns` values",
        ));
    }
    check_positive("dx", dx)?;
    check_positive("dy", dy)?;
    check_finite("datum", datum)?;
    let last_row = heights.len() / columns - 1;
    let mut total = T::ZERO;
    for (i, row) in heights.chunks_exact(columns).enumerate() {
        let mut sum = T::ZERO;
        for (j, h) in row.iter().enumerate() {
            let w = if j == 0 || j + 1 == columns {
                T::ONE
            } else {
                T::TWO
            };
            sum = sum + w * (*h - datum);
        }
        let w = if i == 0 || i == last_row {
            T::ONE
        } else {
            T::TWO
        };
        total = total + w * sum;
    }
    finite(total * ((dx * dy) * T::from_f64(0.25)))
}

/// Volume of independent measured grid heights above a measured datum.
///
/// # Usage
/// `columns` fixes the grid topology. `work` needs at least `heights.len()` elements;
/// its prefix receives the nominal heights. Spacings, heights and datum use one length
/// unit; the value and standard deviation have cubic units. No allocation is needed.
/// Range: finite heights and datum, positive finite spacings, at least two rows and columns.
/// The value is the plain [`grid_volume`] result, including for `f32`.
///
/// Precision: analytic derivatives and the independent sum of squares use `f64`;
/// `f32` callers receive one final rounding of the standard deviation.
///
/// # Errors
/// Returns the plain input error, a `work` input error if the slice is too short,
/// or unavailable if the propagated standard deviation overflows. A spacing within
/// two standard deviations of zero gives a near-limit warning. Correlations between
/// grid heights, spacings or datum are not represented by this independent form.
///
/// # Examples
/// ```
/// use ricemath_arch_geom::{volume::grid_volume_u, uncertain::Measured};
/// let heights = [Measured::new(3.0_f64, 0.2).unwrap(); 4];
/// let result = grid_volume_u(&heights, 2, Measured::exact(2.0),
///     Measured::exact(5.0), Measured::exact(1.0), &mut [0.0; 4]).unwrap();
/// assert_eq!(result.value, 20.0);
/// assert!((result.std_dev - 1.0).abs() < 1e-12);
/// ```
///
/// # How it fits
/// Uses the same fixed grid as [`grid_volume`], with one measured input per height.
/// # See also
/// [`truncated_prism_volume_u`]. Citation: none cited; the method is derived here.
/// # References
///
/// Method: `docs/methods/volume.md#grid_volume_u`.
///
/// - No source text was read; the method is derived here.
pub fn grid_volume_u<T: Float>(
    heights: &[crate::uncertain::Measured<T>],
    columns: usize,
    dx: crate::uncertain::Measured<T>,
    dy: crate::uncertain::Measured<T>,
    datum: crate::uncertain::Measured<T>,
    work: &mut [T],
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    use crate::uncertain::{Unavailable, Uncertain, UncertainError, Warning, WarningKind};

    let values = work
        .get_mut(..heights.len())
        .ok_or_else(|| invalid("work", "needs at least heights.len() elements"))?;
    for (slot, height) in values.iter_mut().zip(heights) {
        *slot = height.value();
    }
    let value = grid_volume(values, columns, dx.value(), dy.value(), datum.value())?;
    let last_row = heights.len() / columns - 1;
    let area = (dx.value().to_f64() * dy.value().to_f64()) / 4.0;
    let mut spread = 0.0_f64;
    let mut total = 0.0_f64;
    let mut weights = 0.0_f64;
    for (i, row) in heights.chunks_exact(columns).enumerate() {
        let row_weight = if i == 0 || i == last_row { 1.0 } else { 2.0 };
        for (j, height) in row.iter().enumerate() {
            let weight = row_weight * if j == 0 || j + 1 == columns { 1.0 } else { 2.0 };
            total += weight * (height.value().to_f64() - datum.value().to_f64());
            weights += weight;
            if height.std_dev() > T::ZERO {
                spread = libm::hypot(spread, area * weight * height.std_dev().to_f64());
            }
        }
    }
    for (input, derivative) in [
        (dx, total * (dy.value().to_f64() / 4.0)),
        (dy, total * (dx.value().to_f64() / 4.0)),
        (datum, -area * weights),
    ] {
        if input.std_dev() > T::ZERO {
            spread = libm::hypot(spread, derivative * input.std_dev().to_f64());
        }
    }
    let std_dev = T::from_f64(spread);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "propagated uncertainty overflows",
        }));
    }
    let warning = [("dx", dx), ("dy", dy)].into_iter().find_map(|(name, m)| {
        (m.std_dev() > T::ZERO && m.value().to_f64() <= 2.0 * m.std_dev().to_f64()).then_some(
            Warning {
                kind: WarningKind::NearLimit,
                input: name,
            },
        )
    });
    Ok(Uncertain {
        value,
        std_dev,
        warning,
    })
}

/// The volume under a triangle with three vertex heights: `|plan area| * (h1 + h2 + h3) / 3`.
///
/// `vertices` are the plan corners and `heights` the heights above the plan plane at them.
/// Operation order: `area * (h1 + h2 + h3) / 3`, with `area = |cross| * 0.5`.
///
/// # Usage
///
/// Use this for the volume between a sloped triangle and its plan, or between two surfaces when
/// `heights` are the differences. Coordinates and heights use one length unit. The result is in
/// cubic units. Prefer `f64` for large inputs: the area product can overflow in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"vertices"` for a nonfinite coordinate or a triangle of zero
/// area, or `"heights"` for a nonfinite height. [`Error::NotFinite`] means intermediate or final
/// arithmetic produced a nonfinite volume.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::volume::truncated_prism_volume;
/// // Plan area 2, heights 1, 2 and 3: volume 2 * 6 / 3 = 4.
/// let v = truncated_prism_volume(&[[0.0_f64, 0.0], [2.0, 0.0], [0.0, 2.0]], [1.0, 2.0, 3.0])
///     .unwrap();
/// assert_eq!(v, 4.0);
/// ```
///
/// # How it fits
///
/// Split a ground surface into triangles and add up their volumes. For a grid of heights use
/// [`grid_volume`]. For a polygon over a tilted plane use
/// [`polygon_volume_under_plane`](crate::polygon_volume_under_plane). For the method, see
/// [arithmetic mean](https://en.wikipedia.org/wiki/Arithmetic_mean).
///
/// # See also
///
/// [`grid_volume`] sums a whole height grid.
/// [`prismoidal_volume`] handles solids along a length.
/// Citation: none cited.
/// # References
///
/// Method: `docs/methods/volume.md#truncated_prism_volume`.
///
/// - No source text was read; the method is derived here.
pub fn truncated_prism_volume<T: Float>(
    vertices: &[[T; 2]; 3],
    heights: [T; 3],
) -> Result<T, Error> {
    let [[x1, y1], [x2, y2], [x3, y3]] = *vertices;
    if ![x1, y1, x2, y2, x3, y3].iter().all(|v| v.is_finite()) {
        return Err(invalid("vertices", "must be finite"));
    }
    let [h1, h2, h3] = heights;
    if ![h1, h2, h3].iter().all(|v| v.is_finite()) {
        return Err(invalid("heights", "must be finite"));
    }
    let area = ((x2 - x1) * (y3 - y1) - (x3 - x1) * (y2 - y1)).abs() * T::HALF;
    if area.is_nan() || area <= T::ZERO {
        return Err(invalid("vertices", "must not have zero area"));
    }
    finite(area * (h1 + h2 + h3) / T::from_u32(3))
}

pub use uncertain_forms::*;
/// The uncertain forms of this module, in a module so that the plain functions stay together.
mod uncertain_forms {
    use super::{
        Float, average_end_area_volume, cone_frustum_volume, frustum_volume, prismoidal_volume,
        spherical_cap_volume, truncated_prism_volume,
    };
    use crate::uncertain::{Measured, Plan, Propagated, Uncertain, UncertainError};

    const NONNEG: (f64, f64) = (0.0, f64::INFINITY);
    const NO_SLOPE: &str = "input has no finite single slope here";

    fn prismoidal_volume_run<T: Float>(
        values: [T; 4],
        std_dev: [T; 4],
        correlation: Option<[[T; 4]; 4]>,
        strict: bool,
    ) -> Result<Propagated<T, 4>, UncertainError> {
        let [a1, am, a2, length] = values;
        let nominal = prismoidal_volume(a1, am, a2, length)?;
        let [a1, am, a2, length] = values.map(Float::to_f64);
        let gradient = [
            length / 6.0,
            4.0 * length / 6.0,
            length / 6.0,
            (a1 + 4.0 * am + a2) / 6.0,
        ];
        Plan {
            nominal,
            values,
            std_dev,
            correlation,
            names: ["a1", "am", "a2", "length"],
            bounds: [NONNEG; 4],
            gradient,
            extra_warning: None,
            reasons: [NO_SLOPE; 4],
            strict,
        }
        .run()
    }

    /// Full gradient and covariance propagation for [`prismoidal_volume`].
    /// # Usage
    /// Same units and ranges as the plain call; the gradient holds every partial derivative,
    /// also of an exact input. A partial that is infinite or has no single value makes the output unavailable.
    /// # Errors
    /// Returns the plain error, an invalid standard deviation or correlation, or unavailable.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::volume::prismoidal_volume_propagate;
    /// assert!(prismoidal_volume_propagate([1.0_f64, 2.0, 2.0, 2.0], [0.01; 4], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`prismoidal_volume`], [`prismoidal_volume_u`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as `prismoidal_volume`.
    pub fn prismoidal_volume_propagate<T: Float>(
        values: [T; 4],
        std_dev: [T; 4],
        correlation: Option<[[T; 4]; 4]>,
    ) -> Result<Propagated<T, 4>, UncertainError> {
        prismoidal_volume_run(values, std_dev, correlation, true)
    }

    /// Measured inputs for [`prismoidal_volume`], one for each input in the order of the plain call.
    /// # Usage
    /// Same units and ranges as the plain call; exact inputs give `std_dev` 0. Within two standard
    /// deviations of a limit the result has the `near_limit` warning.
    /// # Errors
    /// Returns the plain error, an invalid standard deviation, or unavailable.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{volume::prismoidal_volume_u, uncertain::Measured};
    /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
    /// assert!(prismoidal_volume_u(m(2.0), m(2.0), m(2.0), m(2.0)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`prismoidal_volume`], [`prismoidal_volume_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as `prismoidal_volume`.
    pub fn prismoidal_volume_u<T: Float>(
        a1: Measured<T>,
        am: Measured<T>,
        a2: Measured<T>,
        length: Measured<T>,
    ) -> Result<Uncertain<T>, UncertainError> {
        Ok(prismoidal_volume_run(
            [a1.value(), am.value(), a2.value(), length.value()],
            [a1.std_dev(), am.std_dev(), a2.std_dev(), length.std_dev()],
            None,
            false,
        )?
        .output)
    }

    fn average_end_area_volume_run<T: Float>(
        values: [T; 3],
        std_dev: [T; 3],
        correlation: Option<[[T; 3]; 3]>,
        strict: bool,
    ) -> Result<Propagated<T, 3>, UncertainError> {
        let [a1, a2, length] = values;
        let nominal = average_end_area_volume(a1, a2, length)?;
        let [a1, a2, length] = values.map(Float::to_f64);
        let gradient = [length / 2.0, length / 2.0, f64::midpoint(a1, a2)];
        Plan {
            nominal,
            values,
            std_dev,
            correlation,
            names: ["a1", "a2", "length"],
            bounds: [NONNEG; 3],
            gradient,
            extra_warning: None,
            reasons: [NO_SLOPE; 3],
            strict,
        }
        .run()
    }

    /// Full gradient and covariance propagation for [`average_end_area_volume`].
    /// # Usage
    /// Same units and ranges as the plain call; the gradient holds every partial derivative,
    /// also of an exact input. A partial that is infinite or has no single value makes the output unavailable.
    /// # Errors
    /// Returns the plain error, an invalid standard deviation or correlation, or unavailable.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::volume::average_end_area_volume_propagate;
    /// assert!(average_end_area_volume_propagate([1.0_f64, 2.0, 2.0], [0.01; 3], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`average_end_area_volume`], [`average_end_area_volume_u`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as `average_end_area_volume`.
    pub fn average_end_area_volume_propagate<T: Float>(
        values: [T; 3],
        std_dev: [T; 3],
        correlation: Option<[[T; 3]; 3]>,
    ) -> Result<Propagated<T, 3>, UncertainError> {
        average_end_area_volume_run(values, std_dev, correlation, true)
    }

    /// Measured inputs for [`average_end_area_volume`], one for each input in the order of the plain call.
    /// # Usage
    /// Same units and ranges as the plain call; exact inputs give `std_dev` 0. Within two standard
    /// deviations of a limit the result has the `near_limit` warning.
    /// # Errors
    /// Returns the plain error, an invalid standard deviation, or unavailable.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{volume::average_end_area_volume_u, uncertain::Measured};
    /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
    /// assert!(average_end_area_volume_u(m(2.0), m(2.0), m(2.0)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`average_end_area_volume`], [`average_end_area_volume_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as `average_end_area_volume`.
    pub fn average_end_area_volume_u<T: Float>(
        a1: Measured<T>,
        a2: Measured<T>,
        length: Measured<T>,
    ) -> Result<Uncertain<T>, UncertainError> {
        Ok(average_end_area_volume_run(
            [a1.value(), a2.value(), length.value()],
            [a1.std_dev(), a2.std_dev(), length.std_dev()],
            None,
            false,
        )?
        .output)
    }

    fn frustum_volume_run<T: Float>(
        values: [T; 3],
        std_dev: [T; 3],
        correlation: Option<[[T; 3]; 3]>,
        strict: bool,
    ) -> Result<Propagated<T, 3>, UncertainError> {
        let [a1, a2, height] = values;
        let nominal = frustum_volume(a1, a2, height)?;
        let [a1, a2, height] = values.map(Float::to_f64);
        let gradient = [
            (1.0 + libm::sqrt(a2) / (2.0 * libm::sqrt(a1))) * height / 3.0,
            (1.0 + libm::sqrt(a1) / (2.0 * libm::sqrt(a2))) * height / 3.0,
            (a1 + a2 + libm::sqrt(a1) * libm::sqrt(a2)) / 3.0,
        ];
        Plan {
            nominal,
            values,
            std_dev,
            correlation,
            names: ["a1", "a2", "height"],
            bounds: [NONNEG; 3],
            gradient,
            extra_warning: None,
            reasons: [NO_SLOPE; 3],
            strict,
        }
        .run()
    }

    /// Full gradient and covariance propagation for [`frustum_volume`].
    /// # Usage
    /// Same units and ranges as the plain call; the gradient holds every partial derivative,
    /// also of an exact input. A partial that is infinite or has no single value makes the output unavailable.
    /// # Errors
    /// Returns the plain error, an invalid standard deviation or correlation, or unavailable.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::volume::frustum_volume_propagate;
    /// assert!(frustum_volume_propagate([1.0_f64, 2.0, 2.0], [0.01; 3], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`frustum_volume`], [`frustum_volume_u`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as `frustum_volume`.
    pub fn frustum_volume_propagate<T: Float>(
        values: [T; 3],
        std_dev: [T; 3],
        correlation: Option<[[T; 3]; 3]>,
    ) -> Result<Propagated<T, 3>, UncertainError> {
        frustum_volume_run(values, std_dev, correlation, true)
    }

    /// Measured inputs for [`frustum_volume`], one for each input in the order of the plain call.
    /// # Usage
    /// Same units and ranges as the plain call; exact inputs give `std_dev` 0. Within two standard
    /// deviations of a limit the result has the `near_limit` warning.
    /// # Errors
    /// Returns the plain error, an invalid standard deviation, or unavailable.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{volume::frustum_volume_u, uncertain::Measured};
    /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
    /// assert!(frustum_volume_u(m(2.0), m(2.0), m(2.0)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`frustum_volume`], [`frustum_volume_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as `frustum_volume`.
    pub fn frustum_volume_u<T: Float>(
        a1: Measured<T>,
        a2: Measured<T>,
        height: Measured<T>,
    ) -> Result<Uncertain<T>, UncertainError> {
        Ok(frustum_volume_run(
            [a1.value(), a2.value(), height.value()],
            [a1.std_dev(), a2.std_dev(), height.std_dev()],
            None,
            false,
        )?
        .output)
    }

    fn cone_frustum_volume_run<T: Float>(
        values: [T; 3],
        std_dev: [T; 3],
        correlation: Option<[[T; 3]; 3]>,
        strict: bool,
    ) -> Result<Propagated<T, 3>, UncertainError> {
        let [r1, r2, height] = values;
        let nominal = cone_frustum_volume(r1, r2, height)?;
        let [r1, r2, height] = values.map(Float::to_f64);
        let pi = core::f64::consts::PI;
        let gradient = [
            (2.0 * r1 + r2) * height / 3.0 * pi,
            (r1 + 2.0 * r2) * height / 3.0 * pi,
            (r1 * r1 + r1 * r2 + r2 * r2) / 3.0 * pi,
        ];
        Plan {
            nominal,
            values,
            std_dev,
            correlation,
            names: ["r1", "r2", "height"],
            bounds: [NONNEG; 3],
            gradient,
            extra_warning: None,
            reasons: [NO_SLOPE; 3],
            strict,
        }
        .run()
    }

    /// Full gradient and covariance propagation for [`cone_frustum_volume`].
    /// # Usage
    /// Same units and ranges as the plain call; the gradient holds every partial derivative,
    /// also of an exact input. A partial that is infinite or has no single value makes the output unavailable.
    /// # Errors
    /// Returns the plain error, an invalid standard deviation or correlation, or unavailable.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::volume::cone_frustum_volume_propagate;
    /// assert!(cone_frustum_volume_propagate([1.0_f64, 2.0, 2.0], [0.01; 3], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`cone_frustum_volume`], [`cone_frustum_volume_u`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as `cone_frustum_volume`.
    pub fn cone_frustum_volume_propagate<T: Float>(
        values: [T; 3],
        std_dev: [T; 3],
        correlation: Option<[[T; 3]; 3]>,
    ) -> Result<Propagated<T, 3>, UncertainError> {
        cone_frustum_volume_run(values, std_dev, correlation, true)
    }

    /// Measured inputs for [`cone_frustum_volume`], one for each input in the order of the plain call.
    /// # Usage
    /// Same units and ranges as the plain call; exact inputs give `std_dev` 0. Within two standard
    /// deviations of a limit the result has the `near_limit` warning.
    /// # Errors
    /// Returns the plain error, an invalid standard deviation, or unavailable.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{volume::cone_frustum_volume_u, uncertain::Measured};
    /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
    /// assert!(cone_frustum_volume_u(m(2.0), m(2.0), m(2.0)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`cone_frustum_volume`], [`cone_frustum_volume_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as `cone_frustum_volume`.
    pub fn cone_frustum_volume_u<T: Float>(
        r1: Measured<T>,
        r2: Measured<T>,
        height: Measured<T>,
    ) -> Result<Uncertain<T>, UncertainError> {
        Ok(cone_frustum_volume_run(
            [r1.value(), r2.value(), height.value()],
            [r1.std_dev(), r2.std_dev(), height.std_dev()],
            None,
            false,
        )?
        .output)
    }

    const ANY: (f64, f64) = (f64::NEG_INFINITY, f64::INFINITY);

    fn truncated_prism_volume_run<T: Float>(
        values: [T; 9],
        std_dev: [T; 9],
        correlation: Option<[[T; 9]; 9]>,
        strict: bool,
    ) -> Result<Propagated<T, 9>, UncertainError> {
        let [x1, y1, x2, y2, x3, y3, h1, h2, h3] = values;
        let nominal = truncated_prism_volume(&[[x1, y1], [x2, y2], [x3, y3]], [h1, h2, h3])?;
        let [x1, y1, x2, y2, x3, y3, h1, h2, h3] = values.map(Float::to_f64);
        // V = |D| (h1 + h2 + h3) / 6 with D twice the signed area; D is not zero here.
        let d = (x2 - x1) * (y3 - y1) - (x3 - x1) * (y2 - y1);
        let sum = h1 + h2 + h3;
        let k = d.signum() * sum / 6.0;
        let wh = d.abs() / 6.0;
        let gradient = [
            k * (y2 - y3),
            k * (x3 - x2),
            k * (y3 - y1),
            k * (x1 - x3),
            k * (y1 - y2),
            k * (x2 - x1),
            wh,
            wh,
            wh,
        ];
        Plan {
            nominal,
            values,
            std_dev,
            correlation,
            names: ["x1", "y1", "x2", "y2", "x3", "y3", "h1", "h2", "h3"],
            bounds: [ANY; 9],
            gradient,
            extra_warning: None,
            reasons: [NO_SLOPE; 9],
            strict,
        }
        .run()
    }

    /// Full gradient and covariance propagation for [`truncated_prism_volume`].
    /// # Usage
    /// Inputs in order: x1, y1, x2, y2, x3, y3 (the triangle corners), h1, h2, h3 (the heights).
    /// The gradient holds every partial derivative, also of an exact input. A triangle of zero
    /// area is the plain error. A partial that has no single value makes the output unavailable.
    /// # Errors
    /// Returns the plain error, an invalid standard deviation or correlation, or unavailable.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::volume::truncated_prism_volume_propagate;
    /// let v = [0.0_f64, 0.0, 2.0, 0.0, 0.0, 2.0, 1.0, 2.0, 3.0];
    /// assert!(truncated_prism_volume_propagate(v, [0.01; 9], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`truncated_prism_volume`], [`truncated_prism_volume_u`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as `truncated_prism_volume`.
    pub fn truncated_prism_volume_propagate<T: Float>(
        values: [T; 9],
        std_dev: [T; 9],
        correlation: Option<[[T; 9]; 9]>,
    ) -> Result<Propagated<T, 9>, UncertainError> {
        truncated_prism_volume_run(values, std_dev, correlation, true)
    }

    /// Measured inputs for [`truncated_prism_volume`]: three corners as x and y, then three heights.
    /// # Usage
    /// Same units and ranges as the plain call; exact inputs give `std_dev` 0.
    /// # Errors
    /// Returns the plain error, an invalid standard deviation, or unavailable.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{volume::truncated_prism_volume_u, uncertain::Measured};
    /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
    /// let r = truncated_prism_volume_u(
    ///     [m(0.0), m(0.0)], [m(2.0), m(0.0)], [m(0.0), m(2.0)], [m(1.0), m(2.0), m(3.0)],
    /// );
    /// assert!(r.is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`truncated_prism_volume`], [`truncated_prism_volume_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as `truncated_prism_volume`.
    pub fn truncated_prism_volume_u<T: Float>(
        p1: [Measured<T>; 2],
        p2: [Measured<T>; 2],
        p3: [Measured<T>; 2],
        heights: [Measured<T>; 3],
    ) -> Result<Uncertain<T>, UncertainError> {
        let all = [
            p1[0], p1[1], p2[0], p2[1], p3[0], p3[1], heights[0], heights[1], heights[2],
        ];
        Ok(truncated_prism_volume_run(
            all.map(|m| m.value()),
            all.map(|m| m.std_dev()),
            None,
            false,
        )?
        .output)
    }

    fn spherical_cap_volume_run<T: Float>(
        values: [T; 2],
        std_dev: [T; 2],
        correlation: Option<[[T; 2]; 2]>,
        strict: bool,
    ) -> Result<Propagated<T, 2>, UncertainError> {
        let [radius, height] = values;
        let nominal = spherical_cap_volume(radius, height)?;
        let [radius, height] = values.map(Float::to_f64);
        let pi = core::f64::consts::PI;
        let gradient = [pi * height * height, pi * height * (2.0 * radius - height)];
        let context_std = std_dev.map(Float::to_f64);
        let spread = 2.0 * libm::hypot(context_std[0] * -2.0, context_std[1]);
        let extra = (spread > 0.0 && height + spread >= 2.0 * radius).then_some("height");
        Plan {
            nominal,
            values,
            std_dev,
            correlation,
            names: ["radius", "height"],
            bounds: [NONNEG; 2],
            gradient,
            extra_warning: extra,
            reasons: [NO_SLOPE; 2],
            strict,
        }
        .run()
    }

    /// Full gradient and covariance propagation for [`spherical_cap_volume`].
    /// # Usage
    /// Same units and ranges as the plain call; the gradient holds every partial derivative,
    /// also of an exact input. A partial that is infinite or has no single value makes the output unavailable.
    /// # Errors
    /// Returns the plain error, an invalid standard deviation or correlation, or unavailable.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::volume::spherical_cap_volume_propagate;
    /// assert!(spherical_cap_volume_propagate([1.0_f64, 2.0], [0.01; 2], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`spherical_cap_volume`], [`spherical_cap_volume_u`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as `spherical_cap_volume`.
    pub fn spherical_cap_volume_propagate<T: Float>(
        values: [T; 2],
        std_dev: [T; 2],
        correlation: Option<[[T; 2]; 2]>,
    ) -> Result<Propagated<T, 2>, UncertainError> {
        spherical_cap_volume_run(values, std_dev, correlation, true)
    }

    /// Measured inputs for [`spherical_cap_volume`], one for each input in the order of the plain call.
    /// # Usage
    /// Same units and ranges as the plain call; exact inputs give `std_dev` 0. Within two standard
    /// deviations of a limit the result has the `near_limit` warning.
    /// # Errors
    /// Returns the plain error, an invalid standard deviation, or unavailable.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{volume::spherical_cap_volume_u, uncertain::Measured};
    /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
    /// assert!(spherical_cap_volume_u(m(2.0), m(2.0)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`spherical_cap_volume`], [`spherical_cap_volume_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as `spherical_cap_volume`.
    pub fn spherical_cap_volume_u<T: Float>(
        radius: Measured<T>,
        height: Measured<T>,
    ) -> Result<Uncertain<T>, UncertainError> {
        Ok(spherical_cap_volume_run(
            [radius.value(), height.value()],
            [radius.std_dev(), height.std_dev()],
            None,
            false,
        )?
        .output)
    }
}

#[rustfmt::skip]
#[path = "generated/volume.rs"]
mod forms;
pub use forms::*;

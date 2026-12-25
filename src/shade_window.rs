//! Shade on a window from an overhang with side fins, and on a grid of windows.
//!
//! Derivation (plane geometry; no source text was read). The wall is the plane `z = 0`; a window
//! is the rectangle `[0, w] x [0, h]` of the wall. A horizontal plate lies at the height
//! `h + gap` over `x` in `[-left, w + right]` and projects `projection` out from the wall. A
//! plate point at depth `d` casts its shadow on the wall `d*tan(vertical_angle)` lower and
//! `d*tan(horizontal_angle)` toward negative x (the convention of
//! [`finite_overhang_shade`](crate::shade::finite_overhang_shade)). A vertical fin at a window
//! side, `fin_projection` deep and without height limit, casts a vertical strip of the width
//! `fin_projection * |tan(horizontal_angle)|` that starts at the fin and lies toward the shadow
//! direction; only the fin on that side can shade the window. By reflection (distance `u`
//! measured from the side away from the shadow direction) the shaded height fraction of the
//! overhang is a function `f(u)` that is flat, then falls linearly, then is 0, exactly as in
//! `finite_overhang_shade`; the fin strip is `[w + D - fw, w + D]` for the fin at distance `D` past
//! the far window edge and `fw` its strip width. The union area is the integral of `f` over the
//! part of `[0, w]` outside the strip, plus the strip part inside `[0, w]` (the strip is shaded over
//! the full height). With `fin_projection = 0` the result is the finite overhang function.

use crate::error::{Error, check_nonnegative, check_positive, finite, invalid};
use crate::float::Float;
use crate::shade::FiniteOverhang;

fn clamp_fraction<T: Float>(v: T) -> T {
    let v = if v > T::ZERO { v } else { T::ZERO };
    if v < T::ONE { v } else { T::ONE }
}

/// One window in the coordinates `u` (see the module doc).
struct Window<T> {
    projection: T,
    gap: T,
    /// Plate extension past the far window edge (the edge toward the shadow direction).
    far: T,
    width: T,
    height: T,
    v: T,
    t: T,
}

impl<T: Float> Window<T> {
    /// The integral of the shaded height fraction over `[0, x]`, in length units.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    fn integral(&self, x: T) -> Result<T, Error> {
        let reach = finite(self.projection * self.v)?;
        if reach <= self.gap {
            return Ok(T::ZERO);
        }
        let plateau = clamp_fraction((reach - self.gap) / self.height);
        if self.t == T::ZERO {
            return Ok(plateau * x);
        }
        let (p, g, t, w) = (self.projection, self.gap, self.t, self.width);
        let span = finite(w + self.far)?;
        let bottom = finite(g + self.height)?;
        let clip = |u: T| u.max(T::ZERO).min(w);
        let full = clip(span - finite(p.min(bottom / self.v) * t)?);
        let end = clip(span - g / self.v * t);
        let shaded = |u: T| clamp_fraction((p.min((span - u) / t) * self.v - g) / self.height);
        if x <= full {
            return Ok(plateau * x);
        }
        let head = plateau * full;
        let upper = x.min(end);
        finite(head + (upper - full) * (shaded(full) * T::HALF + shaded(upper) * T::HALF))
    }

    /// The shaded fraction of the window when a fin strip of width `fw` ends `offset` past the far edge.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    fn fraction(&self, fw: T, offset: T) -> Result<T, Error> {
        let w = self.width;
        let start = (w + offset - fw).max(T::ZERO).min(w);
        let strip = w - start;
        finite(clamp_fraction((self.integral(start)? + strip) / w))
    }
}

/// Checks the shared arguments in the order of the signature.
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
fn check_common<T: Float>(
    overhang: &FiniteOverhang<T>,
    fin_projection: T,
    vertical_angle: T,
    horizontal_angle: T,
) -> Result<(), Error> {
    check_positive("projection", overhang.projection)?;
    check_nonnegative("gap", overhang.gap)?;
    check_nonnegative("left", overhang.left)?;
    check_nonnegative("right", overhang.right)?;
    check_nonnegative("fin_projection", fin_projection)?;
    if !vertical_angle.is_finite() || vertical_angle < T::ZERO || vertical_angle >= T::FRAC_PI_2 {
        return Err(invalid("vertical_angle", "must be in [0, pi/2)"));
    }
    if !horizontal_angle.is_finite() || horizontal_angle.abs() >= T::FRAC_PI_2 {
        return Err(invalid(
            "horizontal_angle",
            "must have absolute value less than pi/2",
        ));
    }
    Ok(())
}

/// Fraction of a window area shaded by an overhang and a vertical fin on each side.
///
/// Formula: see the module doc. Fins have the window height or more, lie at the window sides
/// and are `fin_projection` deep; `fin_projection = 0` gives
/// [`finite_overhang_shade`](crate::shade::finite_overhang_shade).
///
/// # Usage
///
/// Call `overhang_fins_shade(&plate, fin_projection, width, height, vertical, horizontal)`.
/// Lengths in one unit; `width`, `height` and the plate `projection` greater than 0; `gap`,
/// `left`, `right` and `fin_projection` not negative; `vertical_angle` in `[0, pi/2)` and
/// `horizontal_angle` in `(-pi/2, pi/2)` in radians. The result is in `[0, 1]`.
///
/// # Errors
///
/// `InvalidInput` for `"width"`, `"height"`, `"projection"`, `"gap"`, `"left"`, `"right"`,
/// `"fin_projection"`, `"vertical_angle"`, `"horizontal_angle"`, checked in this order.
/// `NotFinite` for overflow.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::shade::FiniteOverhang;
/// use ricemath_arch_geom::shade_window::overhang_fins_shade;
/// let plate = FiniteOverhang { projection: 1.0_f64, gap: 0.0, left: 0.0, right: 0.0 };
/// // No fins: the same as the overhang alone. A fin 1 deep at 45 degrees shades a strip 1 wide.
/// let a = overhang_fins_shade(&plate, 0.0, 2.0, 2.0, 0.0, 0.5).unwrap();
/// let b = overhang_fins_shade(&plate, 1.0, 2.0, 2.0, 0.0, core::f64::consts::FRAC_PI_4).unwrap();
/// assert!(a == 0.0 && (b - 0.5).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// It extends [`finite_overhang_shade`](crate::shade::finite_overhang_shade).
/// [`window_grid_shade`] repeats it for a grid of windows. For the
/// method, see [union](https://en.wikipedia.org/wiki/Union_(set_theory)).
///
/// # See also
///
/// [`finite_overhang_shade`](crate::shade::finite_overhang_shade), [`fin_shade`](crate::fin_shade).
///
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/shade_window.md#overhang_fins_shade`.
///
/// - No source text was read; the method is derived in this repository.
///
/// Gap: derivation not yet written in the method section.
pub fn overhang_fins_shade<T: Float>(
    overhang: &FiniteOverhang<T>,
    fin_projection: T,
    width: T,
    height: T,
    vertical_angle: T,
    horizontal_angle: T,
) -> Result<T, Error> {
    check_positive("width", width)?;
    check_positive("height", height)?;
    check_common(overhang, fin_projection, vertical_angle, horizontal_angle)?;
    let t = horizontal_angle.tan().abs();
    let fw = finite(fin_projection * t)?;
    let far = if horizontal_angle > T::ZERO {
        overhang.right
    } else {
        overhang.left
    };
    let window = Window {
        projection: overhang.projection,
        gap: overhang.gap,
        far,
        width,
        height,
        v: vertical_angle.tan(),
        t,
    };
    window.fraction(fw, T::ZERO)
}

/// Layout of a grid of identical windows below one overhang.
/// Units: the caller's length unit and radians. Range: see [`window_grid_shade`]. Citation: none cited.
///  Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowGrid<T> {
    /// Window width.
    /// Units: the caller's length unit. Range: finite, greater than 0. Citation: none cited.
    ///  Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub window_width: T,
    /// Window height.
    /// Units: the caller's length unit. Range: finite, greater than 0. Citation: none cited.
    ///  Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub window_height: T,
    /// Clear width between neighbouring windows of a row.
    /// Units: the caller's length unit. Range: finite, not negative. Citation: none cited.
    ///  Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub spacing_x: T,
    /// Clear height between neighbouring rows.
    /// Units: the caller's length unit. Range: finite, not negative. Citation: none cited.
    ///  Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub spacing_y: T,
    /// Number of windows in a row, at least 1.
    /// Units: none. Range: 1 to 16777216. Citation: none cited.
    ///  Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub columns: u32,
    /// Number of rows, at least 1.
    /// Units: none. Range: 1 to 16777216. Citation: none cited.
    ///  Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub rows: u32,
}

/// Shaded area of each window of a grid under one overhang with a fin at each side of the grid.
///
/// The plate lies `overhang.gap` over the top edge of the top row and spans the whole grid plus
/// `left` and `right`; the fins stand at the two sides of the grid and are as high as the grid.
/// `out` gets the shaded area of window `(row, column)` at `out[row * columns + column]` (row 0 is
/// the top row, column 0 the left one). Returns the sum.
///
/// # Usage
///
/// Call `window_grid_shade(&plate, fin_projection, &grid, vertical, horizontal, &mut out)` with
/// `out.len() >= rows * columns`. Areas are in the length unit squared. When `out` is too short the
/// error holds the needed length and nothing is written.
///
/// # Errors
///
/// `InvalidInput` for the window sizes, `"spacing_x"`, `"spacing_y"`, `"columns"` and `"rows"`
/// (0 or over 16777216), then the arguments of [`overhang_fins_shade`] in its order.
/// `BufferTooSmall { needed }`; `NotFinite` for overflow.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::shade::FiniteOverhang;
/// use ricemath_arch_geom::shade_window::{WindowGrid, window_grid_shade};
/// let plate = FiniteOverhang { projection: 1.0_f64, gap: 0.0, left: 0.0, right: 0.0 };
/// let grid = WindowGrid { window_width: 1.0, window_height: 1.0, spacing_x: 0.5,
///     spacing_y: 0.5, columns: 2, rows: 1 };
/// let mut out = [0.0_f64; 2];
/// let total = window_grid_shade(&plate, 0.0, &grid, 0.5, 0.0, &mut out).unwrap();
/// assert!((total - out[0] - out[1]).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// It uses the same single-window model as [`overhang_fins_shade`].
/// Use [`overhang_fins_shade`] when you have only one window. For
/// the method, see [sum](https://en.wikipedia.org/wiki/Summation).
///
/// # See also
///
/// [`overhang_fins_shade`] for one window.
///
/// Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/shade_window.md#window_grid_shade`.
///
/// - No source text was read; the method is derived in this repository.
///
/// Gap: derivation not yet written in the method section.
pub fn window_grid_shade<T: Float>(
    overhang: &FiniteOverhang<T>,
    fin_projection: T,
    grid: &WindowGrid<T>,
    vertical_angle: T,
    horizontal_angle: T,
    out: &mut [T],
) -> Result<T, Error> {
    check_positive("window_width", grid.window_width)?;
    check_positive("window_height", grid.window_height)?;
    check_nonnegative("spacing_x", grid.spacing_x)?;
    check_nonnegative("spacing_y", grid.spacing_y)?;
    let max = 16_777_216;
    if grid.columns == 0 || grid.columns > max {
        return Err(invalid("columns", "must be in 1..=16777216"));
    }
    if grid.rows == 0 || grid.rows > max {
        return Err(invalid("rows", "must be in 1..=16777216"));
    }
    check_common(overhang, fin_projection, vertical_angle, horizontal_angle)?;
    let columns = grid.columns as usize;
    let needed = columns
        .checked_mul(grid.rows as usize)
        .ok_or(Error::NotFinite)?;
    if out.len() < needed {
        return Err(Error::BufferTooSmall { needed });
    }
    let (w, h) = (grid.window_width, grid.window_height);
    let t = horizontal_angle.tan().abs();
    let fw = finite(fin_projection * t)?;
    let right = horizontal_angle > T::ZERO;
    let base = if right { overhang.right } else { overhang.left };
    let (step_x, step_y) = (w + grid.spacing_x, h + grid.spacing_y);
    let v = vertical_angle.tan();
    let mut total = T::ZERO;
    let mut cells = out.iter_mut();
    for r in 0..grid.rows {
        let gap = finite(overhang.gap + T::from_u32(r) * step_y)?;
        for c in 0..grid.columns {
            let beyond = if right { grid.columns - 1 - c } else { c };
            let offset = finite(T::from_u32(beyond) * step_x)?;
            let window = Window {
                projection: overhang.projection,
                gap,
                far: base + offset,
                width: w,
                height: h,
                v,
                t,
            };
            let area = window.fraction(fw, offset)? * w * h;
            total = finite(total + area)?;
            if let Some(cell) = cells.next() {
                *cell = area;
            }
        }
    }
    Ok(total)
}

/// The uncertain forms of this module, in a module so that the plain functions stay together.
mod uncertain_forms {
    use super::{Float, overhang_fins_shade};
    use crate::shade::FiniteOverhang;
    use crate::uncertain::dual::D;
    use crate::uncertain::window_trace::{Problem, Tr, Win, drive, fraction};
    use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};

    fn fins_run<T: Float>(
        values: [T; 9],
        std_dev: [T; 9],
        correlation: Option<[[T; 9]; 9]>,
        strict: bool,
    ) -> Result<Propagated<T, 9>, UncertainError> {
        let [
            projection,
            gap,
            left,
            right,
            fin,
            width,
            height,
            vertical,
            horizontal,
        ] = values;
        let nominal = overhang_fins_shade(
            &FiniteOverhang {
                projection,
                gap,
                left,
                right,
            },
            fin,
            width,
            height,
            vertical,
            horizontal,
        )?;
        let names = [
            "projection",
            "gap",
            "left",
            "right",
            "fin_projection",
            "width",
            "height",
            "vertical_angle",
            "horizontal_angle",
        ];
        let half_pi = core::f64::consts::FRAC_PI_2;
        let open = (0.0, f64::INFINITY);
        let bounds = [
            open,
            open,
            open,
            open,
            open,
            open,
            open,
            (0.0, half_pi),
            (-half_pi, half_pi),
        ];
        let eval = |tr: &mut Tr, raw: [f64; 9]| {
            let [p, g, l, r, f, w, h, v, a] = D::inputs(raw);
            fraction(
                tr,
                &Win {
                    projection: p,
                    gap: g,
                    far: if raw[8] > 0.0 { r } else { l },
                    width: w,
                    height: h,
                    vertical: v,
                    horizontal: a,
                    fin: f,
                },
            )
        };
        drive(&Problem {
            nominal,
            values,
            std_dev,
            correlation,
            names,
            bounds,
            strict,
            h_index: 8,
            eval: &eval,
        })
    }

    /// Full gradient and covariance propagation for [`overhang_fins_shade`].
    /// # Usage
    /// Inputs: projection, gap, left, right, fin projection, width, height, vertical angle,
    /// horizontal angle (radians). The result is continuous; at a change of branch within two
    /// standard deviations it carries the `near_limit` warning and the larger slope is used.
    /// # Errors
    /// Returns the plain error, invalid standard deviations or correlations, or unavailable.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::shade_window::overhang_fins_shade_propagate;
    /// let v = [1.0_f64, 0.1, 0.2, 0.2, 0.3, 1.0, 1.0, 0.8, 0.3];
    /// assert!(overhang_fins_shade_propagate(v, [0.01; 9], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`overhang_fins_shade`], [`overhang_fins_shade_u`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`overhang_fins_shade`].
    ///
    /// Gap: same-as `overhang_fins_shade`, which is incomplete.
    pub fn overhang_fins_shade_propagate<T: Float>(
        values: [T; 9],
        std_dev: [T; 9],
        correlation: Option<[[T; 9]; 9]>,
    ) -> Result<Propagated<T, 9>, UncertainError> {
        fins_run(values, std_dev, correlation, true)
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "stays: a public signature with one Measured per input of the nine-input plain call; changing it would break the public API"
    )]
    /// Measured inputs for [`overhang_fins_shade`]; the plate fields come first.
    /// # Usage
    /// Same units and ranges as the plain call; exact inputs give `std_dev` 0.
    /// # Errors
    /// Returns the plain error, an invalid standard deviation, or unavailable.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{shade_window::overhang_fins_shade_u, uncertain::Measured};
    /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
    /// let r = overhang_fins_shade_u(
    ///     m(1.0), m(0.1), m(0.2), m(0.2), m(0.3), m(1.0), m(1.0), m(0.8), m(0.3));
    /// assert!(r.is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`overhang_fins_shade`], [`overhang_fins_shade_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as [`overhang_fins_shade`].
    ///
    /// Gap: same-as `overhang_fins_shade`, which is incomplete.
    pub fn overhang_fins_shade_u<T: Float>(
        projection: Measured<T>,
        gap: Measured<T>,
        left: Measured<T>,
        right: Measured<T>,
        fin_projection: Measured<T>,
        width: Measured<T>,
        height: Measured<T>,
        vertical_angle: Measured<T>,
        horizontal_angle: Measured<T>,
    ) -> Result<Uncertain<T>, UncertainError> {
        let all = [
            projection,
            gap,
            left,
            right,
            fin_projection,
            width,
            height,
            vertical_angle,
            horizontal_angle,
        ];
        Ok(fins_run(
            all.map(Measured::value),
            all.map(Measured::std_dev),
            None,
            false,
        )?
        .output)
    }
}

pub use uncertain_forms::*;

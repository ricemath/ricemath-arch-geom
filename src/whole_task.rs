//! Whole-task records: a complete stair, and the areas and lengths of a roof, in one call.
//!
//! [`stair_design`](crate::whole_task::stair_design) joins [`stair_layout`], [`stair_check`] and
//! [`headroom_opening_start`](crate::stair_headroom::headroom_opening_start)
//! in one record. [`roof_areas`](crate::whole_task::roof_areas) gives the plan area, the sloped area, the edge lengths and
//! the gable wall area of a rectangle house with a gable roof or a hip roof. Each field is
//! the result of a public function of this crate; no formula is written a second time,
//! except the sums of lengths and the hip length `4 (W/2) sqrt(2 + pitch^2)`.
//!
//! Lengths use one caller unit; areas use its square; angles are in radians. The crate has no
//! building-code value: the limits come from the caller. The areas have no waste for
//! cutting: the user adds it.

use crate::error::{Error, check_nonnegative, check_positive, finite, invalid};
use crate::float::Float;
use crate::pitch::slope_factor;
use crate::roof::{gable_end_area, roof_surface_area};
use crate::stair::{StairCheck, StairLayout, StairLimits, stair_check, stair_layout};
use crate::stair_headroom::headroom_opening_start;

/// A complete straight stair: the layout, the check against caller limits and the opening.
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StairDesign<T> {
    /// The result of [`stair_layout`].
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub layout: StairLayout<T>,
    /// The result of [`stair_check`] on the riser of the layout and the tread.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub check: StairCheck,
    /// Whether the three flags of `check` are true.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub all_ok: bool,
    /// The smallest horizontal distance from the first riser to the opening edge that keeps
    /// the clear height; `None` when the flight has no tread.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub opening_start: Option<T>,
}

/// Designs one straight stair: layout, check against the caller limits and the opening start.
///
/// The layout is [`stair_layout`]`(total_rise, max_riser, tread)`; the check is
/// [`stair_check`]`(layout.riser, tread, limits)`; the opening start is
/// [`headroom_opening_start`]`(total_rise, layout.total_run, opening_height, min_clear)`.
///
/// # Usage
///
/// All lengths use one unit; angles are in radians. `opening_height` is the height of the
/// lower side of the opening edge above the lower floor. The limits come from the caller:
/// the library has no building code values. A stair with a measured input has no `_u` form
/// here, because the number of risers is a step; see
/// [`stair_layout_u`](crate::stair::stair_layout_u) for the layout.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the argument in argument order: `total_rise`, `max_riser`,
/// `tread`, a limit field, `opening_height`, `min_clear` (`min_clear` also when it exceeds
/// `opening_height`). [`Error::NotFinite`] as in the called functions. No input panics.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::StairLimits;
/// use ricemath_arch_geom::whole_task::stair_design;
/// let limits = StairLimits {
///     riser_min: 150.0_f64, riser_max: 190.0, tread_min: 250.0, tread_max: 320.0,
///     step_sum_min: 590.0, step_sum_max: 650.0,
/// };
/// let d = stair_design(2800.0, 175.0, 280.0, &limits, 2500.0, 2000.0).unwrap();
/// assert_eq!(d.layout.risers, 16);
/// assert!(d.all_ok);
/// assert!((d.opening_start.unwrap() - 750.0).abs() < 1e-9);
/// ```
///
/// # How it fits
///
/// It calls [`stair_layout`], [`stair_check`] and [`headroom_opening_start`] and keeps their
/// results unchanged.
///
/// # See also
///
/// [`roof_areas`] is the roof counterpart. Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/whole_task.md#stair_design`.
///
/// - No source text was read; the method is derived here.
pub fn stair_design<T: Float>(
    total_rise: T,
    max_riser: T,
    tread: T,
    limits: &StairLimits<T>,
    opening_height: T,
    min_clear: T,
) -> Result<StairDesign<T>, Error> {
    let layout = stair_layout(total_rise, max_riser, tread)?;
    let check = stair_check(layout.riser, tread, limits)?;
    check_positive("opening_height", opening_height)?;
    check_positive("min_clear", min_clear)?;
    if min_clear > opening_height {
        return Err(invalid("min_clear", "must not exceed opening_height"));
    }
    let opening_start = if layout.treads == 0 {
        None
    } else {
        Some(headroom_opening_start(
            total_rise,
            layout.total_run,
            opening_height,
            min_clear,
        )?)
    };
    Ok(StairDesign {
        layout,
        check,
        all_ok: check.all_ok(),
        opening_start,
    })
}

/// The shape of a rectangle house roof.
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoofKind {
    /// Two planes; the ridge is parallel to `length`.
    Gable,
    /// Four planes with equal pitch; needs `length >= width`.
    Hip,
}

/// Areas and lengths of a rectangle roof. `F` is the number type, or an uncertain field.
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoofAreas<F> {
    /// Plan area `L W` with the overhang included.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub plan_area: F,
    /// Sloped area of all planes, [`roof_surface_area`] of the plan area.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub roof_area: F,
    /// Total length of the eaves.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub eave_length: F,
    /// Length of the ridge.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub ridge_length: F,
    /// Total length of the rakes (gable roof only, else 0).
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub rake_length: F,
    /// Total length of the four hips (hip roof only, else 0).
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub hip_length: F,
    /// Area of the two gable walls without the overhang (gable roof only, else 0).
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub gable_wall_area: F,
    /// Height from the eave edge to the ridge.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub rise: F,
    /// Length of a rafter from the eave edge to the ridge.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub rafter_length: F,
}

fn check_roof_inputs<T: Float>(
    kind: RoofKind,
    length: T,
    width: T,
    pitch: T,
    overhang: T,
) -> Result<(), Error> {
    check_positive("length", length)?;
    check_positive("width", width)?;
    check_positive("pitch", pitch)?;
    check_nonnegative("overhang", overhang)?;
    if kind == RoofKind::Hip && length < width {
        return Err(invalid(
            "length",
            "must not be less than width for a hip roof",
        ));
    }
    Ok(())
}

/// Areas and lengths of the roof of a rectangle house, in one call.
///
/// With `L = length + 2 overhang`, `W = width + 2 overhang` and `f = slope_factor(pitch)`:
/// `plan_area = L W`, `roof_area = roof_surface_area(plan_area, pitch)`, `rise = W/2 pitch`,
/// `rafter_length = W/2 f`. Gable: `eave_length = 2 L`, `ridge_length = L`,
/// `rake_length = 4 (W/2) f`, `hip_length = 0`, `gable_wall_area = 2 gable_end_area(width, pitch)`.
/// Hip: `eave_length = 2 (L + W)`, `ridge_length = L - W`, `hip_length = 4 (W/2) sqrt(2 + pitch^2)`,
/// `rake_length = 0`, `gable_wall_area = 0`.
///
/// # Usage
///
/// `length`, `width` and `overhang` use one length unit; areas use its square. `pitch` is
/// rise / run (0.5 is 6 in 12). The overhang is horizontal and equal on all sides. The areas
/// have no waste for cutting: the user adds it.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the argument in argument order (`length`, `width`, `pitch`,
/// `overhang`): length, width and pitch must be finite and above 0, overhang finite and 0 or
/// more; `length` is named when `length < width` for [`RoofKind::Hip`]. [`Error::NotFinite`]
/// as in the crate.
///
/// # Examples
///
/// ```
/// use ricemath_arch_geom::whole_task::{RoofKind, roof_areas};
/// let r = roof_areas(RoofKind::Gable, 10.0_f64, 8.0, 0.5, 0.5).unwrap();
/// assert_eq!(r.plan_area, 99.0);
/// assert_eq!(r.gable_wall_area, 16.0);
/// ```
///
/// # How it fits
///
/// The uncertain form is [`roof_areas_u`].
///
/// # See also
///
/// [`stair_design`] is the stair counterpart. Citation: none cited. Evaluated in `f32` or `f64`.
/// # References
///
/// Method: `docs/methods/whole_task.md#roof_areas`.
///
/// - No source text was read; the method is derived here.
pub fn roof_areas<T: Float>(
    kind: RoofKind,
    length: T,
    width: T,
    pitch: T,
    overhang: T,
) -> Result<RoofAreas<T>, Error> {
    check_roof_inputs(kind, length, width, pitch, overhang)?;
    let l = length + T::TWO * overhang;
    let w = width + T::TWO * overhang;
    let f = slope_factor(pitch)?;
    let plan_area = finite(l * w)?;
    let roof_area = roof_surface_area(plan_area, pitch)?;
    let half_w = w * T::HALF;
    let rise = finite(half_w * pitch)?;
    let rafter_length = finite(half_w * f)?;
    let four = T::TWO * T::TWO;
    let zero = T::ZERO;
    let (eave_length, ridge_length, rake_length, hip_length, gable_wall_area) = match kind {
        RoofKind::Gable => (
            T::TWO * l,
            l,
            four * half_w * f,
            zero,
            T::TWO * gable_end_area(width, pitch)?,
        ),
        RoofKind::Hip => (
            T::TWO * (l + w),
            l - w,
            zero,
            four * half_w * (T::TWO + pitch * pitch).sqrt(),
            zero,
        ),
    };
    Ok(RoofAreas {
        plan_area,
        roof_area,
        eave_length: finite(eave_length)?,
        ridge_length: finite(ridge_length)?,
        rake_length: finite(rake_length)?,
        hip_length: finite(hip_length)?,
        gable_wall_area: finite(gable_wall_area)?,
        rise,
        rafter_length,
    })
}

/// The uncertain form of [`roof_areas`], in a module so that the plain functions stay together.
mod uncertain_forms {
    use super::{Float, RoofAreas, RoofKind, check_roof_inputs, roof_areas};
    use crate::uncertain::dual::D;
    use crate::uncertain::{Context, Field, Measured, Propagated, UncertainError, field};

    /// Full gradient and covariance propagation for [`roof_areas`], one result per field.
    /// # Usage
    /// Inputs in the order `length`, `width`, `pitch`, `overhang`. Every field is a function of
    /// the original inputs (derivative engine through the whole formula).
    /// # Errors
    /// Plain input errors, invalid standard deviations or correlations, or no available output.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::whole_task::{RoofKind, roof_areas_propagate};
    /// assert!(roof_areas_propagate(RoofKind::Gable, [10.0_f64, 8.0, 0.5, 0.5], [0.01; 4], None).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`roof_areas`], [`roof_areas_u`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as `roof_areas`.
    pub fn roof_areas_propagate<T: Float>(
        kind: RoofKind,
        values: [T; 4],
        std_dev: [T; 4],
        correlation: Option<[[T; 4]; 4]>,
    ) -> Result<RoofAreas<Result<Propagated<T, 4>, crate::uncertain::Unavailable>>, UncertainError>
    {
        let [length, width, pitch, overhang] = values;
        check_roof_inputs(kind, length, width, pitch, overhang)?;
        let nominal = roof_areas(kind, length, width, pitch, overhang)?;
        let context = Context::new(
            values,
            std_dev,
            correlation,
            ["length", "width", "pitch", "overhang"],
            [
                (0.0, f64::INFINITY),
                (0.0, f64::INFINITY),
                (0.0, f64::INFINITY),
                (0.0, f64::INFINITY),
            ],
        )?;
        let [length, width, pitch, overhang] = D::inputs(values.map(Float::to_f64));
        let two = D::c(2.0);
        let four = D::c(4.0);
        let l = length.plus(two.times(overhang));
        let w = width.plus(two.times(overhang));
        let f = D::c(1.0).hypot(pitch);
        let half_w = w.over(two);
        let plan = l.times(w);
        let zero = D::c(0.0);
        let (eave, ridge, rake, hip, wall) = match kind {
            RoofKind::Gable => (
                two.times(l),
                l,
                four.times(half_w).times(f),
                zero,
                width.times(width).times(pitch).over(two),
            ),
            RoofKind::Hip => (
                two.times(l.plus(w)),
                l.minus(w),
                zero,
                four.times(half_w)
                    .times(D::c(core::f64::consts::SQRT_2).hypot(pitch)),
                zero,
            ),
        };
        let result = RoofAreas {
            plan_area: field(context.finish(nominal.plan_area, plan.gradient)),
            roof_area: field(context.finish(nominal.roof_area, plan.times(f).gradient)),
            eave_length: field(context.finish(nominal.eave_length, eave.gradient)),
            ridge_length: field(context.finish(nominal.ridge_length, ridge.gradient)),
            rake_length: field(context.finish(nominal.rake_length, rake.gradient)),
            hip_length: field(context.finish(nominal.hip_length, hip.gradient)),
            gable_wall_area: field(context.finish(nominal.gable_wall_area, wall.gradient)),
            rise: field(context.finish(nominal.rise, half_w.times(pitch).gradient)),
            rafter_length: field(context.finish(nominal.rafter_length, half_w.times(f).gradient)),
        };
        if result.plan_area.is_err() && result.roof_area.is_err() {
            return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
                reason: "no output has a representable uncertainty",
            }));
        }
        Ok(result)
    }

    /// Independent measured inputs for [`roof_areas`]; each field is a function of the inputs.
    /// # Usage
    /// Units and ranges as the plain call. The inputs are independent.
    /// # Errors
    /// Plain input errors, invalid standard deviations, or no available output.
    /// # Examples
    /// ```
    /// use ricemath_arch_geom::{uncertain::Measured, whole_task::{RoofKind, roof_areas_u}};
    /// let m = Measured::exact;
    /// assert!(roof_areas_u(RoofKind::Hip, m(12.0_f64), m(8.0), m(0.75), m(0.5)).is_ok());
    /// ```
    /// # How it fits
    /// Pairs the plain call with its uncertain form; see [`crate::uncertain`].
    /// # See also
    /// [`roof_areas`], [`roof_areas_propagate`]. Citation: none cited.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    /// # References
    ///
    /// Same method as `roof_areas`.
    pub fn roof_areas_u<T: Float>(
        kind: RoofKind,
        length: Measured<T>,
        width: Measured<T>,
        pitch: Measured<T>,
        overhang: Measured<T>,
    ) -> Result<RoofAreas<Field<T>>, UncertainError> {
        let r = roof_areas_propagate(
            kind,
            [
                length.value(),
                width.value(),
                pitch.value(),
                overhang.value(),
            ],
            [
                length.std_dev(),
                width.std_dev(),
                pitch.std_dev(),
                overhang.std_dev(),
            ],
            None,
        )?;
        Ok(RoofAreas {
            plan_area: r.plan_area.map(|p| p.output),
            roof_area: r.roof_area.map(|p| p.output),
            eave_length: r.eave_length.map(|p| p.output),
            ridge_length: r.ridge_length.map(|p| p.output),
            rake_length: r.rake_length.map(|p| p.output),
            hip_length: r.hip_length.map(|p| p.output),
            gable_wall_area: r.gable_wall_area.map(|p| p.output),
            rise: r.rise.map(|p| p.output),
            rafter_length: r.rafter_length.map(|p| p.output),
        })
    }
}
pub use uncertain_forms::*;

#[rustfmt::skip]
#[path = "generated/whole_task.rs"]
mod forms;
pub use forms::*;

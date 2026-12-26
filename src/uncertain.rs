//! First-order propagation of standard deviations. Inputs retain their physical units.
//! Nominal values use the plain functions; derivatives and covariance use f64, including
//! for f32 callers. The measured-value types are those of `ricemath-core` (`num_core::measured`),
//! shared by the ricemath libraries and re-exported here. No source text was read; the chain rule and covariance identity suffice.

use crate::{Error, Float};
use core::fmt;

pub use num_core::Fraction;
pub use num_core::measured::{Field, Measured, Unavailable, Uncertain, Warning, WarningKind};

/// An uncertain output and all partial derivatives, including exact inputs.
/// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// Value, standard deviation, and warning.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub output: Uncertain<T>,
    /// Partials in the plain argument order; units are output units / input units.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub gradient: [T; N],
}
/// Errors specific to propagation; the plain error type remains unchanged.
/// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UncertainError {
    /// A standard deviation is negative or nonfinite.
    BadStdDev {
        /// The input name, or empty for a standalone constructor.
        input: &'static str,
    },
    /// The correlation matrix is invalid.
    BadCorrelation {
        /// Explains the failed matrix property.
        reason: &'static str,
    },
    /// No output is available.
    Unavailable(Unavailable),
    /// The nominal plain call failed.
    Plain(Error),
}
impl From<num_core::measured::UncertainError> for UncertainError {
    fn from(value: num_core::measured::UncertainError) -> Self {
        match value {
            num_core::measured::UncertainError::BadStdDev { input } => Self::BadStdDev { input },
            num_core::measured::UncertainError::BadCorrelation { reason } => {
                Self::BadCorrelation { reason }
            }
            num_core::measured::UncertainError::Unavailable(value) => Self::Unavailable(value),
            _ => Self::Unavailable(Unavailable {
                reason: "uncertainty cannot be represented",
            }),
        }
    }
}
impl From<Error> for UncertainError {
    fn from(value: Error) -> Self {
        Self::Plain(value)
    }
}
impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => f.write_str("std_dev is negative, infinite or NaN"),
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(value) => value.fmt(f),
            Self::Plain(value) => value.fmt(f),
        }
    }
}
impl core::error::Error for UncertainError {}

pub(crate) fn warning(input: &'static str) -> Warning {
    Warning {
        kind: WarningKind::NearLimit,
        input,
    }
}

// Cholesky factors allow a stable norm evaluation even for singular correlations.
// A zero pivot requires a zero residual; roundoff tolerance is scaled to the dimension.
pub(crate) struct Context<const N: usize> {
    pub(crate) std: [f64; N],
    factor: [[f64; N]; N],
    pub(crate) warning: Option<Warning>,
}
impl<const N: usize> Context<N> {
    pub(crate) fn new<T: Float>(
        values: [T; N],
        std: [T; N],
        correlation: Option<[[T; N]; N]>,
        names: [&'static str; N],
        bounds: [(f64, f64); N],
    ) -> Result<Self, UncertainError> {
        let mut result = Self {
            std: std.map(Float::to_f64),
            factor: [[0.0; N]; N],
            warning: None,
        };
        for (((v, u), name), (lo, hi)) in values.into_iter().zip(std).zip(names).zip(bounds) {
            if !u.is_finite() || u < T::ZERO {
                return Err(UncertainError::BadStdDev { input: name });
            }
            if u > T::ZERO
                && (v.to_f64() - 2.0 * u.to_f64() <= lo || v.to_f64() + 2.0 * u.to_f64() >= hi)
            {
                result.warning = result.warning.or(Some(warning(name)));
            }
        }
        let matrix = correlation.map_or_else(
            || core::array::from_fn(|i| core::array::from_fn(|j| if i == j { 1.0 } else { 0.0 })),
            |m| m.map(|r| r.map(Float::to_f64)),
        );
        let tolerance = 64.0 * f64::EPSILON;
        for (i, row) in matrix.iter().enumerate() {
            for (j, entry) in row.iter().copied().enumerate() {
                if !entry.is_finite()
                    || entry.abs() > 1.0
                    || matrix.get(j).and_then(|r| r.get(i)).copied() != Some(entry)
                {
                    return Err(UncertainError::BadCorrelation {
                        reason: "must be finite, symmetric, with entries in [-1, 1]",
                    });
                }
                if i == j && entry.to_bits() != 1.0_f64.to_bits() {
                    return Err(UncertainError::BadCorrelation {
                        reason: "must have diagonal 1",
                    });
                }
                if j > i {
                    continue;
                }
                let a = result.factor.get(i).copied().unwrap_or([0.0; N]);
                let b = result.factor.get(j).copied().unwrap_or([0.0; N]);
                let residual = entry - a.iter().zip(b).take(j).map(|(x, y)| x * y).sum::<f64>();
                let pivot = b.get(j).copied().unwrap_or(0.0);
                let value = if i == j {
                    if residual < -tolerance {
                        return Err(UncertainError::BadCorrelation {
                            reason: "must be positive semidefinite",
                        });
                    }
                    libm::sqrt(residual.max(0.0))
                } else if pivot == 0.0 {
                    if residual.abs() > tolerance {
                        return Err(UncertainError::BadCorrelation {
                            reason: "must be positive semidefinite",
                        });
                    }
                    0.0
                } else {
                    residual / pivot
                };
                if let Some(slot) = result.factor.get_mut(i).and_then(|r| r.get_mut(j)) {
                    *slot = value;
                }
            }
        }
        Ok(result)
    }
    pub(crate) fn sigma(&self, gradient: [f64; N]) -> f64 {
        (0..N).fold(0.0, |norm, j| {
            let component = gradient
                .iter()
                .zip(self.std)
                .zip(self.factor)
                .map(|((g, u), r)| {
                    if u == 0.0 {
                        0.0
                    } else {
                        g * u * r.get(j).copied().unwrap_or(0.0)
                    }
                })
                .sum::<f64>();
            libm::hypot(norm, component)
        })
    }
    pub(crate) fn finish<T: Float>(
        &self,
        value: T,
        gradient: [f64; N],
    ) -> Result<Propagated<T, N>, UncertainError> {
        if gradient.iter().any(|g| !g.is_finite()) {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: "input has no finite single derivative",
            }));
        }
        let std_dev = T::from_f64(self.sigma(gradient));
        let gradient = gradient.map(T::from_f64);
        if !std_dev.is_finite() || gradient.iter().any(|g| !g.is_finite()) {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: "propagated uncertainty or gradient overflows",
            }));
        }
        Ok(Propagated {
            output: Uncertain {
                value,
                std_dev,
                warning: self.warning,
            },
            gradient,
        })
    }
}

pub(crate) mod dual;
pub(crate) mod window_trace;

pub(crate) fn field<T: Float, const N: usize>(
    result: Result<Propagated<T, N>, UncertainError>,
) -> Result<Propagated<T, N>, Unavailable> {
    result.map_err(|error| match error {
        UncertainError::Unavailable(value) => value,
        _ => Unavailable {
            reason: "uncertainty cannot be represented",
        },
    })
}

/// The shadow angles of [`crate::shade::shadow_angles`] with an uncertain field for each angle.
/// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowAnglesU<F> {
    /// Azimuth difference in radians, reduced to `(-pi, pi]`.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub horizontal: F,
    /// Profile angle in radians.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub vertical: F,
    /// True when the sun is above the horizon and in front of the wall (a flag, never uncertain).
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub facing: bool,
}

/// The layout of [`crate::ramp::ramp_layout`] with one uncertain field for each real output.
/// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RampLayoutU<F> {
    /// The number of equal runs (an integer, never uncertain).
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub runs: u32,
    /// Rise of one run.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub run_rise: F,
    /// Horizontal length of one run.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub run_length: F,
    /// Length of one run along the slope.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub slope_length: F,
    /// Horizontal length of the runs and landings.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub total_length: F,
    /// Angle of the maximum slope in radians.
    /// Units follow the plain call; values are finite; see the example in the crate docs; citation: none cited; f32 is evaluated in f64.
    pub angle: F,
}

/// Shared tail of the `_u` and `_propagate` forms of one-output functions.
/// With `strict` (the `_propagate` form) any non-finite partial derivative makes the output
/// unavailable. Without it (the `_u` form) a non-finite partial of an exact input is not used,
/// and one of an input with a positive `std_dev` gives the reason of that input.
pub(crate) struct Plan<T, const N: usize> {
    pub(crate) nominal: T,
    pub(crate) values: [T; N],
    pub(crate) std_dev: [T; N],
    pub(crate) correlation: Option<[[T; N]; N]>,
    pub(crate) names: [&'static str; N],
    pub(crate) bounds: [(f64, f64); N],
    pub(crate) gradient: [f64; N],
    pub(crate) extra_warning: Option<&'static str>,
    pub(crate) reasons: [&'static str; N],
    pub(crate) strict: bool,
}
impl<T: Float, const N: usize> Plan<T, N> {
    pub(crate) fn run(self) -> Result<Propagated<T, N>, UncertainError> {
        let mut context = Context::new(
            self.values,
            self.std_dev,
            self.correlation,
            self.names,
            self.bounds,
        )?;
        if let Some(name) = self.extra_warning {
            context.warning = context.warning.or(Some(warning(name)));
        }
        let mut used = self.gradient;
        if !self.strict {
            for ((g, u), reason) in used.iter_mut().zip(self.std_dev).zip(self.reasons) {
                if !g.is_finite() {
                    if u == T::ZERO {
                        *g = 0.0;
                    } else {
                        return Err(UncertainError::Unavailable(Unavailable { reason }));
                    }
                }
            }
            let mut result = context.finish(self.nominal, used)?;
            result.gradient = self.gradient.map(|g| {
                if g.is_finite() {
                    T::from_f64(g)
                } else {
                    T::ZERO
                }
            });
            return Ok(result);
        }
        context.finish(self.nominal, used)
    }
}

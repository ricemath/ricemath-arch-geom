//! The float trait of the crate: the operations that the functions need, for `f32` and `f64`.
//!
//! Design point D1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
///
/// Units and range: the constants and conversions are unit-free numbers of the type; the
/// angle constants are in radians. Evaluation policy (D45): operations run in the type `T`
/// itself, so `f32` results carry `f32` rounding. Citation: none; the constants are the
/// mathematical values rounded to the type, and no source text was read.
///
/// ```
/// use ricemath_arch_geom::Float;
/// assert_eq!(<f32 as Float>::TWO, 2.0_f32);
/// assert_eq!(<f64 as Float>::HALF, 0.5_f64);
/// ```
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// The number pi.
    const PI: Self;
    /// pi / 2.
    const FRAC_PI_2: Self;
    /// 2 pi (a full turn).
    const TAU: Self;
    /// A quiet NaN.
    const NAN: Self;
    /// Positive infinity.
    const INFINITY: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    /// Use it to supply a constant in shared f32 and f64 code.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    ///
    /// # How it fits
    ///
    /// [`Float::to_f64`](crate::Float::to_f64) converts the other way. [`Float::from_u32`](crate::Float::from_u32) converts a count.
    /// For the idea behind it, see [single-precision format](https://en.wikipedia.org/wiki/Single-precision_floating-point_format).
    fn from_f64(v: f64) -> Self;
    /// The value nearest to `v`.
    /// Use it when a count must take part in a length or area calculation.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    ///
    /// # How it fits
    ///
    /// [`Float::to_count`](crate::Float::to_count) converts a whole-valued number back to a count. [`stair_layout`](crate::stair::stair_layout) and [`ramp_layout`](crate::ramp::ramp_layout) use counts in this way.
    /// For the idea behind it, see [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    fn from_u32(v: u32) -> Self;
    /// The value as `f64` (exact).
    /// Use it when the next tool needs f64.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    ///
    /// # How it fits
    ///
    /// It is the other half of [`Float::from_f64`](crate::Float::from_f64).
    /// For the idea behind it, see [double-precision format](https://en.wikipedia.org/wiki/Double-precision_floating-point_format).
    fn to_f64(self) -> f64;
    /// The absolute value.
    /// Use it when you need a distance without a direction.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    ///
    /// # How it fits
    ///
    /// Use it with [`Float::min`](crate::Float::min) and [`Float::max`](crate::Float::max) to compare sizes without regard to sign. [`Float::hypot`](crate::Float::hypot) also ignores signs.
    /// For the idea behind it, see [absolute value](https://en.wikipedia.org/wiki/Absolute_value).
    #[must_use]
    fn abs(self) -> Self;
    /// The smaller of two values (`other` when `self` is NaN).
    /// Use it to cap a value at an upper bound.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    ///
    /// # How it fits
    ///
    /// [`Float::max`](crate::Float::max) returns the larger number. Together they clamp a value to a range, as [`finite_overhang_shade`](crate::shade::finite_overhang_shade) does with a width.
    /// For the idea behind it, see [NaN](https://en.wikipedia.org/wiki/NaN).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The larger of two values (`other` when `self` is NaN).
    /// Use it to keep a value above a lower bound.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    ///
    /// # How it fits
    ///
    /// [`Float::min`](crate::Float::min) returns the smaller number. [`stair_layout`](crate::stair::stair_layout) uses `max` to make sure that there is at least one riser.
    /// For the idea behind it, see [NaN](https://en.wikipedia.org/wiki/NaN).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// The square root (libm).
    /// Use it when you need a square root in code that accepts either number type.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    ///
    /// # How it fits
    ///
    /// [`frustum_volume`](crate::volume::frustum_volume) uses it for the geometric mean of two areas. [`Float::hypot`](crate::Float::hypot) is the better choice for the long side of a right triangle.
    /// For the idea behind it, see [square root](https://en.wikipedia.org/wiki/Square_root).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `sqrt(self^2 + y^2)` without overflow or underflow of the squares (libm).
    /// Use it for a diagonal when you know the two side lengths.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    ///
    /// # How it fits
    ///
    /// Many functions use it. [`slope_factor`](crate::pitch::slope_factor) is `hypot(1, pitch)`. [`resultant_slope`](crate::ramp::resultant_slope) is `hypot` of two slopes.
    /// For the idea behind it, see [Pythagorean theorem](https://en.wikipedia.org/wiki/Pythagorean_theorem).
    #[must_use]
    fn hypot(self, y: Self) -> Self;
    /// The sine (libm).
    /// Use it to project a length in angle calculations.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    ///
    /// # How it fits
    ///
    /// [`Float::cos`](crate::Float::cos) gives the horizontal part. [`arc_from_radius_angle`](crate::arc::arc_from_radius_angle) and [`hip_valley_at_corner`](crate::roof::hip_valley_at_corner) use the sine.
    /// For the idea behind it, see [sine and cosine](https://en.wikipedia.org/wiki/Sine_and_cosine).
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine (libm).
    /// Use it to project a length in angle calculations.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    ///
    /// # How it fits
    ///
    /// [`Float::sin`](crate::Float::sin) gives the vertical part. [`hip_valley_at_corner`](crate::roof::hip_valley_at_corner) and [`shadow_angles`](crate::shade::shadow_angles) use the cosine.
    /// For the idea behind it, see [sine and cosine](https://en.wikipedia.org/wiki/Sine_and_cosine).
    #[must_use]
    fn cos(self) -> Self;
    /// The tangent (libm).
    /// Use it in angle calculations that need rise per unit run.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    ///
    /// # How it fits
    ///
    /// [`pitch_from_angle`](crate::pitch::pitch_from_angle) uses it after it checks that the angle is in range. [`Float::atan`](crate::Float::atan) undoes it.
    /// For the idea behind it, see [trigonometric functions](https://en.wikipedia.org/wiki/Trigonometric_functions).
    #[must_use]
    fn tan(self) -> Self;
    /// The arc tangent, in `(-pi/2, pi/2)` (libm).
    /// Use it when the horizontal direction is positive.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    ///
    /// # How it fits
    ///
    /// Use [`Float::atan2`](crate::Float::atan2) when the horizontal distance can be negative. [`ramp_layout`](crate::ramp::ramp_layout) uses `atan` for its slope angle.
    /// For the idea behind it, see [inverse trigonometric functions](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions).
    #[must_use]
    fn atan(self) -> Self;
    /// The angle of the point `(x, self)`, in `[-pi, pi]` (libm `atan2(self, x)`).
    /// Use it when the point can lie on either side of the origin.
    /// Units: caller's units; radians for angles. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    ///
    /// # How it fits
    ///
    /// [`pitch_angle`](crate::pitch::pitch_angle) and [`stair_layout`](crate::stair::stair_layout) use it to find a slope angle from a rise and a run.
    /// For the idea behind it, see [atan2](https://en.wikipedia.org/wiki/Atan2).
    #[must_use]
    fn atan2(self, x: Self) -> Self;
    /// The largest whole number not greater than the value (libm).
    /// Use it to find the whole amount that fits without exceeding a value.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    ///
    /// # How it fits
    ///
    /// [`Float::ceil`](crate::Float::ceil) rounds up instead. [`Float::to_count`](crate::Float::to_count) turns a whole-valued result into a count.
    /// For the idea behind it, see [floor and ceiling functions](https://en.wikipedia.org/wiki/Floor_and_ceiling_functions).
    #[must_use]
    fn floor(self) -> Self;
    /// The smallest whole number not less than the value (libm).
    /// Use it to find how many equal parts you need to cover a total.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    ///
    /// # How it fits
    ///
    /// [`stair_layout`](crate::stair::stair_layout), [`ramp_layout`](crate::ramp::ramp_layout) and [`stair_landings`](crate::stair_headroom::stair_landings) use it to round a count of steps, runs or flights up. [`Float::floor`](crate::Float::floor) rounds down.
    /// For the idea behind it, see [floor and ceiling functions](https://en.wikipedia.org/wiki/Floor_and_ceiling_functions).
    #[must_use]
    fn ceil(self) -> Self;
    /// The value as `u32` when it is a whole number in `[0, 16_777_216]` (exact in `f32` and
    /// Use it for step and run counts that both number types can store exactly.
    /// `f64`), else `None`. The stair and ramp rows use it for counts.
    /// Units: caller's units; radians for angles. Example: see `tests/`. Citation: none cited.
    ///
    /// # How it fits
    ///
    /// Use it after [`Float::ceil`](crate::Float::ceil) or [`Float::floor`](crate::Float::floor). [`Float::from_u32`](crate::Float::from_u32) converts a count the other way.
    /// For the idea behind it, see [integer](https://en.wikipedia.org/wiki/Integer).
    fn to_count(self) -> Option<u32>;
    /// True for NaN.
    /// Use it to detect NaN before you use a result.
    /// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    ///
    /// # How it fits
    ///
    /// [`Float::is_finite`](crate::Float::is_finite) also rejects infinity. The geometry functions use that test to reject bad input.
    /// For the idea behind it, see [NaN](https://en.wikipedia.org/wiki/NaN).
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    /// Use it to reject infinity and NaN.
    /// Units: caller's units; radians for angles. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
    ///
    /// # How it fits
    ///
    /// [`Float::is_nan`](crate::Float::is_nan) tests for NaN only. Call this method on a result before you use it, when your own code made it.
    /// For the idea behind it, see [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    fn is_finite(self) -> bool;
}

fn f64_to_f32(v: f64) -> f32 {
    let bits = v.to_bits();
    let sign = low_u32(bits >> 32) & 0x8000_0000;
    let exponent = (bits >> 52) & 0x7ff;
    let fraction = bits & 0x000f_ffff_ffff_ffff;
    let magnitude = match exponent {
        // Preserve the NaN sign and payload bits that fit, and quiet signaling NaNs.
        0x7ff => 0x7f80_0000 | low_u32(fraction >> 29) | u32::from(fraction != 0) << 22,
        0..=872 => 0,
        // Subnormals share a fixed exponent; the hidden bit becomes a fraction bit.
        873..=896 => low_u32(round_shift(fraction | (1 << 52), 926 - exponent)),
        897..=1150 => {
            // Adding the rounded significand carries into the exponent at a binade edge.
            (low_u32(exponent - 897) << 23) + low_u32(round_shift(fraction | (1 << 52), 29))
        }
        _ => 0x7f80_0000,
    };
    f32::from_bits(sign | magnitude)
}

/// Round a positive significand right by `shift` bits, ties to even (shift is 29..=53).
/// Units: caller's units; radians for angles. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
fn round_shift(significand: u64, shift: u64) -> u64 {
    let whole = significand >> shift;
    let remainder = significand & ((1 << shift) - 1);
    let half = 1 << (shift - 1);
    whole + u64::from(remainder > half || (remainder == half && whole & 1 != 0))
}

/// Read the low word of a bit pattern without a narrowing numeric cast.
/// Units: caller's units; radians for angles. Range: finite. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
fn low_u32(bits: u64) -> u32 {
    let [a, b, c, d, _, _, _, _] = bits.to_le_bytes();
    u32::from_le_bytes([a, b, c, d])
}

fn f64_to_f64(v: f64) -> f64 {
    v
}

/// The largest count that [`Float::to_count`] gives: 2^24, exact in `f32` and `f64`.
const MAX_COUNT: f64 = 16_777_216.0;

fn whole_to_u32(v: f64) -> u32 {
    // The caller guarantees a whole number in [0, 2^24]. Zero has no hidden bit.
    if v == 0.0 {
        return 0;
    }
    let bits = v.to_bits();
    let exponent = (bits >> 52) & 0x7ff;
    let significand = (bits & 0x000f_ffff_ffff_ffff) | (1 << 52);
    low_u32(significand >> (1075 - exponent))
}

/// `Some(v as u32)` for a whole number `v` in `[0, 2^24]`, else `None` (also for NaN).
/// Units: caller's units; radians for angles. Example: see `tests/`. Citation: none cited. Evaluated in `f32` or `f64`.
fn count_of(v: f64) -> Option<u32> {
    let whole = (0.0..=MAX_COUNT).contains(&v) && libm::floor(v).to_bits() == v.to_bits();
    whole.then(|| whole_to_u32(v))
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $from:path, $to:path, $sqrt:path, $sin:path, $cos:path, $tan:path, $atan:path, $atan2:path, $floor:path, $ceil:path, $hypot:path, $pi:expr, $half_pi:expr, $tau:expr) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = $pi;
            const FRAC_PI_2: Self = $half_pi;
            const TAU: Self = $tau;
            const NAN: Self = <$t>::NAN;
            const INFINITY: Self = <$t>::INFINITY;
            const EPSILON: Self = <$t>::EPSILON;
            const MAX: Self = <$t>::MAX;
            const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from(v)
            }
            #[inline]
            fn from_u32(v: u32) -> Self {
                $from(f64::from(v))
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self < other { self } else { other }
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self > other { self } else { other }
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn hypot(self, y: Self) -> Self {
                $hypot(self, y)
            }
            #[inline]
            fn sin(self) -> Self {
                $sin(self)
            }
            #[inline]
            fn cos(self) -> Self {
                $cos(self)
            }
            #[inline]
            fn tan(self) -> Self {
                $tan(self)
            }
            #[inline]
            fn atan(self) -> Self {
                $atan(self)
            }
            #[inline]
            fn atan2(self, x: Self) -> Self {
                $atan2(self, x)
            }
            #[inline]
            fn floor(self) -> Self {
                $floor(self)
            }
            #[inline]
            fn ceil(self) -> Self {
                $ceil(self)
            }
            #[inline]
            fn to_count(self) -> Option<u32> {
                count_of($to(self))
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

impl_float!(
    f32,
    u32,
    f64_to_f32,
    f64::from,
    libm::sqrtf,
    libm::sinf,
    libm::cosf,
    libm::tanf,
    libm::atanf,
    libm::atan2f,
    libm::floorf,
    libm::ceilf,
    libm::hypotf,
    core::f32::consts::PI,
    core::f32::consts::FRAC_PI_2,
    core::f32::consts::TAU
);
impl_float!(
    f64,
    u64,
    f64_to_f64,
    f64_to_f64,
    libm::sqrt,
    libm::sin,
    libm::cos,
    libm::tan,
    libm::atan,
    libm::atan2,
    libm::floor,
    libm::ceil,
    libm::hypot,
    core::f64::consts::PI,
    core::f64::consts::FRAC_PI_2,
    core::f64::consts::TAU
);

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn narrowing_rounds_adjacent_values_and_ties_to_even() {
        // Every finite binary32 exponent, including the zero/subnormal binade.
        for exponent in 0..255_u32 {
            for fraction in [0, 1, 2, 0x003f_ffff, 0x0040_0000, 0x007f_fffe, 0x007f_ffff] {
                let lower_bits = (exponent << 23) | fraction;
                if lower_bits == f32::MAX.to_bits() {
                    continue;
                }
                let lower = f64::from(f32::from_bits(lower_bits));
                let upper = f64::from(f32::from_bits(lower_bits + 1));
                let midpoint = lower.midpoint(upper);
                let tie_bits = lower_bits + (lower_bits & 1);
                for (input, expected) in [
                    (lower, lower_bits),
                    (upper, lower_bits + 1),
                    (f64::from_bits(midpoint.to_bits() - 1), lower_bits),
                    (midpoint, tie_bits),
                    (f64::from_bits(midpoint.to_bits() + 1), lower_bits + 1),
                ] {
                    assert_eq!(<f32 as Float>::from_f64(input).to_bits(), expected);
                    assert_eq!(
                        <f32 as Float>::from_f64(-input).to_bits(),
                        expected | 0x8000_0000
                    );
                }
            }
        }
    }

    #[test]
    fn narrowing_preserves_special_values_and_overflow_boundary() {
        let overflow_tie = f64::from(f32::MAX) + f64::from_bits(1126 << 52);
        for (input, expected) in [
            (0.0, 0),
            (-0.0, 0x8000_0000),
            (f64::from_bits(1), 0),
            (-f64::MIN_POSITIVE, 0x8000_0000),
            (
                f64::from_bits(overflow_tie.to_bits() - 1),
                f32::MAX.to_bits(),
            ),
            (overflow_tie, f32::INFINITY.to_bits()),
            (-overflow_tie, f32::NEG_INFINITY.to_bits()),
            (f64::MAX, f32::INFINITY.to_bits()),
            (f64::INFINITY, f32::INFINITY.to_bits()),
            (f64::NEG_INFINITY, f32::NEG_INFINITY.to_bits()),
            (f64::from_bits(0x7ff0_0000_0000_0001), 0x7fc0_0000),
            (f64::from_bits(0xfff8_2468_a000_0000), 0xffc1_2345),
        ] {
            assert_eq!(<f32 as Float>::from_f64(input).to_bits(), expected);
        }
    }

    #[test]
    fn counts_preserve_each_binary_boundary() {
        for exponent in 0..=24 {
            let count = 1_u32 << exponent;
            for value in [count - 1, count] {
                let input = f64::from(value);
                assert_eq!(Float::to_count(input), Some(value));
                assert_eq!(
                    Float::to_count(<f32 as Float>::from_u32(value)),
                    Some(value)
                );
                assert_eq!(Float::to_count(f64::from_bits(input.to_bits() + 1)), None);
            }
        }
        assert_eq!(Float::to_count(-0.0_f64), Some(0));
        assert_eq!(Float::to_count(-0.0_f32), Some(0));
        assert_eq!(Float::to_count(f64::NEG_INFINITY), None);
    }

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64).to_bits(), 2.0_f64.to_bits());
        assert_eq!(Float::sqrt(9.0_f32).to_bits(), 3.0_f32.to_bits());
        assert_eq!(Float::tan(0.0_f64).to_bits(), 0.0_f64.to_bits());
        assert_eq!(Float::hypot(3.0_f32, 4.0).to_bits(), 5.0_f32.to_bits());
        assert_eq!(Float::tan(0.0_f32).to_bits(), 0.0_f32.to_bits());
        assert_eq!(Float::floor(2.75_f64).to_bits(), 2.0_f64.to_bits());
        assert_eq!(Float::floor(-0.5_f32).to_bits(), (-1.0_f32).to_bits());
        assert_eq!(
            <f64 as Float>::FRAC_PI_2.to_bits(),
            (0.5 * core::f64::consts::PI).to_bits()
        );
        assert_eq!(
            <f32 as Float>::PI.to_bits(),
            core::f32::consts::PI.to_bits()
        );
        assert_eq!(Float::sin(0.0_f64).to_bits(), 0.0_f64.to_bits());
        assert_eq!(Float::cos(0.0_f32).to_bits(), 1.0_f32.to_bits());
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32).to_bits(), 2.5_f32.to_bits());
    }

    #[test]
    fn arc_tangents_ceil_and_tau() {
        assert_eq!(Float::atan(0.0_f64).to_bits(), 0.0_f64.to_bits());
        assert_eq!(Float::atan(0.0_f32).to_bits(), 0.0_f32.to_bits());
        assert_eq!(
            Float::atan2(1.0_f64, 1.0).to_bits(),
            core::f64::consts::FRAC_PI_4.to_bits()
        );
        assert_eq!(Float::atan2(0.0_f32, 1.0).to_bits(), 0.0_f32.to_bits());
        assert_eq!(Float::ceil(2.25_f64).to_bits(), 3.0_f64.to_bits());
        assert_eq!(Float::ceil(-0.5_f32).to_bits(), (-0.0_f32).to_bits());
        assert_eq!(
            <f64 as Float>::TAU.to_bits(),
            core::f64::consts::TAU.to_bits()
        );
        assert_eq!(
            <f32 as Float>::TAU.to_bits(),
            core::f32::consts::TAU.to_bits()
        );
    }

    #[test]
    fn counts() {
        assert_eq!(Float::to_count(0.0_f64), Some(0));
        assert_eq!(Float::to_count(16.0_f32), Some(16));
        assert_eq!(Float::to_count(16_777_216.0_f64), Some(16_777_216));
        assert_eq!(Float::to_count(16_777_217.0_f64), None);
        assert_eq!(Float::to_count(2.5_f64), None);
        assert_eq!(Float::to_count(-1.0_f32), None);
        assert_eq!(Float::to_count(f64::NAN), None);
        assert_eq!(Float::to_count(f32::INFINITY), None);
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1).to_bits(), 0.1_f32.to_bits());
        assert_eq!(
            <f32 as Float>::from_u32(16_777_217).to_bits(),
            16_777_216.0_f32.to_bits()
        );
        assert_eq!(Float::to_f64(0.5_f32).to_bits(), 0.5_f64.to_bits());
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(<f64 as Float>::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert_eq!(
            (<f64 as Float>::TWO * <f64 as Float>::HALF).to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(<f32 as Float>::MAX.to_bits(), f32::MAX.to_bits());
        assert_eq!(
            <f64 as Float>::MIN_POSITIVE.to_bits(),
            f64::MIN_POSITIVE.to_bits()
        );
        assert_eq!(<f64 as Float>::EPSILON.to_bits(), f64::EPSILON.to_bits());
        assert_eq!(Float::min(1.0_f64, 2.0).to_bits(), 1.0_f64.to_bits());
        assert_eq!(Float::max(1.0_f32, 2.0).to_bits(), 2.0_f32.to_bits());
        assert_eq!(<f64 as Float>::ZERO.to_bits(), 0);
        assert_eq!(<f32 as Float>::ONE.to_bits(), 1.0_f32.to_bits());
    }
}

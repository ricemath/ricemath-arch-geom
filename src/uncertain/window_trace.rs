//! Private traced evaluation of the window shading fraction with derivatives.
//! Each comparison is a numbered choice, so a side of a seam can be forced and its full gradient read.

use super::dual::D;
use super::{Context, Plan, Propagated, UncertainError};
use crate::float::Float;

/// Records or forces the choices of one evaluation.
pub(crate) struct Tr {
    forced: Option<u64>,
    bits: u64,
    n: u32,
}
impl Tr {
    fn pick(&mut self, natural: bool) -> bool {
        let chosen = match self.forced {
            Some(f) => (f >> self.n) & 1 == 1,
            None => natural,
        };
        if chosen {
            self.bits |= 1 << self.n;
        }
        self.n += 1;
        chosen
    }
    fn min<const N: usize>(&mut self, a: D<N>, b: D<N>) -> D<N> {
        if self.pick(a.value <= b.value) { a } else { b }
    }
    /// The plain `clamp_fraction`: below 0 gives 0, above 1 gives 1.
    fn fraction<const N: usize>(&mut self, x: D<N>) -> D<N> {
        let low = self.pick(x.value <= 0.0);
        let high = self.pick(x.value >= 1.0);
        if low {
            D::c(0.0)
        } else if high {
            D::c(1.0)
        } else {
            x
        }
    }
    /// `x.max(0).min(limit)`.
    fn clip<const N: usize>(&mut self, x: D<N>, limit: D<N>) -> D<N> {
        let low = self.pick(x.value < 0.0);
        let m = if low { D::c(0.0) } else { x };
        let high = self.pick(m.value > limit.value);
        if high { limit } else { m }
    }
}

/// Inputs of the window fraction, as derivative numbers.
pub(crate) struct Win<const N: usize> {
    pub(crate) projection: D<N>,
    pub(crate) gap: D<N>,
    pub(crate) far: D<N>,
    pub(crate) width: D<N>,
    pub(crate) height: D<N>,
    pub(crate) vertical: D<N>,
    pub(crate) horizontal: D<N>,
    /// Fin projection input (zero for a plate alone); the strip width is this times the tangent.
    pub(crate) fin: D<N>,
}

/// The shaded fraction of the window; the plain `Window::fraction` with offset 0.
pub(crate) fn fraction<const N: usize>(tr: &mut Tr, win: &Win<N>) -> D<N> {
    let half = D::c(0.5);
    let (p, g, w, h) = (win.projection, win.gap, win.width, win.height);
    let v = win.vertical.sin().over(win.vertical.cos());
    let sign = if win.horizontal.value < 0.0 {
        -1.0
    } else {
        1.0
    };
    let t = win
        .horizontal
        .sin()
        .over(win.horizontal.cos())
        .times(D::c(sign));
    let reach = p.times(v);
    let none = tr.pick(reach.value <= g.value);
    let plateau = tr.fraction(reach.minus(g).over(h));
    let flat = tr.pick(t.value == 0.0);
    let span = w.plus(win.far);
    let bottom = g.plus(h);
    let low = tr.min(p, bottom.over(v));
    let full_raw = span.minus(low.times(t));
    let full = tr.clip(full_raw, w);
    let end = tr.clip(span.minus(g.over(v).times(t)), w);
    // The strip start and the integral of the fraction up to it.
    let start_raw = w.minus(win.fin.times(t));
    let start = tr.clip(start_raw, w);
    let strip = w.minus(start);
    let left = tr.pick(start.value <= full.value);
    let upper_end = tr.pick(start.value < end.value);
    let upper = if upper_end { start } else { end };
    let shaded = |tr: &mut Tr, u: D<N>| {
        let m = tr.min(p, span.minus(u).over(t));
        tr.fraction(m.times(v).minus(g).over(h))
    };
    let s_full = shaded(tr, full);
    let s_upper = shaded(tr, upper);
    let integral = if none {
        D::c(0.0)
    } else if flat || left {
        plateau.times(start)
    } else {
        plateau.times(full).plus(
            upper
                .minus(full)
                .times(s_full.times(half).plus(s_upper.times(half))),
        )
    };
    tr.fraction(integral.plus(strip).over(w))
}

fn run_once<const N: usize>(
    eval: &dyn Fn(&mut Tr, [f64; N]) -> D<N>,
    raw: [f64; N],
    forced: Option<u64>,
) -> (D<N>, u64) {
    let mut tr = Tr {
        forced,
        bits: 0,
        n: 0,
    };
    let d = eval(&mut tr, raw);
    (d, tr.bits)
}

fn usable<const N: usize>(d: &D<N>) -> bool {
    d.value.is_finite() && d.gradient.iter().all(|g| g.is_finite())
}

fn at<const N: usize>(a: &[f64; N], i: usize) -> f64 {
    a.get(i).copied().unwrap_or(0.0)
}

/// The fixed part of one problem: inputs, their standard deviations and the evaluator.
pub(crate) struct Problem<'a, T, const N: usize> {
    pub(crate) nominal: T,
    pub(crate) values: [T; N],
    pub(crate) std_dev: [T; N],
    pub(crate) correlation: Option<[[T; N]; N]>,
    pub(crate) names: [&'static str; N],
    pub(crate) bounds: [(f64, f64); N],
    pub(crate) strict: bool,
    /// Index of the horizontal angle input, where `|tan|` has a corner.
    pub(crate) h_index: usize,
    pub(crate) eval: &'a dyn Fn(&mut Tr, [f64; N]) -> D<N>,
}

/// Calls `visit` with the points at plus or minus two standard deviations of the moving inputs
/// (all combinations when there are at most 10 of them, and each axis alone).
fn probes<const N: usize>(
    raw: [f64; N],
    sd: [f64; N],
    moving: &[usize],
    mut visit: impl FnMut([f64; N], usize),
) {
    let first = moving.first().copied().unwrap_or(0);
    if moving.len() <= 10 {
        for c in 0..(1_u32 << moving.len()) {
            let mut x = raw;
            for (k, &i) in moving.iter().enumerate() {
                let step = 2.0 * at(&sd, i);
                if let Some(cell) = x.get_mut(i) {
                    *cell += if (c >> k) & 1 == 1 { step } else { -step };
                }
            }
            visit(x, first);
        }
    }
    for &i in moving {
        for s in [-2.0, 2.0] {
            let mut x = raw;
            if let Some(cell) = x.get_mut(i) {
                *cell += s * at(&sd, i);
            }
            visit(x, i);
        }
    }
}

impl<T: Float, const N: usize> Problem<'_, T, N> {
    /// The gradient of the side with the largest standard deviation, and the first input that
    /// reaches a change of branch within two standard deviations.
    fn corners(
        &self,
        context: &Context<N>,
        d0: &D<N>,
        sig0: u64,
    ) -> ([f64; N], Option<&'static str>) {
        let raw = self.values.map(Float::to_f64);
        let sd = self.std_dev.map(Float::to_f64);
        let mut moving = [0_usize; N];
        let mut count = 0;
        for i in 0..N {
            if at(&sd, i) > 0.0 {
                if let Some(cell) = moving.get_mut(count) {
                    *cell = i;
                }
                count += 1;
            }
        }
        let moving = moving.get(..count).unwrap_or(&[]);
        let mut gradient = d0.gradient;
        let mut best = context.sigma(gradient);
        let mut warn = None;
        probes(raw, sd, moving, |x, who| {
            let (dx, sig) = run_once(self.eval, x, None);
            if !usable(&dx) || sig == sig0 {
                return;
            }
            let (side, _) = run_once(self.eval, raw, Some(sig));
            if !usable(&side) {
                return;
            }
            warn = warn.or(self.names.get(who).copied());
            let u = context.sigma(side.gradient);
            if u > best {
                best = u;
                gradient = side.gradient;
            }
        });
        (gradient, warn)
    }

    /// True when the slope with respect to the horizontal angle depends on the direction.
    fn kink(&self) -> bool {
        let raw = self.values.map(Float::to_f64);
        let sd = at(&self.std_dev.map(Float::to_f64), self.h_index);
        let h = at(&raw, self.h_index);
        if !(h == 0.0 || (sd > 0.0 && h.abs() <= 2.0 * sd)) {
            return false;
        }
        let slope = |shift: f64| {
            let mut x = raw;
            if let Some(cell) = x.get_mut(self.h_index) {
                *cell = shift;
            }
            at(&run_once(self.eval, x, None).0.gradient, self.h_index)
        };
        let (a, b) = (slope(1e-9), slope(-1e-9));
        (a - b).abs() > 1e-9 * (1.0 + a.abs() + b.abs())
    }
}

/// Shared driver: full gradient of the active side, corners at choice changes, no slope at 0.
pub(crate) fn drive<T: Float, const N: usize>(
    problem: &Problem<'_, T, N>,
) -> Result<Propagated<T, N>, UncertainError> {
    let context = Context::new(
        problem.values,
        problem.std_dev,
        problem.correlation,
        problem.names,
        problem.bounds,
    )?;
    let raw = problem.values.map(Float::to_f64);
    let (d0, sig0) = run_once(problem.eval, raw, None);
    let (mut gradient, warn) = problem.corners(&context, &d0, sig0);
    // Nested rather than a let chain, which Rust 1.85 does not accept.
    if problem.kink() {
        if let Some(cell) = gradient.get_mut(problem.h_index) {
            *cell = f64::NAN;
        }
    }
    let h_index = problem.h_index;
    Plan {
        nominal: problem.nominal,
        values: problem.values,
        std_dev: problem.std_dev,
        correlation: problem.correlation,
        names: problem.names,
        bounds: problem.bounds,
        gradient,
        extra_warning: warn,
        reasons: core::array::from_fn(|i| {
            if i == h_index {
                "horizontal_angle has no single slope near 0"
            } else {
                "input has no finite single slope here"
            }
        }),
        strict: problem.strict,
    }
    .run()
}

//! Private forward derivatives of smooth expressions; branches are handled by each wrapper.

#[derive(Clone, Copy)]
pub(crate) struct D<const N: usize> {
    pub(crate) value: f64,
    pub(crate) gradient: [f64; N],
}
impl<const N: usize> D<N> {
    pub(crate) fn c(value: f64) -> Self {
        Self {
            value,
            gradient: [0.0; N],
        }
    }
    pub(crate) fn inputs(values: [f64; N]) -> [Self; N] {
        let mut i = 0;
        values.map(|value| {
            let result = Self {
                value,
                gradient: core::array::from_fn(|j| f64::from(i == j)),
            };
            i += 1;
            result
        })
    }
    pub(crate) fn plus(self, rhs: Self) -> Self {
        Self {
            value: self.value + rhs.value,
            gradient: core::array::from_fn(|i| {
                self.gradient.get(i).copied().unwrap_or(0.0)
                    + rhs.gradient.get(i).copied().unwrap_or(0.0)
            }),
        }
    }
    pub(crate) fn neg(self) -> Self {
        Self {
            value: -self.value,
            gradient: self.gradient.map(|x| -x),
        }
    }
    pub(crate) fn minus(self, rhs: Self) -> Self {
        self.plus(rhs.neg())
    }
    pub(crate) fn times(self, rhs: Self) -> Self {
        let mut grad = self.gradient;
        for (g, r) in grad.iter_mut().zip(rhs.gradient) {
            *g = *g * rhs.value + self.value * r;
        }
        Self {
            value: self.value * rhs.value,
            gradient: grad,
        }
    }
    pub(crate) fn over(self, rhs: Self) -> Self {
        let value = self.value / rhs.value;
        let mut grad = self.gradient;
        for (g, r) in grad.iter_mut().zip(rhs.gradient) {
            *g = (*g - value * r) / rhs.value;
        }
        Self {
            value,
            gradient: grad,
        }
    }
    pub(crate) fn sin(self) -> Self {
        Self {
            value: libm::sin(self.value),
            gradient: self.gradient.map(|g| g * libm::cos(self.value)),
        }
    }
    pub(crate) fn cos(self) -> Self {
        Self {
            value: libm::cos(self.value),
            gradient: self.gradient.map(|g| -g * libm::sin(self.value)),
        }
    }
    pub(crate) fn hypot(self, rhs: Self) -> Self {
        let value = libm::hypot(self.value, rhs.value);
        let mut grad = self.gradient;
        for (g, r) in grad.iter_mut().zip(rhs.gradient) {
            *g = *g * (self.value / value) + r * (rhs.value / value);
        }
        Self {
            value,
            gradient: grad,
        }
    }
    pub(crate) fn atan2(self, rhs: Self) -> Self {
        let scale = self.value.abs().max(rhs.value.abs());
        let x = rhs.value / scale;
        let y = self.value / scale;
        let norm = x * x + y * y;
        let mut grad = self.gradient;
        for (g, r) in grad.iter_mut().zip(rhs.gradient) {
            *g = (*g * x - r * y) / norm / scale;
        }
        Self {
            value: libm::atan2(self.value, rhs.value),
            gradient: grad,
        }
    }
    pub(crate) fn atan(self) -> Self {
        self.atan2(Self::c(1.0))
    }
}

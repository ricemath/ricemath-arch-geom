//! Batch lanes retain scalar bits and errors; length faults leave output unchanged.
mod common;
use ricemath_arch_geom::{
    BatchError, Error, Float, average_end_area_volume, average_end_area_volume_batch, batch_kernel,
    cone_frustum_volume, cone_frustum_volume_batch, frustum_volume, frustum_volume_batch,
    prismoidal_volume, prismoidal_volume_batch, spherical_cap_volume, spherical_cap_volume_batch,
};

trait Bits: Float {
    fn bits(self) -> u64;
}
impl Bits for f64 {
    fn bits(self) -> u64 {
        self.to_bits()
    }
}
impl Bits for f32 {
    fn bits(self) -> u64 {
        u64::from(self.to_bits())
    }
}

fn equal<T: Bits>(got: Result<T, Error>, want: Result<T, Error>) {
    match (got, want) {
        (Ok(a), Ok(b)) => assert_eq!(a.bits(), b.bits()),
        (a, b) => assert_eq!(a, b),
    }
}

type Batch<T, const N: usize> = fn([&[T]; N], &mut [Result<T, Error>]) -> Result<(), BatchError>;

fn run<T: Bits, const N: usize>(
    batch: Batch<T, N>,
    inputs: &[Vec<T>; N],
    n: usize,
) -> Vec<Result<T, Error>> {
    let mut output = vec![Err(Error::NotFinite); n];
    assert_eq!(
        batch(inputs.each_ref().map(Vec::as_slice), &mut output),
        Ok(())
    );
    output
}

fn check<T: Bits, const N: usize>(
    name: &str,
    names: [&'static str; N],
    scalar: fn([T; N]) -> Result<T, Error>,
    batch: Batch<T, N>,
) {
    common::replay::<T, _>(name, "-", |c| {
        let args = core::array::from_fn(|i| c.arg(i));
        for n in [0, 1, 63, 64, 65, 200] {
            let inputs: [Vec<T>; N] = args.map(|v| vec![v; n]);
            for result in run(batch, &inputs, n) {
                equal(result, scalar(args));
            }
        }
        run(batch, &args.map(|v| vec![v]), 1).into_iter().collect()
    });
    // Each argument and each side of a chunk boundary can fail alone.
    for arg in 0..N {
        for bad in [f64::NAN, f64::INFINITY, -1.0, -0.0, f64::MAX] {
            for lane in [0, 63, 64, 65, 199] {
                let mut inputs = [(); N].map(|()| vec![T::ONE; 200]);
                inputs[arg][lane] = T::from_f64(bad);
                for (i, got) in run(batch, &inputs, 200).into_iter().enumerate() {
                    equal(got, scalar(core::array::from_fn(|j| inputs[j][i])));
                }
            }
        }
    }
    // Vary each input length and then the output length, on both sides of equality.
    for arg in 0..=N {
        for len in [0, 1, 3] {
            let mut inputs = [(); N].map(|()| vec![T::ONE; 2]);
            let n = if arg == N {
                len
            } else {
                inputs[arg].resize(len, T::ONE);
                2
            };
            let mut output = vec![Ok(T::from_u32(17)); n];
            assert_eq!(
                batch(inputs.each_ref().map(Vec::as_slice), &mut output),
                Err(BatchError {
                    name: names[if arg == N { 0 } else { arg }],
                    expected: n,
                    actual: if arg == N { 2 } else { len },
                })
            );
            assert_eq!(output, vec![Ok(T::from_u32(17)); n]);
        }
    }
}

fn all<T: Bits>() {
    // The same adapter builds scalar and batch calls from the declared argument order.
    macro_rules! case {
        ($scalar:ident, $batch:ident, $($arg:ident),+) => {
            check::<T, _>(stringify!($scalar), [$(stringify!($arg)),+],
                |[$($arg),+]| $scalar($($arg),+),
                |[$($arg),+], out| $batch($($arg),+, out));
        };
    }
    case!(
        prismoidal_volume,
        prismoidal_volume_batch,
        a1,
        am,
        a2,
        length
    );
    case!(
        average_end_area_volume,
        average_end_area_volume_batch,
        a1,
        a2,
        length
    );
    case!(frustum_volume, frustum_volume_batch, a1, a2, height);
    case!(
        cone_frustum_volume,
        cone_frustum_volume_batch,
        r1,
        r2,
        height
    );
    case!(
        spherical_cap_volume,
        spherical_cap_volume_batch,
        radius,
        height
    );
}

#[test]
fn scalar_bits_errors_and_lengths_f64_and_f32() {
    assert_eq!(batch_kernel(), "scalar");
    all::<f64>();
    all::<f32>();
}

//! Batch lanes retain scalar bits and errors; length faults leave output unchanged.
mod common;
use ag::{BatchError, Error, Float};
use ricemath_arch_geom as ag;

type Results<T> = Vec<Result<T, Error>>;
type Batch<T, const N: usize> = fn([&[T]; N], &mut [Result<T, Error>]) -> Result<(), BatchError>;

fn run<T: Float, const N: usize>(f: Batch<T, N>, args: &[Vec<T>; N], n: usize) -> Results<T> {
    let mut output = vec![Err(Error::NotFinite); n];
    f(args.each_ref().map(Vec::as_slice), &mut output).unwrap();
    output
}

fn check<T: Float, const N: usize>(
    name: &str,
    names: [&'static str; N],
    scalar: fn([T; N]) -> Result<T, Error>,
    batch: Batch<T, N>,
    bits: fn(T) -> u64,
) {
    common::replay::<T, _>(name, "-", |c| {
        let args = core::array::from_fn(|i| c.arg(i));
        for n in [0, 1, 63, 64, 65, 200] {
            let inputs: [Vec<T>; N] = args.map(|v| vec![v; n]);
            for result in run(batch, &inputs, n) {
                assert_eq!(result.map(bits), scalar(args).map(bits));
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
                    let want = scalar(core::array::from_fn(|j| inputs[j][i]));
                    assert_eq!(got.map(bits), want.map(bits));
                }
            }
        }
    }
    // Mixed lanes cover vector widths, tails, subnormals and separate rounding.
    for n in [2, 3, 4, 5, 7, 8, 9, 67] {
        let samples = [
            0.0,
            -0.0,
            0.1,
            1.0,
            1.000_000_119_209_289_6,
            f64::MIN_POSITIVE,
            f64::from_bits(1),
            f64::MAX,
            f64::NAN,
            f64::from(f32::from_bits(1)),
            f64::from(f32::MIN_POSITIVE),
        ];
        let inputs = core::array::from_fn(|arg| {
            (0..n)
                .map(|lane| T::from_f64(samples[(lane + arg * 3) % samples.len()]))
                .collect::<Vec<_>>()
        });
        for (lane, got) in run(batch, &inputs, n).into_iter().enumerate() {
            let want = scalar(core::array::from_fn(|arg| inputs[arg][lane]));
            assert_eq!(got.map(bits), want.map(bits));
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

fn all<T: Float>(bits: fn(T) -> u64) {
    macro_rules! cases {
        ($($n:literal: $scalar:ident => $batch:ident($($arg:ident),+);)+) => {$(
            check::<T, $n>(stringify!($scalar), [$(stringify!($arg)),+],
                |[$($arg),+]| ag::$scalar($($arg),+),
                |[$($arg),+], out| ag::$batch($($arg),+, out), bits);
        )+};
    }
    cases! {
        4: prismoidal_volume => prismoidal_volume_batch(a1, am, a2, length);
        3: average_end_area_volume => average_end_area_volume_batch(a1, a2, length);
        3: frustum_volume => frustum_volume_batch(a1, a2, height);
        3: cone_frustum_volume => cone_frustum_volume_batch(r1, r2, height);
        2: spherical_cap_volume => spherical_cap_volume_batch(radius, height);
    }
}

#[test]
fn scalar_bits_errors_and_lengths_f64_and_f32() {
    #[cfg(not(feature = "simd"))]
    assert_eq!(ag::batch_kernel(), "scalar");
    all::<f64>(f64::to_bits);
    all::<f32>(|v| u64::from(v.to_bits()));
}

#[cfg(feature = "simd")]
#[test]
fn simd_kernel_has_scalar_bits_and_forced_scalar_passes() {
    // Both kernels are compared with the scalar function inside `all`.
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    let want = if std::is_x86_feature_detected!("avx2") {
        "avx2"
    } else {
        "scalar"
    };
    #[cfg(target_arch = "aarch64")]
    let want = "neon";
    #[cfg(not(any(target_arch = "aarch64", all(target_arch = "x86_64", feature = "std"))))]
    let want = "scalar";
    ag::batch::force_scalar(false);
    assert_eq!(ag::batch_kernel(), want);
    all::<f64>(f64::to_bits);
    all::<f32>(|v| u64::from(v.to_bits()));
    ag::batch::force_scalar(true);
    assert_eq!(ag::batch_kernel(), "scalar");
    all::<f64>(f64::to_bits);
    all::<f32>(|v| u64::from(v.to_bits()));
    ag::batch::force_scalar(false);
}

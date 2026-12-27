# Batch volume benchmarks

Measured on 2026-12-27. Processor family: Intel Xeon E5 v4 (Broadwell),
model E5-2699 v4. Architecture: x86-64. Selected kernel: AVX2.
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25).
The command uses Cargo's release profile, with the default target settings.
No extra compiler flags were set.

Repeat from the repository root on an AVX2 or AArch64 NEON processor:

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --bench batch --features simd -- --ignored --nocapture
```

The program uses the standard test harness. It needs no new dependency.
The timing test is ignored during normal tests. It reports the selected kernel.
It stops if the processor selects only the scalar kernel.

Each cell is nanoseconds per element. A smaller value is better.
Each time is the median of five samples after one warm-up call.
Each sample processes at least 2,000,000 elements through repeated calls.
Input values cycle from 1 to 1.75 in steps of 1/128 for each argument.
All inputs are valid and all results are finite.
Input and output allocation takes place before timing.
The scalar loop and both batch paths use the same input slices and output format.
Each timed call passes its inputs and outputs through `black_box`.
The scalar batch uses `force_scalar(true)`. The SIMD batch uses normal dispatch.
The program checks both batch outputs against scalar result bits before timing.
The checks and the switch between kernels are outside the timed samples.
These numbers do not measure error paths, allocation or application work.

| Function | Type | Elements | Scalar loop | Scalar batch | SIMD batch |
|---|---|---|---|---|---|
| `prismoidal_volume` | f32 | 64 | 38.344 | 37.803 | 6.556 |
| `prismoidal_volume` | f32 | 1000 | 38.470 | 36.130 | 5.400 |
| `prismoidal_volume` | f32 | 100000 | 59.499 | 47.061 | 17.132 |
| `average_end_area_volume` | f32 | 64 | 15.627 | 13.091 | 10.290 |
| `average_end_area_volume` | f32 | 1000 | 13.833 | 12.896 | 9.794 |
| `average_end_area_volume` | f32 | 100000 | 14.205 | 12.928 | 10.828 |
| `frustum_volume` | f32 | 64 | 28.681 | 24.222 | 9.996 |
| `frustum_volume` | f32 | 1000 | 28.771 | 24.991 | 10.055 |
| `frustum_volume` | f32 | 100000 | 29.430 | 25.190 | 10.904 |
| `cone_frustum_volume` | f32 | 64 | 27.273 | 26.943 | 9.696 |
| `cone_frustum_volume` | f32 | 1000 | 29.125 | 27.759 | 11.019 |
| `cone_frustum_volume` | f32 | 100000 | 31.755 | 29.469 | 14.694 |
| `spherical_cap_volume` | f32 | 64 | 22.555 | 22.786 | 6.900 |
| `spherical_cap_volume` | f32 | 1000 | 22.561 | 23.947 | 6.846 |
| `spherical_cap_volume` | f32 | 100000 | 23.971 | 24.484 | 7.062 |
| `prismoidal_volume` | f64 | 64 | 17.706 | 16.730 | 6.254 |
| `prismoidal_volume` | f64 | 1000 | 16.115 | 14.520 | 5.709 |
| `prismoidal_volume` | f64 | 100000 | 19.553 | 17.172 | 5.459 |
| `average_end_area_volume` | f64 | 64 | 12.736 | 11.583 | 9.326 |
| `average_end_area_volume` | f64 | 1000 | 12.605 | 10.901 | 10.598 |
| `average_end_area_volume` | f64 | 100000 | 15.100 | 12.826 | 12.688 |
| `frustum_volume` | f64 | 64 | 17.283 | 15.376 | 14.501 |
| `frustum_volume` | f64 | 1000 | 18.093 | 13.791 | 12.925 |
| `frustum_volume` | f64 | 100000 | 15.602 | 14.872 | 14.934 |
| `cone_frustum_volume` | f64 | 64 | 14.663 | 14.132 | 10.051 |
| `cone_frustum_volume` | f64 | 1000 | 17.175 | 13.718 | 11.733 |
| `cone_frustum_volume` | f64 | 100000 | 15.211 | 14.543 | 12.865 |
| `spherical_cap_volume` | f64 | 64 | 12.442 | 16.050 | 6.163 |
| `spherical_cap_volume` | f64 | 1000 | 15.700 | 11.660 | 5.482 |
| `spherical_cap_volume` | f64 | 100000 | 12.123 | 12.182 | 5.747 |

Cause. The old AVX2 code called a small kernel for each group of 4 or 8 elements. It copied
the inputs into arrays, chose the operation with a string compare, and passed the vectors through
memory. After the repair each kernel is one function with `#[target_feature(enable = "avx2")]`.
It holds the whole loop, loads the input slices directly, and chooses the operation at compile
time. One vector compare and a mask check a full group. The scalar function runs only for a lane
with an invalid input or a non-finite result, so the result bits do not change.
There is no fused multiply-add and the order of the operations is unchanged.

All five volume functions keep the AVX2 path for f32 and for f64. In the median of five runs, each
one is faster than the scalar loop at 1000 elements. `frustum_volume` and `average_end_area_volume`
for f64 are close to the scalar batch, because the square root and the memory writes limit them.
The scalar loop and scalar batch times can differ by a few percent between runs, because the machine
is shared. The NEON kernel is not changed and not measured here. Repeat the command on AArch64
to measure NEON.


SIMD batch before and after the repair, in nanoseconds per element at 1000 elements:

| Kernel | Type | SIMD before | SIMD after |
|---|---|---|---|
| prismoidal_volume | f32 | 20.555 | 5.400 |
| average_end_area_volume | f32 | 17.002 | 9.794 |
| frustum_volume | f32 | 17.847 | 10.055 |
| cone_frustum_volume | f32 | 17.940 | 11.019 |
| spherical_cap_volume | f32 | 13.264 | 6.846 |
| prismoidal_volume | f64 | 17.692 | 5.709 |
| average_end_area_volume | f64 | 13.724 | 10.598 |
| frustum_volume | f64 | 20.133 | 12.925 |
| cone_frustum_volume | f64 | 18.896 | 11.733 |
| spherical_cap_volume | f64 | 11.854 | 5.482 |

To check the table format and the README feature text without timing:

```sh
nice -n 10 cargo test --offline --locked -j 2 --bench batch
```

The two checks are `benchmark_document_has_all_measurements_and_repeat_command`
and `readme_explains_simd_and_equal_bits` in `benches/batch.rs`.
The gate runs them with and without `simd`.

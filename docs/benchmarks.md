# Batch volume benchmarks

Measured on 2026-12-14. Processor family: Intel Xeon E5 v4 (Broadwell),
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
| `prismoidal_volume` | f32 | 64 | 36.339 | 34.865 | 21.418 |
| `prismoidal_volume` | f32 | 1000 | 33.524 | 43.512 | 20.555 |
| `prismoidal_volume` | f32 | 100000 | 38.426 | 43.844 | 27.400 |
| `average_end_area_volume` | f32 | 64 | 14.102 | 12.257 | 18.067 |
| `average_end_area_volume` | f32 | 1000 | 13.543 | 11.961 | 17.002 |
| `average_end_area_volume` | f32 | 100000 | 15.660 | 11.636 | 19.336 |
| `frustum_volume` | f32 | 64 | 27.189 | 26.870 | 17.297 |
| `frustum_volume` | f32 | 1000 | 27.400 | 23.684 | 17.847 |
| `frustum_volume` | f32 | 100000 | 30.505 | 29.571 | 23.103 |
| `cone_frustum_volume` | f32 | 64 | 27.206 | 29.107 | 17.831 |
| `cone_frustum_volume` | f32 | 1000 | 25.291 | 26.715 | 17.940 |
| `cone_frustum_volume` | f32 | 100000 | 27.448 | 28.753 | 19.427 |
| `spherical_cap_volume` | f32 | 64 | 20.323 | 20.810 | 14.196 |
| `spherical_cap_volume` | f32 | 1000 | 19.418 | 19.348 | 13.264 |
| `spherical_cap_volume` | f32 | 100000 | 21.791 | 23.796 | 19.879 |
| `prismoidal_volume` | f64 | 64 | 17.181 | 15.345 | 19.333 |
| `prismoidal_volume` | f64 | 1000 | 17.143 | 13.374 | 17.692 |
| `prismoidal_volume` | f64 | 100000 | 8.575 | 12.738 | 12.713 |
| `average_end_area_volume` | f64 | 64 | 11.092 | 8.562 | 15.311 |
| `average_end_area_volume` | f64 | 1000 | 10.286 | 10.645 | 13.724 |
| `average_end_area_volume` | f64 | 100000 | 10.649 | 7.012 | 14.308 |
| `frustum_volume` | f64 | 64 | 7.603 | 14.666 | 27.639 |
| `frustum_volume` | f64 | 1000 | 14.717 | 15.127 | 20.133 |
| `frustum_volume` | f64 | 100000 | 12.346 | 12.485 | 24.233 |
| `cone_frustum_volume` | f64 | 64 | 17.016 | 11.341 | 18.477 |
| `cone_frustum_volume` | f64 | 1000 | 12.358 | 17.445 | 18.896 |
| `cone_frustum_volume` | f64 | 100000 | 15.525 | 11.372 | 20.127 |
| `spherical_cap_volume` | f64 | 64 | 10.739 | 6.014 | 12.158 |
| `spherical_cap_volume` | f64 | 1000 | 6.955 | 10.492 | 11.854 |
| `spherical_cap_volume` | f64 | 100000 | 8.497 | 7.820 | 11.996 |

SIMD does not give a gain for every function or size in this run.
Some AVX2 times exceed both scalar times. The gain is smaller than the lane count
might suggest. These measurements include batch checks and output writes.
They do not isolate vector arithmetic. Scheduling and processor load can change the times.
No NEON time was measured here. Repeat the command on AArch64 to measure NEON.

To check the table format and the README feature text without timing:

```sh
nice -n 10 cargo test --offline --locked -j 2 --bench batch
```

The two checks are `benchmark_document_has_all_measurements_and_repeat_command`
and `readme_explains_simd_and_equal_bits` in `benches/batch.rs`.
The gate runs them with and without `simd`.

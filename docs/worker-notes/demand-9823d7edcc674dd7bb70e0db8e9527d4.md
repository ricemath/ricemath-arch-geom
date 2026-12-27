Start: read docs/benchmarks.md and src/simd, find cause of slow SIMD batches, repair or drop AVX2 path.
Rewrote x86_64.rs: whole loop in one avx2 kernel, const OP, direct loads. Next: build, test bits, bench.
x86_64 kernel compiles+clippy clean. Next: run tests (simd) and bench.

Start: read docs/benchmarks.md and src/simd, find cause of slow SIMD batches, repair or drop AVX2 path.
Rewrote x86_64.rs: whole loop in one avx2 kernel, const OP, direct loads. Next: build, test bits, bench.
x86_64 kernel compiles+clippy clean. Next: run tests (simd) and bench.
- 2026-12-27T23:17:26Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: docs/worker-notes/demand-9823d7edcc674dd7bb70e0db8e9527d4.md, src/simd/x86_64.rs.
Done: kernel rewritten, bench table/docs/README/CHANGELOG updated, batch tests green. Aarch64 untouched.

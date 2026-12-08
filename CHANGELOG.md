# Changelog

## Unreleased

- Python wheel built by maturin: the abi3 pyo3 module `pyrmatharchgeom._native_pyo3` is used first, with the ctypes layer as fallback; the gate installs the wheel in a fresh virtual environment and replays the fixtures (not published).

- Python ctypes package with f64/f32 calls, typed errors, equal-bit fixture and thread tests, and a checked example in `docs/python.md` (not published, no wheel).

- WebAssembly module and private JavaScript wrapper with f64/f32 calls, typed errors, fixture replay and a gate-checked example in `docs/wasm.md` (not published).

- C library `capi/` (24 functions in f64 and f32, with the bits of the Rust result, stateless error codes, caller-owned error details, generated header `capi/include/ricemath_archgeom.h`, `no_std` static library, not published).

## 0.1.0 (not yet published)

- Architectural geometry for `f32` and `f64`, without allocation or unsafe code;
  `no_std` without default features, with `libm` as the only dependency.
- Shared `Float` and `Error` API and crate-root re-exports of every geometry item.
- Roof pitch angles, inverse pitch, slope factors and common rafter lengths.
- Straight stair layouts and riser, tread and step-sum checks against caller limits.
- Equal-run ramp layouts with landings and checks against caller limits.
- Simple polygon area, signed area, perimeter, centroid and volume under a plane.
- Prismoidal, average-end-area, pyramid-frustum, cone-frustum and spherical-cap volumes.
- Hip and valley geometry over a square corner, roof plane and gable end areas.
- Sun shadow angles, overhang shade and projection, and fin shade.
- Circular arc geometry from chord and rise or radius and angle.
- Specs and generated `f64`/`f32` fixtures checked against mpmath routes O and S,
  numpy route X, and Rust property tests (route P).
- Deterministic [validation report](docs/validation-report.json): per-function replay counts,
  error rows, route X rows and largest route O error in units of `EPSILON * scale`.
- Gate with lint standard v1, fixture integrity, spec coverage and Rust checks;
  owner release checklist. Publication remains disabled until the owner releases it.

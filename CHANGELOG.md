# Release notes

## 0.1.1 — 2026-12-08

- Rust release 0.1.1 provides the building geometry calculations for `f32` and `f64`.
- JavaScript and TypeScript users can install `@ricemath/arch-geom` from npm.
  Its 0.1.1 release was published on 2026-12-10.
  The package runs the Rust calculations through WebAssembly in Node and browsers.
- Python users can install `pyrmatharchgeom` from PyPI.
  Its 0.1.1 release was published on 2026-12-13.
  Platform wheels use the native module first, with the ctypes interface as a fallback.
- The C library offers `f64` and `f32` calls with caller-owned error details.
  Build it from a checkout with the steps in [the C guide](docs/c-api.md).
- Go, Perl, MATLAB and Octave, and Excel support is available in this repository.
  Build from a checkout with the [Go](docs/go.md), [Perl](docs/perl.md),
  [MATLAB and Octave](docs/matlab.md), or [Excel](docs/excel.md) guide.
  Go has no released package yet, so `go get` is not available.

## 0.1.0 — 2026-12-07

- First Rust release of `ricemath-arch-geom`.
- Find roof pitch angles, slope factors and common rafter lengths.
- Lay out straight stairs with equal step heights.
  Check step height, tread depth and step sum against limits you supply.
- Lay out equal ramp runs with level landings between them.
  Check slope and rise against limits you supply.
- Find polygon area, perimeter and balance point, or volume below a sloping plane.
- Find volumes from end and middle areas, or from cone, pyramid and sphere dimensions.
- Find hip and valley lengths above a right-angle corner, roof surface area and gable area.
- Find sun shadow angles, window shade from overhangs and fins, and required overhang reach.
- Find circular arc size from chord and rise, or from radius and angle.
- Choose `f32` or `f64` numbers and your own length unit.
  Angles use radians. The library supplies no building or design limits.
- Use the library without memory allocation.
  Disable default features for `no_std` use; `libm` is the only dependency.

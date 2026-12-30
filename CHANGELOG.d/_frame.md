# Release notes

## GitHub gate image (unreleased)

<!-- parts -->
- The GitHub check runs with corrected tool versions.

## Review gate scope (unreleased)

- A review that sets SKYBUILD_REVIEW_BASE runs only the gate steps of the languages that the change touches; the merge gate runs every step.

## Language pages (unreleased)

- The MATLAB and Octave page closes each code block on its own line, so the text after the examples reads as text. The page check finds a block that does not close, a closing fence with text after it, and a page that ends in an open block.
- New pages for Kotlin, PHP, Swift and Visual Basic say that each package is in preparation and name the page to use now.
## SIMD batch speed (unreleased)

- The AVX2 batch kernels are one function for each float type, with the whole loop inside. Each is faster than the scalar loop at 1000 elements. Result bits are unchanged. `docs/benchmarks.md` has the times before and after.

## C library names (unreleased)

- The C shared library no longer points to its build folder on macOS and Linux, so a program that links with it starts on another machine.

## Licence notices (unreleased)

- `NOTICE` holds the licence texts of the crates that compiled packages contain (written by `tools/third_party_notices.py`, checked by the gate). The wheel, the npm package and the C archive carry `NOTICE`. libm is MIT only.

## Minimum Rust version (unreleased)

- The core crate and the C API build with Rust 1.85.0, the `rust-version` in Cargo.toml. Code that needed
  let chains, `_` as a const generic argument or other newer forms now uses the older forms; results are unchanged.
- `tools/gate.sh` runs `cargo check --lib` with that toolchain when it is installed (required when `CI=true`).

## Language bindings (unreleased)

- Rust: new module `whole_task` (not re-exported at the crate root) with `stair_design` (layout, check, `all_ok` and opening start of one stair), `roof_areas` and `roof_areas_u` (areas and lengths of a gable or hip roof over a rectangle house). Oracle generator `tools/oracle/gen_whole_task.py`; `tools/oracle/gen_uncertainty_scope.py` no longer lists the `_u` and `_propagate` forms as separate names. The other languages do not have these functions yet.

- Release CI: the native and Alpine jobs run all tests of the C package (`cargo test --release --locked -p ricemath-arch-geom-capi`), not a named list, so `whole_task_exports`, `c_release_measured`, `c_release_workflow` and `release_ci_package` now run on each platform. `release_ci_package.rs` fails when a capi test file is in no job and has no `# capi-test-exception:` line with a reason. No file is excepted.

- Gate and release CI: the crate package is tested as a user gets it (unpacked in a new folder, no python3, node or git). `include` in `Cargo.toml` leaves out the tests that read the repository or start another program; they still run in the gate. `.github/cross.toml` is new.
- Gate: the Ada gnatcheck step puts `$HOME/.local/opt/gnatcheck/gate-bin` first on `PATH` when that folder exists and keeps SKIPPED only when gnatcheck is still missing. `ada/gnatcheck.rules` names the rule `Metrics_Cyclomatic_Complexity:20` (the old name was unknown to gnatcheck). `Propagate` in the Ada uncertain package moved its input checks into two private helpers; no result changed.

- Rust API change (for release 0.2.0; the package version is unchanged): `uncertain::Measured`, `Warning`, `WarningKind`, `Uncertain`, `Unavailable` and `Field` are now the shared types of `ricemath-core` (`num_core::measured`), re-exported at the same paths, and `uncertain::Fraction` is exported. `Measured::new` returns `num_core::measured::UncertainError`, which has `From` into the `UncertainError` of this library with the same input names and texts; `Measured::value` and `std_dev` take `&self`. No result, warning or error text changed.

- Gate: the Ada AUnit step finds `aunit.gpr` (adds `/usr/share/gpr`, `/usr/local/share/gpr` and `$HOME/.local/share/gpr` to `GPR_PROJECT_PATH`), fails and names the missing tool instead of printing SKIPPED, runs `run_tests` from the repository root, keeps its exit status and prints the count of tests run; no Ada result changed.

- CI: the GitHub `gate` workflow runs on pushes to `main`, `dev-*` and `release/**`, on tags and on pull requests only; `task/...` branch pushes no longer queue a run, and a new push cancels the older run of the same ref except for tags and `release/` refs.

- C# and Fortran: `truncated_prism_volume` measured form (`TruncatedPrismVolume` / `TruncatedPrismVolumePropagate` in C#, `rm_archgeom_truncated_prism_volume` with `type(rm_measured)` arrays in Fortran), replayed against the uncertainty reference table.

- Gate: when the Ada gnatcheck step fails, it prints each finding (file, line and column, with the rule text) from `gnatcheck.out` in the Ada object folder, or the gnatcheck output and the path it looked for, and it deletes an old `gnatcheck.out` before the run.
- Go, JavaScript and MATLAB: uncertainty forms for truncated_prism_volume (JavaScript and MATLAB; MATLAB takes the same two arrays as the plain call, as number arrays or struct arrays with `value` and `std_dev`) and, in Go, `ShadowAnglesU`, `OverhangShadeU`, `OverhangProjectionU`, `FinShadeU`, `StairLayoutU`, `SpiralStairLayoutU`, `TruncatedPrismVolumeU` with a `Propagate` form for each, written in native Go. Go also has `FiniteOverhangShadeU`, `OverhangFinsShadeU` and `StairLandingsU`, each with a `Propagate` form.
- Ada: Measured overloads (value and standard deviation per input, optional correlation) for `Ramp_Layout`, `Curved_Ramp_Slopes`, `Stair_Layout`, `Spiral_Stair_Layout`, `Hip_Valley` and `Hip_Valley_At_Corner`. `tools/check_ada_uncertain_coverage.py` lists the functions that still have no form.
- Ada: Measured overloads for `Winder_Tread`, `Flight_Clear_Height`, `Winder_Clear_Height`, `Headroom_Opening_Start` (Expansion) and `Shadow_Angles` (Shade), with tests against central differences of the plain calls. `Finite_Overhang_Shade`, `Overhang_Fins_Shade` and `Stair_Landings` have no Measured form yet; the gate check `tools/check_ada_uncertain_coverage.py` still fails for them.
- Ada: `Finite_Overhang_Shade` (Shade), `Overhang_Fins_Shade` and `Stair_Landings` (Expansion) have Measured overloads (full gradient, optional correlation, seam and near_limit rules of the Rust core), through the new child package `Window_Trace`. Every function with an uncertainty form in the C header now has one in ada/, and `tools/check_ada_uncertain_coverage.py` in the gate keeps it so. Plain calls are unchanged.
- Uncertainty: `truncated_prism_volume_propagate` and `truncated_prism_volume_u` (Rust), and `rm_arch_geom_truncated_prism_volume_propagate`, `_u` and their `_f32` forms (C) take the 9 numbers of the triangle corners and heights. A new gate check (`tools/check_uncertain_scope.py`) fails when an in-scope function of the scope page has no C uncertainty form. The Fortran and MATLAB bindings keep no same-name form for it because the plain call takes arrays.
- Python: wheels.yml builds a source package (it needs no built C library: the pyo3 module holds the C functions) and wheels for free-threaded Python 3.14t; both are `extra-` artifacts that the publish job does not take.
- C release: add archives for Windows on ARM64 and for x86-64-v3 and x86-64-v4 (Linux and Windows, built with `-fma` off and replayed against the baseline results). The baseline archives keep their names.
- Gate: tools/gate.sh installs the R package into a temporary library and runs all testthat tests of r/ with the fixture replay; a missing R tool fails the gate. The R DESCRIPTION now gives the maintainer an email address so that `R CMD INSTALL` accepts it.
- R: the existing in-scope function names accept S3 `uncertain` objects (fields `nominal`, `std_dev`, optional `covariance` and `id`) mixed with plain numbers. Results are rebuilt from the nominal value and the full gradient with the caller's operators; `near_limit` conditions name the input and unavailable fields are `NA` with an `unavailable` attribute. No Imports entry is added and plain calls are unchanged.
- JavaScript and WebAssembly: the calls accept `{ value, stdDev }` records mixed with numbers and return value, stdDev, gradient, warnings and an unavailable map. The plain calls are unchanged.
- Perl: the in-scope calls accept `{ value => ..., std_dev => ... }` records mixed with numbers and return value, std_dev and gradient, with `carp` near_limit warnings and an unavailable map. The plain calls are unchanged.
- MATLAB and Octave: the in-scope calls accept scalar structs with `value` and `std_dev` mixed with numbers and return value, std_dev, gradient and an unavailable reason struct, with `ricemath:archgeom:near_limit` warnings. The plain calls are unchanged.
- Fortran: the module `ricemath_archgeom_measured` has a same-name generic for each in-scope function that has a C `_propagate` export, with `rm_measured` inputs, an optional correlation matrix, nominal values, standard deviations, gradients, per-output notes and a note text function. Plain calls are unchanged.
- COBOL: the copybooks `rm-archgeom-measured.cpy` and `rm-archgeom-measured-calls.cpy` give a `-U` record and a `RUN-<NAME>-U` paragraph for each in-scope function that has a C `_propagate` export (double precision), with value and standard deviation inputs, optional correlation, gradients, per-output notes and a note text paragraph. Plain calls are unchanged.
- COBOL: gate step builds and runs the replay and measured tests; the replay and `cobol/README.md` now cover polygon_clip_half_plane, polygon_clip_convex, polygon_offset and polygon_triangulate (buffers in L, counts as size_t).
- C#: each in-scope method (all but truncated_prism_volume, which has no C _propagate export) has an overload with the same name whose arguments are Measured(Value, StdDev). It returns a PropagationResult with outputs, gradient and Warnings. The Propagate methods take spans and a correlation matrix. New error kinds BadStdDev, BadCorrelation and Unavailable. The wrappers are generated by tools/gen_csharp_uncertain.py. Plain calls are unchanged.
- Ada: the Pitch functions have measured overloads with the same names, a result with value, standard deviation, gradient and note, and an `Image` function. Plain calls are unchanged.
- Ada: Average_End_Area_Volume, Frustum_Volume, Cone_Frustum_Volume and Gable_End_Area have measured overloads (optional correlation matrix; a slope that is not finite with a standard deviation above zero gives the unavailable output). Plain calls are unchanged.
- Ada: Resultant_Slope, Overhang_Shade, Overhang_Projection and Fin_Shade have measured overloads (same rules as the Rust core: clamp slopes, near_limit, unavailable at the origin and near zero horizontal angle). Plain calls are unchanged.
- Ada: Truncated_Prism_Volume has a measured overload with nine measured inputs (`Max_Inputs` is now 9). New gate step `tools/check_ada_uncertain_coverage.py` fails and names each function with an uncertainty form in the C header and none in ada/. Plain calls are unchanged.
- Ada: Rafter_Cuts (package Expansion) has a measured overload that returns a result with one output for each of the four angles (optional correlation matrix). The slopes are tested against central differences of the plain call. - Ada: Arc_From_Chord_Rise and Arc_From_Radius_Angle have measured overloads that return a `Measured_Segment` (six outputs, full gradient, optional correlation matrix), tested against central differences of the plain call. Fourteen functions still lack a form; the gate check names them.
- Add the optional C uncertainty header `ricemath_arch_geom_uncertain.h` with a `_propagate` export in both precisions for each in-scope function, linked inputs, row-major gradients and notes. The plain header is unchanged.

- Accept uncertain scalar inputs (objects with `nominal` and `std_dev`) in the in-scope Python functions under the existing names, through the C `_propagate` exports, with `NearLimitWarning` and `unavailable` fields. The plain call is unchanged.

- Add polygon triangulation, half-plane and convex clipping, and mitred offsets to C and Java in both precisions, and Excel XLL in double precision, with reference replay.

- Add polygon triangulation, half-plane and convex clipping, and mitred offsets to MATLAB and Octave in both precisions, with reference replay.

- Add stair winders, headroom, landings, rafter cuts, framing lists and window shading to C, Java, Python, Perl, Fortran, MATLAB/Octave, R, COBOL, WebAssembly and Excel, with reference replay.

- Add polygon triangulation, half-plane and convex clipping, and mitred offsets to Perl and R in both precisions, with reference tests.

## Go and Ada (unreleased)

- Add native Ada polygon clipping (half-plane and convex), mitred offset and triangulation, with reference replay.

- Add native Go and Ada winder, headroom, landing, rafter-cut, framing-list and window-shading functions, with checked examples and reference replays.

## Rust (unreleased)

- New functions `winder_tread`, `flight_clear_height`, `winder_clear_height`, `headroom_opening_start` and `stair_landings` for winders, stair headroom and landings. No present result changes.
- Add Rust polygon ear-clipping triangulation and half-plane/convex clipping with caller buffers; offsets remain deferred in the X50 expansion note.

## Python 0.1.2 — 2026-12-14

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## Rust 0.1.2 — 2026-12-14

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New batch functions: `prismoidal_volume_batch`, `average_end_area_volume_batch`, `frustum_volume_batch`, `cone_frustum_volume_batch` and `spherical_cap_volume_batch` compute many volumes in one call. Each result is the same as one call of the plain function. `batch_kernel` gives the name of the kernel. Slices of different lengths give the error `BatchError`.
- The batch functions give each lane the result or error of the plain function.
- No change to the other functions or their results.
- Add ARM64 NEON batch kernels behind `simd`, with optional cross-target gate checks.

- Add Rust batch volume functions with scalar lane results and typed length errors.

## Python 0.1.1 — 2026-12-13

- Install `pyrmatharchgeom` from PyPI to use the building geometry calculations in Python.
- Platform wheels use the native module first, with the ctypes interface as a fallback.
- Choose `f64` or `f32` calculations and receive named results and typed errors.
  See [the Python guide](docs/python.md).

## JavaScript 0.1.1 — 2026-12-10

- Install `@ricemath/arch-geom` from npm for JavaScript and TypeScript.
- Run the Rust calculations through WebAssembly in Node and browsers.
- Choose `f64` or `f32` calls with typed errors.
  See [the JavaScript guide](wasm/js/README.md).

## Rust 0.1.1 — 2026-12-08

- Release 0.1.1 provides the building geometry calculations for `f32` and `f64`.
- The C interface provides calls in both number types and caller-owned error details.
  Build from a checkout with the steps in [the C guide](docs/c-api.md).
- Go, Perl, MATLAB and Octave, and Excel support is available in this repository.
  Build from a checkout with the [Go](docs/go.md), [Perl](docs/perl.md),
  [MATLAB and Octave](docs/matlab.md), or [Excel](docs/excel.md) guide.
  Go has no released package yet, so `go get` is not available.

## Rust 0.1.0 — 2026-12-07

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

# MATLAB and Octave

## Status

The unpublished `matlab/` binding calls Rust through the C library and one MEX gateway. The local Octave binary package is host-specific. No File Exchange upload has been made.

## Build with Octave

From the repository root, with Rust, Octave >= 8.0.0 and `mkoctfile` installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-arch-geom-capi
mkdir -p target/matlab
mkoctfile --mex -std=c99 -Wall -Wextra -Werror -Icapi/include -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_arch_geom_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_archgeom_mex
```

In Octave, from the repository root:

```matlab
root = pwd;
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'), fullfile(root, 'matlab', 'pkg'));
fprintf('%s\n', ricemath.archgeom.version());
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(root, 'target', 'matlab', ...
                                    ['ricemath_archgeom_mex.', mexext()]));
pkg('install', '-local', archive);
rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
clear ricemath_archgeom_mex ricemath_archgeom_call;
pkg('load', 'ricemath-archgeom');
assert(ricemath.archgeom.rafter_length(3, 0) == 3);
```

`build_pkg(out_dir, mex_file)` writes `ricemath-archgeom-0.1.0.tar.gz` outside the repository and cleans its temporary staging folder. The archive contains `DESCRIPTION`, an `INDEX` from the gateway function list, `gateway-source/`, both
licences and MIT `COPYING`. Its `inst/` contains the generated namespace, call helper and prebuilt MEX binary; installation does not compile the included source. Rebuild for each target host. Remove with `pkg unload ricemath-archgeom` and
`pkg uninstall -local ricemath-archgeom`. The package test uses a temporary prefix and list file.

## Build with MATLAB

Build the Rust static library as above, then use a supported C compiler in MATLAB. For a Linux host, from the repository root:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_arch_geom_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_archgeom_mex');
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
```

Adjust libraries and system link flags for other platforms. The gate has no MATLAB licence and does not run this build. MATLAB `checkcode` and build verification are owner steps (D54). MATLAB uses source folders and its own MEX binary;
`pkg` is Octave-only.

## API

Calls use `ricemath.archgeom`; the table lists double C exports. Single inputs select `_f32` twins. List computing functions with `ricemath_archgeom_mex('functions')`. `version()` calls `rm_archgeom_version` and returns text.
`rm_archgeom_error_kind` and `rm_archgeom_error_kind_name` decode failures internally and have no MATLAB wrappers.

Numeric inputs must be real, full arrays, all `double` or all `single`; mixed classes, integers, sparse and complex arrays fail. Scalars broadcast; nonscalars require identical shapes. Results preserve that shape and floating class,
including counts and flags (0/1). Structured results are one struct with array fields.

Lengths use one caller-chosen unit; areas and volumes use its square and cube. Angles are radians; pitches and slopes are rise/run ratios. All limits are caller inputs, with no building-code or design-code values supplied.

Polygon inputs are row/column vectors `[x1, y1, x2, y2, ...]`; self-intersection is not checked. `holes` is a cell vector of at most 64 same-class rings (empty means none). Grid heights are row-major with same-class integer `columns`. A
truncated prism takes six coordinates and three heights. Slice calls return one result; other numeric arguments must be scalars.

| C export (double) | MATLAB call | Arguments in order | Result fields or value |
|---|---|---|---|
| `rm_archgeom_arc_from_chord_rise` | `ricemath.archgeom.arc_from_chord_rise(...)` | `chord, rise` | radius, angle, chord, rise, arc_length, area |
| `rm_archgeom_arc_from_radius_angle` | `ricemath.archgeom.arc_from_radius_angle(...)` | `radius, angle` | radius, angle, chord, rise, arc_length, area |
| `rm_archgeom_average_end_area_volume` | `ricemath.archgeom.average_end_area_volume(...)` | `a1, a2, length` | numeric value |
| `rm_archgeom_cone_frustum_volume` | `ricemath.archgeom.cone_frustum_volume(...)` | `r1, r2, height` | numeric value |
| `rm_archgeom_curved_ramp_slopes` | `ricemath.archgeom.curved_ramp_slopes(...)` | `rise, turn, centre_radius, width` | inner, centre, outer, centre_length |
| `rm_archgeom_fin_shade` | `ricemath.archgeom.fin_shade(...)` | `projection, gap, width, horizontal_angle` | numeric value |
| `rm_archgeom_finite_overhang_shade` | `ricemath.archgeom.finite_overhang_shade(...)` | `projection, gap, left, right, width, height, vertical_angle, horizontal_angle` | numeric value |
| `rm_archgeom_frustum_volume` | `ricemath.archgeom.frustum_volume(...)` | `a1, a2, height` | numeric value |
| `rm_archgeom_gable_end_area` | `ricemath.archgeom.gable_end_area(...)` | `span, pitch` | numeric value |
| `rm_archgeom_grid_volume` | `ricemath.archgeom.grid_volume(...)` | `heights, columns, dx, dy, datum` | numeric value |
| `rm_archgeom_hip_valley` | `ricemath.archgeom.hip_valley(...)` | `rise, pitch_a, pitch_b` | plan_length, length, pitch, plan_angle, dihedral |
| `rm_archgeom_hip_valley_at_corner` | `ricemath.archgeom.hip_valley_at_corner(...)` | `rise, pitch_a, pitch_b, corner` | plan_length, length, pitch, plan_angle, dihedral |
| `rm_archgeom_overhang_projection` | `ricemath.archgeom.overhang_projection(...)` | `gap, height, vertical_angle, fraction` | numeric value |
| `rm_archgeom_overhang_shade` | `ricemath.archgeom.overhang_shade(...)` | `projection, gap, height, vertical_angle` | numeric value |
| `rm_archgeom_pitch_angle` | `ricemath.archgeom.pitch_angle(...)` | `rise, run` | numeric value |
| `rm_archgeom_pitch_from_angle` | `ricemath.archgeom.pitch_from_angle(...)` | `angle` | numeric value |
| `rm_archgeom_polygon_props` | `ricemath.archgeom.polygon_props(...)` | `vertices` | area, signed_area, perimeter, cx, cy |
| `rm_archgeom_polygon_volume_under_plane` | `ricemath.archgeom.polygon_volume_under_plane(...)` | `vertices, z0, gx, gy` | numeric value |
| `rm_archgeom_polygon_with_holes_props` | `ricemath.archgeom.polygon_with_holes_props(...)` | `outer, holes` | area, signed_area, perimeter, cx, cy |
| `rm_archgeom_prismoidal_volume` | `ricemath.archgeom.prismoidal_volume(...)` | `a1, am, a2, length` | numeric value |
| `rm_archgeom_rafter_length` | `ricemath.archgeom.rafter_length(...)` | `run, pitch` | numeric value |
| `rm_archgeom_ramp_check` | `ricemath.archgeom.ramp_check(...)` | `rise, run, max_slope, max_run_rise` | slope_ok, rise_ok, all_ok |
| `rm_archgeom_ramp_layout` | `ricemath.archgeom.ramp_layout(...)` | `total_rise, max_slope, max_run_rise, landing` | runs, run_rise, run_length, slope_length, total_length, angle |
| `rm_archgeom_resultant_slope` | `ricemath.archgeom.resultant_slope(...)` | `running, cross` | numeric value |
| `rm_archgeom_roof_surface_area` | `ricemath.archgeom.roof_surface_area(...)` | `plan_area, pitch` | numeric value |
| `rm_archgeom_shadow_angles` | `ricemath.archgeom.shadow_angles(...)` | `altitude, azimuth, wall_azimuth` | horizontal, vertical, facing |
| `rm_archgeom_slope_factor` | `ricemath.archgeom.slope_factor(...)` | `pitch` | numeric value |
| `rm_archgeom_spherical_cap_volume` | `ricemath.archgeom.spherical_cap_volume(...)` | `radius, height` | numeric value |
| `rm_archgeom_spiral_stair_layout` | `ricemath.archgeom.spiral_stair_layout(...)` | `total_rise, max_riser, turn, walkline_radius` | risers, riser, treads, tread_angle, walkline_tread, walkline_angle, rise_per_turn |
| `rm_archgeom_stair_check` | `ricemath.archgeom.stair_check(...)` | `riser, tread, riser_min, riser_max, tread_min, tread_max, step_sum_min, step_sum_max` | riser_ok, tread_ok, step_sum_ok, all_ok |
| `rm_archgeom_stair_layout` | `ricemath.archgeom.stair_layout(...)` | `total_rise, max_riser, tread` | risers, riser, treads, total_run, angle, nosing_line, step_sum |
| `rm_archgeom_truncated_prism_volume` | `ricemath.archgeom.truncated_prism_volume(...)` | `vertices, heights` | numeric value |
| `rm_archgeom_version` | `ricemath.archgeom.version()` | none | version text |

### Error forms

`result = ricemath.archgeom.rafter_length(2, 0)` returns a result or throws. `[result, err] = ricemath.archgeom.rafter_length(2, -1)` returns `result = []` and an error struct; success returns `err = []`. Broadcast calls stop at the first
failing element and discard the result. Errors contain `status`, `kind_name`, `field`, `reason`, `message`. Optional `expected`, `found`, `index`, `expected_value`, `found_value` follow C detail presence flags; integer details are `uint64`.
See [C error details](c-api.md). Status is kind + 256 * (C argument position + 1), or kind alone without an argument. Hidden lengths count.

Thrown core identifiers have prefix `ricemath:archgeom:` and suffix `invalid_input`, `not_finite`, `null_pointer`, `panic`, `unknown_error`. Gateway failures throw in both output forms: `size` for dimensions/vector lengths, `invalid_input`
for types/precision, `usage` for commands/arity.

## Bits

The gateway copies Rust/C results without recomputation: `single` uses f32, `double` f64, and transcendental functions use core `libm`. Native replay checks `num2hex` in both classes, structured fields, counts, flags, status codes and error
fields; slice/broadcast tests also run. No fixtures change. See [validation](validation-report.json) for oracle bounds; matching native bits does not imply exact real arithmetic.

## Lint and tests

Run the complete gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The gate checks generation with `python3 -I tools/matlab/gen_mex.py --check`, then runs available `mh_lint --brief matlab` and `mh_metric --ci matlab`. Gateway C lint uses C99 and `-Wall -Wextra -Werror`; C-library checks also use available
clang-tidy and cppcheck. Generated wrappers have local lint exclusions. Exceptions use `% mh:ignore_style -- reason` on the smallest line; this row needs none.

The Octave step builds the gateway with the command above and creates a native Rust fixture-results stream. To run that step separately after the build:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-arch-geom-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_ARCH_GEOM_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --quiet --eval "addpath('matlab/src', 'matlab/generated', 'matlab/tests', 'target/matlab'); run_tests"
```

`matlab/tests/run_tests.m` runs errors, shapes, native replay, documentation and package tests in under one minute. `test_docs.m` checks script text, output lines and function coverage, including a changed-output failure naming its line.
`test_pkg.m` builds, installs with a temporary prefix/list, removes source paths, loads, calls and uninstalls the package. `onCleanup` restores paths and removes temporary folders even on failure.

## Example

Run from the repository root after adding the binding folders: `eval(fileread('matlab/examples/example.m'))`.

```matlab
%EXAMPLE  Geometry calls with caller-chosen units and limits.
angle = ricemath.archgeom.pitch_angle(6, 12);
fprintf('pitch angle: %.12g radians\n', angle);
stairs = ricemath.archgeom.stair_layout(10, 3, 4);
fprintf('stairs: %.12g risers, %.12g run\n', stairs.risers, stairs.total_run);
polygon = ricemath.archgeom.polygon_props([0, 0, 4, 0, 4, 3, 0, 3]);
fprintf('polygon: %.12g area, %.12g perimeter\n', polygon.area, polygon.perimeter);
volume = ricemath.archgeom.prismoidal_volume(2, 3, 4, 6);
fprintf('volume: %.12g\n', volume);
arc = ricemath.archgeom.arc_from_chord_rise(4, 2);
fprintf('arc: %.12g radius, %.12g length\n', arc.radius, arc.arc_length);
[result, err] = ricemath.archgeom.rafter_length(2, -1);
fprintf('error: %.12g, %s\n', err.status, err.message);
```

<!-- expected output of matlab/examples/example.m -->
```text
pitch angle: 0.463647609001 radians
stairs: 4 risers, 12 run
polygon: 12 area, 14 perimeter
volume: 18
arc: 2 radius, 6.28318530718 length
error: 513, invalid input pitch: must be finite and not negative
```

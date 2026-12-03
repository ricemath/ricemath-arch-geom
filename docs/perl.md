# Perl binding

## Status

`Math::RiceMath::ArchGeom` version 0.1.0 is in `perl/`. It is not on CPAN.
The distribution is licensed MIT OR Apache-2.0. It provides 32 geometry functions,
each in double precision and single precision, with explicit imports and no default exports.

## Why this route

FFI::Platypus calls the shared C library, which calls the Rust core. The Perl
binding contains no geometry formulas. It marshals arrays and records, returns
Perl numbers or hash references, and throws exceptions with the C error details.
FFI::Platypus 2.00 or newer is the only runtime dependency outside Perl's standard
library. Tests use Test2::V0. See [the C library guide](c-api.md) for the ABI.

## Setup

Use Perl 5.20 or newer, Cargo with the dependencies available locally, and
FFI::Platypus 2.00 or newer. From the repository root, build the C library and
run the example directly from the checkout:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-arch-geom-capi
perl -Iperl/lib perl/examples/example.pl
```

The loader defaults to `target/release/libricemath_arch_geom_capi.so` relative
to the checkout, or `.dylib` on macOS. To choose another shared library, set
`RICEMATH_ARCH_GEOM_LIB` to its absolute path before the first computing call.
The loader caches that library for the process. An installed Perl distribution
also needs this variable when the library is outside the default location.

To install the local Perl distribution, with the runtime dependency already
available, run `perl Makefile.PL`, `make`, and `make install` from `perl/`,
using a writable Perl installation prefix as needed. These commands install the
Perl modules; they do not build or install the C library. No CPAN upload is needed.

## API

Import only the functions you use:

```text
use Math::RiceMath::ArchGeom qw(pitch_angle polygon_props);
```

Arguments below are positional. The unsuffixed function uses f64. Every explicitly
listed `_f32` twin rounds inputs to f32 and returns the f32 results as Perl
numbers. Counts are integers and flags are 0 or 1, including `all_ok`.
There is no separate `all_ok` method on a result hash.

Lengths share one caller-selected unit, areas use its square, and volumes its
cube. Angles are radians. Pitch and slope mean rise/run. Supply every check limit;
the binding contains no building-code or design-code limits. Supply the sun
position and use one azimuth convention, with wall azimuth the outward normal.

| Function (f64 / f32) | Arguments in order | Result |
|---|---|---|
| `pitch_angle` / `pitch_angle_f32` | rise, run | angle |
| `pitch_from_angle` / `pitch_from_angle_f32` | angle | pitch |
| `slope_factor` / `slope_factor_f32` | pitch | length factor |
| `rafter_length` / `rafter_length_f32` | run, pitch | length |
| `arc_from_chord_rise` / `arc_from_chord_rise_f32` | chord, rise | ArcSegment hash |
| `arc_from_radius_angle` / `arc_from_radius_angle_f32` | radius, angle | ArcSegment hash |
| `polygon_props` / `polygon_props_f32` | vertices | PolygonProps hash |
| `polygon_volume_under_plane` / `polygon_volume_under_plane_f32` | vertices, z0, gx, gy | signed volume under z = z0 + gx*x + gy*y |
| `polygon_with_holes_props` / `polygon_with_holes_props_f32` | outer, holes | PolygonProps hash |
| `curved_ramp_slopes` / `curved_ramp_slopes_f32` | rise, turn, centre_radius, width | CurvedRampSlopes hash |
| `resultant_slope` / `resultant_slope_f32` | running, cross | resultant slope |
| `ramp_layout` / `ramp_layout_f32` | total_rise, max_slope, max_run_rise, landing | RampLayout hash |
| `ramp_check` / `ramp_check_f32` | rise, run, max_slope, max_run_rise | RampCheck hash |
| `hip_valley` / `hip_valley_f32` | rise, pitch_a, pitch_b | HipValley hash |
| `hip_valley_at_corner` / `hip_valley_at_corner_f32` | rise, pitch_a, pitch_b, corner | HipValley hash |
| `roof_surface_area` / `roof_surface_area_f32` | plan_area, pitch | area |
| `gable_end_area` / `gable_end_area_f32` | span, pitch | area |
| `shadow_angles` / `shadow_angles_f32` | altitude, azimuth, wall_azimuth | ShadowAngles hash |
| `overhang_shade` / `overhang_shade_f32` | projection, gap, height, vertical_angle | shaded height fraction |
| `overhang_projection` / `overhang_projection_f32` | gap, height, vertical_angle, fraction | projection |
| `fin_shade` / `fin_shade_f32` | projection, gap, width, horizontal_angle | shaded width fraction |
| `finite_overhang_shade` / `finite_overhang_shade_f32` | overhang, width, height, vertical_angle, horizontal_angle | shaded area fraction |
| `stair_layout` / `stair_layout_f32` | total_rise, max_riser, tread | StairLayout hash |
| `stair_check` / `stair_check_f32` | riser, tread, limits | StairCheck hash |
| `spiral_stair_layout` / `spiral_stair_layout_f32` | total_rise, max_riser, turn, walkline_radius | SpiralStairLayout hash |
| `prismoidal_volume` / `prismoidal_volume_f32` | a1, am, a2, length | volume |
| `average_end_area_volume` / `average_end_area_volume_f32` | a1, a2, length | volume |
| `frustum_volume` / `frustum_volume_f32` | a1, a2, height | volume |
| `cone_frustum_volume` / `cone_frustum_volume_f32` | r1, r2, height | volume |
| `spherical_cap_volume` / `spherical_cap_volume_f32` | radius, height | volume |
| `grid_volume` / `grid_volume_f32` | heights, columns, dx, dy, datum | signed volume |
| `truncated_prism_volume` / `truncated_prism_volume_f32` | triangle, elevations | signed volume |

Structured results are unblessed hash references with these keys:

| Result | Keys |
|---|---|
| ArcSegment | radius, angle, chord, rise, arc_length, area |
| PolygonProps | area, signed_area, perimeter, cx, cy |
| CurvedRampSlopes | inner, centre, outer, centre_length |
| RampLayout | runs, run_rise, run_length, slope_length, total_length, angle |
| RampCheck | slope_ok, rise_ok, all_ok |
| HipValley | plan_length, length, pitch, plan_angle, dihedral |
| ShadowAngles | horizontal, vertical, facing |
| StairLayout | risers, riser, treads, total_run, angle, nosing_line, step_sum |
| StairCheck | riser_ok, tread_ok, step_sum_ok, all_ok |
| SpiralStairLayout | risers, riser, treads, tread_angle, walkline_tread, walkline_angle, rise_per_turn |

A vertex ring is an array reference of `[x, y]` array references. `outer` is one
ring; `holes` is an array reference of rings (use `[]` for no holes). Polygons
must be simple; self-crossing is not detected. Either winding is accepted.
`limits` is a hash reference with all six keys: `riser_min`, `riser_max`,
`tread_min`, `tread_max`, `step_sum_min`, `step_sum_max`. `overhang` is a hash
reference with `projection`, `gap`, `left`, `right`.

`grid_volume` takes a flat row-major array reference of heights and a nonnegative
integer column count; the core checks grid dimensions. `triangle` contains
exactly three `[x, y]` pairs and `elevations` exactly three heights. Heights,
elevations, and datum may be signed. Shade fractions lie in [0, 1]. Layout counts
are at most 2^24. Geometric domain checks and result overflow are handled by the core.

## Errors

Catch exceptions with `eval`, save `$@` immediately, and check the object with
`->isa`, as in the example below. C errors inherit from
`Math::RiceMath::ArchGeom::Error`, with subclasses `InvalidInput`, `NotFinite`,
`NullPointer`, `Panic`, and `UnknownError` under that namespace. `LibraryNotFound`
also inherits from the base and its message names the selected and default paths.
Library loading occurs on the first computing call.

C exception accessors are `status`, `kind`, `kind_name`, `field`, `reason`, and
`position`. Position is the zero-based C argument position, including the hidden
pointer lengths; it is undefined for kind-only codes. A `stair_check` limits
error identifies the C limits argument while `field` retains the individual
limit name. `expected`, `found`, `index`, `expected_value`, and `found_value`
are undefined unless the C detail presence bits set them. Stringification gives
the message. Each exception owns its details; there is no shared last-error state.
`LibraryNotFound` supplies a message rather than a C status/detail record.

Perl argument-shape errors, such as a missing hash field or the wrong number of
arguments, are plain `croak` strings rather than C exception objects. Check
`ref` before calling `->isa` on a caught value. See [C status codes](c-api.md#status-codes)
for encoding and the distinction between invalid input and result overflow.

## Lint and tests

Run the project gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The Perl steps run `perl -Iperl/lib -c` on modules, tests, examples, and
`Makefile.PL`; `podchecker -warnings -warnings` on modules; `perlcritic` at
severity 3 with `perl/.perlcriticrc`; and a no-change comparison against
`perltidy --profile=perl/.perltidyrc -st`. An exception uses the exact syntax
`## no critic (Policy::Name) -- reason`. Lint tools are skipped with a reason
when absent. The gate then builds the C library and native Rust reference
results and runs `prove -I perl/lib -r perl/t` with `RICEMATH_ARCH_GEOM_LIB` and
`RICEMATH_ARCH_GEOM_RESULTS` set. Perl tests are skipped with a reason if
FFI::Platypus or Test2::V0 is missing. A successful gate ends with `GATE GREEN`.

`20-docs.t` checks every exported name, the script block, and each output line.
`21-dist.t` copies the distribution to a temporary directory outside the checkout,
runs `perl Makefile.PL`, `make -j 2 distcheck`, and `make -j 2 dist`, and checks
the example and documentation tests in the tarball. It skips with a reason if
`make` is missing. Temporary packaging files are removed automatically; no
Makefile, metadata, or archive is created in the checkout. Tests use Test2::V0;
fixture replay uses the Rust reference output generated by the gate.

## Example

Run `perl -Iperl/lib perl/examples/example.pl` from the repository root. The
arbitrary stair inputs illustrate geometry, not recommended design limits.

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Carp qw(croak);

# Load at runtime so perl -c works without the optional FFI dependency.
require Math::RiceMath::ArchGeom;
Math::RiceMath::ArchGeom->import(
    qw(
        rafter_length polygon_props stair_layout average_end_area_volume overhang_shade_f32
    )
);

printf "Rafter length: %.3f\n", rafter_length( 4, 0.75 );
my $polygon = polygon_props( [ [ 0, 0 ], [ 4, 0 ], [ 4, 3 ], [ 0, 3 ] ] );
printf "Polygon area: %.3f; perimeter: %.3f\n", $polygon->{area}, $polygon->{perimeter};
my $stairs = stair_layout( 10, 2, 3 );
printf "Stair risers: %d; riser: %.3f\n",        $stairs->{risers}, $stairs->{riser};
printf "Average end area volume: %.3f\n",        average_end_area_volume( 2, 4, 3 );
printf "Overhang shaded fraction (f32): %.3f\n", overhang_shade_f32( 1, 0, 2, 0.5 );

my $error;
{
    local $@ = undef;
    my $ignored = eval { rafter_length( 0, 0.5 ) };
    $error = $@;
}
croak 'Expected an InvalidInput exception'
    if !ref $error || !$error->isa('Math::RiceMath::ArchGeom::Error::InvalidInput');
printf "Caught %s for %s (position %d)\n", $error->kind_name, $error->field, $error->position;
```

<!-- expected output of perl/examples/example.pl -->

```text
Rafter length: 5.000
Polygon area: 12.000; perimeter: 14.000
Stair risers: 5; riser: 2.000
Average end area volume: 9.000
Overhang shaded fraction (f32): 0.273
Caught invalid_input for run (position 0)
```

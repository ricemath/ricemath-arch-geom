# Math::RiceMath::ArchGeom

Calculate roof lengths, stairs, ramps, polygon areas, volumes and shade.
Use radians for angles. Give all lengths in the same unit. Supply check limits.
Requires Perl 5.20 and FFI::Platypus 2.00. Licensed under MIT OR Apache-2.0.
Get the native `.so`, `.dylib` or `.dll` from the
[release page](https://github.com/ricemath/ricemath-arch-geom/releases).
Set `RICEMATH_ARCH_GEOM_LIB` to its full path before calling a function.
A missing explicit path causes an error.
The loader also checks optional Alien::RiceMath, installed share directories,
optional FFI::CheckLib, system paths and the checkout `target/release` directory.

Install from CPAN with `cpanm Math::RiceMath::ArchGeom`.

```perl
use Math::RiceMath::ArchGeom qw(rafter_length average_end_area_volume);
printf "Length: %.3f; volume: %.3f\n", rafter_length(4, 0.75), average_end_area_volume(2, 4, 3);
```

Read the [Perl guide](https://github.com/ricemath/ricemath-arch-geom/blob/HEAD/docs/perl.md).
See LICENSE for full license texts and notices.

Stair winders, headroom, landings, rafter cuts, framing lists and window grids
are available in both precisions. See the examples and input ranges in the Perl guide.

Polygon tools `polygon_clip_half_plane`, `polygon_clip_convex`, `polygon_offset` and
`polygon_triangulate` are available in both precisions. Each takes array refs of `[x, y]` pairs and
returns an array ref of points (or of index triples for the triangulation).

## Whole task functions

`roof_areas($kind, $length, $width, $pitch, $overhang)`: Rectangular gable (kind 0) or hip (kind 1) roof; length, width and pitch must be positive, overhang nonnegative. A hip roof requires length at least width. Returns plan_area, roof_area, eave_length, ridge_length, rake_length, hip_length, gable_wall_area, rise and rafter_length.

`stair_design($total_rise, $max_riser, $tread, $limits, $opening_height, $min_clear)`: Combines stair layout, caller limit checks and opening position. Lengths use one unit. All six limits come from the caller. opening_height and min_clear are positive, with min_clear no greater than opening_height. The result includes layout values, check flags and an opening position with a presence flag (has_opening_start is false and opening_start is NaN for a single riser). Both return hash references and have `_f32` forms. limits is the same six-field hash reference as stair_check.

Exports: `roof_areas`, `roof_areas_f32`, `stair_design`, `stair_design_f32`.

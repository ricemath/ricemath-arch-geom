# Math::RiceMath::ArchGeom, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-arch-geom/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-arch-geom/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-arch-geom/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-arch-geom/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-arch-geom/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-arch-geom/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-arch-geom/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-arch-geom/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-arch-geom/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-arch-geom/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-arch-geom/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-arch-geom/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-arch-geom/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-arch-geom/blob/main/cobol/README.md)

This library is a set of calculations for computer programs that work with building shapes.
It works out lengths, areas and volumes from numbers that you give.
Builders, designers and people who write calculation tools can use it.
For example, you can find the length of a sloping roof beam from its horizontal reach and roof steepness.
You can also find how much a roof shade covers a window.
You choose the units and the limits for each check.

`Math::RiceMath::ArchGeom` is the Perl module of this library, version 0.1.2. It calls the shared C library of this repository through FFI::Platypus. The Perl code has no geometry formulas of its own. Each function has a double precision form and a single precision twin that ends in `_f32`.

## Install

Install the Perl module from CPAN:

```sh
cpanm Math::RiceMath::ArchGeom
```

The module page is on [MetaCPAN](https://metacpan.org/pod/Math::RiceMath::ArchGeom).
The CPAN package does not contain the C library. Get a prebuilt C library from the [release page](https://github.com/ricemath/ricemath-arch-geom/releases).
Set `RICEMATH_ARCH_GEOM_LIB` to its absolute path, or install it in a system library directory.

To build the module and the C library from a checkout, follow these steps:

- Perl 5.20 or newer.
- FFI::Platypus 2.00 or newer. This is the only module that you need besides Perl itself.
- Cargo, to build the C library.
- Platforms: Linux (`.so`), macOS (`.dylib`) and Windows (`.dll`).

```sh
git clone https://github.com/ricemath/ricemath-arch-geom
cd ricemath-arch-geom
cargo build --release -p ricemath-arch-geom-capi
perl -Iperl/lib perl/examples/example.pl
```

Set `RICEMATH_ARCH_GEOM_LIB` to the absolute native library path before the first call.
A missing explicit path causes a `LibraryNotFound` error.
Get prebuilt C archives from the [release page](https://github.com/ricemath/ricemath-arch-geom/releases).
Without an explicit path, the loader checks optional `Alien::RiceMath`, installed distribution share directories, optional `FFI::CheckLib`, platform library paths and standard library directories, in that order.
The checkout `target/release` directory is the last choice.
The optional discovery modules are not required dependencies. To install the Perl files, run `perl Makefile.PL`, `make` and `make install` from `perl/`. This does not install the C library.

Import only the functions that you use. There are no default exports:

```text
use Math::RiceMath::ArchGeom qw(pitch_angle polygon_props);
```

## Quick start

This program gets results and then catches an error with `eval`. It runs as it is from the root of the checkout:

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

## Calls with measured inputs

Plain calls do not change. A call with plain numbers has the same arguments, the same result and the same errors as before.
A measured input is a hash reference `{ value => ..., std_dev => ... }` in the place of a number. You can mix records and plain numbers in the same call, in the order of the plain call.
A plain number counts as exact. The standard deviation is in the unit of the input.

Each number of the result is then a hash reference with `value`, `std_dev` and `gradient`. The gradient lists the partial derivative of the result for each input, in argument order. For `finite_overhang_shade` and `overhang_fins_shade`, the four fields of `overhang` come first. A count and a flag stay plain integers.

Plain call and measured call side by side. The measured call treats the inputs as independent: it uses no correlation between them.

```perl
use strict;
use warnings;
require Math::RiceMath::ArchGeom;
Math::RiceMath::ArchGeom->import('rafter_length');

my $plain    = rafter_length( 12, 0.75 );
my $measured = rafter_length( { value => 12, std_dev => 0.1 }, { value => 0.75, std_dev => 0.01 } );
printf "plain: %.3f\n",             $plain;
printf "measured: %.3f +- %.3f\n", $measured->{value}, $measured->{std_dev};
printf "gradient: %.3f %.3f\n",    @{ $measured->{gradient} };
```

<!-- expected output of the measured call -->

```text
plain: 15.000
measured: 15.000 +- 0.144
gradient: 1.250 7.200
```

The value is the plain result. Inputs with a zero `std_dev` give a zero result `std_dev`.

For inputs that are linked, use the gradient `g` with your own correlations. The variance of the result is the sum of `g[i] * g[j] * u[i] * u[j] * r[i][j]` over all pairs of inputs, where `u` are the standard deviations and `r` the correlations. This example uses a correlation of 0.5 between the two inputs:

```perl
use strict;
use warnings;
require Math::RiceMath::ArchGeom;
Math::RiceMath::ArchGeom->import('rafter_length');

my @u      = ( 0.1, 0.01 );
my $result = rafter_length( { value => 12, std_dev => $u[0] }, { value => 0.75, std_dev => $u[1] } );
my @g      = @{ $result->{gradient} };
my @r      = ( [ 1, 0.5 ], [ 0.5, 1 ] );
my $variance = 0;
for my $i ( 0, 1 ) {
    for my $j ( 0, 1 ) {
        $variance += $g[$i] * $g[$j] * $u[$i] * $u[$j] * $r[$i][$j];
    }
}
printf "independent: %.3f\n", $result->{std_dev};
printf "correlated: %.3f\n",  sqrt $variance;
```

```text
independent: 0.144
correlated: 0.173
```

Errors and warnings:

- An object of RiceMath Uncertain is an error, because its correlations would be lost. Pass a record and use the gradient.
- A `std_dev` that is negative, infinite or not a number is an error. So is a nominal value out of range.
- If the two-standard-deviation interval of an input leaves its range, the call returns the full result and `carp` gives a `near_limit` warning that names the input.
- Near a seam of the formula, a small step gives a `near_limit` warning and a larger `std_dev`. A large jump gives `undef` for the affected result, with the reason in the `unavailable` hash of the result. If no result is left, the call is an error.

## Functions

Arguments are positional. Lengths share one unit that you choose. Areas use the square of that unit and volumes use the cube. Angles are in radians. A pitch or slope is a ratio: rise divided by run. Counts are integers. Flags are 0 or 1. A structured result is an unblessed hash reference.

A vertex ring is an array reference of `[x, y]` array references. `outer` is one ring. `holes` is an array reference of rings; use `[]` for no holes. Polygons must be simple: a self-crossing polygon is not detected. Either winding is accepted. `limits` is a hash reference with all six keys `riser_min`, `riser_max`, `tread_min`, `tread_max`, `step_sum_min` and `step_sum_max`. `overhang` is a hash reference with the keys `projection`, `gap`, `left` and `right`. `grid_volume` takes a flat row-major array reference of heights and a column count. `triangle` has exactly three `[x, y]` pairs and `elevations` exactly three heights.

| Function | Use |
|---|---|
| [`pitch_angle`](#pitch_angle) / `pitch_angle_f32` | Tells you how steep a roof is as an angle. |
| [`pitch_from_angle`](#pitch_from_angle) / `pitch_from_angle_f32` | Converts a roof angle to the height gained for each unit of horizontal distance. |
| [`slope_factor`](#slope_factor) / `slope_factor_f32` | Tells you how much longer a sloping line is than its horizontal reach. |
| [`rafter_length`](#rafter_length) / `rafter_length_f32` | Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. |
| [`stair_layout`](#stair_layout) / `stair_layout_f32` | Splits a stair height into equal steps. |
| [`stair_check`](#stair_check) / `stair_check_f32` | Checks a stair step against the limits you supply. |
| [`spiral_stair_layout`](#spiral_stair_layout) / `spiral_stair_layout_f32` | Splits a turning stair into equal steps. |
| [`ramp_layout`](#ramp_layout) / `ramp_layout_f32` | Splits a ramp into equal sloping runs with level landings between them. |
| [`ramp_check`](#ramp_check) / `ramp_check_f32` | Checks a ramp run against the slope and height limits you supply. |
| [`curved_ramp_slopes`](#curved_ramp_slopes) / `curved_ramp_slopes_f32` | Tells you how steep a curved ramp is at its inner edge, centre and outer edge. |
| [`resultant_slope`](#resultant_slope) / `resultant_slope_f32` | Combines steepness along a path with steepness across it. |
| [`polygon_props`](#polygon_props) / `polygon_props_f32` | Finds the area, edge length and balance point of a flat shape with straight sides. |
| [`polygon_volume_under_plane`](#polygon_volume_under_plane) / `polygon_volume_under_plane_f32` | Finds how much space lies between a flat base shape and a sloping surface. |
| [`polygon_with_holes_props`](#polygon_with_holes_props) / `polygon_with_holes_props_f32` | Finds the usable area and balance point of a flat shape with openings. |
| [`polygon_clip_half_plane`](#polygon_clip_half_plane) / `polygon_clip_half_plane_f32` | Cuts a flat shape along a straight line and keeps the part on the left of the line. |
| [`polygon_clip_convex`](#polygon_clip_convex) / `polygon_clip_convex_f32` | Cuts a flat shape to the inside of a convex shape. |
| [`polygon_offset`](#polygon_offset) / `polygon_offset_f32` | Moves every edge of a flat shape out or in by one distance and joins the corners. |
| [`polygon_triangulate`](#polygon_triangulate) / `polygon_triangulate_f32` | Splits a flat shape into triangles. |
| [`grid_volume`](#grid_volume) / `grid_volume_f32` | Finds the volume above or below a chosen height from a grid of measured heights. |
| [`truncated_prism_volume`](#truncated_prism_volume) / `truncated_prism_volume_f32` | Finds the volume over a triangular base with a height at each corner. |
| [`prismoidal_volume`](#prismoidal_volume) / `prismoidal_volume_f32` | Finds a solid's volume from slices at its two ends and middle. |
| [`average_end_area_volume`](#average_end_area_volume) / `average_end_area_volume_f32` | Estimates volume from the areas at two ends. |
| [`frustum_volume`](#frustum_volume) / `frustum_volume_f32` | Finds the volume of a pyramid with its tip cut off. |
| [`cone_frustum_volume`](#cone_frustum_volume) / `cone_frustum_volume_f32` | Finds the volume of a cone with its tip cut off. |
| [`spherical_cap_volume`](#spherical_cap_volume) / `spherical_cap_volume_f32` | Finds the volume of a rounded cap cut from a sphere. |
| [`hip_valley`](#hip_valley) / `hip_valley_f32` | Finds the length and direction of a roof join above a right-angle corner. |
| [`hip_valley_at_corner`](#hip_valley_at_corner) / `hip_valley_at_corner_f32` | Finds a roof join above a corner that need not be a right angle. |
| [`roof_surface_area`](#roof_surface_area) / `roof_surface_area_f32` | Finds how much sloping roof surface covers a horizontal area. |
| [`gable_end_area`](#gable_end_area) / `gable_end_area_f32` | Finds the triangular wall area below a roof with two equal slopes. |
| [`shadow_angles`](#shadow_angles) / `shadow_angles_f32` | Tells you where the sun is relative to a wall. |
| [`overhang_shade`](#overhang_shade) / `overhang_shade_f32` | Finds the part of a window's height shaded by an overhang. |
| [`overhang_projection`](#overhang_projection) / `overhang_projection_f32` | Finds how far an overhang must reach to shade a chosen part of a window. |
| [`fin_shade`](#fin_shade) / `fin_shade_f32` | Finds the part of a window's width shaded by a side fin. |
| [`finite_overhang_shade`](#finite_overhang_shade) / `finite_overhang_shade_f32` | Finds the part of a window's area shaded by an overhang with a limited width. |
| [`arc_from_chord_rise`](#arc_from_chord_rise) / `arc_from_chord_rise_f32` | Finds the circle size and curved length of an arch from its width and rise. |
| [`arc_from_radius_angle`](#arc_from_radius_angle) / `arc_from_radius_angle_f32` | Finds the size of a circular arc when you know its circle radius and angle. |
The batch functions are in the Rust library only.
Not in this language: prismoidal_volume_batch, average_end_area_volume_batch, frustum_volume_batch, cone_frustum_volume_batch, spherical_cap_volume_batch, batch_kernel

Not in this language: StairCheck::all_ok, RampCheck::all_ok, Float::from_f64, Float::from_u32, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::hypot, Float::sin, Float::cos, Float::tan, Float::atan, Float::atan2, Float::floor, Float::ceil, Float::to_count, Float::is_nan, Float::is_finite

The result hash has no `all_ok` method. Read the key `all_ok` instead. Number methods of the Rust library are not functions in Perl; Perl numbers do that work.

### Words to know

- Geometry means the sizes and shapes of lines, surfaces and solids.
- A function is a named calculation that you call with input values.
- A method is a function that belongs to a type or a value.
- A crate is a Rust library package.
- A plane is a flat surface that can extend without an edge.
- A plan is a view from directly above.
- Rise is vertical height; run is horizontal distance.
- Pitch or slope is rise divided by run, with no unit.
- A ratio compares two numbers by division.
- A radian is an angle unit; pi radians is half a turn.
- Pi is the circle circumference divided by its diameter; TAU is twice pi.
- A rafter is a roof beam that follows the roof slope.
- A riser is the vertical part of a stair step.
- A tread is the horizontal part of a stair step.
- A nosing is the front edge of a tread.
- The step sum is twice the riser height plus the tread depth.
- A landing is a level part between ramp runs.
- A walkline is the path used to measure stair treads.
- Cross slope is steepness across a path rather than along it.
- A polygon is a flat shape with straight sides.
- A vertex is a corner point of a shape; vertices means more than one vertex.
- Coordinates give a point's position along the x and y directions.
- A perimeter is the length around a shape.
- A centroid is the balance point of a flat shape with even thickness.
- Signed area records the direction in which vertices go around a shape.
- A datum is a chosen height from which other heights are measured.
- A cross-section is a flat slice through a solid.
- A prismoid is a solid whose corner points all lie in two parallel planes.
- A frustum is the part of a cone or pyramid left after a parallel cut removes its tip.
- A spherical cap is the part of a sphere cut off by a plane.
- A hip is an outward roof ridge; a valley is an inward roof join.
- A gable is the triangular wall below a roof with two equal slopes.
- A normal is a line at a right angle to a plane.
- A dihedral here is the angle between the normals of two roof planes.
- Altitude is the sun's angle above the horizon.
- Azimuth is a direction angle measured around the horizon.
- A shadow angle describes the sun's direction relative to a wall.
- An overhang is a horizontal shade above a window.
- A fin is a vertical shade beside a window.
- Projection is the distance a shade extends out from the wall.
- A fraction is a part of a whole; 0 means none and 1 means all.
- An arc is part of a circle's edge.
- A chord is the straight line between an arc's ends.
- Arc rise is the greatest distance from the chord to the arc.
- A circular segment is the region between a chord and its arc.
- A radius is the distance from a circle's centre to its edge.
- A central angle is the angle between the radii to an arc's ends.
- A finite number is neither infinity nor NaN, the value that means “not a number”.
- A floating-point type stores numbers with limited precision; Rust offers f32 and f64 here.
- Overflow means a number is too large for the chosen number type.
- A flag is a true or false result.
- libm is the maths library used for roots and angle calculations.
- A square root is a number that gives the original value when multiplied by itself.
- Sine and cosine give the vertical and horizontal parts of a line of length one at an angle.
- Tangent is sine divided by cosine; for a slope angle it gives rise divided by run.
- Inverse tangent converts that ratio back to an angle.
- A geometric mean of two nonnegative values is the square root of their product.
- A weighted average gives some values more influence than others.
- A series adds a sequence of terms to calculate a value.
- Integration adds small contributions across a length, area or volume.
- Clipping limits a value or shape to a chosen boundary.
- Inclusive limits accept values on the limits.
- Counterclockwise means the direction opposite to a clock's hands.
- Perpendicular lines meet at a right angle; parallel lines stay the same distance apart.
- Logical AND is true only when every input flag is true.
- A bit is one binary digit; f32 uses 32 bits and f64 uses 64 bits.
- An unsigned integer is a whole number with no negative values.
- Rounding selects a nearby value that the number type can store.
- A conversion changes the type used to store a value.
- Some holds a value in Rust; None means that no value was returned.

Use one length unit throughout a call.
Below, L means that length unit, L² means its square and L³ means its cube.
Angles use radians, never degrees.
All numeric geometry inputs must be finite.
“Positive” means greater than 0; “nonnegative” means 0 or greater.
Geometry functions return a value or an Error.
InvalidInput names an input that fails a check.
NotFinite means a checked calculation produces a nonfinite value.
The library supplies no building or design limits.

### `pitch_angle`

- **In plain words:** Tells you how steep a roof is as an angle. Use it when you know the height gained over a horizontal distance.

- **Call:** `Math::RiceMath::ArchGeom::pitch_angle(...)` after `use Math::RiceMath::ArchGeom qw(pitch_angle);`. Single precision: `pitch_angle_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rise` | number | L | height gained | nonnegative |
  | `run` | number | L | horizontal reach | positive |

- **Result:** a Perl number. Slope angle in radians.

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or is outside its range. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(pitch_angle);
  my $value = pitch_angle( 3, 12 );
  printf "value=%.6f err=<nil>\n", $value;
  ```

  ```text
  value=0.244979 err=<nil>
  ```

- **Method:** Uses the two-input inverse tangent of rise and run.

### `pitch_from_angle`

- **In plain words:** Converts a roof angle to the height gained for each unit of horizontal distance. Use it when another tool gives you an angle.

- **Call:** `Math::RiceMath::ArchGeom::pitch_from_angle(...)` after `use Math::RiceMath::ArchGeom qw(pitch_from_angle);`. Single precision: `pitch_from_angle_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `angle` | number | radians | slope above horizontal | at least 0 and less than pi/2 |

- **Result:** a Perl number. Pitch as a ratio with no unit.

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: The angle is not finite or is outside its range, or the result overflows. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(pitch_from_angle);
  my $value = pitch_from_angle( 0.4 );
  printf "value=%.6f err=<nil>\n", $value;
  ```

  ```text
  value=0.422793 err=<nil>
  ```

- **Method:** Takes the tangent of the angle.

### `slope_factor`

- **In plain words:** Tells you how much longer a sloping line is than its horizontal reach. Use it to convert a horizontal length or area to one along the slope.

- **Call:** `Math::RiceMath::ArchGeom::slope_factor(...)` after `use Math::RiceMath::ArchGeom qw(slope_factor);`. Single precision: `slope_factor_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pitch` | number | ratio, no unit | rise per unit run | nonnegative |

- **Result:** a Perl number. Length multiplier with no unit.

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: Pitch is not finite or is negative, or the result overflows. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(slope_factor);
  my $value = slope_factor( 0.5 );
  printf "value=%.6f err=<nil>\n", $value;
  ```

  ```text
  value=1.118034 err=<nil>
  ```

- **Method:** Finds the length of a right triangle with sides one and pitch.

### `rafter_length`

- **In plain words:** Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. Add any overhang to the reach first. Make your own allowance for the ridge board.

- **Call:** `Math::RiceMath::ArchGeom::rafter_length(...)` after `use Math::RiceMath::ArchGeom qw(rafter_length);`. Single precision: `rafter_length_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `run` | number | L | horizontal reach | positive |
  | `pitch` | number | ratio, no unit | roof steepness | nonnegative |

- **Result:** a Perl number. Length along the rafter (L).

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or is outside its range, or the length overflows. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(rafter_length);
  my $value = rafter_length( 4, 0.75 );
  printf "value=%.6f err=<nil>\n", $value;
  ```

  ```text
  value=5.000000 err=<nil>
  ```

- **Method:** Multiplies the run by the slope factor.

### `stair_layout`

- **In plain words:** Splits a stair height into equal steps. Use it to find the number of steps and the floor space for a straight stair.

- **Call:** `Math::RiceMath::ArchGeom::stair_layout(...)` after `use Math::RiceMath::ArchGeom qw(stair_layout);`. Single precision: `stair_layout_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `total_rise` | number | L | floor-to-floor height | positive |
  | `max_riser` | number | L | your largest permitted step height | positive |
  | `tread` | number | L | depth of each tread | positive |

- **Result:** an unblessed hash reference with these fields: `risers`, `riser`, `treads`, `total_run`, `angle`, `nosing_line`, `step_sum`. `StairLayout`: riser and tread counts; riser height, total horizontal run, nosing-line length and step sum (L); stair angle (radians). There is one fewer tread than risers. The upper floor is the last step.

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or is outside its range, more than 16,777,216 risers are needed, or a result overflows. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(stair_layout);
  my $result = stair_layout( 2.8, 0.18, 0.28 );
  printf "risers=%d riser=%.4f treads=%d total_run=%.4f angle=%.4f nosing_line=%.4f step_sum=%.4f err=<nil>\n",
      $result->{risers},
      $result->{riser},
      $result->{treads},
      $result->{total_run},
      $result->{angle},
      $result->{nosing_line},
      $result->{step_sum};
  ```

  ```text
  risers=16 riser=0.1750 treads=15 total_run=4.2000 angle=0.5586 nosing_line=4.9528 step_sum=0.6300 err=<nil>
  ```

- **Method:** Rounds the required riser count up, then divides the height equally.

### `stair_check`

- **In plain words:** Checks a stair step against the limits you supply. Use it to see which of the height, depth and step-sum checks pass.

- **Call:** `Math::RiceMath::ArchGeom::stair_check(...)` after `use Math::RiceMath::ArchGeom qw(stair_check);`. Single precision: `stair_check_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `riser` | number | L | step height | positive |
  | `tread` | number | L | step depth | positive |
  | `limits` | hash ref | `StairLimits` | your `riser_min` | `riser_max`, `tread_min`, `tread_max`, `step_sum_min` and `step_sum_max` (L), all nonnegative with each minimum at most its maximum |

- **Result:** an unblessed hash reference with these fields: `riser_ok`, `tread_ok`, `step_sum_ok`, `all_ok`. `StairCheck` with `riser_ok`, `tread_ok` and `step_sum_ok` flags. A value on a limit passes.

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input or limit is not finite or is outside its range, or a minimum exceeds its maximum. A failed comparison returns a false flag, not an error. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(stair_check);
  my $result = stair_check( 0.175, 0.28, { riser_min => 0.1, riser_max => 0.2, tread_min => 0.25, tread_max => 0.4, step_sum_min => 0.6, step_sum_max => 0.65 } );
  printf "riser_ok=%s tread_ok=%s step_sum_ok=%s all_ok=%s err=<nil>\n",
      $result->{riser_ok} ? 'true' : 'false',
      $result->{tread_ok} ? 'true' : 'false',
      $result->{step_sum_ok} ? 'true' : 'false',
      $result->{all_ok} ? 'true' : 'false';
  ```

  ```text
  riser_ok=true tread_ok=true step_sum_ok=true all_ok=true err=<nil>
  ```

- **Method:** Compares the riser, tread and step sum with inclusive limits.

### `spiral_stair_layout`

- **In plain words:** Splits a turning stair into equal steps. Use it to find tread sizes along the path where a person walks.

- **Call:** `Math::RiceMath::ArchGeom::spiral_stair_layout(...)` after `use Math::RiceMath::ArchGeom qw(spiral_stair_layout);`. Single precision: `spiral_stair_layout_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `total_rise` | number | L | total height | positive |
  | `max_riser` | number | L | largest step height | positive |
  | `turn` | number | radians | total rotation | positive with no upper bound |
  | `walkline_radius` | number | L | distance from the centre to the walking path | positive |

- **Result:** an unblessed hash reference with these fields: `risers`, `riser`, `treads`, `tread_angle`, `walkline_tread`, `walkline_angle`, `rise_per_turn`. `SpiralStairLayout`: riser and tread counts; riser height (L); tread angle (radians); tread length along the walkline (L); walkline slope angle (radians); height gained per full turn (L).

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or positive, the count exceeds 16,777,216 risers, only one riser is needed, or a result overflows. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(spiral_stair_layout);
  my $result = spiral_stair_layout( 2.8, 0.2, 6.2832, 0.6 );
  printf "risers=%d riser=%.4f treads=%d tread_angle=%.4f walkline_tread=%.4f walkline_angle=%.4f rise_per_turn=%.4f err=<nil>\n",
      $result->{risers},
      $result->{riser},
      $result->{treads},
      $result->{tread_angle},
      $result->{walkline_tread},
      $result->{walkline_angle},
      $result->{rise_per_turn};
  ```

  ```text
  risers=14 riser=0.2000 treads=13 tread_angle=0.4833 walkline_tread=0.2900 walkline_angle=0.6038 rise_per_turn=2.6000 err=<nil>
  ```

- **Method:** Divides the height into equal risers and the turn among the treads.

### `ramp_layout`

- **In plain words:** Splits a ramp into equal sloping runs with level landings between them. Use it to find how much horizontal space the ramp needs.

- **Call:** `Math::RiceMath::ArchGeom::ramp_layout(...)` after `use Math::RiceMath::ArchGeom qw(ramp_layout);`. Single precision: `ramp_layout_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `total_rise` | number | L | total height | positive |
  | `max_slope` | number | ratio, no unit | your largest slope | positive |
  | `max_run_rise` | number | L | your largest height gain per run | positive |
  | `landing` | number | L | length of each intermediate landing | nonnegative |

- **Result:** an unblessed hash reference with these fields: `runs`, `run_rise`, `run_length`, `slope_length`, `total_length`, `angle`. `RampLayout`: run count; rise, horizontal length and sloping length per run (L); total horizontal length including intermediate landings (L); slope angle (radians). End landings are not included.

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or is outside its range, more than 16,777,216 runs are needed, or a result overflows. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(ramp_layout);
  my $result = ramp_layout( 1.2, 0.0833, 0.76, 1.5 );
  printf "runs=%d run_rise=%.4f run_length=%.4f slope_length=%.4f total_length=%.4f angle=%.4f err=<nil>\n",
      $result->{runs},
      $result->{run_rise},
      $result->{run_length},
      $result->{slope_length},
      $result->{total_length},
      $result->{angle};
  ```

  ```text
  runs=2 run_rise=0.6000 run_length=7.2029 slope_length=7.2278 total_length=15.9058 angle=0.0831 err=<nil>
  ```

- **Method:** Rounds the run count up and divides the rise equally at the supplied slope.

### `ramp_check`

- **In plain words:** Checks a ramp run against the slope and height limits you supply. Use it to see which limit a proposed run meets.

- **Call:** `Math::RiceMath::ArchGeom::ramp_check(...)` after `use Math::RiceMath::ArchGeom qw(ramp_check);`. Single precision: `ramp_check_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rise` | number | L | run height gain | positive |
  | `run` | number | L | horizontal distance | positive |
  | `max_slope` | number | ratio, no unit | your largest slope | positive |
  | `max_run_rise` | number | L | your largest run height gain | positive |

- **Result:** an unblessed hash reference with these fields: `slope_ok`, `rise_ok`, `all_ok`. `RampCheck` with `slope_ok` and `rise_ok` flags. A value on a limit passes.

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or positive. A failed comparison returns a false flag, not an error. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(ramp_check);
  my $result = ramp_check( 0.5, 6, 0.0833, 0.76 );
  printf "slope_ok=%s rise_ok=%s all_ok=%s err=<nil>\n",
      $result->{slope_ok} ? 'true' : 'false',
      $result->{rise_ok} ? 'true' : 'false',
      $result->{all_ok} ? 'true' : 'false';
  ```

  ```text
  slope_ok=false rise_ok=true all_ok=false err=<nil>
  ```

- **Method:** Compares rise divided by run and rise with the supplied upper limits.

### `curved_ramp_slopes`

- **In plain words:** Tells you how steep a curved ramp is at its inner edge, centre and outer edge. Use it because the shorter inner path is steeper than the outer path.

- **Call:** `Math::RiceMath::ArchGeom::curved_ramp_slopes(...)` after `use Math::RiceMath::ArchGeom qw(curved_ramp_slopes);`. Single precision: `curved_ramp_slopes_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rise` | number | L | height gain | positive |
  | `turn` | number | radians | rotation along the ramp | positive with no upper bound |
  | `centre_radius` | number | L | radius of the centre path | positive |
  | `width` | number | L | ramp width | positive and less than twice the centre radius |

- **Result:** an unblessed hash reference with these fields: `inner`, `centre`, `outer`, `centre_length`. `CurvedRampSlopes`: `inner`, `centre` and `outer` slopes (ratios, no unit), and sloping `centre_length` (L).

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or is outside its range, or a result overflows. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(curved_ramp_slopes);
  my $result = curved_ramp_slopes( 0.6, 1.5708, 5, 1.5 );
  printf "inner=%.4f centre=%.4f outer=%.4f centre_length=%.4f err=<nil>\n",
      $result->{inner},
      $result->{centre},
      $result->{outer},
      $result->{centre_length};
  ```

  ```text
  inner=0.0899 centre=0.0764 outer=0.0664 centre_length=7.8769 err=<nil>
  ```

- **Method:** Divides rise by each horizontal arc length and finds the sloping centre length.

### `resultant_slope`

- **In plain words:** Combines steepness along a path with steepness across it. Use it to find the greatest slope on that surface.

- **Call:** `Math::RiceMath::ArchGeom::resultant_slope(...)` after `use Math::RiceMath::ArchGeom qw(resultant_slope);`. Single precision: `resultant_slope_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `running` | number | ratio, no unit | slope along the path | none stated |
  | `cross` | number | ratio, no unit | slope across it; both finite | with either sign allowed |

- **Result:** a Perl number. Nonnegative combined slope (ratio, no unit).

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or the result overflows. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(resultant_slope);
  my $value = resultant_slope( 0.05, 0.02 );
  printf "value=%.6f err=<nil>\n", $value;
  ```

  ```text
  value=0.053852 err=<nil>
  ```

- **Method:** Finds the length of a right triangle whose sides are the two slopes.

### `polygon_props`

- **In plain words:** Finds the area, edge length and balance point of a flat shape with straight sides. Use it for a floor outline or a site boundary.

- **Call:** `Math::RiceMath::ArchGeom::polygon_props(...)` after `use Math::RiceMath::ArchGeom qw(polygon_props);`. Single precision: `polygon_props_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | array ref of [x, y] pairs | pairs of x and y coordinates, L | at least three finite points in boundary order | with nonzero area. Either direction is allowed. Edges must not cross; the function does not check crossings |

- **Result:** an unblessed hash reference with these fields: `area`, `signed_area`, `perimeter`, `cx`, `cy`. `PolygonProps`: positive `area` and `signed_area` (L²), `perimeter` (L), and centroid coordinates `cx`, `cy` (L). Counterclockwise order gives positive signed area.

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: There are fewer than three points, a coordinate is not finite, the calculated area is zero, or a result is not finite. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(polygon_props);
  my $result = polygon_props( [ [ 0, 0 ], [ 4, 0 ], [ 4, 3 ], [ 0, 3 ] ] );
  printf "area=%.4f signed_area=%.4f perimeter=%.4f cx=%.4f cy=%.4f err=<nil>\n",
      $result->{area},
      $result->{signed_area},
      $result->{perimeter},
      $result->{cx},
      $result->{cy};
  ```

  ```text
  area=12.0000 signed_area=12.0000 perimeter=14.0000 cx=2.0000 cy=1.5000 err=<nil>
  ```

- **Method:** Adds edge contributions relative to the first vertex using the shoelace method.

### `polygon_volume_under_plane`

- **In plain words:** Finds how much space lies between a flat base shape and a sloping surface. Use it for a height that changes steadily across a site. Parts below zero height subtract from the volume.

- **Call:** `Math::RiceMath::ArchGeom::polygon_volume_under_plane(...)` after `use Math::RiceMath::ArchGeom qw(polygon_volume_under_plane);`. Single precision: `polygon_volume_under_plane_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | array ref of [x, y] pairs | coordinate pairs, L | the same range as `polygon_props` | none stated |
  | `z0` | number | L | surface height at the coordinate origin | none stated |
  | `gx` | number | none | `gy` (ratios | no unit), height changes per unit x and y distance; these three values must be finite and may have either sign |

- **Result:** a Perl number. Signed volume (L³).

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: The boundary has fewer than three points, nonfinite coordinates or zero calculated area, another input is not finite, or the volume is not finite. Crossings are not checked. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(polygon_volume_under_plane);
  my $value = polygon_volume_under_plane( [ [ 0, 0 ], [ 4, 0 ], [ 4, 3 ], [ 0, 3 ] ], 1, 0.1, 0 );
  printf "value=%.6f err=<nil>\n", $value;
  ```

  ```text
  value=14.400000 err=<nil>
  ```

- **Method:** Multiplies the polygon area by the plane height at its centroid.

### `polygon_with_holes_props`

- **In plain words:** Finds the usable area and balance point of a flat shape with openings. Use it for a floor with spaces to leave out. The edge length includes the edges of the openings.

- **Call:** `Math::RiceMath::ArchGeom::polygon_with_holes_props(...)` after `use Math::RiceMath::ArchGeom qw(polygon_with_holes_props);`. Single precision: `polygon_with_holes_props_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `outer` | array ref of [x, y] pairs | coordinate pairs, L | the outer boundary | none stated |
  | `holes` | array ref of rings | list of boundaries, coordinate pairs, L | possibly empty. Each boundary needs at least three finite points and nonzero area | in either direction. The remaining area must be positive. Supply holes inside the outer boundary with no overlap or crossing; containment and intersections are not checked |

- **Result:** an unblessed hash reference with these fields: `area`, `signed_area`, `perimeter`, `cx`, `cy`. `PolygonProps`: net area and signed area (L²), total boundary perimeter (L), and net centroid coordinates (L). Signed area follows the outer boundary direction.

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: A boundary has too few points, a coordinate is not finite, a boundary has zero area, the net area is not positive, or a checked calculation is not finite. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(polygon_with_holes_props);
  my $result = polygon_with_holes_props( [ [ 0, 0 ], [ 10, 0 ], [ 10, 10 ], [ 0, 10 ] ], [ [ [ 4, 4 ], [ 6, 4 ], [ 6, 6 ], [ 4, 6 ] ] ] );
  printf "area=%.4f signed_area=%.4f perimeter=%.4f cx=%.4f cy=%.4f err=<nil>\n",
      $result->{area},
      $result->{signed_area},
      $result->{perimeter},
      $result->{cx},
      $result->{cy};
  ```

  ```text
  area=96.0000 signed_area=96.0000 perimeter=48.0000 cx=5.0000 cy=5.0000 err=<nil>
  ```

- **Method:** Subtracts hole areas and their area-weighted centre positions from the outer shape.

### `polygon_clip_half_plane`

- **In plain words:** Cuts a flat shape along a straight line and keeps the part on the left of the line. Use it to trim a floor outline at a boundary.

- **Call:** `Math::RiceMath::ArchGeom::polygon_clip_half_plane(...)` after `use Math::RiceMath::ArchGeom qw(polygon_clip_half_plane);`. Single precision: `polygon_clip_half_plane_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | array ref of [x, y] pairs | coordinate pairs, L | the ring to cut | at least three finite points, no repeated closing point, no collinear neighbours, no crossing edges |
  | `line_start` | array ref [x, y] | coordinate pair, L | first point of the directed line | finite |
  | `line_end` | array ref [x, y] | coordinate pair, L | second point of the directed line | finite, not equal to line_start |

- **Result:** an array ref of [x, y] pairs: the cut ring in the order and direction of the input. It is empty when only the boundary touches the kept side.

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: The ring has fewer than three points, repeats a point, crosses itself, a coordinate is not finite, the two line points are equal, or the cut splits the ring into separate pieces.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(polygon_clip_half_plane);
  my $result = polygon_clip_half_plane( [ [ 0, 0 ], [ 2, 0 ], [ 0, 2 ] ], [ 1, -1 ], [ 1, 3 ] );
  print join( q{ }, map { join q{,}, @{$_} } @{$result} ), "\n";
  ```

  ```text
  0,0 1,0 1,1 0,2
  ```

- **Method:** Finds the signed distance of each vertex from the line and adds a point where an edge changes sign.

### `polygon_clip_convex`

- **In plain words:** Cuts a flat shape to the inside of a convex shape. Use it to find the part of a floor outline that lies inside a room or window frame.

- **Call:** `Math::RiceMath::ArchGeom::polygon_clip_convex(...)` after `use Math::RiceMath::ArchGeom qw(polygon_clip_convex);`. Single precision: `polygon_clip_convex_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | array ref of [x, y] pairs | coordinate pairs, L | the ring to cut | at least three finite points, no repeated closing point, no collinear neighbours, no crossing edges |
  | `clip` | array ref of [x, y] pairs | coordinate pairs, L | the strictly convex ring to cut with | either direction; at least three points |

- **Result:** an array ref of [x, y] pairs: the part of the first ring inside the clip ring, in the order of the input. It is empty when the two rings only touch.

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: A ring is not valid, the clip ring is not strictly convex, a coordinate is not finite, or a cut splits the ring into separate pieces.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(polygon_clip_convex);
  my $result = polygon_clip_convex(
      [ [ 0, 0 ], [ 4, 0 ], [ 4, 4 ], [ 0, 4 ] ],
      [ [ 1, 1 ], [ 5, 1 ], [ 5, 5 ], [ 1, 5 ] ]
  );
  print join( q{ }, map { join q{,}, @{$_} } @{$result} ), "\n";
  ```

  ```text
  4,1 4,4 1,4 1,1
  ```

- **Method:** Cuts the ring once for each edge of the clip ring.

### `polygon_offset`

- **In plain words:** Moves every edge of a flat shape out or in by one distance and joins the corners. Use it to find an outline a wall thickness larger or smaller.

- **Call:** `Math::RiceMath::ArchGeom::polygon_offset(...)` after `use Math::RiceMath::ArchGeom qw(polygon_offset);`. Single precision: `polygon_offset_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | array ref of [x, y] pairs | coordinate pairs, L | the ring to offset | at least three finite points, no repeated closing point, no collinear neighbours, no crossing edges |
  | `distance` | number | L | positive grows the shape, negative shrinks it, zero copies it | finite |
  | `miter_limit` | number | none | longest corner tip as a multiple of the distance; a longer tip is cut with a bevel | at least 1 |

- **Result:** an array ref of [x, y] pairs. A bevelled corner gives two points, so the result has from n to 2n points.

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: The ring is not valid, the miter limit is below 1, a coordinate is not finite, the shape vanishes, the new ring crosses itself, or an inward offset would split the shape.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(polygon_offset);
  my $result = polygon_offset( [ [ 0, 0 ], [ 4, 0 ], [ 4, 4 ], [ 0, 4 ] ], -1, 2 );
  print join( q{ }, map { join q{,}, @{$_} } @{$result} ), "\n";
  ```

  ```text
  1,1 3,1 3,3 1,3
  ```

- **Method:** Shifts both lines at each corner and takes their meeting point, or a bevel when the tip is too long.

### `polygon_triangulate`

- **In plain words:** Splits a flat shape into triangles. Use it when a tool needs triangles, for example to find areas or draw a floor.

- **Call:** `Math::RiceMath::ArchGeom::polygon_triangulate(...)` after `use Math::RiceMath::ArchGeom qw(polygon_triangulate);`. Single precision: `polygon_triangulate_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | array ref of [x, y] pairs | coordinate pairs, L | the ring to split | at least three finite points, no repeated closing point, no collinear neighbours, no crossing edges |

- **Result:** an array ref of triangles. Each triangle is an array ref of three zero-based indexes into the input vertices. A ring of n points gives n - 2 triangles.

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: The ring has fewer than three points, repeats a point, crosses itself, or a coordinate is not finite.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(polygon_triangulate);
  my $result = polygon_triangulate( [ [ 0, 0 ], [ 4, 0 ], [ 4, 4 ], [ 0, 4 ] ] );
  print join( q{ }, map { join q{,}, @{$_} } @{$result} ), "\n";
  ```

  ```text
  3,0,1 1,2,3
  ```

- **Method:** Clips ears: a corner whose triangle holds no other vertex is cut off until three points remain.

### `grid_volume`

- **In plain words:** Finds the volume above or below a chosen height from a grid of measured heights. Use it when site measurements are spaced equally in rows and columns. Heights below the chosen height subtract from the volume.

- **Call:** `Math::RiceMath::ArchGeom::grid_volume(...)` after `use Math::RiceMath::ArchGeom qw(grid_volume);`. Single precision: `grid_volume_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `heights` | array ref of numbers | L | finite grid heights listed row by row | none stated |
  | `columns` | integer | count | at least 2 | with an exact number of complete rows and at least 2 rows |
  | `dx` | number | none | `dy` (L) | positive column and row spacing |
  | `datum` | number | L | finite reference height of either sign | none stated |

- **Result:** a Perl number. Signed volume (L³).

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: Heights or datum are not finite, the grid shape is invalid, spacing is not finite or positive, or the volume is not finite. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(grid_volume);
  my $value = grid_volume( [ 1, 2, 3, 4 ], 2, 1, 1, 0 );
  printf "value=%.6f err=<nil>\n", $value;
  ```

  ```text
  value=2.500000 err=<nil>
  ```

- **Method:** Adds each cell area times the mean of its four corner heights above the datum.

### `truncated_prism_volume`

- **In plain words:** Finds the volume over a triangular base with a height at each corner. Use it when a site surface is split into triangles. Negative heights subtract from the volume.

- **Call:** `Math::RiceMath::ArchGeom::truncated_prism_volume(...)` after `use Math::RiceMath::ArchGeom qw(truncated_prism_volume);`. Single precision: `truncated_prism_volume_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | array ref of 3 [x, y] pairs | exactly three x and y pairs, L | finite points forming a nonzero-area triangle | none stated |
  | `heights` | array ref of 3 numbers | exactly three values, L | finite heights at the corresponding corners | with either sign allowed |

- **Result:** a Perl number. Signed volume (L³).

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: A coordinate or height is not finite, the calculated triangle area is zero or NaN, or the volume is not finite. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(truncated_prism_volume);
  my $value = truncated_prism_volume( [ [ 0, 0 ], [ 4, 0 ], [ 0, 3 ] ], [ 1, 2, 3 ] );
  printf "value=%.6f err=<nil>\n", $value;
  ```

  ```text
  value=12.000000 err=<nil>
  ```

- **Method:** Multiplies the triangle area by the mean of its three corner heights.

### `prismoidal_volume`

- **In plain words:** Finds a solid's volume from slices at its two ends and middle. Use it when the middle size helps describe a changing shape.

- **Call:** `Math::RiceMath::ArchGeom::prismoidal_volume(...)` after `use Math::RiceMath::ArchGeom qw(prismoidal_volume);`. Single precision: `prismoidal_volume_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a1` | number | none | `am` | `a2` (L²), first-end, middle and second-end cross-section areas, nonnegative |
  | `length` | number | L | distance between ends | positive |

- **Result:** a Perl number. Volume (L³), exact for a prismoid.

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or is outside its range, or the volume is not finite. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(prismoidal_volume);
  my $value = prismoidal_volume( 10, 12, 14, 6 );
  printf "value=%.6f err=<nil>\n", $value;
  ```

  ```text
  value=72.000000 err=<nil>
  ```

- **Method:** Uses the prismoidal weighted average of the end and middle areas.

### `average_end_area_volume`

- **In plain words:** Estimates volume from the areas at two ends. Use it when you have end measurements but no middle measurement.

- **Call:** `Math::RiceMath::ArchGeom::average_end_area_volume(...)` after `use Math::RiceMath::ArchGeom qw(average_end_area_volume);`. Single precision: `average_end_area_volume_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a1` | number | none | `a2` (L²) | end cross-section areas, nonnegative |
  | `length` | number | L | distance between ends | positive |

- **Result:** a Perl number. Volume (L³), exact when cross-section area changes at a constant rate along the length.

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or is outside its range, or the volume is not finite. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(average_end_area_volume);
  my $value = average_end_area_volume( 10, 14, 6 );
  printf "value=%.6f err=<nil>\n", $value;
  ```

  ```text
  value=72.000000 err=<nil>
  ```

- **Method:** Multiplies the mean of the end areas by the length.

### `frustum_volume`

- **In plain words:** Finds the volume of a pyramid with its tip cut off. Use it when the two parallel ends have the same shape at different sizes. One end may be a point.

- **Call:** `Math::RiceMath::ArchGeom::frustum_volume(...)` after `use Math::RiceMath::ArchGeom qw(frustum_volume);`. Single precision: `frustum_volume_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a1` | number | none | `a2` (L²) | areas of the similar parallel ends, nonnegative |
  | `height` | number | L | perpendicular distance between ends | positive |

- **Result:** a Perl number. Volume (L³).

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or is outside its range, or the volume is not finite. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(frustum_volume);
  my $value = frustum_volume( 4, 9, 3 );
  printf "value=%.6f err=<nil>\n", $value;
  ```

  ```text
  value=19.000000 err=<nil>
  ```

- **Method:** Uses the pyramid-frustum formula with the geometric mean of the end areas.

### `cone_frustum_volume`

- **In plain words:** Finds the volume of a cone with its tip cut off. Use it for a solid with two circular parallel ends. One end may be a point.

- **Call:** `Math::RiceMath::ArchGeom::cone_frustum_volume(...)` after `use Math::RiceMath::ArchGeom qw(cone_frustum_volume);`. Single precision: `cone_frustum_volume_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r1` | number | none | `r2` (L) | end radii, nonnegative |
  | `height` | number | L | perpendicular distance between ends | positive |

- **Result:** a Perl number. Volume (L³).

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or is outside its range, or the volume is not finite. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(cone_frustum_volume);
  my $value = cone_frustum_volume( 1, 2, 3 );
  printf "value=%.6f err=<nil>\n", $value;
  ```

  ```text
  value=21.991149 err=<nil>
  ```

- **Method:** Uses the circular cone-frustum formula.

### `spherical_cap_volume`

- **In plain words:** Finds the volume of a rounded cap cut from a sphere. Use it when you know the sphere size and the cap height.

- **Call:** `Math::RiceMath::ArchGeom::spherical_cap_volume(...)` after `use Math::RiceMath::ArchGeom qw(spherical_cap_volume);`. Single precision: `spherical_cap_volume_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `radius` | number | L | sphere radius | positive |
  | `height` | number | L | distance from the cut plane to the cap top | from 0 through twice the radius, inclusive |

- **Result:** a Perl number. Volume (L³); zero height gives zero volume.

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or is outside its range, or the volume is not finite. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(spherical_cap_volume);
  my $value = spherical_cap_volume( 2, 1 );
  printf "value=%.6f err=<nil>\n", $value;
  ```

  ```text
  value=5.235988 err=<nil>
  ```

- **Method:** Uses the spherical-cap formula.

### `hip_valley`

- **In plain words:** Finds the length and direction of a roof join above a right-angle corner. Use it for a hip or valley where two roof slopes meet.

- **Call:** `Math::RiceMath::ArchGeom::hip_valley(...)` after `use Math::RiceMath::ArchGeom qw(hip_valley);`. Single precision: `hip_valley_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rise` | number | L | height of the join | positive |
  | `pitch_a` | number | none | `pitch_b` (ratios | no unit), the two roof pitches, positive |

- **Result:** an unblessed hash reference with these fields: `plan_length`, `length`, `pitch`, `plan_angle`, `dihedral`. `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or positive, or a result is not finite. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(hip_valley);
  my $result = hip_valley( 3, 0.5, 0.5 );
  printf "plan_length=%.4f length=%.4f pitch=%.4f plan_angle=%.4f dihedral=%.4f err=<nil>\n",
      $result->{plan_length},
      $result->{length},
      $result->{pitch},
      $result->{plan_angle},
      $result->{dihedral};
  ```

  ```text
  plan_length=8.4853 length=9.0000 pitch=0.3536 plan_angle=0.7854 dihedral=0.6435 err=<nil>
  ```

- **Method:** Finds the intersection of two roof planes above a right-angle plan corner.

### `hip_valley_at_corner`

- **In plain words:** Finds a roof join above a corner that need not be a right angle. Use it for a hip or valley above an angled building corner.

- **Call:** `Math::RiceMath::ArchGeom::hip_valley_at_corner(...)` after `use Math::RiceMath::ArchGeom qw(hip_valley_at_corner);`. Single precision: `hip_valley_at_corner_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rise` | number | L | height of the join | positive |
  | `pitch_a` | number | none | `pitch_b` (ratios | no unit), roof pitches, positive |
  | `corner` | number | radians | interior plan corner angle | greater than 0 and less than pi |

- **Result:** an unblessed hash reference with these fields: `plan_length`, `length`, `pitch`, `plan_angle`, `dihedral`. `HipValley`: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or is outside its range, or a checked calculation is not finite. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(hip_valley_at_corner);
  my $result = hip_valley_at_corner( 3, 0.5, 0.75, 1.5708 );
  printf "plan_length=%.4f length=%.4f pitch=%.4f plan_angle=%.4f dihedral=%.4f err=<nil>\n",
      $result->{plan_length},
      $result->{length},
      $result->{pitch},
      $result->{plan_angle},
      $result->{dihedral};
  ```

  ```text
  plan_length=7.2111 length=7.8102 pitch=0.4160 plan_angle=0.9828 dihedral=0.7734 err=<nil>
  ```

- **Method:** Solves the roof-plane intersection at the supplied corner angle.

### `roof_surface_area`

- **In plain words:** Finds how much sloping roof surface covers a horizontal area. Use it to estimate the area of roofing material for one roof plane.

- **Call:** `Math::RiceMath::ArchGeom::roof_surface_area(...)` after `use Math::RiceMath::ArchGeom qw(roof_surface_area);`. Single precision: `roof_surface_area_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plan_area` | number | L² | area seen from above | positive |
  | `pitch` | number | ratio, no unit | roof steepness | nonnegative |

- **Result:** a Perl number. Sloping surface area (L²).

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or is outside its range, or the area is not finite. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(roof_surface_area);
  my $value = roof_surface_area( 100, 0.5 );
  printf "value=%.6f err=<nil>\n", $value;
  ```

  ```text
  value=111.803399 err=<nil>
  ```

- **Method:** Multiplies plan area by the slope factor.

### `gable_end_area`

- **In plain words:** Finds the triangular wall area below a roof with two equal slopes. Use it when you know the full roof width and steepness.

- **Call:** `Math::RiceMath::ArchGeom::gable_end_area(...)` after `use Math::RiceMath::ArchGeom qw(gable_end_area);`. Single precision: `gable_end_area_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `span` | number | L | full width between the roof supports | positive |
  | `pitch` | number | ratio, no unit | roof steepness | nonnegative |

- **Result:** a Perl number. Gable triangle area (L²).

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or is outside its range, or the area is not finite. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(gable_end_area);
  my $value = gable_end_area( 8, 0.5 );
  printf "value=%.6f err=<nil>\n", $value;
  ```

  ```text
  value=8.000000 err=<nil>
  ```

- **Method:** Uses the triangle area with the rise implied by half the span.

### `shadow_angles`

- **In plain words:** Tells you where the sun is relative to a wall. Use it before working out the shade from an overhang or fin. You supply the sun position.

- **Call:** `Math::RiceMath::ArchGeom::shadow_angles(...)` after `use Math::RiceMath::ArchGeom qw(shadow_angles);`. Single precision: `shadow_angles_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `altitude` | number | radians | sun angle above the horizon | from -pi/2 through pi/2 |
  | `azimuth` | number | radians | sun direction | from -TAU through TAU |
  | `wall_azimuth` | number | radians | outward wall-normal direction in the same convention | from -TAU through TAU; all endpoints are included |

- **Result:** an unblessed hash reference with these fields: `horizontal`, `vertical`, `facing`. `ShadowAngles`: horizontal angle in (-pi, pi] and vertical angle (radians), plus `facing`, true when the sun is above the horizon and in front of the wall. Check the flag before using shade functions.

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or is outside its range, or a result is not finite. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(shadow_angles);
  my $result = shadow_angles( 0.6, 0.5, 0 );
  printf "horizontal=%.4f vertical=%.4f facing=%s err=<nil>\n",
      $result->{horizontal},
      $result->{vertical},
      $result->{facing} ? 'true' : 'false';
  ```

  ```text
  horizontal=0.5000 vertical=0.6622 facing=true err=<nil>
  ```

- **Method:** Wraps the direction difference and projects the sun direction onto the wall's vertical plane.

### `overhang_shade`

- **In plain words:** Finds the part of a window's height shaded by an overhang. Use it when the overhang extends far enough on both sides that its ends do not affect the shade.

- **Call:** `Math::RiceMath::ArchGeom::overhang_shade(...)` after `use Math::RiceMath::ArchGeom qw(overhang_shade);`. Single precision: `overhang_shade_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `projection` | number | L | reach out from the wall | positive |
  | `gap` | number | L | vertical distance above the window | nonnegative |
  | `height` | number | L | window height | positive |
  | `vertical_angle` | number | radians | vertical shadow angle | at least 0 and less than pi/2 |

- **Result:** a Perl number. Shaded height fraction, from 0 through 1, with no unit.

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(overhang_shade);
  my $value = overhang_shade( 1, 0.2, 2, 0.8 );
  printf "value=%.6f err=<nil>\n", $value;
  ```

  ```text
  value=0.414819 err=<nil>
  ```

- **Method:** Projects the overhang shadow down the wall and limits the covered height to the window.

### `overhang_projection`

- **In plain words:** Finds how far an overhang must reach to shade a chosen part of a window. Use it when you have a shade target for a given sun direction.

- **Call:** `Math::RiceMath::ArchGeom::overhang_projection(...)` after `use Math::RiceMath::ArchGeom qw(overhang_projection);`. Single precision: `overhang_projection_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gap` | number | L | vertical distance above the window | nonnegative |
  | `height` | number | L | window height | positive |
  | `vertical_angle` | number | radians | vertical shadow angle | greater than 0 and less than pi/2 |
  | `fraction` | number | no unit | wanted shaded height fraction | from 0 through 1, inclusive |

- **Result:** a Perl number. Required projection (L) for an overhang whose side ends do not affect shade.

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or is outside its range, or the projection is not finite. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(overhang_projection);
  my $value = overhang_projection( 0.2, 2, 0.8, 0.5 );
  printf "value=%.6f err=<nil>\n", $value;
  ```

  ```text
  value=1.165458 err=<nil>
  ```

- **Method:** Divides the required shadow drop by the tangent of the vertical shadow angle.

### `fin_shade`

- **In plain words:** Finds the part of a window's width shaded by a side fin. Use it for a fin on the sun side that is tall enough for its top and bottom ends to have no effect.

- **Call:** `Math::RiceMath::ArchGeom::fin_shade(...)` after `use Math::RiceMath::ArchGeom qw(fin_shade);`. Single precision: `fin_shade_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `projection` | number | L | reach out from the wall | positive |
  | `gap` | number | L | horizontal distance beside the window | nonnegative |
  | `width` | number | L | window width | positive |
  | `horizontal_angle` | number | radians | horizontal shadow angle | greater than -pi/2 and less than pi/2 |

- **Result:** a Perl number. Shaded width fraction, from 0 through 1, with no unit.

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or is outside its range. The calculation limits the fraction to 0 through 1, including when its intermediate value overflows. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(fin_shade);
  my $value = fin_shade( 0.5, 0.1, 1.5, 0.6 );
  printf "value=%.6f err=<nil>\n", $value;
  ```

  ```text
  value=0.161379 err=<nil>
  ```

- **Method:** Projects the fin shadow across the wall and limits the covered width to the window.

### `finite_overhang_shade`

- **In plain words:** Finds the part of a window's area shaded by an overhang with a limited width. Use it when sunlight can pass around either end of the overhang.

- **Call:** `Math::RiceMath::ArchGeom::finite_overhang_shade(...)` after `use Math::RiceMath::ArchGeom qw(finite_overhang_shade);`. Single precision: `finite_overhang_shade_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `overhang` | hash ref | `FiniteOverhang` | : `projection` (L) | positive reach from the wall |
  | `gap` | ? | L | nonnegative height above the window | none stated |
  | `left` | ? | none | `right` (L) | nonnegative extensions past the window edges. `width`, `height` (L), window sizes, positive |
  | `vertical_angle` | number | radians | at least 0 and less than pi/2 | none stated |
  | `horizontal_angle` | number | radians | greater than -pi/2 and less than pi/2. Positive horizontal angles use the right extension; negative angles use the left | none stated |

- **Result:** a Perl number. Shaded window area fraction, from 0 through 1, with no unit.

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input or overhang field is not finite or is outside its range, or a checked calculation is not finite. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(finite_overhang_shade);
  my $value = finite_overhang_shade( { projection => 1, gap => 0.2, left => 0.3, right => 0.3 }, 2, 2, 0.8, 0.3 );
  printf "value=%.6f err=<nil>\n", $value;
  ```

  ```text
  value=0.414783 err=<nil>
  ```

- **Method:** Integrates the clipped shadow height across the window width.

### `arc_from_chord_rise`

- **In plain words:** Finds the circle size and curved length of an arch from its width and rise. Use it when you can measure the straight distance between the ends and the greatest height above that line.

- **Call:** `Math::RiceMath::ArchGeom::arc_from_chord_rise(...)` after `use Math::RiceMath::ArchGeom qw(arc_from_chord_rise);`. Single precision: `arc_from_chord_rise_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `chord` | number | L | straight distance between arc ends | positive |
  | `rise` | number | L | greatest distance from chord to arc | positive. Rise may exceed half the chord for an arc larger than a semicircle |

- **Result:** an unblessed hash reference with these fields: `radius`, `angle`, `chord`, `rise`, `arc_length`, `area`. `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or positive, or a result is not finite. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(arc_from_chord_rise);
  my $result = arc_from_chord_rise( 6, 1 );
  printf "radius=%.4f angle=%.4f chord=%.4f rise=%.4f arc_length=%.4f area=%.4f err=<nil>\n",
      $result->{radius},
      $result->{angle},
      $result->{chord},
      $result->{rise},
      $result->{arc_length},
      $result->{area};
  ```

  ```text
  radius=5.0000 angle=1.2870 chord=6.0000 rise=1.0000 arc_length=6.4350 area=4.0875 err=<nil>
  ```

- **Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.

### `arc_from_radius_angle`

- **In plain words:** Finds the size of a circular arc when you know its circle radius and angle. Use it to find the curved length or the area between the arc and its straight chord.

- **Call:** `Math::RiceMath::ArchGeom::arc_from_radius_angle(...)` after `use Math::RiceMath::ArchGeom qw(arc_from_radius_angle);`. Single precision: `arc_from_radius_angle_f32(...)`, same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `radius` | number | L | circle radius | positive |
  | `angle` | number | radians | central angle | greater than 0 and less than TAU |

- **Result:** an unblessed hash reference with these fields: `radius`, `angle`, `chord`, `rise`, `arc_length`, `area`. `ArcSegment`: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

- **Errors:** the call dies with an exception object. `Math::RiceMath::ArchGeom::Error::InvalidInput` (test: `$@->isa('Math::RiceMath::ArchGeom::Error::InvalidInput')`), and `field` names the input. Cause: An input is not finite or is outside its range, or a result is not finite. Correct: give finite values inside the limits of the Inputs table. `Math::RiceMath::ArchGeom::Error::NotFinite` means that the result is too large for the number type. Correct: use smaller values or the double precision call.

- **Example:**

  ```perl
  use Math::RiceMath::ArchGeom qw(arc_from_radius_angle);
  my $result = arc_from_radius_angle( 5, 1 );
  printf "radius=%.4f angle=%.4f chord=%.4f rise=%.4f arc_length=%.4f area=%.4f err=<nil>\n",
      $result->{radius},
      $result->{angle},
      $result->{chord},
      $result->{rise},
      $result->{arc_length},
      $result->{area};
  ```

  ```text
  radius=5.0000 angle=1.0000 chord=4.7943 rise=0.6121 arc_length=5.0000 area=1.9816 err=<nil>
  ```

- **Method:** Uses circle geometry and a small-angle series for segment area to reduce rounding loss.


## Errors

Catch an exception with `eval`. Save `$@` at once. Check `ref` first, then use `->isa`:

```perl
use Math::RiceMath::ArchGeom qw(rafter_length);
my $ok = eval { rafter_length( 0, 0.5 ); 1 };
my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::ArchGeom::Error::InvalidInput') ) {
    printf "kind=%s field=%s position=%d\n", $error->kind_name, $error->field, $error->position;
}
```

```text
kind=invalid_input field=run position=0
```

- The exception classes are `Math::RiceMath::ArchGeom::Error::InvalidInput`, `NotFinite`, `NullPointer`, `Panic`, `UnknownError` and `LibraryNotFound`. All inherit from `Math::RiceMath::ArchGeom::Error`.
- The accessors are `status`, `kind`, `kind_name`, `field`, `reason` and `position`. `position` is the zero-based position of the C argument. The accessors `expected`, `found`, `index`, `expected_value` and `found_value` are undefined unless the C library sets them.
- Stringification gives the message. Each exception holds its own details.
- A wrong Perl call, such as a missing hash key or the wrong number of arguments, gives a plain `croak` string, not an object. So test `ref $error` before `->isa`.
- `LibraryNotFound` means that the C library was not found. Its message names the paths. It is raised on the first computing call.

## Number types

- Inputs are Perl numbers. The call without a suffix computes in double precision (`f64`).
- A call with the suffix `_f32` rounds the inputs to single precision and returns single precision results as Perl numbers.
- Counts, such as `risers`, are integers. Layout counts are at most 2^24.
- Flags, such as `all_ok`, are 0 or 1.

## Accuracy

The Perl module calls the Rust calculations through the C library. It gives the same numbers as the Rust code and the C library. The Perl tests replay the results that the Rust code gives for the shared case files of this library (`float64` and `float32` rows) and compare them with the Perl results. The comparison uses the tolerance of each row, the same bounds as the Rust tests.

## Release notes

Newest first. These are the notes that a Perl user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-arch-geom/blob/main/CHANGELOG.md).

### Rust 0.1.1, 2026-12-08

- Perl support is in this repository. Install the CPAN package with `cpanm Math::RiceMath::ArchGeom`, or build it from a checkout, as in Install.

### Rust 0.1.0, 2026-12-07

- First release of the calculations that the Perl module calls.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-arch-geom/issues).

## Stair openings, framing and window grids

## Stair, framing and shading calls

Functions: `winder_tread`, `flight_clear_height`, `winder_clear_height`, `headroom_opening_start`, `stair_landings`, `rafter_cuts`, `hip_roof_framing`, `overhang_fins_shade`, `window_grid_shade`.

| Plain call | Inputs and units | Result |
|---|---|---|
| `winder_tread(1.0, 1.0, 3.0, 1.5)` | angle is in (0, pi) radians. inner_distance is nonnegative; stair_width is positive; walkline_distance is between zero and stair_width. Distances are L. All numbers must be finite. | A hash reference. narrow_width, walkline_width and wide_width are L; area is L². |
| `flight_clear_height(3.0, 4.0, 2.0, 5.0)` | total_rise and total_run are positive L. opening_start is in [0, total_run] L; opening_height is positive L. All numbers must be finite. | A hash reference. vertical and normal are clear heights in L; a negative value means the edge is below the nosing line. |
| `winder_clear_height(2.0, 3.0, 1.0, 5.0)` | turn is positive radians; opening_angle is in [0, turn] radians. winder_rise and opening_height are positive L. All numbers must be finite. | A number. Vertical clear height in L. |
| `headroom_opening_start(3.0, 4.0, 5.0, 2.0)` | total_rise, total_run and opening_height are positive L; min_clear is positive L and must not exceed opening_height. All numbers must be finite. | A number. Distance from the first riser in L; it can exceed total_run. |
| `stair_landings(3.0, 0.2, 1.6, 0.3, 1.0)` | total_rise, max_riser, max_flight_rise and tread_depth are positive L. landing_depth is nonnegative L. max_flight_rise must hold at least one riser. All numbers must be finite. | A hash reference. risers, flights, landings, risers_longest and risers_shortest are integer counts. riser, landing_height and total_run are L. Longer flights come first. |
| `rafter_cuts(0.5, 0.75)` | pitch_a and pitch_b are positive rise/run ratios. All numbers must be finite. | A hash reference. backing_a, backing_b, side_cut_a and side_cut_b are radians. |
| `hip_roof_framing(10.0, 6.0, 0.75, 2.0)` | length, width and spacing are positive L; length must be at least width. pitch is a positive rise/run ratio. All numbers must be finite. | A array reference of group hashes. Each RafterGroup has integer kind (0 common, 1 hip, 2 jack), integer count and length in L. Common and hip groups precede the jack groups. |
| `overhang_fins_shade({ projection => 1, gap => 0, left => 0, right => 0 }, 0.5, 2, 3, 0.5, 0.2)` | overhang is a hash with projection, gap, left and right, in L, with positive projection and nonnegative other fields. fin_projection is nonnegative L. width and height are positive L. vertical_angle is in [0, pi/2) radians; abs(horizontal_angle) is less than pi/2. All numbers must be finite. | A number. Shaded fraction in [0, 1], including overlap only once. |
| `window_grid_shade({ projection => 1, gap => 0, left => 0, right => 0 }, 0.5, { window_width => 2, window_height => 3, spacing_x => 0.2, spacing_y => 0.2, columns => 2, rows => 1 }, 0.5, 0.2)` | overhang and fin_projection have the same units and ranges as overhang_fins_shade. grid is a hash with window_width, window_height, spacing_x, spacing_y, columns and rows: positive window dimensions in L, nonnegative gaps in L, positive integer counts. Angles have the ranges of overhang_fins_shade. All numbers must be finite. | A hash reference. cells is a array reference of shaded areas in row-major order, in L². total is their sum in L². |

All numeric inputs must be finite. Invalid inputs and overflow use the error handling described on this page. The single precision forms take the same inputs and return the same fields.

Single precision calls: `winder_tread_f32`, `flight_clear_height_f32`, `winder_clear_height_f32`, `headroom_opening_start_f32`, `stair_landings_f32`, `rafter_cuts_f32`, `hip_roof_framing_f32`, `overhang_fins_shade_f32`, `window_grid_shade_f32`. They share the input ranges, result fields and errors above.

### Examples

```perl
use strict;
use warnings;
use Math::RiceMath::ArchGeom qw(winder_tread flight_clear_height winder_clear_height headroom_opening_start stair_landings rafter_cuts hip_roof_framing overhang_fins_shade window_grid_shade);
my $result = winder_tread(1.0, 1.0, 3.0, 1.5);
printf "%.6f\n", $result->{narrow_width};
$result = flight_clear_height(3.0, 4.0, 2.0, 5.0);
printf "%.6f\n", $result->{vertical};
$result = winder_clear_height(2.0, 3.0, 1.0, 5.0);
printf "%.6f\n", $result;
$result = headroom_opening_start(3.0, 4.0, 5.0, 2.0);
printf "%.6f\n", $result;
$result = stair_landings(3.0, 0.2, 1.6, 0.3, 1.0);
printf "%.6f\n", $result->{total_run};
$result = rafter_cuts(0.5, 0.75);
printf "%.6f\n", $result->{backing_a};
$result = hip_roof_framing(10.0, 6.0, 0.75, 2.0);
printf "%.6f\n", scalar @{$result};
$result = overhang_fins_shade({ projection => 1, gap => 0, left => 0, right => 0 }, 0.5, 2, 3, 0.5, 0.2);
printf "%.6f\n", $result;
$result = window_grid_shade({ projection => 1, gap => 0, left => 0, right => 0 }, 0.5, { window_width => 2, window_height => 3, spacing_x => 0.2, spacing_y => 0.2, columns => 2, rows => 1 }, 0.5, 0.2);
printf "%.6f\n", $result->{total};
```

```text
1.092605
3.500000
3.500000
4.000000
4.900000
0.250687
3.000000
0.221243
2.420062
```

`window_grid_shade_f32` takes the same inputs and returns the same fields as `window_grid_shade`, with single precision arithmetic.

## Technical notes

For maintainers.

### Why this route

FFI::Platypus calls the shared C library, which calls the Rust core. The Perl
binding contains no geometry formulas. It marshals arrays and records, returns
Perl numbers or hash references, and throws exceptions with the C error details.
FFI::Platypus 2.00 or newer is the only runtime dependency outside Perl's standard
library. Tests use Test2::V0. See [the C library guide](c-api.md) for the ABI.

### Lint and tests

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-arch-geom/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Whole task functions

`roof_areas($kind, $length, $width, $pitch, $overhang)`: Rectangular gable (kind 0) or hip (kind 1) roof; length, width and pitch must be positive, overhang nonnegative. A hip roof requires length at least width. Returns plan_area, roof_area, eave_length, ridge_length, rake_length, hip_length, gable_wall_area, rise and rafter_length.

`stair_design($total_rise, $max_riser, $tread, $limits, $opening_height, $min_clear)`: Combines stair layout, caller limit checks and opening position. Lengths use one unit. All six limits come from the caller. opening_height and min_clear are positive, with min_clear no greater than opening_height. The result includes layout values, check flags and an opening position with a presence flag (has_opening_start is false and opening_start is NaN for a single riser). Both return hash references and have `_f32` forms. limits is the same six-field hash reference as stair_check.

Exports: `roof_areas`, `roof_areas_f32`, `stair_design`, `stair_design_f32`.

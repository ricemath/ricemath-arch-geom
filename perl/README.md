# Math::RiceMath::ArchGeom

Calculate roof lengths, stair and ramp layouts, polygon areas, volumes and shade.
Angles are radians. Give all lengths in the same unit.
You supply the limits for each check.

The Perl module calls the RiceMath C library through FFI::Platypus.
It requires Perl 5.20 or newer and FFI::Platypus 2.00 or newer.
Get a native archive for your platform from the
[release page](https://github.com/ricemath/ricemath-arch-geom/releases).
Extract the archive. Set `RICEMATH_ARCH_GEOM_LIB` to the full library path.
Use `.so` on Linux, `.dylib` on macOS or `.dll` on Windows.

Install the Perl module after the owner publishes it to CPAN:

```sh
cpanm Math::RiceMath::ArchGeom
```

Set `RICEMATH_ARCH_GEOM_LIB` before the first function call.
The loader also checks Alien::RiceMath, distribution share directories,
FFI::CheckLib, platform library paths and standard library directories.
Alien::RiceMath and FFI::CheckLib are optional.
The checkout `target/release` directory is the last search location.
A missing explicit path causes an error.

```perl
use strict;
use warnings;
use Math::RiceMath::ArchGeom qw(rafter_length average_end_area_volume);

printf "Rafter length: %.3f\n", rafter_length(4, 0.75);
printf "Volume: %.3f\n", average_end_area_volume(2, 4, 3);
```

The example prints a length of `5.000` and a volume of `9.000`.
Read the [Perl guide](https://github.com/ricemath/ricemath-arch-geom/blob/HEAD/docs/perl.md)
for all functions and error details.

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.
See LICENSE for the license texts and notices.

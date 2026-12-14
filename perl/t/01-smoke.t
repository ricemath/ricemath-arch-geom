#!/usr/bin/env perl
use strict;
use warnings;
use Test2::V0;
use Carp       qw(croak);
use File::Temp qw(tempdir);
use File::Spec;
use version                  ();
use Math::RiceMath::ArchGeom ();

# Given each platform, when names are requested, then native suffixes are used.
is( [ Math::RiceMath::ArchGeom::library_names('MSWin32') ],
    [qw(ricemath_arch_geom_capi.dll libricemath_arch_geom_capi.dll)],
    'Windows names'
);
is( [ Math::RiceMath::ArchGeom::library_names('darwin') ],
    ['libricemath_arch_geom_capi.dylib'],
    'macOS name'
);
is( [ Math::RiceMath::ArchGeom::library_names('linux') ],
    ['libricemath_arch_geom_capi.so'],
    'Linux name'
);
ok( version::is_strict($Math::RiceMath::ArchGeom::VERSION), 'strict CPAN version' );
is( $Math::RiceMath::ArchGeom::VERSION, 'v0.1.1', 'release version' );

# Given an explicit missing path, when discovery runs, then it fails before fallback.
{
    local $ENV{RICEMATH_ARCH_GEOM_LIB} = '/nonexistent/ricemath-library';
    my $error = dies { Math::RiceMath::ArchGeom::library_path() };
    isa_ok( $error, ['Math::RiceMath::ArchGeom::Error::LibraryNotFound'] );
    like( "$error", qr/RICEMATH_ARCH_GEOM_LIB/xms, 'names override' );
    like(
        "$error",
        qr{https://github.com/ricemath/ricemath-arch-geom/releases}xms,
        'gives archive location'
    );
}

# Given an installed library, when public functions run, then geometry is returned.
my $path;
my $error = dies { $path = Math::RiceMath::ArchGeom::library_path() };
SKIP: {
    if ($error) {
        croak $error if defined $ENV{RICEMATH_ARCH_GEOM_LIB} && length $ENV{RICEMATH_ARCH_GEOM_LIB};
        note("Native calls skipped: $error");
        skip 'native library is not installed', 3;
    }
    is( Math::RiceMath::ArchGeom::rafter_length( 4, 0.75 ),           5, 'rafter length' );
    is( Math::RiceMath::ArchGeom::average_end_area_volume( 2, 4, 3 ), 9, 'volume' );
    is( Math::RiceMath::ArchGeom::polygon_props( [ [ 0, 0 ], [ 4, 0 ], [ 4, 3 ], [ 0, 3 ] ] )
            ->{area},
        12,
        'polygon area'
    );
}
done_testing();

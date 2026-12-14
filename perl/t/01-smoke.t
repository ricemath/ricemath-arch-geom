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

# Given candidates at several locations, when searched, then the first file wins.
{
    my $directory = tempdir( CLEANUP => 1 );
    my @names     = Math::RiceMath::ArchGeom::library_names('MSWin32');
    my @files     = map { File::Spec->catfile( $directory, $_ ) } @names;
    for my $file (@files) {
        open my $handle, '>', $file or croak "Cannot create candidate: $!";
        close $handle or croak "Cannot close candidate: $!";
    }
    is( Math::RiceMath::ArchGeom::first_library(
            [ undef, sub { }, '/missing', $directory ], \@names
        ),
        $files[0],
        'candidate order and non-directory INC entries'
    );
    local $ENV{RICEMATH_ARCH_GEOM_LIB} = $files[1];
    is( Math::RiceMath::ArchGeom::library_path(), $files[1], 'explicit file takes precedence' );

    # Optional providers are mocked so these checks need no extra CPAN modules.
    my $providers = mock 'Math::RiceMath::ArchGeom' => (
        override => [
            alien_library  => sub { return $files[0]; },
            system_library => sub { return $files[1]; }
        ],
    );
    local $ENV{RICEMATH_ARCH_GEOM_LIB} = q{};
    is( Math::RiceMath::ArchGeom::library_path(), $files[0], 'Alien precedes system search' );
}

# Given a share directory, when Alien is absent, then share precedes system search.
{
    require File::Path;
    my $directory = tempdir( CLEANUP => 1 );
    my $share = File::Spec->catdir( $directory, 'auto', 'share', 'dist', 'Math-RiceMath-ArchGeom' );
    File::Path::make_path($share);
    my ($name) = Math::RiceMath::ArchGeom::library_names($^O);
    my $file = File::Spec->catfile( $share, $name );
    open my $handle, '>', $file or croak "Cannot create share candidate: $!";
    close $handle or croak "Cannot close share candidate: $!";
    my $providers = mock 'Math::RiceMath::ArchGeom' => (
        override => [
            alien_library  => sub { return; },
            system_library => sub { croak 'system search must follow share search'; }
        ],
    );
    local @INC = ( $directory, @INC );
    local $ENV{RICEMATH_ARCH_GEOM_LIB} = undef;
    is( Math::RiceMath::ArchGeom::library_path(), $file, 'installed share directory' );
}

# Given optional providers, when available, then their existing files are used.
{
    my $directory = tempdir( CLEANUP => 1 );
    my ($name)    = Math::RiceMath::ArchGeom::library_names($^O);
    my $file      = File::Spec->catfile( $directory, $name );
    open my $handle, '>', $file or croak "Cannot create provider candidate: $!";
    close $handle or croak "Cannot close provider candidate: $!";
    local $INC{'Alien/RiceMath.pm'} = __FILE__;
    my $alien = mock 'Alien::RiceMath' =>
        ( add => [ dynamic_libs => sub { return '/missing', $file; } ], );
    is( Math::RiceMath::ArchGeom::alien_library( [$name] ),
        $file, 'optional Alien dynamic libraries' );
    $alien->override( dynamic_libs => sub { return; } );
    $alien->add( dist_dir => sub { return $directory; } );
    is( Math::RiceMath::ArchGeom::alien_library( [$name] ),
        $file, 'optional Alien distribution directory' );
    $alien->override( dynamic_libs => sub { croak 'provider unavailable'; } );
    is( Math::RiceMath::ArchGeom::alien_library( [$name] ),
        undef, 'failed optional Alien falls through' );

    local $INC{'FFI/CheckLib.pm'} = __FILE__;
    my $mode    = FFI::CheckLib->can('find_lib') ? 'override' : 'add';
    my $checker = mock 'FFI::CheckLib' => ( $mode => [ find_lib => sub { return $file; } ], );
    is( Math::RiceMath::ArchGeom::system_library( [$name] ), $file, 'optional CheckLib result' );
    $checker->override( find_lib => sub { return '/missing'; } );
    my $variable
        = $^O eq 'MSWin32' ? 'PATH' : $^O eq 'darwin' ? 'DYLD_LIBRARY_PATH' : 'LD_LIBRARY_PATH';
    local $ENV{$variable} = $directory;
    is( Math::RiceMath::ArchGeom::system_library( [$name] ), $file, 'core platform path scan' );
    $checker->override( find_lib => sub { croak 'provider unavailable'; } );
    is( Math::RiceMath::ArchGeom::system_library( [$name] ),
        $file, 'failed optional CheckLib falls through' );
}

# Given no candidates, when discovery ends, then the error explains installation.
{
    local $ENV{RICEMATH_ARCH_GEOM_LIB} = undef;
    my $providers = mock 'Math::RiceMath::ArchGeom' => (
        override => [
            alien_library  => sub { return; },
            first_library  => sub { return; },
            system_library => sub { return; }
        ],
    );
    my $error = dies { Math::RiceMath::ArchGeom::library_path() };
    isa_ok( $error, ['Math::RiceMath::ArchGeom::Error::LibraryNotFound'] );
    my ($name) = Math::RiceMath::ArchGeom::library_names($^O);
    like( "$error", qr/\Q$name\E/xms, 'missing-library error names platform filename' );
    like(
        "$error",
        qr{https://github.com/ricemath/ricemath-arch-geom/releases}xms,
        'missing-library archive hint'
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

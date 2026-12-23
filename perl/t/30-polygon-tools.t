#!/usr/bin/env perl
use strict;
use warnings;
use FindBin qw($RealBin);
use Carp    qw(croak);
use Test2::V0;
use Math::RiceMath::ArchGeom qw(
    polygon_clip_half_plane polygon_clip_convex polygon_offset polygon_triangulate polygon_props
    polygon_clip_half_plane_f32 polygon_clip_convex_f32 polygon_offset_f32
    polygon_triangulate_f32 polygon_props_f32
);

my $dir = "$RealBin/../../tests/data/polygon_tools";
plan( skip_all => 'repository reference files required' ) if !-d $dir;

sub ring_of {
    my @flat = split /,/xms, shift;
    return [ map { [ splice @flat, 0, 2 ] } 1 .. @flat / 2 ];
}

# Given each case of the reference file, when the function runs, then the value at the index
# is within the bound of the Rust test (bound = k * eps * scale).
sub case_values {
    my ( $name, $args, $single ) = @_;
    my $suffix = $single ? '_f32' : q{};
    my @parts  = split /;/xms, $args;
    my $ring   = ring_of( $parts[0] );
    my $call   = sub { Math::RiceMath::ArchGeom->can( $_[0] . $suffix )->( @_[ 1 .. $#_ ] ) };
    if ( $name eq 'polygon_triangulate' ) {
        my $rows  = $call->( 'polygon_triangulate', $ring );
        my $props = Math::RiceMath::ArchGeom->can( 'polygon_props' . $suffix );
        my $total = 0;
        $total += $props->( [ map { $ring->[$_] } @{$_} ] )->{area} for @{$rows};
        return ( scalar @{$rows}, $total );
    }
    my $rows;
    if ( $name eq 'polygon_clip_half_plane' ) {
        my $line = ring_of( $parts[1] );
        $rows = $call->( $name, $ring, @{$line} );
    }
    elsif ( $name eq 'polygon_clip_convex' ) {
        $rows = $call->( $name, $ring, ring_of( $parts[1] ) );
    }
    else {
        my ( $distance, $limit ) = split /,/xms, $parts[1];
        $rows = $call->( $name, $ring, $distance, $limit );
    }
    return ( scalar @{$rows}, map { @{$_} } @{$rows} );
}

for my $name (qw(polygon_clip_half_plane polygon_clip_convex polygon_offset polygon_triangulate)) {
    open my $fh, '<', "$dir/$name.tsv" or croak "Cannot read $name.tsv: $!";
    my @lines = grep { !/\A\#/xms } <$fh>;
    chomp @lines;
    close $fh or croak "Cannot close $name.tsv: $!";
    shift @lines;
    for my $single ( 0, 1 ) {
        my $eps = $single ? 2**-23 : 2**-52;
        my ( $bad, %cache ) = (0);
        for my $line (@lines) {
            my @f   = split /\t/xms, $line;
            my $key = $f[3];
            $cache{$key} //= [ case_values( $name, $key, $single ) ];
            my $got   = $cache{$key}[ $f[4] ];
            my $bound = $f[8] * $eps * $f[7];
            $bad++ if !defined $got || abs( $got - $f[6] ) > $bound;
        }
        is( $bad, 0, "$name matches its reference file in " . ( $single ? 'f32' : 'f64' ) );
    }
}

# Given an invalid ring, when a function runs, then it dies with an InvalidInput error.
my $bad    = [ [ 0, 0 ], [ 2, 2 ], [ 0, 2 ], [ 2, 0 ] ];
my $square = [ [ 0, 0 ], [ 4, 0 ], [ 4, 4 ], [ 0, 4 ] ];
for my $call (
    sub { polygon_triangulate($bad) },
    sub { polygon_offset( $square, 1, 0.5 ) },
    sub { polygon_clip_half_plane( $bad, [ 0, 0 ], [ 1, 0 ] ) },
    sub { polygon_clip_convex( $square, $bad ) },
    )
{
    my $error = dies { $call->() };
    ok( ref $error && $error->isa('Math::RiceMath::ArchGeom::Error'),
        'invalid input dies with an error object' );
}
done_testing();

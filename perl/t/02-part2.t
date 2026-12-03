#!/usr/bin/env perl
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Math::RiceMath::ArchGeom ();
my @names
    = qw(pitch_angle pitch_from_angle slope_factor rafter_length arc_from_chord_rise arc_from_radius_angle polygon_props polygon_volume_under_plane polygon_with_holes_props curved_ramp_slopes resultant_slope ramp_layout ramp_check hip_valley hip_valley_at_corner roof_surface_area gable_end_area);
{
    local $ENV{RICEMATH_ARCH_GEOM_LIB} = '/nonexistent/ricemath-library';
    my $error;
    {
        local $@ = undef;
        my $ignored = eval { Math::RiceMath::ArchGeom::FFI::library() };
        $error = $@;
    }
    isa_ok( $error, ['Math::RiceMath::ArchGeom::Error::LibraryNotFound'] );
    like(
        "$error",
        qr{RICEMATH_ARCH_GEOM_LIB=.*repository[ ]default=}xms,
        'both library locations'
    );
}

# Expected values come from one native Rust fixture_results run, never from the binding.
sub decode_args {
    my ( $id, $input ) = @_;
    my @args = map { unpack 'd>', pack 'H*', $_ } split /,/xms, $input;
    if ( $id == 18 || $id == 19 ) {
        my @plane = $id == 19 ? splice @args, 0, 3 : ();
        my @ring;
        push @ring, [ splice @args, 0, 2 ] while @args;
        @args = ( \@ring, @plane );
    }
    elsif ( $id == 24 ) {
        my @rings;
        while (@args) {
            my $count = shift @args;
            my @ring;
            push @ring,  [ splice @args, 0, 2 ] for 1 .. $count;
            push @rings, \@ring;
        }
        @args = ( shift @rings, \@rings );
    }
    return @args;
}

sub replay {
    my @ids = ( 0, 1, 2, 3, 12, 13, 18, 19, 24, 25, 26, 16, 17, 4, 27, 5, 6 );
    my %names;
    @names{@ids} = @names;
    my %fields = (
        4  => [qw(plan_length length pitch plan_angle dihedral)],
        12 => [qw(radius angle chord rise arc_length area)],
        16 => [qw(runs run_rise run_length slope_length total_length angle)],
        17 => [qw(slope_ok rise_ok all_ok)],
        18 => [qw(area signed_area perimeter cx cy)],
        25 => [qw(inner centre outer centre_length)]
    );
    @fields{ 13, 24, 27 } = @fields{ 12, 18, 4 };
    my $path = $ENV{RICEMATH_ARCH_GEOM_RESULTS} // 'target/perl/fixture_results.tsv';
    open my $fh, '<', $path or croak "Cannot read Rust results: $!";
    my ( %seen, %errors );
    my @lines = <$fh>;
    close $fh or croak "Cannot close Rust results: $!";

    for my $line (@lines) {
        chomp $line;
        my ( $tag, $precision, $id, $case, $input, $expected, $status, $field ) = split /\t/xms,
            $line;
        next if $tag ne 'R' || !exists $names{$id};
        my @args = decode_args( $id, $input );
        $status += 256 if $id == 24 && $field eq 'holes';
        my $name = $names{$id} . ( $precision eq 'f32' ? '_f32' : q{} );
        my $call = Math::RiceMath::ArchGeom->can($name);
        my ( $result, $error );
        {
            local $@ = undef;
            $result = eval { $call->(@args) };
            $error  = $@;
        }
        if ($status) {
            isa_ok(
                $error,
                [   'Math::RiceMath::ArchGeom::Error::'
                        . ( ( $status & 255 ) == 1 ? 'InvalidInput' : 'NotFinite' )
                ],
                "$name $case class"
            );
            is( $error->status, 0 + $status,   "$name $case status" );
            is( $error->kind,   $status & 255, "$name kind" );
            is( $error->position,
                $status >= 256 ? int( $status / 256 ) - 1 : undef,
                "$name position"
            );
            is( $error->expected, undef,                        "$name absent numeric field" );
            is( $error->field,    $field eq '-' ? q{} : $field, "$name $case field" );
            ok( length $error->reason || ( $status & 255 ) == 2, "$name reason" );
            $errors{$name}++;
        }
        else {
            is( $error, q{}, "$name $case success" );
            my @values = $fields{$id} ? @{$result}{ @{ $fields{$id} } } : ($result);
            pop @values if $id == 17;
            my @wanted = map { unpack 'd>', pack 'H*', $_ } split /,/xms, $expected;
            my $format = $precision eq 'f32' ? 'f*' : 'd*';
            is( unpack( 'H*', pack( $format, @values ) ),
                unpack( 'H*', pack( $format, @wanted ) ),
                "$name $case Rust bits"
            );
            $seen{$name}{$input} = 1;
        }
    }
    for my $name (@Math::RiceMath::ArchGeom::EXPORT_OK) {
        cmp_ok( scalar keys %{ $seen{$name} }, '>=', 2, "$name two distinct valid inputs" );
        ok( $errors{$name}, "$name errors tested" ) if $name !~ /resultant/xms;
    }
    return;
}
replay();
open my $pod_fh, '<', 'perl/lib/Math/RiceMath/ArchGeom.pm' or croak "Cannot read POD: $!";
my $pod = do { local $/ = undef; <$pod_fh> };
close $pod_fh or croak "Cannot close POD: $!";
($pod) = $pod =~ /__END__(.*)/xms;
for my $name (@Math::RiceMath::ArchGeom::EXPORT_OK) {
    like( $pod, qr/\b\Q$name\E\b/xms, "$name documented" );
}
done_testing();

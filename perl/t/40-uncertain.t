#!/usr/bin/env perl
use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($RealBin);

# Runtime loading keeps the gate's syntax check independent of optional test modules.
require Test2::V0;
Test2::V0->import();
plan( skip_all => 'repository checkout required' ) if !-e "$RealBin/../../.git";
require Math::RiceMath::ArchGeom;
plan( skip_all => 'native library not found' )
    if !eval { Math::RiceMath::ArchGeom::library_path(); 1 };
Math::RiceMath::ArchGeom->import(qw(pitch_angle rafter_length slope_factor shadow_angles));

my $root = "$RealBin/../..";
open my $fh, '<', "$root/tests/data/uncertain_reference.tsv" or croak "Cannot read reference: $!";
my @rows;
while ( my $line = <$fh> ) {
    chomp $line;
    next if $line eq q{} or $line =~ /\A\#/xms;
    push @rows, [ split /\t/xms, $line ];
}
close $fh or croak "Cannot close reference: $!";

my %call = (
    pitch_angle   => \&pitch_angle,
    rafter_length => \&rafter_length,
    slope_factor  => \&slope_factor,
);

# Given the reference rows, when measured records are passed, then the value is the plain result
# bit for bit and the uncertainty agrees with the reference.
for my $row (@rows) {
    my ( $name, $xs, $sds, $value, $sd, $grad ) = @{$row};
    my $function = $call{$name} or next;
    my @x        = split /,/xms, $xs;
    my @u        = split /,/xms, $sds;
    my @g        = split /,/xms, $grad;
    my $got      = $function->( map { { value => $x[$_], std_dev => $u[$_] } } 0 .. $#x );
    is( $got->{value}, $function->(@x), "$name value equals the plain result" );
    ok( abs( $got->{std_dev} - $sd ) <= 1e-9 * $sd, "$name std_dev" );

    for my $i ( 0 .. $#g ) {
        ok( abs( $got->{gradient}[$i] - $g[$i] ) <= 1e-9 * abs $g[$i], "$name gradient $i" );
    }
    my $exact = $function->( map { { value => $_, std_dev => 0 } } @x );
    is( $exact->{std_dev}, 0, "$name exact inputs give zero std_dev" );
}

# Given plain numbers, when the function runs, then the result is the plain number.
is( ref scalar rafter_length( 12, 0.75 ), q{}, 'plain result is a number' );
my $mixed = rafter_length( 12, { value => 0.75, std_dev => 0.01 } );
is( $mixed->{gradient}[0], 1.25, 'mixed call has a gradient for each input' );

# Given bad records, when the function runs, then the error names the cause.
like( dies( sub { rafter_length( { value => 1, std_dev => -1 }, 1 ) } ),
    qr/std_dev/xms, 'negative' );
like( dies( sub { rafter_length( { value => 1, std_dev => 9**9**9 }, 1 ) } ),
    qr/std_dev/xms, 'infinite' );
like( dies( sub { rafter_length( { value => 1, std_dev => 'nan' }, 1 ) } ), qr/std_dev/xms, 'nan' );
like(
    dies( sub { rafter_length( bless( {}, 'Math::RiceMath::Uncertain' ), 1 ) } ),
    qr/correlations[ ]would[ ]be[ ]lost/xms,
    'Uncertain object rejected'
);
ok( dies( sub { rafter_length( { value => -1, std_dev => 0.1 }, 1 ) } ), 'nominal out of range' );

# Given an interval that leaves the range, when the function runs, then carp warns.
{
    my @warnings;
    local $SIG{__WARN__} = sub { push @warnings, @_ };
    my $near = pitch_angle( { value => 0.01, std_dev => 0.02 }, 2 );
    ok( $near->{value} > 0,                         'full result' );
    ok( ( grep {/near_limit.*rise/xms} @warnings ), 'near_limit warning names the input' );
}

# Given a jump near a seam, when the function runs, then the field is undef with a reason.
{
    local $SIG{__WARN__} = sub { };
    my $jump = shadow_angles( 0.3, { value => 3.14059265, std_dev => 0.01 }, 0 );
    ok( !defined $jump->{horizontal},            'jump output is undef' );
    ok( length $jump->{unavailable}{horizontal}, 'reason is given' );
}
done_testing();

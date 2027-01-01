package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Math::RiceMath::ArchGeom ();

plan( skip_all => 'repository whole-task data required' ) if !-r 'tests/data/whole_task.tsv';

# Given generated whole-task rows, native wrappers must preserve values and errors.
open my $input, '<', 'tests/data/whole_task.tsv' or croak $!;
my @lines = <$input>;
close $input or croak $!;
my $rows = 0;
for my $single ( 0, 1 ) {
    for my $line (@lines) {
        next if $line =~ /\A[#]/xms || $line =~ /\Afunction\t/xms;
        chomp $line;
        my ( $name, $method, $case, $text, $index, $error, $oracle, $scale, $k ) = split /\t/xms,
            $line;
        my @args = split /,/xms, $text;
        if ( $name eq 'stair_design' ) {
            my %limits;
            @limits{qw(riser_min riser_max tread_min tread_max step_sum_min step_sum_max)}
                = splice @args, 3, 6;
            splice @args, 3, 0, \%limits;
        }
        my $call    = Math::RiceMath::ArchGeom->can( $name . ( $single ? '_f32' : q{} ) );
        my $result  = eval { $call->(@args) };
        my $failure = $@;
        if ( $error ne '-' ) {
            my ( $kind, $field ) = split /:/xms, $error;
            ok( $failure, "$name $case fails" );
            is( $failure->{field}, $field, "$name $case field" ) if defined $field;
        }
        else {
            ok( !$failure, "$name $case succeeds" );
            my @fields
                = $name eq 'roof_areas'
                ? qw(plan_area roof_area eave_length ridge_length rake_length hip_length gable_wall_area rise rafter_length)
                : qw(risers riser treads total_run angle nosing_line step_sum all_ok opening_start);
            my $actual = $result->{ $fields[$index] };
            ok( abs( $actual - $oracle ) <= $k * 2**( $single ? -23 : -52 ) * $scale,
                "$name $case field $index" );
            if ( $name eq 'stair_design' ) {
                my @one = @args;
                $one[0] = $one[1];
                my $one = $call->(@one);
                is( $one->{has_opening_start}, 0, 'single riser has no opening' );
                ok( $one->{opening_start} != $one->{opening_start}, 'absent opening is NaN' );
                is( $result->{has_opening_start},
                    $result->{treads} > 0 ? 1 : 0,
                    'opening presence'
                );
                is( $result->{all_ok},
                    $result->{riser_ok} && $result->{tread_ok} && $result->{step_sum_ok} ? 1 : 0,
                    'all checks' );
            }
        }
        $rows++;
    }
}
ok( $rows > 0, 'generated whole-task rows replayed' );
done_testing;

1;

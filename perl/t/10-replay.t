#!/usr/bin/env perl
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use lib 'perl/t/lib';
use Replay ();

my $path = $ENV{RICEMATH_ARCH_GEOM_RESULTS}
    // croak 'RICEMATH_ARCH_GEOM_RESULTS must name the Rust fixture results';

# Given Rust records, when public Perl subs run, then bits, status and field agree.
my $report = Replay::replay($path);
note($_) for @{ $report->{messages} };
note("Replayed $report->{count} R lines; $report->{differences} differences");
is( $report->{differences}, 0, 'every R record preserves status, bits and detail field' );

# Given the trailer, when counted, then all records and both precisions are present.
is( $report->{count}, $report->{end}, 'R count equals END' );
for my $name ( Replay::names() ) {
    for my $precision (qw(f64 f32)) {
        ok( $report->{seen}{"$precision:$name"}, "$precision $name has a line" );
    }
}

# Given no results variable, when this test runs, then it fails naming the variable.
{
    local $ENV{RICEMATH_ARCH_GEOM_RESULTS} = undef;
    open my $child, '-|', $^X, '-Iperl/lib', '-e',
        'open STDERR, ">&STDOUT" or die $!; do "./perl/t/10-replay.t"; die $@ if $@;'
        or croak "Cannot start missing-variable check: $!";
    my $output  = do { local $/ = undef; <$child> };
    my $success = close $child;
    ok( !$success, 'unset results variable fails' );
    like( $output, qr/RICEMATH_ARCH_GEOM_RESULTS/xms, 'failure names results variable' );
}
done_testing();

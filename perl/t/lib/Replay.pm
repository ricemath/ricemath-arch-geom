package Replay;
use strict;
use warnings;
use Carp                     qw(croak);
use Scalar::Util             qw(blessed);
use Math::RiceMath::ArchGeom ();

# IDs follow the native numbered-call ABI, not the Perl export order.
my @names = qw(pitch_angle pitch_from_angle slope_factor rafter_length hip_valley
    roof_surface_area gable_end_area prismoidal_volume average_end_area_volume
    frustum_volume cone_frustum_volume spherical_cap_volume arc_from_chord_rise
    arc_from_radius_angle stair_layout stair_check ramp_layout ramp_check
    polygon_props polygon_volume_under_plane shadow_angles overhang_shade
    overhang_projection fin_shade polygon_with_holes_props curved_ramp_slopes
    resultant_slope hip_valley_at_corner finite_overhang_shade spiral_stair_layout
    grid_volume truncated_prism_volume winder_tread flight_clear_height winder_clear_height
    headroom_opening_start stair_landings rafter_cuts hip_roof_framing overhang_fins_shade window_grid_shade);
my %functions;

for my $name (@names) {
    $functions{$name} = {
        f64      => Math::RiceMath::ArchGeom->can($name),
        f32      => Math::RiceMath::ArchGeom->can( $name . '_f32' ),
        integers => $name eq 'grid_volume' ? [0] : []
    };
}
my %fields = (
    winder_tread        => [qw(narrow_width walkline_width wide_width area)],
    flight_clear_height => [qw(vertical normal)],
    stair_landings      =>
        [qw(risers flights landings risers_longest risers_shortest riser landing_height total_run)],
    rafter_cuts         => [qw(backing_a backing_b side_cut_a side_cut_b)],
    hip_valley          => [qw(plan_length length pitch plan_angle dihedral)],
    arc_from_chord_rise => [qw(radius angle chord rise arc_length area)],
    stair_layout        => [qw(risers riser treads total_run angle nosing_line step_sum)],
    stair_check         => [qw(riser_ok tread_ok step_sum_ok)],
    ramp_layout         => [qw(runs run_rise run_length slope_length total_length angle)],
    ramp_check          => [qw(slope_ok rise_ok)],
    polygon_props       => [qw(area signed_area perimeter cx cy)],
    shadow_angles       => [qw(horizontal vertical facing)],
    curved_ramp_slopes  => [qw(inner centre outer centre_length)],
    spiral_stair_layout =>
        [qw(risers riser treads tread_angle walkline_tread walkline_angle rise_per_turn)]
);
@fields{qw(hip_valley_at_corner arc_from_radius_angle polygon_with_holes_props)}
    = @fields{qw(hip_valley arc_from_chord_rise polygon_props)};

sub names { return @names; }

sub from_bits {
    my ( $hex, $precision ) = @_;
    my $single = defined $precision && $precision eq 'f32';
    my $width  = $single ? 8 : 16;
    croak 'Invalid floating-point bits' if $hex !~ /\A[0-9a-f]{$width}\z/xms;
    my $integer = unpack $single ? 'L<' : 'Q<', scalar reverse pack 'H*', $hex;
    return unpack $single ? 'f<' : 'd<', pack $single ? 'L<' : 'Q<', $integer;
}

sub to_bits {
    my ( $value, $precision ) = @_;
    my $single = defined $precision && $precision eq 'f32';
    return sprintf $single ? '%08x' : '%016x',
        unpack $single ? 'L<' : 'Q<', pack $single ? 'f<' : 'd<', $value;
}

sub points {
    my @flat = @_;
    croak 'Incomplete vertex' if @flat % 2;
    return [ map { [ splice @flat, 0, 2 ] } 1 .. @flat / 2 ];
}

sub arguments {
    my ( $name, $text ) = @_;
    my @args = $text eq '-' ? () : map { from_bits($_) } split /,/xms, $text;
    for my $position ( @{ $functions{$name}{integers} } ) {
        croak 'Invalid integer argument' if $args[$position] != int $args[$position];
        $args[$position] = int $args[$position];
    }
    return ( points(@args) )                    if $name eq 'polygon_props';
    return ( points( splice @args, 3 ), @args ) if $name eq 'polygon_volume_under_plane';
    if ( $name eq 'polygon_with_holes_props' ) {
        my @rings;
        while (@args) {
            my $count = shift @args;
            croak 'Invalid ring count' if $count < 0 || $count != int $count || 2 * $count > @args;
            push @rings, points( splice @args, 0, 2 * $count );
        }
        return ( shift @rings, \@rings );
    }
    if ( $name eq 'window_grid_shade' ) {
        my %overhang;
        @overhang{qw(projection gap left right)} = splice @args, 0, 4;
        my %grid;
        @grid{qw(window_width window_height spacing_x spacing_y columns rows)} = splice @args, 1, 6;
        return ( \%overhang, $args[0], \%grid, @args[ 1, 2 ] );
    }
    if (   $name eq 'stair_check'
        || $name eq 'finite_overhang_shade'
        || $name eq 'overhang_fins_shade' )
    {
        my @keys
            = $name eq 'stair_check'
            ? qw(riser_min riser_max tread_min tread_max step_sum_min step_sum_max)
            : qw(projection gap left right);
        my %structure;
        @structure{@keys} = splice @args, $name eq 'stair_check' ? 2 : 0, scalar @keys;
        return $name eq 'stair_check' ? ( @args, \%structure ) : ( \%structure, @args );
    }
    return ( [ splice @args, 4 ],          @args )  if $name eq 'grid_volume';
    return ( points( splice @args, 0, 6 ), \@args ) if $name eq 'truncated_prism_volume';
    return @args;
}

sub expected_status {
    my ( $name, $status, $field ) = @_;

    # C counts occupy arguments omitted from the numbered-call argument groups.
    return $status + 256
        if ( $name eq 'polygon_with_holes_props' && $field eq 'holes' )
        || ( $name eq 'grid_volume' && $status >= 512 );
    my %positions = (
        overhang_fins_shade => [ 0, 0, 0, 0, 1, 2, 3, 4, 5 ],
        window_grid_shade   => [ 0, 0, 0, 0, 1, 2, 2, 2, 2, 2, 2, 3, 4 ],
    );
    return ( $status & 255 ) + 256 * ( $positions{$name}[ int( $status / 256 ) - 1 ] + 1 )
        if $status >= 256 && exists $positions{$name};
    return 0 + $status;
}

sub outcome {
    my ( $name, $precision, $args ) = @_;
    my ( $result, $error );
    {
        local $@ = undef;
        $result = eval { $functions{$name}{$precision}->( @{$args} ) };
        $error  = $@;
    }
    if ($error) {
        croak $error if !blessed($error) || !$error->isa('Math::RiceMath::ArchGeom::Error');
        return ( '-', $error->status, $error->field || '-' );
    }
    my @values = $fields{$name} ? @{$result}{ @{ $fields{$name} } } : ($result);

    @values = map { @{$_}{qw(kind count length)} } @{$result} if $name eq 'hip_roof_framing';
    @values = ( @{ $result->{cells} }, $result->{total} )     if $name eq 'window_grid_shade';

    # Native f32 results are widened to f64 in the R format. Compare all 64 bits.
    return ( join( q{,}, map { to_bits($_) } @values ) || '-', 0, '-' );
}

sub check_record {
    my ( $report, $line ) = @_;
    my @columns = split /\t/xms, $line, -1;
    croak 'R record must have eight columns' if @columns != 8;
    my ( $tag, $precision, $id, $label, $input, $expected, $status, $field ) = @columns;
    croak 'Invalid R tag or precision' if $tag ne 'R' || $precision !~ /\Af(?:32|64)\z/xms;
    croak 'Invalid function id'        if $id     !~ /\A(?:0|[1-9][0-9]*)\z/xms || $id >= @names;
    croak 'Invalid status'             if $status !~ /\A[0-9]+\z/xms;
    my $name   = $names[$id];
    my @args   = arguments( $name, $input );
    my @actual = outcome( $name, $precision, \@args );
    my @wanted = ( $expected, expected_status( $name, $status, $field ), $field );

    if ( join( q{/}, @actual ) ne join q{/}, @wanted ) {
        if ( $report->{differences} < 10 ) {
            push @{ $report->{messages} },
                "$precision $name $label: expected " . join( q{/}, @wanted ) . '; got ' . join q{/},
                @actual;
        }
        $report->{differences}++;
    }
    $report->{seen}{"$precision:$name"}++;
    $report->{count}++;
    return;
}

sub replay {
    my ($path) = @_;
    open my $fh, '<', $path or croak "Cannot read RICEMATH_ARCH_GEOM_RESULTS: $!";
    my @lines = <$fh>;
    close $fh or croak "Cannot close RICEMATH_ARCH_GEOM_RESULTS: $!";
    my $report = { count => 0, differences => 0, messages => [], seen => {} };
    for my $line (@lines) {
        chomp $line;
        croak 'Unexpected record after END' if exists $report->{end};
        if ( $line =~ /\AEND[ ]([0-9]+)\z/xms ) {
            $report->{end} = 0 + $1;
        }
        else {
            check_record( $report, $line );
        }
    }
    croak 'Missing END count' if !exists $report->{end};
    return $report;
}
1;
__END__
=head1 NAME

Replay - Compare public Perl geometry calls with native Rust fixture records

=cut

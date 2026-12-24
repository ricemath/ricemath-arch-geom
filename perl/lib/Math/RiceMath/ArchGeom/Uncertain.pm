package Math::RiceMath::ArchGeom::Uncertain;
use strict;
use warnings;
use Carp                  qw(carp croak);
use Scalar::Util          qw(blessed looks_like_number);
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Math::RiceMath::ArchGeom::FFI;

# Names of the outputs of each in-scope function, in the order of the C export.
my @hip     = qw(plan_length length pitch plan_angle dihedral);
my @arc     = qw(radius angle chord rise arc_length area);
my %outputs = (
    pitch_angle             => ['angle'],
    pitch_from_angle        => ['pitch'],
    slope_factor            => ['slope_factor'],
    rafter_length           => ['length'],
    hip_valley              => [@hip],
    hip_valley_at_corner    => [@hip],
    roof_surface_area       => ['area'],
    gable_end_area          => ['area'],
    prismoidal_volume       => ['volume'],
    average_end_area_volume => ['volume'],
    frustum_volume          => ['volume'],
    cone_frustum_volume     => ['volume'],
    spherical_cap_volume    => ['volume'],
    arc_from_chord_rise     => [@arc],
    arc_from_radius_angle   => [@arc],
    stair_layout            => [qw(risers riser treads total_run angle nosing_line step_sum)],
    spiral_stair_layout     =>
        [qw(risers riser treads tread_angle walkline_tread walkline_angle rise_per_turn)],
    ramp_layout            => [qw(runs run_rise run_length slope_length total_length angle)],
    curved_ramp_slopes     => [qw(inner centre outer centre_length)],
    resultant_slope        => ['slope'],
    shadow_angles          => [qw(horizontal vertical facing)],
    overhang_shade         => ['fraction'],
    overhang_projection    => ['projection'],
    fin_shade              => ['fraction'],
    finite_overhang_shade  => ['fraction'],
    overhang_fins_shade    => ['fraction'],
    rafter_cuts            => [qw(backing_a backing_b side_cut_a side_cut_b)],
    winder_tread           => [qw(narrow_width walkline_width wide_width area)],
    flight_clear_height    => [qw(vertical normal)],
    winder_clear_height    => ['clear_height'],
    headroom_opening_start => ['opening_start'],
    stair_landings         => [qw(risers flights riser landing_height total_run)],
);
my %counts = map { $_ => 1 } qw(risers treads runs flights landings facing);
my @plate  = qw(projection gap left right);
my %functions;

sub in_scope {
    my ($name) = @_;
    return exists $outputs{$name};
}

# A plain call goes straight to the plain function with no change. A call with a reference runs
# the uncertain path, which hands the call back when it finds no record.
sub wrap {
    my ( $name, $names, $single, $plain ) = @_;
    return $plain if !in_scope($name);
    return sub {
        for my $value (@_) {
            return propagate( $name, $names, $single, $plain, \@_ ) if ref $value;
        }
        goto &{$plain};
    };
}

sub read_input {
    my ( $label, $value ) = @_;
    my $class = blessed $value;
    if ( defined $class ) {
        croak "$label is a $class object; its correlations would be lost, "
            . 'pass { value => ..., std_dev => ... } and use the gradient'
            if $class =~ /Uncertain/xms;
        croak "$label must be a number or a { value, std_dev } record";
    }
    return ( $value, 0, 0 )                                        if !ref $value;
    croak "$label must be a number or a { value, std_dev } record" if ref $value ne 'HASH';
    for my $key ( sort keys %{$value} ) {
        croak "$label has an unknown record key $key" if $key ne 'value' && $key ne 'std_dev';
    }
    croak "$label needs both value and std_dev"
        if !exists $value->{value} || !exists $value->{std_dev};
    my ( $nominal, $std_dev ) = @{$value}{qw(value std_dev)};
    croak "value of $label must be a number" if !looks_like_number($nominal);
    croak "std_dev of $label must be finite and >= 0, found " . ( $std_dev // 'undef' )
        if !looks_like_number($std_dev)
        || $std_dev != $std_dev
        || abs($std_dev) == 9**9**9
        || $std_dev < 0;
    return ( $nominal, $std_dev, 1 );
}

# Flatten the arguments in the order of the C export: a finite overhang gives its plate fields.
sub flatten {
    my ( $names, $values ) = @_;
    my ( @labels, @items );
    for my $index ( 0 .. $#{$names} ) {
        my ( $name, $value ) = ( $names->[$index], $values->[$index] );
        if ( $name eq 'overhang' ) {
            croak 'overhang must be a hash reference' if ref $value ne 'HASH' || blessed $value;
            for my $field (@plate) {
                croak "missing overhang field $field" if !exists $value->{$field};
                push @labels, "overhang.$field";
                push @items,  $value->{$field};
            }
        }
        else {
            push @labels, $name;
            push @items,  $value;
        }
    }
    return ( \@labels, \@items );
}

sub note_text {
    my ($note) = @_;
    my $text
        = Math::RiceMath::ArchGeom::FFI::library()
        ->function( 'rm_arch_geom_note_text', ['sint32'], 'string' )
        ->call($note);
    return $text // "note $note";
}

sub warn_notes {
    my ( $labels, $notes ) = @_;
    my %seen;
    for my $note ( @{$notes} ) {
        next if $note % 256 != 1 || $seen{$note}++;
        my $label = $labels->[ int( $note / 256 ) - 1 ];
        carp defined $label
            ? "near_limit: input $label is within two standard deviations of a limit"
            : 'near_limit: an input is within two standard deviations of a formula seam';
    }
    return;
}

sub propagate {
    my ( $name, $names, $single, $plain, $arguments ) = @_;
    croak 'wrong number of arguments' if @{$arguments} != @{$names};
    my ( $labels, $items ) = flatten( $names, $arguments );
    my @reads = map { [ read_input( $labels->[$_], $items->[$_] ) ] } 0 .. $#{$items};
    return $plain->( @{$arguments} ) if !grep { $_->[2] } @reads;
    my ( $format, $size ) = $single ? ( 'f', 12 ) : ( 'd', 24 );
    my $template = $single ? 'f f l' : 'd d l x4';
    my $fields   = $outputs{$name};
    my ( $count, $total ) = ( scalar @reads, scalar @{$fields} );
    my $cname        = 'rm_arch_geom_' . $name . '_propagate' . ( $single ? '_f32' : q{} );
    my $detail_class = 'Math::RiceMath::ArchGeom::FFI::Detail';
    my $function     = $functions{$cname}
        //= Math::RiceMath::ArchGeom::FFI::library()
        ->function( $cname,
        [ 'opaque', 'opaque', 'opaque', 'opaque', "record($detail_class)*" ], 'sint32' );
    my $input    = pack $format . '*', map { ( $_->[0], $_->[1] ) } @reads;
    my $output   = pack 'x' . ( $size * $total );
    my $gradient = pack 'x' . ( length( pack $format, 0 ) * $total * $count );
    my ($p_in)   = scalar_to_buffer($input);
    my ($p_out)  = scalar_to_buffer($output);
    my ($p_grad) = scalar_to_buffer($gradient);
    my $detail   = $detail_class->new();
    my $status   = $function->call( $p_in, undef, $p_out, $p_grad, $detail );
    Math::RiceMath::ArchGeom::FFI::check_status( $status, $detail );
    my @slots = map { [ unpack 'x' . ( $_ * $size ) . q{ } . $template, $output ] } 0 .. $total - 1;
    my @g     = unpack $format . '*', $gradient;
    my @notes = map { $_->[2] } @slots;
    warn_notes( $labels, \@notes );
    my @lost = map { $_->[2] % 256 == 2 ? 1 : 0 } @slots;

    if ( @{$fields} == 1 ? $lost[0] : !grep { !$_ } @lost ) {
        my $failure = $detail_class->new();
        $failure->field( $fields->[0] );
        $failure->reason( substr note_text( $notes[0] ), 0, 127 );
        Math::RiceMath::ArchGeom::FFI::check_status( 8, $failure );
    }
    my ( %result, %unavailable );
    for my $k ( 0 .. $total - 1 ) {
        my $field = $fields->[$k];
        if ( $lost[$k] ) {
            $result{$field}      = undef;
            $unavailable{$field} = note_text( $notes[$k] );
        }
        elsif ( $counts{$field} ) {
            $result{$field} = $field eq 'facing' ? ( $slots[$k][0] ? 1 : 0 ) : int $slots[$k][0];
        }
        else {
            $result{$field} = {
                value    => $slots[$k][0],
                std_dev  => $slots[$k][1],
                gradient => [ @g[ $k * $count .. $k * $count + $count - 1 ] ],
            };
        }
    }
    return $result{ $fields->[0] } if @{$fields} == 1;
    $result{unavailable} = \%unavailable;
    return \%result;
}
1;
__END__

=head1 NAME

Math::RiceMath::ArchGeom::Uncertain - Measured inputs for the existing function names

=cut

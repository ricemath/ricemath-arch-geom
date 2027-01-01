package Math::RiceMath::ArchGeom::FFI;
use strict;
use warnings;
use Carp qw(croak);
use FFI::Platypus 2.00;
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Math::RiceMath::ArchGeom::Error;
my $ffi;
END { undef $ffi; }
our %FIELDS;

sub library {
    return $ffi if $ffi;
    my $path = Math::RiceMath::ArchGeom::library_path();
    $ffi = FFI::Platypus->new( api => 2, lib => [$path] );
    initialize_layouts();
    return $ffi;
}

sub ring {
    my ( $points, $single, $keep ) = @_;
    croak 'vertices must be an array reference' if ref $points ne 'ARRAY';
    my @flat;
    for my $point ( @{$points} ) {
        croak 'each vertex must contain two coordinates' if ref $point ne 'ARRAY' || @{$point} != 2;
        push @flat, @{$point};
    }
    push @{$keep}, pack( $single ? 'f*' : 'd*', @flat, 0 );
    my ($pointer) = scalar_to_buffer( $keep->[-1] );
    return ( $pointer, scalar @{$points} );
}

sub record_arg {
    my ( $value, $name, $single ) = @_;
    croak "$name must be a hash reference" if ref $value ne 'HASH';
    my $class = __PACKAGE__ . '::' . $name . ( $single ? '32' : '64' );
    my $item  = $class->new();
    for my $field ( @{ $FIELDS{$name} } ) {
        croak "missing $name field $field" if !exists $value->{$field};
        $item->$field( $value->{$field} );
    }
    return $item;
}

sub array_arg {
    my ( $name, $value, $single, $keep ) = @_;
    if ( $name eq 'triangle' ) {
        croak 'vertices must contain three pairs' if ref $value ne 'ARRAY' || @{$value} != 3;
        my ($pointer) = ring( $value, $single, $keep );
        return $pointer;
    }
    croak 'heights must be an array reference' if ref $value ne 'ARRAY';
    croak 'heights must contain three values'  if $name eq 'elevations' && @{$value} != 3;
    push @{$keep}, pack( $single ? 'f*' : 'd*', @{$value}, 0 );
    my ($pointer) = scalar_to_buffer( $keep->[-1] );
    return ( $pointer, scalar @{$value} ) if $name eq 'heights';
    return $pointer;
}

sub marshal {
    my ( $name, $value, $single, $keep ) = @_;
    return ring( $value, $single, $keep ) if $name eq 'vertices' || $name eq 'outer';
    return record_arg( $value, 'WindowGrid',     $single ) if $name eq 'grid';
    return record_arg( $value, 'StairLimits',    $single ) if $name eq 'limits';
    return record_arg( $value, 'FiniteOverhang', $single ) if $name eq 'overhang';
    return array_arg( $name, $value, $single, $keep )
        if $name =~ /\A(?:heights|elevations|triangle)\z/xms;
    if ( $name eq 'columns' ) {
        croak 'columns must be a nonnegative integer'
            if !defined $value || $value !~ /\A[0-9]+\z/xms;
    }
    return $value                            if $name ne 'holes';
    croak 'holes must be an array reference' if ref $value ne 'ARRAY';
    my ( @pointers, @lengths );
    for my $hole ( @{$value} ) {
        my ( $pointer, $length ) = ring( $hole, $single, $keep );
        push @pointers, $pointer;
        push @lengths,  $length;
    }
    return ( \@pointers, \@lengths, scalar @{$value} );
}

sub arguments {
    my ( $names, $values, $single, $keep ) = @_;
    croak 'wrong number of arguments' if @{$names} != @{$values};
    return map { marshal( $_, shift @{$values}, $single, $keep ) } @{$names};
}

sub arg_types {
    my ( $name, $scalar, $single ) = @_;
    return 'sint32'               if $name eq 'kind';
    return 'size_t'               if $name eq 'columns';
    return ( 'opaque', 'size_t' ) if $name eq 'heights'  || $name eq 'vertices' || $name eq 'outer';
    return 'opaque'               if $name eq 'triangle' || $name eq 'elevations';
    return ( 'opaque[]', 'size_t[]', 'size_t' ) if $name eq 'holes';
    return $scalar if $name ne 'limits' && $name ne 'overhang' && $name ne 'grid';
    my $class
        = $name eq 'limits' ? 'StairLimits' : $name eq 'grid' ? 'WindowGrid' : 'FiniteOverhang';
    return 'record(' . __PACKAGE__ . '::' . $class . ( $single ? '32' : '64' ) . ')*';
}

sub point_arg {
    my ( $value, $name, $single, $keep ) = @_;
    croak "$name must be an [x, y] array reference" if ref $value ne 'ARRAY' || @{$value} != 2;
    push @{$keep}, pack( $single ? 'f*' : 'd*', @{$value} );
    my ($pointer) = scalar_to_buffer( $keep->[-1] );
    return $pointer;
}

# Polygon tools write a ring or index list into a buffer that this sub owns. A throw in Perl
# never happens inside the C call, because the buffers are plain packed strings.
sub tool_buffer {
    my ( $format, $items, $keep ) = @_;
    my $buffer = pack( $format . '*', (0) x ( $items || 1 ) );
    push @{$keep}, $buffer;
    my ($pointer) = scalar_to_buffer( $keep->[-1] );
    return ($pointer);
}

# Convert the arguments of a polygon tool into C arguments; return the two ring sizes.
sub tool_inputs {
    my ( $names, $values, $single, $keep, $args ) = @_;
    my ( $vertex_count, $clip_count );
    for my $index ( 0 .. $#{$names} ) {
        my ( $name, $value ) = ( $names->[$index], $values->[$index] );
        if ( $name eq 'vertices' || $name eq 'clip' ) {
            my ( $pointer, $count ) = ring( $value, $single, $keep );
            $vertex_count = $count if $name eq 'vertices';
            $clip_count   = $count if $name eq 'clip';
            push @{$args}, $pointer, $count;
        }
        elsif ( $name eq 'line_start' || $name eq 'line_end' ) {
            push @{$args}, point_arg( $value, $name, $single, $keep );
        }
        else {
            push @{$args}, $value;
        }
    }
    return ( $vertex_count, $clip_count );
}

sub make_tool {
    my ( $cname, $names, $kind, $single ) = @_;
    my $scalar       = $single ? 'float' : 'double';
    my $format       = $single ? 'f'     : 'd';
    my $detail_class = __PACKAGE__ . '::Detail';
    my %types        = (
        vertices    => [ 'opaque', 'size_t' ],
        clip        => [ 'opaque', 'size_t' ],
        line_start  => ['opaque'],
        line_end    => ['opaque'],
        distance    => [$scalar],
        miter_limit => [$scalar],
    );
    my @types = map { @{ $types{$_} } } @{$names};
    my @tail
        = $kind eq 'triangulate' ? ( 'opaque', 'size_t', 'opaque', 'size_t', 'size_t*' )
        : $kind eq 'clip_convex'
        ? ( 'opaque', 'size_t', 'opaque', 'size_t', 'opaque', 'size_t', 'size_t*' )
        : ( 'opaque', 'size_t', 'size_t*' );
    my $function;
    return sub {
        $function //= library()
            ->function( $cname, [ @types, @tail, "record($detail_class)*" ], 'sint32' );
        croak 'wrong number of arguments' if @_ != @{$names};
        my ( @keep, @args );
        my ( $vertex_count, $clip_count ) = tool_inputs( $names, [@_], $single, \@keep, \@args );
        my $detail = $detail_class->new();
        my $count  = 0;
        my ( $format_out, $slot, @extra );
        if ( $kind eq 'triangulate' ) {
            my $triangles = $vertex_count > 2 ? $vertex_count - 2 : 0;
            my $output    = tool_buffer( 'Q', 3 * $triangles, \@keep );
            my $scratch   = tool_buffer( 'Q', $vertex_count,  \@keep );
            @extra      = ( $output, $triangles, $scratch, $vertex_count );
            $slot       = $#keep - 1;
            $format_out = 'Q';
        }
        else {
            my $capacity
                = $kind eq 'offset' ? 2 * $vertex_count : $vertex_count + ( $clip_count // 0 ) + 2;
            my $output = tool_buffer( $format, 2 * $capacity, \@keep );
            $slot = $#keep;
            push @extra, $output, $capacity;
            if ( $kind eq 'clip_convex' ) {
                push @extra, tool_buffer( $format, 2 * $capacity, \@keep ), $capacity;
                push @extra, tool_buffer( $format, 2 * $capacity, \@keep ), $capacity;
            }
            $format_out = $format;
        }
        my $status = $function->call( @args, @extra, \$count, $detail );
        check_status( $status, $detail );
        my $width  = $kind eq 'triangulate' ? 3 : 2;
        my @values = unpack $format_out . '*', $keep[$slot];
        my @rows;
        push @rows, [ @values[ $_ * $width .. $_ * $width + $width - 1 ] ] for 0 .. $count - 1;
        return \@rows;
    };
}

sub make {
    my ( $cname, $names, $result, $single ) = @_;
    if ( $result =~ /\ATool:(\w+)\z/xms ) {
        my $kind = $1;
        return make_tool( $cname, $names, $kind, $single );
    }
    return make_buffer( $cname, $names, $result, $single )
        if $result eq 'FramingBuffer' || $result eq 'GridBuffer';
    my $scalar       = $single ? 'float' : 'double';
    my @types        = map { arg_types( $_, $scalar, $single ) } @{$names};
    my $class        = __PACKAGE__ . '::' . $result . ( $single ? '32' : '64' );
    my $detail_class = __PACKAGE__ . '::Detail';
    my $function;
    return sub {
        $function
            //= library()
            ->function( $cname,
            [ @types, $result ? "record($class)*" : "$scalar*", "record($detail_class)*" ],
            'sint32' );
        my ( $out, $detail, @keep ) = ( 0, $detail_class->new() );
        my @args = arguments( $names, [@_], $single, \@keep );
        $out = $class->new() if $result;
        my $status = $function->call( @args, $result ? $out : \$out, $detail );
        check_status( $status, $detail );
        return $result ? { map { $_ => $out->$_() } @{ $FIELDS{$result} } } : $out;
    };
}

sub check_status {
    my ( $status, $detail ) = @_;
    return if !$status;
    my %data = map { $_ => $detail->$_() }
        qw(set expected found index expected_value found_value field reason);
    $data{$_} =~ s/\x00.*\z//xms for qw(field reason);
    $data{kind_name}
        = library()->function( 'rm_archgeom_error_kind_name', ['sint32'], 'string' )->call($status);
    Math::RiceMath::ArchGeom::Error->throw( $status, \%data );
    return;
}

sub make_buffer {
    my ( $cname, $names, $result, $single ) = @_;
    my $scalar       = $single ? 'float' : 'double';
    my $format       = $single ? 'f'     : 'd';
    my $group_format = 'L L ' . $format;
    my $framing      = $result eq 'FramingBuffer';
    my $detail_class = __PACKAGE__ . '::Detail';
    my @types        = map { arg_types( $_, $scalar, $single ) } @{$names};
    my @outputs      = $framing ? ('size_t*') : ("$scalar*");
    my $function;
    return sub {
        $function
            //= library()
            ->function( $cname,
            [ @types, 'opaque', 'size_t', @outputs, "record($detail_class)*" ], 'sint32' );
        my $length = $framing ? 1024 : $_[2]{columns} * $_[2]{rows};
        croak 'the grid is too large' if !$framing && $length >= 2**24;
        my $item_size
            = length pack( $framing ? $group_format : $format, $framing ? ( 0, 0, 0 ) : (0) );
        my $buffer = pack 'x' . ( $item_size * ( $length || 1 ) );
        my ($pointer) = scalar_to_buffer($buffer);
        my @keep;
        my @args   = arguments( $names, [@_], $single, \@keep );
        my $detail = $detail_class->new();
        my $out    = 0;
        my $status = $function->call( @args, $pointer, $length, \$out, $detail );
        check_status( $status, $detail );

        if ($framing) {
            my @groups;
            for my $index ( 0 .. $out - 1 ) {
                my @values = unpack $group_format, substr $buffer, $index * $item_size, $item_size;
                push @groups, { kind => $values[0], count => $values[1], length => $values[2] };
            }
            return \@groups;
        }
        my @cells = unpack $format . $length, $buffer;
        return { cells => \@cells, total => $out };
    };
}

sub register_layout {
    my ( $class, @layout ) = @_;
    my $layout_ffi = $ffi;

    my $ok = eval 'package '    ## no critic (BuiltinFunctions::ProhibitStringyEval) -- The record API uses the calling package.
        . $class . '; FFI::Platypus::Record::record_layout_1($layout_ffi, @layout); 1;';
    croak $@ if !$ok;
    return;
}
use FFI::Platypus::Record ();

sub initialize_layouts {
    my %layouts = (
        RoofAreas => 'plan_area roof_area eave_length ridge_length rake_length hip_length gable_wall_area rise rafter_length',
        StairDesign => 'risers riser treads total_run angle nosing_line step_sum riser_ok tread_ok step_sum_ok all_ok opening_start has_opening_start',
        ShadowAngles      => 'horizontal vertical facing',
        StairLayout       => 'risers riser treads total_run angle nosing_line step_sum',
        StairCheck        => 'riser_ok tread_ok step_sum_ok all_ok',
        SpiralStairLayout =>
            'risers riser treads tread_angle walkline_tread walkline_angle rise_per_turn',
        StairLimits      => 'riser_min riser_max tread_min tread_max step_sum_min step_sum_max',
        FiniteOverhang   => 'projection gap left right',
        HipValley        => 'plan_length length pitch plan_angle dihedral',
        ArcSegment       => 'radius angle chord rise arc_length area',
        PolygonProps     => 'area signed_area perimeter cx cy',
        CurvedRampSlopes => 'inner centre outer centre_length',
        RampLayout       => 'runs run_rise run_length slope_length total_length angle',
        RampCheck        => 'slope_ok rise_ok all_ok',
        WinderTread      => 'narrow_width walkline_width wide_width area',
        FlightClearance  => 'vertical normal',
        LandingLayout    =>
            'risers flights landings risers_longest risers_shortest riser landing_height total_run',
        RafterCuts => 'backing_a backing_b side_cut_a side_cut_b',
        WindowGrid => 'window_width window_height spacing_x spacing_y columns rows'
    );
    my %integers = map { $_ => 1 }
        qw(runs risers treads flights landings risers_longest risers_shortest columns rows);
    for my $name ( sort keys %layouts ) {
        $FIELDS{$name} = [ split /[ ]/xms, $layouts{$name} ];
        for my $single ( 0, 1 ) {
            my @layout = map {
                (     $name eq 'RampCheck' || $name eq 'StairCheck' || $_ eq 'facing' || $_ =~ /(?:_ok|has_opening_start)\z/xms ? 'sint32'
                    : exists $integers{$_}                                            ? 'uint32'
                    : $single                                                         ? 'float'
                    :                                                                   'double'
                ) => $_
            } @{ $FIELDS{$name} };
            register_layout( __PACKAGE__ . '::' . $name . ( $single ? '32' : '64' ), @layout );
        }
    }
    my @detail = qw(sint32 code uint32 set uint64 expected uint64 found uint64 index
        double expected_value double found_value);
    register_layout(
        __PACKAGE__ . '::Detail', @detail,
        'string(32)'  => 'field',
        'string(128)' => 'reason'
    );
    return;
}
1;
__END__
=head1 NAME

Math::RiceMath::ArchGeom::FFI - Internal loader, caller-owned records and buffers

=cut

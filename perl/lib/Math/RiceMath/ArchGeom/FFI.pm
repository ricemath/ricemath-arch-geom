package Math::RiceMath::ArchGeom::FFI;
use strict;
use warnings;
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus 2.00;
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Math::RiceMath::ArchGeom::Error;
my $ffi;
my $records;
END { undef $ffi; undef $records; }
our %FIELDS;

sub library {
    return $ffi if $ffi;
    my $root = dirname(
        dirname( dirname( dirname( dirname( dirname( File::Spec->rel2abs(__FILE__) ) ) ) ) ) );
    my $default = File::Spec->catfile( $root, 'target', 'release',
        'libricemath_arch_geom_capi' . ( $^O eq 'darwin' ? '.dylib' : '.so' ) );
    my $path = $ENV{RICEMATH_ARCH_GEOM_LIB} // $default;
    if ( !-f $path ) {
        croak
            bless { message => "Library not found: RICEMATH_ARCH_GEOM_LIB="
                . ( $ENV{RICEMATH_ARCH_GEOM_LIB} // '(unset)' )
                . "; repository default=$default" },
            'Math::RiceMath::ArchGeom::Error::LibraryNotFound';
    }
    my $loaded = FFI::Platypus->new( api => 2 );
    $loaded->lib($path);
    $records = $loaded;
    initialize_layouts();
    $ffi = $loaded;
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

sub arguments {
    my ( $names, $values, $single, $keep ) = @_;
    croak 'wrong number of arguments' if @{$names} != @{$values};
    my @args;
    for my $name ( @{$names} ) {
        my $value = shift @{$values};
        if ( $name eq 'vertices' || $name eq 'outer' ) {
            push @args, ring( $value, $single, $keep );
        }
        elsif ( $name eq 'holes' ) {
            croak 'holes must be an array reference' if ref $value ne 'ARRAY';
            my ( @pointers, @lengths );
            for my $hole ( @{$value} ) {
                my ( $pointer, $length ) = ring( $hole, $single, $keep );
                push @pointers, $pointer;
                push @lengths,  $length;
            }
            push @args, \@pointers, \@lengths, scalar @{$value};
        }
        else { push @args, $value; }
    }
    return @args;
}

sub make {
    my ( $cname, $names, $result, $single ) = @_;
    my $scalar = $single ? 'float' : 'double';
    my @types;
    for my $name ( @{$names} ) {
        push @types,
              $name eq 'holes'                        ? ( 'opaque[]', 'size_t[]', 'size_t' )
            : $name eq 'vertices' || $name eq 'outer' ? ( 'opaque', 'size_t' )
            :                                           $scalar;
    }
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
        if ($status) {
            my %data = map { $_ => $detail->$_() }
                qw(set expected found index expected_value found_value field reason);
            $data{$_} =~ s/\x00.*\z//xms for qw(field reason);
            $data{kind_name}
                = library()
                ->function( 'rm_archgeom_error_kind_name', ['sint32'], 'string' )
                ->call($status);
            Math::RiceMath::ArchGeom::Error->throw( $status, \%data );
        }
        return $result ? { map { $_ => $out->$_() } @{ $FIELDS{$result} } } : $out;
    };
}

sub register_layout {
    my ( $class, @layout ) = @_;
    my $layout_ffi = $records;

    # Only fixed package names and ABI layouts below reach this registration.
    my $ok = eval 'package '    ## no critic (BuiltinFunctions::ProhibitStringyEval) -- The record API uses the calling package.
        . $class . '; FFI::Platypus::Record::record_layout_1($layout_ffi, @layout); 1;';
    croak $@ if !$ok;
    return;
}
use FFI::Platypus::Record ();

sub initialize_layouts {
    my %layouts = (
        HipValley        => 'plan_length length pitch plan_angle dihedral',
        ArcSegment       => 'radius angle chord rise arc_length area',
        PolygonProps     => 'area signed_area perimeter cx cy',
        CurvedRampSlopes => 'inner centre outer centre_length',
        RampLayout       => 'runs run_rise run_length slope_length total_length angle',
        RampCheck        => 'slope_ok rise_ok all_ok'
    );
    for my $name ( sort keys %layouts ) {
        $FIELDS{$name} = [ split /[ ]/xms, $layouts{$name} ];
        for my $single ( 0, 1 ) {
            my @layout = map {
                (     $name eq 'RampCheck' ? 'sint32'
                    : $_ eq 'runs'         ? 'uint32'
                    : $single              ? 'float'
                    :                        'double'
                ) => $_
            } @{ $FIELDS{$name} };
            register_layout( __PACKAGE__ . '::' . $name . ( $single ? '32' : '64' ), @layout );
        }
    }
    register_layout(
        __PACKAGE__ . '::Detail',
        'sint32'      => 'code',
        'uint32'      => 'set',
        'uint64'      => 'expected',
        'uint64'      => 'found',
        'uint64'      => 'index',
        'double'      => 'expected_value',
        'double'      => 'found_value',
        'string(32)'  => 'field',
        'string(128)' => 'reason'
    );
    return;
}
1;
__END__
=head1 NAME

Math::RiceMath::ArchGeom::FFI - Internal C ABI loader and records

=head1 DESCRIPTION

Uses RICEMATH_ARCH_GEOM_LIB when set, otherwise the repository target/release
shared library (.so, or .dylib on macOS). Each invocation owns its result,
error detail and polygon buffers. This module is internal.

=cut

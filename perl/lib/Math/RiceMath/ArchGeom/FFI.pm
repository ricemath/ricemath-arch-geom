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
my $records = FFI::Platypus->new( api => 2 );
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
$FIELDS{HipValley} = [qw(plan_length length pitch plan_angle dihedral)];

package Math::RiceMath::ArchGeom::FFI::HipValley64;    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records share the internal loader file.
use FFI::Platypus::Record;
record_layout_1(
    $records,
    'double' => 'plan_length',
    'double' => 'length',
    'double' => 'pitch',
    'double' => 'plan_angle',
    'double' => 'dihedral'
);

package Math::RiceMath::ArchGeom::FFI::HipValley32;    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records share the internal loader file.
use FFI::Platypus::Record;
record_layout_1(
    $records,
    'float' => 'plan_length',
    'float' => 'length',
    'float' => 'pitch',
    'float' => 'plan_angle',
    'float' => 'dihedral'
);
$FIELDS{ArcSegment} = [qw(radius angle chord rise arc_length area)];

package Math::RiceMath::ArchGeom::FFI::ArcSegment64;    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records share the internal loader file.
use FFI::Platypus::Record;
record_layout_1(
    $records,
    'double' => 'radius',
    'double' => 'angle',
    'double' => 'chord',
    'double' => 'rise',
    'double' => 'arc_length',
    'double' => 'area'
);

package Math::RiceMath::ArchGeom::FFI::ArcSegment32;    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records share the internal loader file.
use FFI::Platypus::Record;
record_layout_1(
    $records,
    'float' => 'radius',
    'float' => 'angle',
    'float' => 'chord',
    'float' => 'rise',
    'float' => 'arc_length',
    'float' => 'area'
);
$FIELDS{PolygonProps} = [qw(area signed_area perimeter cx cy)];

package Math::RiceMath::ArchGeom::FFI::PolygonProps64;    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records share the internal loader file.
use FFI::Platypus::Record;
record_layout_1(
    $records,
    'double' => 'area',
    'double' => 'signed_area',
    'double' => 'perimeter',
    'double' => 'cx',
    'double' => 'cy'
);

package Math::RiceMath::ArchGeom::FFI::PolygonProps32;    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records share the internal loader file.
use FFI::Platypus::Record;
record_layout_1(
    $records,
    'float' => 'area',
    'float' => 'signed_area',
    'float' => 'perimeter',
    'float' => 'cx',
    'float' => 'cy'
);
$FIELDS{CurvedRampSlopes} = [qw(inner centre outer centre_length)];

package Math::RiceMath::ArchGeom::FFI::CurvedRampSlopes64;    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records share the internal loader file.
use FFI::Platypus::Record;
record_layout_1(
    $records,
    'double' => 'inner',
    'double' => 'centre',
    'double' => 'outer',
    'double' => 'centre_length'
);

package Math::RiceMath::ArchGeom::FFI::CurvedRampSlopes32;    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records share the internal loader file.
use FFI::Platypus::Record;
record_layout_1(
    $records,
    'float' => 'inner',
    'float' => 'centre',
    'float' => 'outer',
    'float' => 'centre_length'
);
$FIELDS{RampLayout} = [qw(runs run_rise run_length slope_length total_length angle)];

package Math::RiceMath::ArchGeom::FFI::RampLayout64;          ## no critic (Modules::ProhibitMultiplePackages) -- ABI records share the internal loader file.
use FFI::Platypus::Record;
record_layout_1(
    $records,
    'uint32' => 'runs',
    'double' => 'run_rise',
    'double' => 'run_length',
    'double' => 'slope_length',
    'double' => 'total_length',
    'double' => 'angle'
);

package Math::RiceMath::ArchGeom::FFI::RampLayout32;          ## no critic (Modules::ProhibitMultiplePackages) -- ABI records share the internal loader file.
use FFI::Platypus::Record;
record_layout_1(
    $records,
    'uint32' => 'runs',
    'float'  => 'run_rise',
    'float'  => 'run_length',
    'float'  => 'slope_length',
    'float'  => 'total_length',
    'float'  => 'angle'
);
$FIELDS{RampCheck} = [qw(slope_ok rise_ok all_ok)];

package Math::RiceMath::ArchGeom::FFI::RampCheck64;    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records share the internal loader file.
use FFI::Platypus::Record;
record_layout_1( $records, 'sint32' => 'slope_ok', 'sint32' => 'rise_ok', 'sint32' => 'all_ok' );

package Math::RiceMath::ArchGeom::FFI::RampCheck32;    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records share the internal loader file.
use FFI::Platypus::Record;
record_layout_1( $records, 'sint32' => 'slope_ok', 'sint32' => 'rise_ok', 'sint32' => 'all_ok' );

package Math::RiceMath::ArchGeom::FFI::Detail;         ## no critic (Modules::ProhibitMultiplePackages) -- ABI records share the internal loader file.
use FFI::Platypus::Record;
record_layout_1(
    $records,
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
1;
__END__
=head1 NAME

Math::RiceMath::ArchGeom::FFI - Internal C ABI loader and records

=head1 DESCRIPTION

Uses RICEMATH_ARCH_GEOM_LIB when set, otherwise the repository target/release
shared library (.so, or .dylib on macOS). Each invocation owns its result,
error detail and polygon buffers. This module is internal.

=cut

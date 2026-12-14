package Math::RiceMath::ArchGeom;
use strict;
use warnings;
use Exporter       qw(import);
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::ArchGeom::FFI;
our $VERSION = 'v0.1.1';

# Discovery is separate from loading so missing native libraries do not prevent imports.
sub _library_names {
    my ($os) = @_;
    return qw(ricemath_arch_geom_capi.dll libricemath_arch_geom_capi.dll) if $os eq 'MSWin32';
    return 'libricemath_arch_geom_capi.dylib'                             if $os eq 'darwin';
    return 'libricemath_arch_geom_capi.so';
}

sub _first_library {
    my ( $directories, $names ) = @_;
    for my $directory ( @{$directories} ) {
        next if !defined $directory || ref $directory || !length $directory;
        for my $name ( @{$names} ) {
            my $path = File::Spec->catfile( $directory, $name );
            return File::Spec->rel2abs($path) if -f $path;
        }
    }
    return;
}

sub _alien_library {
    my ($names) = @_;
    my $path;
    my $loaded = eval {
        require Alien::RiceMath;
        if ( Alien::RiceMath->can('dynamic_libs') ) {
            ($path) = grep { defined $_ && -f $_ } Alien::RiceMath->dynamic_libs();
        }
        if ( !$path && Alien::RiceMath->can('dist_dir') ) {
            my $directory = Alien::RiceMath->dist_dir();
            $path
                = _first_library( [ $directory, File::Spec->catdir( $directory, 'lib' ) ], $names );
        }
        1;
    };
    return $loaded ? $path : undef;
}

sub _system_library {
    my ($names) = @_;
    my $path;
    my $loaded = eval {
        require FFI::CheckLib;
        $path = FFI::CheckLib::find_lib( lib => 'ricemath_arch_geom_capi' );
        1;
    };
    return $path if $loaded && defined $path && -f $path;
    my $variable
        = $^O eq 'MSWin32' ? 'PATH' : $^O eq 'darwin' ? 'DYLD_LIBRARY_PATH' : 'LD_LIBRARY_PATH';
    my $separator   = $^O eq 'MSWin32' ? qr/;/xms : qr/:/xms;
    my @directories = split $separator, $ENV{$variable} // q{};
    push @directories, qw(/usr/local/lib /usr/lib /opt/homebrew/lib);
    return _first_library( \@directories, $names );
}

sub _library_path {
    my @names    = _library_names($^O);
    my $override = $ENV{RICEMATH_ARCH_GEOM_LIB};
    if ( defined $override && length $override ) {
        return File::Spec->rel2abs($override) if -f $override;
    }
    else {
        my $path = _alien_library( \@names );
        return $path if $path;
        my @shares
            = map { File::Spec->catdir( $_, 'auto', 'share', 'dist', 'Math-RiceMath-ArchGeom' ) }
            grep { !ref $_ } @INC;
        $path = _first_library( \@shares, \@names ) // _system_library( \@names );
        return $path if $path;
        my $root
            = dirname( dirname( dirname( dirname( dirname( File::Spec->rel2abs(__FILE__) ) ) ) ) );
        $path = _first_library( [ File::Spec->catdir( $root, 'target', 'release' ) ], \@names );
        return $path if $path;
    }
    croak
        bless { message => 'Library not found: RICEMATH_ARCH_GEOM_LIB='
            . ( $override // '(unset)' )
            . '; platform filenames='
            . join( ', ', @names )
            . '; get a native archive at https://github.com/ricemath/ricemath-arch-geom/releases' },
        'Math::RiceMath::ArchGeom::Error::LibraryNotFound';
}

our @EXPORT_OK;
my @functions
    = map { [ $_->[0], 'rm_archgeom_' . $_->[0], [ split /[ ]/xms, $_->[1] ], $_->[2] ] } (
    [ 'pitch_angle',                'rise run',                      '' ],
    [ 'pitch_from_angle',           'angle',                         '' ],
    [ 'slope_factor',               'pitch',                         '' ],
    [ 'rafter_length',              'run pitch',                     '' ],
    [ 'arc_from_chord_rise',        'chord rise',                    'ArcSegment' ],
    [ 'arc_from_radius_angle',      'radius angle',                  'ArcSegment' ],
    [ 'polygon_props',              'vertices',                      'PolygonProps' ],
    [ 'polygon_volume_under_plane', 'vertices z0 gx gy',             '' ],
    [ 'polygon_with_holes_props',   'outer holes',                   'PolygonProps' ],
    [ 'curved_ramp_slopes',         'rise turn centre_radius width', 'CurvedRampSlopes' ],
    [ 'resultant_slope',            'running cross',                 '' ],
    [ 'ramp_layout',                'total_rise max_slope max_run_rise landing', 'RampLayout' ],
    [ 'ramp_check',                 'rise run max_slope max_run_rise',           'RampCheck' ],
    [ 'hip_valley',                 'rise pitch_a pitch_b',                      'HipValley' ],
    [ 'hip_valley_at_corner',       'rise pitch_a pitch_b corner',               'HipValley' ],
    [ 'roof_surface_area',          'plan_area pitch',                           '' ],
    [ 'gable_end_area',             'span pitch',                                '' ],
    [ 'shadow_angles',              'altitude azimuth wall_azimuth',             'ShadowAngles' ],
    [ 'overhang_shade',             'projection gap height vertical_angle',      '' ],
    [ 'overhang_projection',        'gap height vertical_angle fraction',        '' ],
    [ 'fin_shade',                  'projection gap width horizontal_angle',     '' ],
    [ 'finite_overhang_shade',      'overhang width height vertical_angle horizontal_angle', '' ],
    [ 'stair_layout',            'total_rise max_riser tread',                'StairLayout' ],
    [ 'stair_check',             'riser tread limits',                        'StairCheck' ],
    [ 'spiral_stair_layout',     'total_rise max_riser turn walkline_radius', 'SpiralStairLayout' ],
    [ 'prismoidal_volume',       'a1 am a2 length',                           '' ],
    [ 'average_end_area_volume', 'a1 a2 length',                              '' ],
    [ 'frustum_volume',          'a1 a2 height',                              '' ],
    [ 'cone_frustum_volume',     'r1 r2 height',                              '' ],
    [ 'spherical_cap_volume',    'radius height',                             '' ],
    [ 'grid_volume',             'heights columns dx dy datum',               '' ],
    [ 'truncated_prism_volume',  'triangle elevations',                       '' ],
    );

for my $row (@functions) {
    my ( $name, $cname, $args, $result ) = @{$row};
    for my $single ( 0, 1 ) {
        my $suffix = $single ? '_f32' : q{};
        push @EXPORT_OK, $name . $suffix;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the public table entries.
        *{ $name . $suffix }
            = Math::RiceMath::ArchGeom::FFI::make( $cname . $suffix, $args, $result, $single );
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::ArchGeom - Architectural geometry through the RiceMath C library

=head1 DESCRIPTION

Import names explicitly with C<use Math::RiceMath::ArchGeom qw(pitch_angle)>.
Angles are radians; lengths share a unit. Each _f32 twin uses single precision.
Results are scalars or hashes with C field names. Vertices contain [x, y]
pairs; holes contains rings. Callers supply limits. RICEMATH_ARCH_GEOM_LIB
selects a native file. A missing explicit path throws LibraryNotFound.
The loader then checks optional Alien::RiceMath, installed distribution share
directories, optional FFI::CheckLib, platform library paths and standard library
directories. The checkout target/release directory is the last choice.
Linux uses .so, macOS uses .dylib and Windows uses .dll.
Get native archives at L<https://github.com/ricemath/ricemath-arch-geom/releases>.

    pitch_angle(rise, run), pitch_angle_f32
    pitch_from_angle(angle), pitch_from_angle_f32
    slope_factor(pitch), slope_factor_f32
    rafter_length(run, pitch), rafter_length_f32
    arc_from_chord_rise(chord, rise), arc_from_chord_rise_f32
    arc_from_radius_angle(radius, angle), arc_from_radius_angle_f32
    polygon_props(vertices), polygon_props_f32
    polygon_volume_under_plane(vertices, z0, gx, gy), polygon_volume_under_plane_f32
    polygon_with_holes_props(outer, holes), polygon_with_holes_props_f32
    curved_ramp_slopes(rise, turn, centre_radius, width), curved_ramp_slopes_f32
    resultant_slope(running, cross), resultant_slope_f32
    ramp_layout(total_rise, max_slope, max_run_rise, landing), ramp_layout_f32
    ramp_check(rise, run, max_slope, max_run_rise), ramp_check_f32
    hip_valley(rise, pitch_a, pitch_b), hip_valley_f32
    hip_valley_at_corner(rise, pitch_a, pitch_b, corner), hip_valley_at_corner_f32
    roof_surface_area(plan_area, pitch), roof_surface_area_f32
    gable_end_area(span, pitch), gable_end_area_f32

    shadow_angles(altitude, azimuth, wall_azimuth), shadow_angles_f32
    overhang_shade(projection, gap, height, vertical_angle), overhang_shade_f32
    overhang_projection(gap, height, vertical_angle, fraction), overhang_projection_f32
    fin_shade(projection, gap, width, horizontal_angle), fin_shade_f32
    finite_overhang_shade(overhang, width, height, vertical_angle, horizontal_angle), finite_overhang_shade_f32
    stair_layout(total_rise, max_riser, tread), stair_layout_f32
    stair_check(riser, tread, limits), stair_check_f32
    spiral_stair_layout(total_rise, max_riser, turn, walkline_radius), spiral_stair_layout_f32
    prismoidal_volume(a1, am, a2, length), prismoidal_volume_f32
    average_end_area_volume(a1, a2, length), average_end_area_volume_f32
    frustum_volume(a1, a2, height), frustum_volume_f32
    cone_frustum_volume(r1, r2, height), cone_frustum_volume_f32
    spherical_cap_volume(radius, height), spherical_cap_volume_f32
    grid_volume(heights, columns, dx, dy, datum), grid_volume_f32
    truncated_prism_volume(vertices, heights), truncated_prism_volume_f32

C<overhang> is a hash with projection, gap, left and right fields.
C<limits> is a hash with riser_min, riser_max, tread_min, tread_max,
step_sum_min and step_sum_max fields. They are all required.
C<grid_volume> takes a flat row-major height array and an integer column count.
C<truncated_prism_volume(vertices, heights)> takes exactly three [x, y] pairs
and three heights. Heights and datum may be signed. Stair counts are integers;
check and facing flags are 0 or 1. Shading results are fractions in [0, 1].

=head1 ERRORS

C failures throw Math::RiceMath::ArchGeom::Error subclasses InvalidInput,
NotFinite, NullPointer, Panic or UnknownError; LibraryNotFound names the override and platform filenames.
Objects stringify to the message; status, kind, kind_name, field, reason and
zero-based position (undefined for kind-only codes) expose C details.
expected, found, index, expected_value and found_value exist only if set marks
them. C<throw(status, detail_hash)> raises an independently owned exception.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut

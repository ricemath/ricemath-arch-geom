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
sub library_names {
    my ($os) = @_;
    return qw(ricemath_arch_geom_capi.dll libricemath_arch_geom_capi.dll) if $os eq 'MSWin32';
    return 'libricemath_arch_geom_capi.dylib'                             if $os eq 'darwin';
    return 'libricemath_arch_geom_capi.so';
}

sub first_library {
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

sub alien_library {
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
                = first_library( [ $directory, File::Spec->catdir( $directory, 'lib' ) ], $names );
        }
        1;
    };
    return $loaded ? $path : undef;
}

sub system_library {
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
    return first_library( \@directories, $names );
}

sub library_path {
    my @names    = library_names($^O);
    my $override = $ENV{RICEMATH_ARCH_GEOM_LIB};
    if ( defined $override && length $override ) {
        return File::Spec->rel2abs($override) if -f $override;
    }
    else {
        my $path = alien_library( \@names );
        return $path if $path;
        my @shares
            = map { File::Spec->catdir( $_, 'auto', 'share', 'dist', 'Math-RiceMath-ArchGeom' ) }
            grep { !ref $_ } @INC;
        $path = first_library( \@shares, \@names ) // system_library( \@names );
        return $path if $path;
        my $root
            = dirname( dirname( dirname( dirname( dirname( File::Spec->rel2abs(__FILE__) ) ) ) ) );
        $path = first_library( [ File::Spec->catdir( $root, 'target', 'release' ) ], \@names );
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

Math::RiceMath::ArchGeom - Architectural geometry for roofs, stairs, ramps, shading, areas and volumes

=head1 VERSION

This document describes version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::ArchGeom qw(rafter_length polygon_props stair_layout);

    printf "Rafter length: %.3f\n", rafter_length( 4, 0.75 );
    my $polygon = polygon_props( [ [ 0, 0 ], [ 4, 0 ], [ 4, 3 ], [ 0, 3 ] ] );
    printf "Polygon area: %.3f; perimeter: %.3f\n", $polygon->{area}, $polygon->{perimeter};
    my $stairs = stair_layout( 10, 2, 3 );
    printf "Stair risers: %d; riser: %.3f\n", $stairs->{risers}, $stairs->{riser};

=head1 DESCRIPTION

C<Math::RiceMath::ArchGeom> calculates architectural geometry.
It covers roof pitch and rafters, hips and valleys, arcs, polygons,
ramps, stairs, shading from overhangs and fins, and cut and fill volumes.
The Perl module has no geometry code of its own.
It calls the verified Rust core through the C<ricemath-arch-geom-capi>
C shared library, with L<FFI::Platypus>.
Get prebuilt binaries at L<https://github.com/ricemath/ricemath-arch-geom/releases>.
Or set C<RICEMATH_ARCH_GEOM_LIB> to the path of the library file.

Import names explicitly with C<use Math::RiceMath::ArchGeom qw(pitch_angle)>.
Angles are radians. Lengths share one unit.
Each C<_f32> twin uses single precision.
Results are scalars or hashes with the C field names.
Vertices are C<[x, y]> pairs. C<holes> is a list of rings.
The caller supplies the limits.
A missing explicit library path throws C<LibraryNotFound>.
The loader then checks optional C<Alien::RiceMath>, installed distribution share
directories, optional C<FFI::CheckLib>, platform library paths and standard library
directories. The target/release directory of a checkout is the last choice.
Linux uses .so, macOS uses .dylib and Windows uses .dll.

=head1 INSTALLATION

First install the prebuilt C<ricemath-arch-geom-capi> shared library.
Get it from L<https://github.com/ricemath/ricemath-arch-geom/releases>.
Or set C<RICEMATH_ARCH_GEOM_LIB> to the path of the library file.
Then run:

    cpanm Math::RiceMath::ArchGeom

The module needs Perl 5.20 or newer and C<FFI::Platypus> 2.00 or newer.

=head1 EXPORTS

The module exports nothing by default.
Every function in C<@EXPORT_OK> is available on request:

    use Math::RiceMath::ArchGeom qw(pitch_angle pitch_angle_f32);

Each function has a double precision form and a single precision form with the suffix C<_f32>.

=head1 FUNCTIONS

Argument hashes: C<overhang> is a hash with projection, gap, left and right fields.
C<limits> is a hash with riser_min, riser_max, tread_min, tread_max,
step_sum_min and step_sum_max fields. All are required.
C<grid_volume> takes a flat row-major height array and an integer column count.
C<truncated_prism_volume> takes exactly three C<[x, y]> pairs and three heights.
Heights and datum can be signed. Stair counts are integers.
Check and facing flags are 0 or 1. Shading results are fractions in [0, 1].

=head2 pitch_angle

Tells you how steep a roof is as an angle. Use it when you know the height gained over a horizontal distance.

    pitch_angle($rise, $run)
    pitch_angle_f32($rise, $run)

Inputs:

=over 4

=item C<rise>

number; unit L; height gained; limit: nonnegative.

=item C<run>

number; unit L; horizontal reach; limit: positive.

=back

Returns: a Perl number. Slope angle in radians.

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(pitch_angle);
    my $value = pitch_angle( 3, 12 );
    printf "value=%.6f err=<nil>\n", $value;

Output:

    value=0.244979 err=<nil>

=head2 pitch_angle_f32

Single precision form of L</pitch_angle>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 pitch_from_angle

Converts a roof angle to the height gained for each unit of horizontal distance. Use it when another tool gives you an angle.

    pitch_from_angle($angle)
    pitch_from_angle_f32($angle)

Inputs:

=over 4

=item C<angle>

number; unit radians; slope above horizontal; limit: at least 0 and less than pi/2.

=back

Returns: a Perl number. Pitch as a ratio with no unit.

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(pitch_from_angle);
    my $value = pitch_from_angle( 0.4 );
    printf "value=%.6f err=<nil>\n", $value;

Output:

    value=0.422793 err=<nil>

=head2 pitch_from_angle_f32

Single precision form of L</pitch_from_angle>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 slope_factor

Tells you how much longer a sloping line is than its horizontal reach. Use it to convert a horizontal length or area to one along the slope.

    slope_factor($pitch)
    slope_factor_f32($pitch)

Inputs:

=over 4

=item C<pitch>

number; unit ratio, no unit; rise per unit run; limit: nonnegative.

=back

Returns: a Perl number. Length multiplier with no unit.

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(slope_factor);
    my $value = slope_factor( 0.5 );
    printf "value=%.6f err=<nil>\n", $value;

Output:

    value=1.118034 err=<nil>

=head2 slope_factor_f32

Single precision form of L</slope_factor>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 rafter_length

Tells you how long a rafter must be when you know its horizontal reach and the roof steepness. Add any overhang to the reach first. Make your own allowance for the ridge board.

    rafter_length($run, $pitch)
    rafter_length_f32($run, $pitch)

Inputs:

=over 4

=item C<run>

number; unit L; horizontal reach; limit: positive.

=item C<pitch>

number; unit ratio, no unit; roof steepness; limit: nonnegative.

=back

Returns: a Perl number. Length along the rafter (L).

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(rafter_length);
    my $value = rafter_length( 4, 0.75 );
    printf "value=%.6f err=<nil>\n", $value;

Output:

    value=5.000000 err=<nil>

=head2 rafter_length_f32

Single precision form of L</rafter_length>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 arc_from_chord_rise

Finds the circle size and curved length of an arch from its width and rise. Use it when you can measure the straight distance between the ends and the greatest height above that line.

    arc_from_chord_rise($chord, $rise)
    arc_from_chord_rise_f32($chord, $rise)

Inputs:

=over 4

=item C<chord>

number; unit L; straight distance between arc ends; limit: positive.

=item C<rise>

number; unit L; greatest distance from chord to arc; limit: positive. Rise may exceed half the chord for an arc larger than a semicircle.

=back

Returns: an unblessed hash reference with these fields: C<radius>, C<angle>, C<chord>, C<rise>, C<arc_length>, C<area>. C<ArcSegment>: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(arc_from_chord_rise);
    my $result = arc_from_chord_rise( 6, 1 );
    printf "radius=%.4f angle=%.4f chord=%.4f rise=%.4f arc_length=%.4f area=%.4f err=<nil>\n",
        $result->{radius},
        $result->{angle},
        $result->{chord},
        $result->{rise},
        $result->{arc_length},
        $result->{area};

Output:

    radius=5.0000 angle=1.2870 chord=6.0000 rise=1.0000 arc_length=6.4350 area=4.0875 err=<nil>

=head2 arc_from_chord_rise_f32

Single precision form of L</arc_from_chord_rise>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 arc_from_radius_angle

Finds the size of a circular arc when you know its circle radius and angle. Use it to find the curved length or the area between the arc and its straight chord.

    arc_from_radius_angle($radius, $angle)
    arc_from_radius_angle_f32($radius, $angle)

Inputs:

=over 4

=item C<radius>

number; unit L; circle radius; limit: positive.

=item C<angle>

number; unit radians; central angle; limit: greater than 0 and less than TAU.

=back

Returns: an unblessed hash reference with these fields: C<radius>, C<angle>, C<chord>, C<rise>, C<arc_length>, C<area>. C<ArcSegment>: radius, chord, rise and arc length (L), central angle (radians), and circular segment area (L²).

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(arc_from_radius_angle);
    my $result = arc_from_radius_angle( 5, 1 );
    printf "radius=%.4f angle=%.4f chord=%.4f rise=%.4f arc_length=%.4f area=%.4f err=<nil>\n",
        $result->{radius},
        $result->{angle},
        $result->{chord},
        $result->{rise},
        $result->{arc_length},
        $result->{area};

Output:

    radius=5.0000 angle=1.0000 chord=4.7943 rise=0.6121 arc_length=5.0000 area=1.9816 err=<nil>

=head2 arc_from_radius_angle_f32

Single precision form of L</arc_from_radius_angle>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 polygon_props

Finds the area, edge length and balance point of a flat shape with straight sides. Use it for a floor outline or a site boundary.

    polygon_props($vertices)
    polygon_props_f32($vertices)

Inputs:

=over 4

=item C<vertices>

array ref of [x, y] pairs; unit pairs of x and y coordinates, L; at least three finite points in boundary order; limit: with nonzero area. Either direction is allowed. Edges must not cross; the function does not check crossings.

=back

Returns: an unblessed hash reference with these fields: C<area>, C<signed_area>, C<perimeter>, C<cx>, C<cy>. C<PolygonProps>: positive C<area> and C<signed_area> (L²), C<perimeter> (L), and centroid coordinates C<cx>, C<cy> (L). Counterclockwise order gives positive signed area.

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(polygon_props);
    my $result = polygon_props( [ [ 0, 0 ], [ 4, 0 ], [ 4, 3 ], [ 0, 3 ] ] );
    printf "area=%.4f signed_area=%.4f perimeter=%.4f cx=%.4f cy=%.4f err=<nil>\n",
        $result->{area},
        $result->{signed_area},
        $result->{perimeter},
        $result->{cx},
        $result->{cy};

Output:

    area=12.0000 signed_area=12.0000 perimeter=14.0000 cx=2.0000 cy=1.5000 err=<nil>

=head2 polygon_props_f32

Single precision form of L</polygon_props>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 polygon_volume_under_plane

Finds how much space lies between a flat base shape and a sloping surface. Use it for a height that changes steadily across a site. Parts below zero height subtract from the volume.

    polygon_volume_under_plane($vertices, $z0, $gx, $gy)
    polygon_volume_under_plane_f32($vertices, $z0, $gx, $gy)

Inputs:

=over 4

=item C<vertices>

array ref of [x, y] pairs; unit coordinate pairs, L; the same range as C<polygon_props>; limit: none stated.

=item C<z0>

number; unit L; surface height at the coordinate origin; limit: none stated.

=item C<gx>

number; unit none; C<gy> (ratios; limit: no unit), height changes per unit x and y distance; these three values must be finite and may have either sign.

=back

Returns: a Perl number. Signed volume (L³).

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(polygon_volume_under_plane);
    my $value = polygon_volume_under_plane( [ [ 0, 0 ], [ 4, 0 ], [ 4, 3 ], [ 0, 3 ] ], 1, 0.1, 0 );
    printf "value=%.6f err=<nil>\n", $value;

Output:

    value=14.400000 err=<nil>

=head2 polygon_volume_under_plane_f32

Single precision form of L</polygon_volume_under_plane>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 polygon_with_holes_props

Finds the usable area and balance point of a flat shape with openings. Use it for a floor with spaces to leave out. The edge length includes the edges of the openings.

    polygon_with_holes_props($outer, $holes)
    polygon_with_holes_props_f32($outer, $holes)

Inputs:

=over 4

=item C<outer>

array ref of [x, y] pairs; unit coordinate pairs, L; the outer boundary; limit: none stated.

=item C<holes>

array ref of rings; unit list of boundaries, coordinate pairs, L; possibly empty. Each boundary needs at least three finite points and nonzero area; limit: in either direction. The remaining area must be positive. Supply holes inside the outer boundary with no overlap or crossing; containment and intersections are not checked.

=back

Returns: an unblessed hash reference with these fields: C<area>, C<signed_area>, C<perimeter>, C<cx>, C<cy>. C<PolygonProps>: net area and signed area (L²), total boundary perimeter (L), and net centroid coordinates (L). Signed area follows the outer boundary direction.

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(polygon_with_holes_props);
    my $result = polygon_with_holes_props( [ [ 0, 0 ], [ 10, 0 ], [ 10, 10 ], [ 0, 10 ] ], [ [ [ 4, 4 ], [ 6, 4 ], [ 6, 6 ], [ 4, 6 ] ] ] );
    printf "area=%.4f signed_area=%.4f perimeter=%.4f cx=%.4f cy=%.4f err=<nil>\n",
        $result->{area},
        $result->{signed_area},
        $result->{perimeter},
        $result->{cx},
        $result->{cy};

Output:

    area=96.0000 signed_area=96.0000 perimeter=48.0000 cx=5.0000 cy=5.0000 err=<nil>

=head2 polygon_with_holes_props_f32

Single precision form of L</polygon_with_holes_props>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 curved_ramp_slopes

Tells you how steep a curved ramp is at its inner edge, centre and outer edge. Use it because the shorter inner path is steeper than the outer path.

    curved_ramp_slopes($rise, $turn, $centre_radius, $width)
    curved_ramp_slopes_f32($rise, $turn, $centre_radius, $width)

Inputs:

=over 4

=item C<rise>

number; unit L; height gain; limit: positive.

=item C<turn>

number; unit radians; rotation along the ramp; limit: positive with no upper bound.

=item C<centre_radius>

number; unit L; radius of the centre path; limit: positive.

=item C<width>

number; unit L; ramp width; limit: positive and less than twice the centre radius.

=back

Returns: an unblessed hash reference with these fields: C<inner>, C<centre>, C<outer>, C<centre_length>. C<CurvedRampSlopes>: C<inner>, C<centre> and C<outer> slopes (ratios, no unit), and sloping C<centre_length> (L).

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(curved_ramp_slopes);
    my $result = curved_ramp_slopes( 0.6, 1.5708, 5, 1.5 );
    printf "inner=%.4f centre=%.4f outer=%.4f centre_length=%.4f err=<nil>\n",
        $result->{inner},
        $result->{centre},
        $result->{outer},
        $result->{centre_length};

Output:

    inner=0.0899 centre=0.0764 outer=0.0664 centre_length=7.8769 err=<nil>

=head2 curved_ramp_slopes_f32

Single precision form of L</curved_ramp_slopes>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 resultant_slope

Combines steepness along a path with steepness across it. Use it to find the greatest slope on that surface.

    resultant_slope($running, $cross)
    resultant_slope_f32($running, $cross)

Inputs:

=over 4

=item C<running>

number; unit ratio, no unit; slope along the path; limit: none stated.

=item C<cross>

number; unit ratio, no unit; slope across it; both finite; limit: with either sign allowed.

=back

Returns: a Perl number. Nonnegative combined slope (ratio, no unit).

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(resultant_slope);
    my $value = resultant_slope( 0.05, 0.02 );
    printf "value=%.6f err=<nil>\n", $value;

Output:

    value=0.053852 err=<nil>

=head2 resultant_slope_f32

Single precision form of L</resultant_slope>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 ramp_layout

Splits a ramp into equal sloping runs with level landings between them. Use it to find how much horizontal space the ramp needs.

    ramp_layout($total_rise, $max_slope, $max_run_rise, $landing)
    ramp_layout_f32($total_rise, $max_slope, $max_run_rise, $landing)

Inputs:

=over 4

=item C<total_rise>

number; unit L; total height; limit: positive.

=item C<max_slope>

number; unit ratio, no unit; your largest slope; limit: positive.

=item C<max_run_rise>

number; unit L; your largest height gain per run; limit: positive.

=item C<landing>

number; unit L; length of each intermediate landing; limit: nonnegative.

=back

Returns: an unblessed hash reference with these fields: C<runs>, C<run_rise>, C<run_length>, C<slope_length>, C<total_length>, C<angle>. C<RampLayout>: run count; rise, horizontal length and sloping length per run (L); total horizontal length including intermediate landings (L); slope angle (radians). End landings are not included.

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(ramp_layout);
    my $result = ramp_layout( 1.2, 0.0833, 0.76, 1.5 );
    printf "runs=%d run_rise=%.4f run_length=%.4f slope_length=%.4f total_length=%.4f angle=%.4f err=<nil>\n",
        $result->{runs},
        $result->{run_rise},
        $result->{run_length},
        $result->{slope_length},
        $result->{total_length},
        $result->{angle};

Output:

    runs=2 run_rise=0.6000 run_length=7.2029 slope_length=7.2278 total_length=15.9058 angle=0.0831 err=<nil>

=head2 ramp_layout_f32

Single precision form of L</ramp_layout>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 ramp_check

Checks a ramp run against the slope and height limits you supply. Use it to see which limit a proposed run meets.

    ramp_check($rise, $run, $max_slope, $max_run_rise)
    ramp_check_f32($rise, $run, $max_slope, $max_run_rise)

Inputs:

=over 4

=item C<rise>

number; unit L; run height gain; limit: positive.

=item C<run>

number; unit L; horizontal distance; limit: positive.

=item C<max_slope>

number; unit ratio, no unit; your largest slope; limit: positive.

=item C<max_run_rise>

number; unit L; your largest run height gain; limit: positive.

=back

Returns: an unblessed hash reference with these fields: C<slope_ok>, C<rise_ok>, C<all_ok>. C<RampCheck> with C<slope_ok> and C<rise_ok> flags. A value on a limit passes.

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(ramp_check);
    my $result = ramp_check( 0.5, 6, 0.0833, 0.76 );
    printf "slope_ok=%s rise_ok=%s all_ok=%s err=<nil>\n",
        $result->{slope_ok} ? 'true' : 'false',
        $result->{rise_ok} ? 'true' : 'false',
        $result->{all_ok} ? 'true' : 'false';

Output:

    slope_ok=false rise_ok=true all_ok=false err=<nil>

=head2 ramp_check_f32

Single precision form of L</ramp_check>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 hip_valley

Finds the length and direction of a roof join above a right-angle corner. Use it for a hip or valley where two roof slopes meet.

    hip_valley($rise, $pitch_a, $pitch_b)
    hip_valley_f32($rise, $pitch_a, $pitch_b)

Inputs:

=over 4

=item C<rise>

number; unit L; height of the join; limit: positive.

=item C<pitch_a>

number; unit none; C<pitch_b> (ratios; limit: no unit), the two roof pitches, positive.

=back

Returns: an unblessed hash reference with these fields: C<plan_length>, C<length>, C<pitch>, C<plan_angle>, C<dihedral>. C<HipValley>: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(hip_valley);
    my $result = hip_valley( 3, 0.5, 0.5 );
    printf "plan_length=%.4f length=%.4f pitch=%.4f plan_angle=%.4f dihedral=%.4f err=<nil>\n",
        $result->{plan_length},
        $result->{length},
        $result->{pitch},
        $result->{plan_angle},
        $result->{dihedral};

Output:

    plan_length=8.4853 length=9.0000 pitch=0.3536 plan_angle=0.7854 dihedral=0.6435 err=<nil>

=head2 hip_valley_f32

Single precision form of L</hip_valley>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 hip_valley_at_corner

Finds a roof join above a corner that need not be a right angle. Use it for a hip or valley above an angled building corner.

    hip_valley_at_corner($rise, $pitch_a, $pitch_b, $corner)
    hip_valley_at_corner_f32($rise, $pitch_a, $pitch_b, $corner)

Inputs:

=over 4

=item C<rise>

number; unit L; height of the join; limit: positive.

=item C<pitch_a>

number; unit none; C<pitch_b> (ratios; limit: no unit), roof pitches, positive.

=item C<corner>

number; unit radians; interior plan corner angle; limit: greater than 0 and less than pi.

=back

Returns: an unblessed hash reference with these fields: C<plan_length>, C<length>, C<pitch>, C<plan_angle>, C<dihedral>. C<HipValley>: plan length and true length (L), join pitch (ratio, no unit), plan angle from wall A and dihedral (radians).

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(hip_valley_at_corner);
    my $result = hip_valley_at_corner( 3, 0.5, 0.75, 1.5708 );
    printf "plan_length=%.4f length=%.4f pitch=%.4f plan_angle=%.4f dihedral=%.4f err=<nil>\n",
        $result->{plan_length},
        $result->{length},
        $result->{pitch},
        $result->{plan_angle},
        $result->{dihedral};

Output:

    plan_length=7.2111 length=7.8102 pitch=0.4160 plan_angle=0.9828 dihedral=0.7734 err=<nil>

=head2 hip_valley_at_corner_f32

Single precision form of L</hip_valley_at_corner>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 roof_surface_area

Finds how much sloping roof surface covers a horizontal area. Use it to estimate the area of roofing material for one roof plane.

    roof_surface_area($plan_area, $pitch)
    roof_surface_area_f32($plan_area, $pitch)

Inputs:

=over 4

=item C<plan_area>

number; unit L²; area seen from above; limit: positive.

=item C<pitch>

number; unit ratio, no unit; roof steepness; limit: nonnegative.

=back

Returns: a Perl number. Sloping surface area (L²).

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(roof_surface_area);
    my $value = roof_surface_area( 100, 0.5 );
    printf "value=%.6f err=<nil>\n", $value;

Output:

    value=111.803399 err=<nil>

=head2 roof_surface_area_f32

Single precision form of L</roof_surface_area>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 gable_end_area

Finds the triangular wall area below a roof with two equal slopes. Use it when you know the full roof width and steepness.

    gable_end_area($span, $pitch)
    gable_end_area_f32($span, $pitch)

Inputs:

=over 4

=item C<span>

number; unit L; full width between the roof supports; limit: positive.

=item C<pitch>

number; unit ratio, no unit; roof steepness; limit: nonnegative.

=back

Returns: a Perl number. Gable triangle area (L²).

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(gable_end_area);
    my $value = gable_end_area( 8, 0.5 );
    printf "value=%.6f err=<nil>\n", $value;

Output:

    value=8.000000 err=<nil>

=head2 gable_end_area_f32

Single precision form of L</gable_end_area>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 shadow_angles

Tells you where the sun is relative to a wall. Use it before working out the shade from an overhang or fin. You supply the sun position.

    shadow_angles($altitude, $azimuth, $wall_azimuth)
    shadow_angles_f32($altitude, $azimuth, $wall_azimuth)

Inputs:

=over 4

=item C<altitude>

number; unit radians; sun angle above the horizon; limit: from -pi/2 through pi/2.

=item C<azimuth>

number; unit radians; sun direction; limit: from -TAU through TAU.

=item C<wall_azimuth>

number; unit radians; outward wall-normal direction in the same convention; limit: from -TAU through TAU; all endpoints are included.

=back

Returns: an unblessed hash reference with these fields: C<horizontal>, C<vertical>, C<facing>. C<ShadowAngles>: horizontal angle in (-pi, pi] and vertical angle (radians), plus C<facing>, true when the sun is above the horizon and in front of the wall. Check the flag before using shade functions.

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(shadow_angles);
    my $result = shadow_angles( 0.6, 0.5, 0 );
    printf "horizontal=%.4f vertical=%.4f facing=%s err=<nil>\n",
        $result->{horizontal},
        $result->{vertical},
        $result->{facing} ? 'true' : 'false';

Output:

    horizontal=0.5000 vertical=0.6622 facing=true err=<nil>

=head2 shadow_angles_f32

Single precision form of L</shadow_angles>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 overhang_shade

Finds the part of a window's height shaded by an overhang. Use it when the overhang extends far enough on both sides that its ends do not affect the shade.

    overhang_shade($projection, $gap, $height, $vertical_angle)
    overhang_shade_f32($projection, $gap, $height, $vertical_angle)

Inputs:

=over 4

=item C<projection>

number; unit L; reach out from the wall; limit: positive.

=item C<gap>

number; unit L; vertical distance above the window; limit: nonnegative.

=item C<height>

number; unit L; window height; limit: positive.

=item C<vertical_angle>

number; unit radians; vertical shadow angle; limit: at least 0 and less than pi/2.

=back

Returns: a Perl number. Shaded height fraction, from 0 through 1, with no unit.

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(overhang_shade);
    my $value = overhang_shade( 1, 0.2, 2, 0.8 );
    printf "value=%.6f err=<nil>\n", $value;

Output:

    value=0.414819 err=<nil>

=head2 overhang_shade_f32

Single precision form of L</overhang_shade>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 overhang_projection

Finds how far an overhang must reach to shade a chosen part of a window. Use it when you have a shade target for a given sun direction.

    overhang_projection($gap, $height, $vertical_angle, $fraction)
    overhang_projection_f32($gap, $height, $vertical_angle, $fraction)

Inputs:

=over 4

=item C<gap>

number; unit L; vertical distance above the window; limit: nonnegative.

=item C<height>

number; unit L; window height; limit: positive.

=item C<vertical_angle>

number; unit radians; vertical shadow angle; limit: greater than 0 and less than pi/2.

=item C<fraction>

number; unit no unit; wanted shaded height fraction; limit: from 0 through 1, inclusive.

=back

Returns: a Perl number. Required projection (L) for an overhang whose side ends do not affect shade.

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(overhang_projection);
    my $value = overhang_projection( 0.2, 2, 0.8, 0.5 );
    printf "value=%.6f err=<nil>\n", $value;

Output:

    value=1.165458 err=<nil>

=head2 overhang_projection_f32

Single precision form of L</overhang_projection>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 fin_shade

Finds the part of a window's width shaded by a side fin. Use it for a fin on the sun side that is tall enough for its top and bottom ends to have no effect.

    fin_shade($projection, $gap, $width, $horizontal_angle)
    fin_shade_f32($projection, $gap, $width, $horizontal_angle)

Inputs:

=over 4

=item C<projection>

number; unit L; reach out from the wall; limit: positive.

=item C<gap>

number; unit L; horizontal distance beside the window; limit: nonnegative.

=item C<width>

number; unit L; window width; limit: positive.

=item C<horizontal_angle>

number; unit radians; horizontal shadow angle; limit: greater than -pi/2 and less than pi/2.

=back

Returns: a Perl number. Shaded width fraction, from 0 through 1, with no unit.

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(fin_shade);
    my $value = fin_shade( 0.5, 0.1, 1.5, 0.6 );
    printf "value=%.6f err=<nil>\n", $value;

Output:

    value=0.161379 err=<nil>

=head2 fin_shade_f32

Single precision form of L</fin_shade>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 finite_overhang_shade

Finds the part of a window's area shaded by an overhang with a limited width. Use it when sunlight can pass around either end of the overhang.

    finite_overhang_shade($overhang, $width, $height, $vertical_angle, $horizontal_angle)
    finite_overhang_shade_f32($overhang, $width, $height, $vertical_angle, $horizontal_angle)

Inputs:

=over 4

=item C<overhang>

hash ref; unit C<FiniteOverhang>; : C<projection> (L); limit: positive reach from the wall.

=item C<gap>

?; unit L; nonnegative height above the window; limit: none stated.

=item C<left>

?; unit none; C<right> (L); limit: nonnegative extensions past the window edges. C<width>, C<height> (L), window sizes, positive.

=item C<vertical_angle>

number; unit radians; at least 0 and less than pi/2; limit: none stated.

=item C<horizontal_angle>

number; unit radians; greater than -pi/2 and less than pi/2. Positive horizontal angles use the right extension; negative angles use the left; limit: none stated.

=back

Returns: a Perl number. Shaded window area fraction, from 0 through 1, with no unit.

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(finite_overhang_shade);
    my $value = finite_overhang_shade( { projection => 1, gap => 0.2, left => 0.3, right => 0.3 }, 2, 2, 0.8, 0.3 );
    printf "value=%.6f err=<nil>\n", $value;

Output:

    value=0.414783 err=<nil>

=head2 finite_overhang_shade_f32

Single precision form of L</finite_overhang_shade>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 stair_layout

Splits a stair height into equal steps. Use it to find the number of steps and the floor space for a straight stair.

    stair_layout($total_rise, $max_riser, $tread)
    stair_layout_f32($total_rise, $max_riser, $tread)

Inputs:

=over 4

=item C<total_rise>

number; unit L; floor-to-floor height; limit: positive.

=item C<max_riser>

number; unit L; your largest permitted step height; limit: positive.

=item C<tread>

number; unit L; depth of each tread; limit: positive.

=back

Returns: an unblessed hash reference with these fields: C<risers>, C<riser>, C<treads>, C<total_run>, C<angle>, C<nosing_line>, C<step_sum>. C<StairLayout>: riser and tread counts; riser height, total horizontal run, nosing-line length and step sum (L); stair angle (radians). There is one fewer tread than risers. The upper floor is the last step.

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(stair_layout);
    my $result = stair_layout( 2.8, 0.18, 0.28 );
    printf "risers=%d riser=%.4f treads=%d total_run=%.4f angle=%.4f nosing_line=%.4f step_sum=%.4f err=<nil>\n",
        $result->{risers},
        $result->{riser},
        $result->{treads},
        $result->{total_run},
        $result->{angle},
        $result->{nosing_line},
        $result->{step_sum};

Output:

    risers=16 riser=0.1750 treads=15 total_run=4.2000 angle=0.5586 nosing_line=4.9528 step_sum=0.6300 err=<nil>

=head2 stair_layout_f32

Single precision form of L</stair_layout>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 stair_check

Checks a stair step against the limits you supply. Use it to see which of the height, depth and step-sum checks pass.

    stair_check($riser, $tread, $limits)
    stair_check_f32($riser, $tread, $limits)

Inputs:

=over 4

=item C<riser>

number; unit L; step height; limit: positive.

=item C<tread>

number; unit L; step depth; limit: positive.

=item C<limits>

hash ref; unit C<StairLimits>; your C<riser_min>; limit: C<riser_max>, C<tread_min>, C<tread_max>, C<step_sum_min> and C<step_sum_max> (L), all nonnegative with each minimum at most its maximum.

=back

Returns: an unblessed hash reference with these fields: C<riser_ok>, C<tread_ok>, C<step_sum_ok>, C<all_ok>. C<StairCheck> with C<riser_ok>, C<tread_ok> and C<step_sum_ok> flags. A value on a limit passes.

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(stair_check);
    my $result = stair_check( 0.175, 0.28, { riser_min => 0.1, riser_max => 0.2, tread_min => 0.25, tread_max => 0.4, step_sum_min => 0.6, step_sum_max => 0.65 } );
    printf "riser_ok=%s tread_ok=%s step_sum_ok=%s all_ok=%s err=<nil>\n",
        $result->{riser_ok} ? 'true' : 'false',
        $result->{tread_ok} ? 'true' : 'false',
        $result->{step_sum_ok} ? 'true' : 'false',
        $result->{all_ok} ? 'true' : 'false';

Output:

    riser_ok=true tread_ok=true step_sum_ok=true all_ok=true err=<nil>

=head2 stair_check_f32

Single precision form of L</stair_check>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 spiral_stair_layout

Splits a turning stair into equal steps. Use it to find tread sizes along the path where a person walks.

    spiral_stair_layout($total_rise, $max_riser, $turn, $walkline_radius)
    spiral_stair_layout_f32($total_rise, $max_riser, $turn, $walkline_radius)

Inputs:

=over 4

=item C<total_rise>

number; unit L; total height; limit: positive.

=item C<max_riser>

number; unit L; largest step height; limit: positive.

=item C<turn>

number; unit radians; total rotation; limit: positive with no upper bound.

=item C<walkline_radius>

number; unit L; distance from the centre to the walking path; limit: positive.

=back

Returns: an unblessed hash reference with these fields: C<risers>, C<riser>, C<treads>, C<tread_angle>, C<walkline_tread>, C<walkline_angle>, C<rise_per_turn>. C<SpiralStairLayout>: riser and tread counts; riser height (L); tread angle (radians); tread length along the walkline (L); walkline slope angle (radians); height gained per full turn (L).

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(spiral_stair_layout);
    my $result = spiral_stair_layout( 2.8, 0.2, 6.2832, 0.6 );
    printf "risers=%d riser=%.4f treads=%d tread_angle=%.4f walkline_tread=%.4f walkline_angle=%.4f rise_per_turn=%.4f err=<nil>\n",
        $result->{risers},
        $result->{riser},
        $result->{treads},
        $result->{tread_angle},
        $result->{walkline_tread},
        $result->{walkline_angle},
        $result->{rise_per_turn};

Output:

    risers=14 riser=0.2000 treads=13 tread_angle=0.4833 walkline_tread=0.2900 walkline_angle=0.6038 rise_per_turn=2.6000 err=<nil>

=head2 spiral_stair_layout_f32

Single precision form of L</spiral_stair_layout>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 prismoidal_volume

Finds a solid's volume from slices at its two ends and middle. Use it when the middle size helps describe a changing shape.

    prismoidal_volume($a1, $am, $a2, $length)
    prismoidal_volume_f32($a1, $am, $a2, $length)

Inputs:

=over 4

=item C<a1>

number; unit none; C<am>; limit: C<a2> (L²), first-end, middle and second-end cross-section areas, nonnegative.

=item C<length>

number; unit L; distance between ends; limit: positive.

=back

Returns: a Perl number. Volume (L³), exact for a prismoid.

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(prismoidal_volume);
    my $value = prismoidal_volume( 10, 12, 14, 6 );
    printf "value=%.6f err=<nil>\n", $value;

Output:

    value=72.000000 err=<nil>

=head2 prismoidal_volume_f32

Single precision form of L</prismoidal_volume>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 average_end_area_volume

Estimates volume from the areas at two ends. Use it when you have end measurements but no middle measurement.

    average_end_area_volume($a1, $a2, $length)
    average_end_area_volume_f32($a1, $a2, $length)

Inputs:

=over 4

=item C<a1>

number; unit none; C<a2> (L²); limit: end cross-section areas, nonnegative.

=item C<length>

number; unit L; distance between ends; limit: positive.

=back

Returns: a Perl number. Volume (L³), exact when cross-section area changes at a constant rate along the length.

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(average_end_area_volume);
    my $value = average_end_area_volume( 10, 14, 6 );
    printf "value=%.6f err=<nil>\n", $value;

Output:

    value=72.000000 err=<nil>

=head2 average_end_area_volume_f32

Single precision form of L</average_end_area_volume>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 frustum_volume

Finds the volume of a pyramid with its tip cut off. Use it when the two parallel ends have the same shape at different sizes. One end may be a point.

    frustum_volume($a1, $a2, $height)
    frustum_volume_f32($a1, $a2, $height)

Inputs:

=over 4

=item C<a1>

number; unit none; C<a2> (L²); limit: areas of the similar parallel ends, nonnegative.

=item C<height>

number; unit L; perpendicular distance between ends; limit: positive.

=back

Returns: a Perl number. Volume (L³).

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(frustum_volume);
    my $value = frustum_volume( 4, 9, 3 );
    printf "value=%.6f err=<nil>\n", $value;

Output:

    value=19.000000 err=<nil>

=head2 frustum_volume_f32

Single precision form of L</frustum_volume>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 cone_frustum_volume

Finds the volume of a cone with its tip cut off. Use it for a solid with two circular parallel ends. One end may be a point.

    cone_frustum_volume($r1, $r2, $height)
    cone_frustum_volume_f32($r1, $r2, $height)

Inputs:

=over 4

=item C<r1>

number; unit none; C<r2> (L); limit: end radii, nonnegative.

=item C<height>

number; unit L; perpendicular distance between ends; limit: positive.

=back

Returns: a Perl number. Volume (L³).

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(cone_frustum_volume);
    my $value = cone_frustum_volume( 1, 2, 3 );
    printf "value=%.6f err=<nil>\n", $value;

Output:

    value=21.991149 err=<nil>

=head2 cone_frustum_volume_f32

Single precision form of L</cone_frustum_volume>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 spherical_cap_volume

Finds the volume of a rounded cap cut from a sphere. Use it when you know the sphere size and the cap height.

    spherical_cap_volume($radius, $height)
    spherical_cap_volume_f32($radius, $height)

Inputs:

=over 4

=item C<radius>

number; unit L; sphere radius; limit: positive.

=item C<height>

number; unit L; distance from the cut plane to the cap top; limit: from 0 through twice the radius, inclusive.

=back

Returns: a Perl number. Volume (L³); zero height gives zero volume.

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(spherical_cap_volume);
    my $value = spherical_cap_volume( 2, 1 );
    printf "value=%.6f err=<nil>\n", $value;

Output:

    value=5.235988 err=<nil>

=head2 spherical_cap_volume_f32

Single precision form of L</spherical_cap_volume>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 grid_volume

Finds the volume above or below a chosen height from a grid of measured heights. Use it when site measurements are spaced equally in rows and columns. Heights below the chosen height subtract from the volume.

    grid_volume($heights, $columns, $dx, $dy, $datum)
    grid_volume_f32($heights, $columns, $dx, $dy, $datum)

Inputs:

=over 4

=item C<heights>

array ref of numbers; unit L; finite grid heights listed row by row; limit: none stated.

=item C<columns>

integer; unit count; at least 2; limit: with an exact number of complete rows and at least 2 rows.

=item C<dx>

number; unit none; C<dy> (L); limit: positive column and row spacing.

=item C<datum>

number; unit L; finite reference height of either sign; limit: none stated.

=back

Returns: a Perl number. Signed volume (L³).

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(grid_volume);
    my $value = grid_volume( [ 1, 2, 3, 4 ], 2, 1, 1, 0 );
    printf "value=%.6f err=<nil>\n", $value;

Output:

    value=2.500000 err=<nil>

=head2 grid_volume_f32

Single precision form of L</grid_volume>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head2 truncated_prism_volume

Finds the volume over a triangular base with a height at each corner. Use it when a site surface is split into triangles. Negative heights subtract from the volume.

    truncated_prism_volume($triangle, $elevations)
    truncated_prism_volume_f32($triangle, $elevations)

Inputs:

=over 4

=item C<vertices>

array ref of 3 [x, y] pairs; unit exactly three x and y pairs, L; finite points forming a nonzero-area triangle; limit: none stated.

=item C<heights>

array ref of 3 numbers; unit exactly three values, L; finite heights at the corresponding corners; limit: with either sign allowed.

=back

Returns: a Perl number. Signed volume (L³).

Errors: the call throws C<Math::RiceMath::ArchGeom::Error::InvalidInput> when an input is not finite or is outside its limits. It throws C<Math::RiceMath::ArchGeom::Error::NotFinite> when the result is too large for the number type. See L</ERRORS>.

Example:

    use Math::RiceMath::ArchGeom qw(truncated_prism_volume);
    my $value = truncated_prism_volume( [ [ 0, 0 ], [ 4, 0 ], [ 0, 3 ] ], [ 1, 2, 3 ] );
    printf "value=%.6f err=<nil>\n", $value;

Output:

    value=12.000000 err=<nil>

=head2 truncated_prism_volume_f32

Single precision form of L</truncated_prism_volume>. The arguments and result fields are the same. Inputs are rounded to single precision.

=head1 ERRORS

A failure in the C library throws a subclass of C<Math::RiceMath::ArchGeom::Error>.
The subclasses are C<Math::RiceMath::ArchGeom::Error::InvalidInput>,
C<NotFinite>, C<NullPointer>, C<Panic>, C<UnknownError> and C<LibraryNotFound>.

=over 4

=item InvalidInput

An input is not finite or is outside its range.

=item NotFinite

A result is too large for the number type.

=item NullPointer

The C library received a null pointer.

=item Panic

The Rust core stopped with a panic.

=item UnknownError

The C library gave a status that has no other class.

=item LibraryNotFound

The native library was not found. The message names the override
and the platform file names. The call that needs the library throws it.

=back

An exception object stringifies to its message.
The methods C<status>, C<kind>, C<kind_name>, C<field>, C<reason> and C<position>
give the C details. C<position> is zero-based and is undefined for codes that carry only a kind.
The methods C<expected>, C<found>, C<index>, C<expected_value> and C<found_value>
give a value only when the C library sets it.
C<throw(status, detail_hash)> raises an independently owned exception.
A wrong Perl call, such as a missing hash key, gives a plain C<croak> string.
So test C<ref $error> before you call C<< $error->isa(...) >>.

    my $ok    = eval { rafter_length( 0, 0.5 ); 1 };
    my $error = $@;
    if ( !$ok && ref $error && $error->isa('Math::RiceMath::ArchGeom::Error::InvalidInput') ) {
        printf "field=%s position=%d\n", $error->field, $error->position;
    }

=head1 NUMBER TYPES AND ACCURACY

Inputs are Perl numbers.
A call without a suffix computes in double precision.
A call with the suffix C<_f32> rounds the inputs to single precision.
It returns single precision results as Perl numbers.
Counts, such as C<risers>, are integers. Layout counts are at most 2^24.
Flags, such as C<all_ok>, are 0 or 1.

The module calls the Rust calculations through the C library.
It gives the same numbers as the Rust code and the C library.
The Perl tests replay the results of the Rust code for the shared case files.
They use the tolerance of each row.

=head1 SEE ALSO

L<Math::RiceMath::ArchGeom::Error>, L<Math::RiceMath::ArchGeom::FFI>, L<Math::RiceMath>,
L<https://github.com/ricemath/ricemath-arch-geom/blob/HEAD/docs/perl.md>,
L<https://ricemath.com/>.

=head1 SUPPORT

Report problems at L<https://github.com/ricemath/ricemath-arch-geom/issues>.
Read the documentation at L<https://metacpan.org/pod/Math::RiceMath::ArchGeom>.

=head1 AUTHOR

Kevin J. Rice <info@ricemath.com>

=head1 COPYRIGHT AND LICENSE

Copyright Kevin J. Rice. See L<https://justanyone.com>.
Licensed under MIT OR Apache-2.0, at your option.

=cut

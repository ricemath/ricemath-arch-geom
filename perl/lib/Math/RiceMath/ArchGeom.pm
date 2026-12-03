package Math::RiceMath::ArchGeom;
use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::ArchGeom::FFI;
our $VERSION = '0.1.0';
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
Results are scalars or hash references with C field names. Vertices are arrays
of [x, y] pairs; holes is an array of rings. Callers supply all limits.
The loader uses RICEMATH_ARCH_GEOM_LIB, else the repository target/release
shared library (.so, or .dylib on macOS).

=head1 FUNCTIONS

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

=head1 ERRORS

C failures throw Math::RiceMath::ArchGeom::Error subclasses InvalidInput,
NotFinite, NullPointer, Panic or UnknownError; LibraryNotFound names both paths.
Objects stringify to the message. Accessors expose status, kind, kind_name,
field, reason and zero-based position (undefined for kind-only codes).
expected, found, index, expected_value and found_value exist only if set marks
them. C<throw(status, detail_hash)> raises an independently owned exception.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut

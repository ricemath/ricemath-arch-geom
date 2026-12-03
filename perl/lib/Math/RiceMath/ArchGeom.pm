package Math::RiceMath::ArchGeom;
use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::ArchGeom::FFI;
our $VERSION = '0.1.0';
our @EXPORT_OK;
my @functions = (
    [ 'pitch_angle',         'rm_archgeom_pitch_angle',         [qw(rise run)],   '' ],
    [ 'pitch_from_angle',    'rm_archgeom_pitch_from_angle',    [qw(angle)],      '' ],
    [ 'slope_factor',        'rm_archgeom_slope_factor',        [qw(pitch)],      '' ],
    [ 'rafter_length',       'rm_archgeom_rafter_length',       [qw(run pitch)],  '' ],
    [ 'arc_from_chord_rise', 'rm_archgeom_arc_from_chord_rise', [qw(chord rise)], 'ArcSegment' ],
    [   'arc_from_radius_angle', 'rm_archgeom_arc_from_radius_angle',
        [qw(radius angle)],      'ArcSegment'
    ],
    [ 'polygon_props', 'rm_archgeom_polygon_props', [qw(vertices)], 'PolygonProps' ],
    [   'polygon_volume_under_plane', 'rm_archgeom_polygon_volume_under_plane',
        [qw(vertices z0 gx gy)],      ''
    ],
    [   'polygon_with_holes_props', 'rm_archgeom_polygon_with_holes_props',
        [qw(outer holes)],          'PolygonProps'
    ],
    [   'curved_ramp_slopes',                'rm_archgeom_curved_ramp_slopes',
        [qw(rise turn centre_radius width)], 'CurvedRampSlopes'
    ],
    [ 'resultant_slope', 'rm_archgeom_resultant_slope', [qw(running cross)], '' ],
    [   'ramp_layout',                                   'rm_archgeom_ramp_layout',
        [qw(total_rise max_slope max_run_rise landing)], 'RampLayout'
    ],
    [ 'ramp_check', 'rm_archgeom_ramp_check', [qw(rise run max_slope max_run_rise)], 'RampCheck' ],
    [ 'hip_valley', 'rm_archgeom_hip_valley', [qw(rise pitch_a pitch_b)],            'HipValley' ],
    [   'hip_valley_at_corner',            'rm_archgeom_hip_valley_at_corner',
        [qw(rise pitch_a pitch_b corner)], 'HipValley'
    ],
    [ 'roof_surface_area', 'rm_archgeom_roof_surface_area', [qw(plan_area pitch)], '' ],
    [ 'gable_end_area',    'rm_archgeom_gable_end_area',    [qw(span pitch)],      '' ],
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

=head1 SYNOPSIS

    use Math::RiceMath::ArchGeom qw(pitch_angle);
    my $angle = pitch_angle(3, 4);

=head1 DESCRIPTION

Lengths share one caller-selected unit; angles are radians, pitches are rise/run.
Each function has an _f32 twin using single precision. Structured results are
hash references with the field names of the C header. Vertices are array
references of [x, y] pairs; holes is an array reference of such rings. Nothing
is exported by default. Limits are supplied by the caller.

=head1 FUNCTIONS

=head2 pitch_angle(rise, run), pitch_angle_f32

The angle of a slope, in radians.

=head2 pitch_from_angle(angle), pitch_from_angle_f32

The pitch from an angle in radians.

=head2 slope_factor(pitch), slope_factor_f32

The dimensionless slope factor.

=head2 rafter_length(run, pitch), rafter_length_f32

The rafter length, in length units.

=head2 arc_from_chord_rise(chord, rise), arc_from_chord_rise_f32

The arc geometry from chord and rise.

=head2 arc_from_radius_angle(radius, angle), arc_from_radius_angle_f32

The arc geometry from radius and angle.

=head2 polygon_props(vertices), polygon_props_f32

Area, perimeter and centroid of a polygon.

=head2 polygon_volume_under_plane(vertices, z0, gx, gy), polygon_volume_under_plane_f32

The volume under a plane over a polygon.

=head2 polygon_with_holes_props(outer, holes), polygon_with_holes_props_f32

Polygon properties of an outer ring minus holes (at most 64).

=head2 curved_ramp_slopes(rise, turn, centre_radius, width), curved_ramp_slopes_f32

The running slopes and centreline length of a curved ramp.

=head2 resultant_slope(running, cross), resultant_slope_f32

The resultant of running and cross slopes.

=head2 ramp_layout(total_rise, max_slope, max_run_rise, landing), ramp_layout_f32

A ramp layout, in length units and radians.

=head2 ramp_check(rise, run, max_slope, max_run_rise), ramp_check_f32

Checks a ramp against the limits that the caller gives.

=head2 hip_valley(rise, pitch_a, pitch_b), hip_valley_f32

The hip or valley geometry at a right corner.

=head2 hip_valley_at_corner(rise, pitch_a, pitch_b, corner), hip_valley_at_corner_f32

The hip or valley geometry at a corner angle in radians.

=head2 roof_surface_area(plan_area, pitch), roof_surface_area_f32

The roof area, in squared length units.

=head2 gable_end_area(span, pitch), gable_end_area_f32

The gable area, in squared length units.

=head1 ERRORS

C failures throw Math::RiceMath::ArchGeom::Error subclasses: InvalidInput,
NotFinite, NullPointer, Panic or UnknownError. The object exposes status, kind,
kind_name, field, reason, position and any numeric detail fields selected by set.
A missing library throws LibraryNotFound with both search locations. Calls keep
independent details. See L<Math::RiceMath::ArchGeom::Error>.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut

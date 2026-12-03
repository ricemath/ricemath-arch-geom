package Math::RiceMath::ArchGeom;
use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::ArchGeom::FFI;
our $VERSION = '0.1.0';
our @EXPORT_OK;
my @functions = map {
    my ( $name, $args, $result ) = @{$_};
    [ $name, "rm_archgeom_$name", [ split /[ ]/xms, $args ], $result ]
} ( [ 'pitch_angle',                'rise run',                      '' ],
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

=over

=item pitch_angle(rise, run), pitch_angle_f32

=item pitch_from_angle(angle), pitch_from_angle_f32

=item slope_factor(pitch), slope_factor_f32

=item rafter_length(run, pitch), rafter_length_f32

=item arc_from_chord_rise(chord, rise), arc_from_chord_rise_f32

=item arc_from_radius_angle(radius, angle), arc_from_radius_angle_f32

=item polygon_props(vertices), polygon_props_f32

=item polygon_volume_under_plane(vertices, z0, gx, gy), polygon_volume_under_plane_f32

=item polygon_with_holes_props(outer, holes), polygon_with_holes_props_f32

=item curved_ramp_slopes(rise, turn, centre_radius, width), curved_ramp_slopes_f32

=item resultant_slope(running, cross), resultant_slope_f32

=item ramp_layout(total_rise, max_slope, max_run_rise, landing), ramp_layout_f32

=item ramp_check(rise, run, max_slope, max_run_rise), ramp_check_f32

=item hip_valley(rise, pitch_a, pitch_b), hip_valley_f32

=item hip_valley_at_corner(rise, pitch_a, pitch_b, corner), hip_valley_at_corner_f32

=item roof_surface_area(plan_area, pitch), roof_surface_area_f32

=item gable_end_area(span, pitch), gable_end_area_f32

=back

=head1 ERRORS

C failures throw Math::RiceMath::ArchGeom::Error subclasses: InvalidInput,
NotFinite, NullPointer, Panic or UnknownError. The object exposes status, kind,
kind_name, field, reason, position and any numeric detail fields selected by set.
A missing library throws LibraryNotFound with both search locations. Calls keep
independent details. See L<Math::RiceMath::ArchGeom::Error>.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut

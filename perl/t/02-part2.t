#!/usr/bin/env perl
use strict;
use warnings;
use Carp qw(croak);
require Test2::V0;
Test2::V0->import();
require Math::RiceMath::ArchGeom;
my @names = qw(pitch_angle pitch_from_angle slope_factor rafter_length arc_from_chord_rise arc_from_radius_angle polygon_props polygon_volume_under_plane polygon_with_holes_props curved_ramp_slopes resultant_slope ramp_layout ramp_check hip_valley hip_valley_at_corner roof_surface_area gable_end_area);
is(scalar @Math::RiceMath::ArchGeom::EXPORT_OK, 34, "all precision variants exported");
for my $name (@names) {
    for my $suffix (q{}, q{_f32}) {
        ok(Math::RiceMath::ArchGeom->can($name . $suffix), "$name$suffix callable");
    }
}
done_testing();

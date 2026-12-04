%EXAMPLE  Geometry calls with caller-chosen units and limits.
angle = ricemath.archgeom.pitch_angle(6, 12);
fprintf('pitch angle: %.12g radians\n', angle);
stairs = ricemath.archgeom.stair_layout(10, 3, 4);
fprintf('stairs: %.12g risers, %.12g run\n', stairs.risers, stairs.total_run);
polygon = ricemath.archgeom.polygon_props([0, 0, 4, 0, 4, 3, 0, 3]);
fprintf('polygon: %.12g area, %.12g perimeter\n', polygon.area, polygon.perimeter);
volume = ricemath.archgeom.prismoidal_volume(2, 3, 4, 6);
fprintf('volume: %.12g\n', volume);
arc = ricemath.archgeom.arc_from_chord_rise(4, 2);
fprintf('arc: %.12g radius, %.12g length\n', arc.radius, arc.arc_length);
[result, err] = ricemath.archgeom.rafter_length(2, -1);
fprintf('error: %.12g, %s\n', err.status, err.message);

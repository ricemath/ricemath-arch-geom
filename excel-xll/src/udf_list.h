#ifndef ARCHGEOM_XLL_SHAPES
#define ARCHGEOM_XLL_SHAPES
#define PARAMS_ONE double a
#define FORWARD_ONE a
#define PARAMS_TWO double a, double b
#define FORWARD_TWO a, b
#define PARAMS_THREE double a, double b, double c
#define FORWARD_THREE a, b, c
#define TYPES_THREE "QBBB$"
#define PARAMS_FOUR double a, double b, double c, double d
#define FORWARD_FOUR a, b, c, d
#define TYPES_FOUR "QBBBB$"
#define PARAMS_ARC double a, double b
#define FORWARD_ARC a, b
#define TYPES_ARC "QBB$"
#define PARAMS_HIP double a, double b, double c
#define FORWARD_HIP a, b, c
#define TYPES_HIP "QBBB$"
#define PARAMS_CORNER double a, double b, double c, double d
#define FORWARD_CORNER a, b, c, d
#define TYPES_CORNER "QBBBB$"
#define PARAMS_STAIR double a, double b, double c
#define FORWARD_STAIR a, b, c
#define TYPES_STAIR "QBBB$"
#define PARAMS_RAMP double a, double b, double c, double d
#define FORWARD_RAMP a, b, c, d
#define TYPES_RAMP "QBBBB$"
#define PARAMS_CHECK double a, double b, double c, double d
#define FORWARD_CHECK a, b, c, d
#define TYPES_CHECK "QBBBB$"
#define PARAMS_CURVED double a, double b, double c, double d
#define FORWARD_CURVED a, b, c, d
#define TYPES_CURVED "QBBBB$"
#define PARAMS_SPIRAL double a, double b, double c, double d
#define FORWARD_SPIRAL a, b, c, d
#define TYPES_SPIRAL "QBBBB$"
#define PARAMS_SHADOW double a, double b, double c
#define FORWARD_SHADOW a, b, c
#define TYPES_SHADOW "QBBB$"
#define PARAMS_POLYGON const XLOPER12 *a
#define FORWARD_POLYGON a
#define TYPES_POLYGON "QQ$"
#define PARAMS_PLANE const XLOPER12 *a, double b, double c, double d
#define FORWARD_PLANE a, b, c, d
#define TYPES_PLANE "QQBBB$"
#define PARAMS_HOLES const XLOPER12 *a, const XLOPER12 *b
#define FORWARD_HOLES a, b
#define TYPES_HOLES "QQQ$"
#define PARAMS_LIMITS double a, double b, const XLOPER12 *c
#define FORWARD_LIMITS a, b, c
#define TYPES_LIMITS "QBBQ$"
#define PARAMS_OVERHANG const XLOPER12 *a, double b, double c, double d, double e
#define FORWARD_OVERHANG a, b, c, d, e
#define TYPES_OVERHANG "QQBBBB$"
#define PARAMS_GRID const XLOPER12 *a, double b, double c, double d, double e
#define FORWARD_GRID a, b, c, d, e
#define TYPES_GRID "QQBBBB$"
#define PARAMS_PRISM const XLOPER12 *a, const XLOPER12 *b
#define FORWARD_PRISM a, b
#define TYPES_PRISM "QQQ$"
#define PARAMS_WINDER PARAMS_FOUR
#define FORWARD_WINDER FORWARD_FOUR
#define TYPES_WINDER "QBBBB$"
#define PARAMS_CLEAR PARAMS_FOUR
#define FORWARD_CLEAR FORWARD_FOUR
#define TYPES_CLEAR "QBBBB$"
#define PARAMS_CUTS PARAMS_TWO
#define FORWARD_CUTS FORWARD_TWO
#define TYPES_CUTS "QBB$"
#define PARAMS_FRAMING PARAMS_FOUR
#define FORWARD_FRAMING FORWARD_FOUR
#define TYPES_FRAMING "QBBBB$"
#define PARAMS_LANDINGS double a, double b, double c, double d, double e
#define FORWARD_LANDINGS a, b, c, d, e
#define TYPES_LANDINGS "QBBBBB$"
#define PARAMS_FINS const XLOPER12 *a, double b, double c, double d, double e, double f
#define FORWARD_FINS a, b, c, d, e, f
#define TYPES_FINS "QQBBBBB$"
#define PARAMS_WINDOWS const XLOPER12 *a, double b, const XLOPER12 *c, double d, double e
#define FORWARD_WINDOWS a, b, c, d, e
#define TYPES_WINDOWS "QQBQBB$"
#define PARAMS_TRI PARAMS_POLYGON
#define FORWARD_TRI FORWARD_POLYGON
#define TYPES_TRI TYPES_POLYGON
#define PARAMS_OFFSET const XLOPER12 *a, double b, double c
#define FORWARD_OFFSET a, b, c
#define TYPES_OFFSET "QQBB$"
#define PARAMS_HALF PARAMS_HOLES
#define FORWARD_HALF FORWARD_HOLES
#define TYPES_HALF TYPES_HOLES
#define PARAMS_CONV PARAMS_HOLES
#define FORWARD_CONV FORWARD_HOLES
#define TYPES_CONV TYPES_HOLES
#endif
/* C name, Excel ID, scalar shape, function help with units. */
UDF(pitch_angle, PITCH_ANGLE, TWO, "The angle of a slope from its rise and run; lengths in one unit, result in radians.")
UDF(pitch_from_angle, PITCH_FROM_ANGLE, ONE, "The pitch (rise / run) of a slope at an angle in radians; result without unit.")
UDF(slope_factor, SLOPE_FACTOR, ONE, "The slope factor sqrt(1 + pitch^2): the length along the slope per unit of run; pitch without unit.")
UDF(rafter_length, RAFTER_LENGTH, TWO, "The length of a common rafter over a horizontal run; result in the unit of run, pitch without unit.")

UDF(arc_from_chord_rise, ARC_FROM_CHORD_RISE, ARC, "Arc geometry: lengths L, angle radians, area L^2.")
UDF(arc_from_radius_angle, ARC_FROM_RADIUS_ANGLE, ARC, "Arc geometry: radius L, angle radians; area L^2.")
UDF(polygon_props, POLYGON_PROPS, POLYGON, "Polygon x,y pairs L; areas L^2, perimeter and centroid L.")
UDF(polygon_volume_under_plane, POLYGON_VOLUME_UNDER_PLANE, PLANE, "Vertices and z0 L, gradients ratios; volume L^3.")
UDF(polygon_with_holes_props, POLYGON_WITH_HOLES_PROPS, HOLES, "Outer x,y pairs L; holes packed as vertex count then pairs; areas L^2, centroid L.")
UDF(curved_ramp_slopes, CURVED_RAMP_SLOPES, CURVED, "Rise, radius, width L; turn radians; slopes ratios and centre length L.")
UDF(resultant_slope, RESULTANT_SLOPE, TWO, "Running and cross slopes ratios; resultant ratio.")
UDF(ramp_layout, RAMP_LAYOUT, RAMP, "Rise, run rise and landing L; slope ratio; layout L and radians.")
UDF(ramp_check, RAMP_CHECK, CHECK, "Rise, run and maximum rise L; slope ratio; pass flags.")
UDF(hip_valley, HIP_VALLEY, HIP, "Rise L, pitches ratios; lengths L and angles radians.")
UDF(hip_valley_at_corner, HIP_VALLEY_AT_CORNER, CORNER, "Rise L, pitches ratios, corner radians; lengths L and angles radians.")
UDF(roof_surface_area, ROOF_SURFACE_AREA, TWO, "Plan area L^2, pitch ratio; roof area L^2.")
UDF(gable_end_area, GABLE_END_AREA, TWO, "Span L, pitch ratio; gable area L^2.")
UDF(shadow_angles, SHADOW_ANGLES, SHADOW, "Altitude and azimuths radians; shadow angles radians and facing flag.")
UDF(overhang_shade, OVERHANG_SHADE, FOUR, "Projection, gap, height L; vertical angle radians; fraction.")
UDF(overhang_projection, OVERHANG_PROJECTION, FOUR, "Gap and height L, vertical angle radians, fraction; projection L.")
UDF(fin_shade, FIN_SHADE, FOUR, "Projection, gap, width L; horizontal angle radians; fraction.")
UDF(finite_overhang_shade, FINITE_OVERHANG_SHADE, OVERHANG, "Overhang projection,gap,left,right L; width,height L; angles radians; fraction.")
UDF(stair_layout, STAIR_LAYOUT, STAIR, "Rise, maximum riser and tread L; layout counts, L and radians.")
UDF(stair_check, STAIR_CHECK, LIMITS, "Riser and tread L; six limits L in declaration order; pass flags.")
UDF(spiral_stair_layout, SPIRAL_STAIR_LAYOUT, SPIRAL, "Rise, maximum riser, walkline radius L; turn radians; counts, L and radians.")
UDF(prismoidal_volume, PRISMOIDAL_VOLUME, FOUR, "Areas L^2 and length L; volume L^3.")
UDF(average_end_area_volume, AVERAGE_END_AREA_VOLUME, THREE, "Areas L^2 and length L; volume L^3.")
UDF(frustum_volume, FRUSTUM_VOLUME, THREE, "Areas L^2 and height L; volume L^3.")
UDF(cone_frustum_volume, CONE_FRUSTUM_VOLUME, THREE, "Radii and height L; volume L^3.")
UDF(spherical_cap_volume, SPHERICAL_CAP_VOLUME, TWO, "Radius and height L; volume L^3.")
UDF(grid_volume, GRID_VOLUME, GRID, "Row-major heights L, integer columns, dx,dy,datum L; signed volume L^3.")
UDF(truncated_prism_volume, TRUNCATED_PRISM_VOLUME, PRISM, "Three x,y pairs and three heights L; signed volume L^3.")
UDF(winder_tread, WINDER_TREAD, WINDER, "winder tread; lengths L, angles radians, pitches ratios, counts whole; areas L^2.")
UDF(flight_clear_height, FLIGHT_CLEAR_HEIGHT, CLEAR, "flight clear height; lengths L, angles radians, pitches ratios, counts whole; areas L^2.")
UDF(winder_clear_height, WINDER_CLEAR_HEIGHT, FOUR, "winder clear height; lengths L, angles radians, pitches ratios, counts whole; areas L^2.")
UDF(headroom_opening_start, HEADROOM_OPENING_START, FOUR, "headroom opening start; lengths L, angles radians, pitches ratios, counts whole; areas L^2.")
UDF(stair_landings, STAIR_LANDINGS, LANDINGS, "stair landings; lengths L, angles radians, pitches ratios, counts whole; areas L^2.")
UDF(rafter_cuts, RAFTER_CUTS, CUTS, "rafter cuts; lengths L, angles radians, pitches ratios, counts whole; areas L^2.")
UDF(hip_roof_framing, HIP_ROOF_FRAMING, FRAMING, "hip roof framing; lengths L, angles radians, pitches ratios, counts whole; areas L^2.")
UDF(overhang_fins_shade, OVERHANG_FINS_SHADE, FINS, "overhang fins shade; lengths L, angles radians, pitches ratios, counts whole; areas L^2.")
UDF(window_grid_shade, WINDOW_GRID_SHADE, WINDOWS, "window grid shade; lengths L, angles radians, pitches ratios, counts whole; areas L^2.")

UDF(polygon_triangulate, POLYGON_TRIANGULATE, TRI, "Simple ring x,y pairs L; triangle count then zero-based index triples.")
UDF(polygon_clip_half_plane, POLYGON_CLIP_HALF_PLANE, HALF, "Ring x,y pairs and directed line x0,y0,x1,y1 L; count then clipped pairs L.")
UDF(polygon_clip_convex, POLYGON_CLIP_CONVEX, CONV, "Simple ring and convex clip x,y pairs L; count then clipped pairs L.")
UDF(polygon_offset, POLYGON_OFFSET, OFFSET, "Simple ring x,y pairs L, signed distance L, positive miter limit ratio; count then offset pairs L.")

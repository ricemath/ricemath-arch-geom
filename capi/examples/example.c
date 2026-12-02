#include <stdio.h>
#include "ricemath_archgeom.h"

int main(void)
{
    double out = 0;
    float narrow = 0;
    rm_archgeom_stair_layout_result stair;
    rm_archgeom_polygon_props_result polygon;
    rm_archgeom_arc_segment arc;
    rm_archgeom_error_detail d;
    const double vertices[] = {0, 0, 2, 0, 2, 5.5, 0, 5.5};
    int32_t code;

    if (rm_archgeom_rafter_length(12, 0.5, &out, NULL) != 0) {
        return 1;
    }
    printf("rafter_length: %.15g\n", out);
    if (rm_archgeom_stair_layout(3, 0.25, 0.5, &stair, NULL) != 0) {
        return 1;
    }
    printf("stair_layout: %lu %lu %.15g\n",
           (unsigned long)stair.risers, (unsigned long)stair.treads, stair.total_run);
    if (rm_archgeom_polygon_props(vertices, 4, &polygon, NULL) != 0) {
        return 1;
    }
    printf("polygon_props: %.15g %.15g %.15g %.15g\n",
           polygon.area, polygon.perimeter, polygon.cx, polygon.cy);
    if (rm_archgeom_arc_from_chord_rise(4, 1, &arc, NULL) != 0) {
        return 1;
    }
    printf("arc_from_chord_rise: %.15g %.15g\n", arc.radius, arc.arc_length);
    if (rm_archgeom_rafter_length_f32(12.0f, 0.5f, &narrow, NULL) != 0) {
        return 1;
    }
    printf("rafter_length_f32: %.6g\n", (double)narrow);
    code = rm_archgeom_rafter_length(12, -1, &out, &d);
    printf("error: %ld %ld %s %ld %s %s\n", (long)code,
           (long)rm_archgeom_error_kind(code), rm_archgeom_error_kind_name(code),
           (long)(code / 256 - 1), d.field, d.reason);
    if (code != 513) {
        return 1;
    }
    return 0;
}

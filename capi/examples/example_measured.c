#include <math.h>
#include <stdio.h>
#include "ricemath_arch_geom_uncertain.h"

static void show(const char *name, const rm_measured_out *o)
{
    if ((o->note & 255) == RM_ARCH_GEOM_NOTE_UNAVAILABLE) {
        printf("%s: unavailable (%s)\n", name, rm_arch_geom_note_text(o->note));
    } else if (o->note != 0) {
        printf("%s: %.6g +- %.3g warning (%s)\n", name, o->value, o->std_dev,
               rm_arch_geom_note_text(o->note));
    } else {
        printf("%s: %.6g +- %.3g\n", name, o->value, o->std_dev);
    }
}

int main(void)
{
    double plain = 0;
    rm_measured_out out;
    rm_arch_geom_shadow_angles_measured shade;
    rm_measured_out one;
    rm_measured run = {12, 0.1};
    rm_measured pitch = {0.5, 0.01};
    rm_measured exact = {12, 0};
    rm_measured limit = {1.5, 0.05};
    rm_measured elevation = {0.6, 0};
    rm_measured azimuth = {3.14, 0.01};
    rm_measured zero = {0, 0};
    rm_measured bad = {12, -1};
    rm_measured in[2];
    double gradient[2];
    rm_archgeom_error_detail d;
    int32_t code;

    if (rm_archgeom_rafter_length(12, 0.5, &plain, NULL) != 0) {
        return 1;
    }
    printf("plain rafter_length: %.6g\n", plain);
    if (rm_arch_geom_rafter_length_u(run, pitch, &out, NULL) != 0) {
        return 1;
    }
    show("measured rafter_length", &out);
    if (rm_arch_geom_rafter_length_u(exact, pitch, &out, NULL) != 0) {
        return 1;
    }
    show("exact run", &out);
    if (rm_arch_geom_pitch_from_angle_u(limit, &one, NULL) != 0) {
        return 1;
    }
    show("near limit", &one);
    /* The wrap of the horizontal angle is a jump: status 0, one output unavailable. */
    if (rm_arch_geom_shadow_angles_u(elevation, azimuth, zero, &shade, NULL) != 0) {
        return 1;
    }
    show("shadow horizontal", &shade.horizontal);
    show("shadow vertical", &shade.vertical);
    in[0] = run;
    in[1] = pitch;
    if (rm_arch_geom_rafter_length_propagate(in, NULL, &out, gradient, NULL) != 0) {
        return 1;
    }
    printf("gradient: %.6g %.6g\n", gradient[0], gradient[1]);
    out.value = 99;
    code = rm_arch_geom_rafter_length_u(bad, pitch, &out, &d);
    printf("error: %d %d unchanged=%d\n", (int)code, (int)(code & 255), out.value == 99);
    return 0;
}

/* Given native R/END records, compare every f64 UDF result and require coverage. */
#include <stdlib.h>
#include <errno.h>
static const char *const functions[] = {
    "pitch_angle", "pitch_from_angle", "slope_factor", "rafter_length", "hip_valley", "roof_surface_area", "gable_end_area", "prismoidal_volume",
    "average_end_area_volume", "frustum_volume", "cone_frustum_volume", "spherical_cap_volume", "arc_from_chord_rise", "arc_from_radius_angle", "stair_layout", "stair_check",
    "ramp_layout", "ramp_check", "polygon_props", "polygon_volume_under_plane", "shadow_angles", "overhang_shade", "overhang_projection", "fin_shade",
    "polygon_with_holes_props", "curved_ramp_slopes", "resultant_slope", "hip_valley_at_corner", "finite_overhang_shade", "spiral_stair_layout", "grid_volume", "truncated_prism_volume"
};
static unsigned coverage(HMODULE module) {
    unsigned missing = 0;
    for (size_t i = 0; i < sizeof functions / sizeof functions[0]; ++i) {
        char proc[128]; (void)snprintf(proc, sizeof proc, "xll_%s", functions[i]);
        unsigned found = 0;
        for (size_t j = 0; j < sizeof rows / sizeof rows[0]; ++j) { found += (unsigned)(strcmp(rows[j].proc, proc) == 0); }
        if (found != 1 || GetProcAddress(module, proc) == NULL) { ++missing; (void)printf("missing UDF: rm_archgeom_%s\n", functions[i]); }
    }
    return missing;
}

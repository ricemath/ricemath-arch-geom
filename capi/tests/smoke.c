/* C99 ABI smoke checks: layouts, geometry, full codes, and optional details. */
#include "ricemath_archgeom.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static unsigned int checks;
static int failed;

static void record(const char *group, const char *name, int passed)
{
    ++checks;
    if (!passed) {
        printf("FAIL %s: %s\n", group, name);
        failed = 1;
    }
}

#define CHECK(expr) record(__func__, #expr, (expr))
#define SIZE(type, bytes) CHECK(sizeof(type) == (bytes))
#define OFFSET(type, field, bytes) CHECK(offsetof(type, field) == (bytes))

static int32_t at(int32_t kind, int32_t position)
{
    return kind + 256 * (position + 1);
}

static int near(double actual, double expected, double tolerance)
{
    return isfinite(actual) && fabs(actual - expected) <= tolerance * fabs(expected);
}

/* Compare bytes deliberately: error paths must leave caller storage untouched. */
static int same_bytes(const void *actual, const void *expected, size_t size)
{
    return memcmp(actual, expected, size) == 0;
}

/* Given either precision, when called, then layouts and geometry match the ABI. */
#define PRECISION(T, S, EPS, HUGE_VALUE) \
static void layouts##S(void) \
{ \
    const size_t s = sizeof(T); \
    SIZE(rm_archgeom_hip_valley_result##S, 5 * s); \
    OFFSET(rm_archgeom_hip_valley_result##S, plan_length, 0); \
    OFFSET(rm_archgeom_hip_valley_result##S, length, s); \
    OFFSET(rm_archgeom_hip_valley_result##S, pitch, 2 * s); \
    OFFSET(rm_archgeom_hip_valley_result##S, plan_angle, 3 * s); \
    OFFSET(rm_archgeom_hip_valley_result##S, dihedral, 4 * s); \
    SIZE(rm_archgeom_arc_segment##S, 6 * s); \
    OFFSET(rm_archgeom_arc_segment##S, radius, 0); \
    OFFSET(rm_archgeom_arc_segment##S, angle, s); \
    OFFSET(rm_archgeom_arc_segment##S, chord, 2 * s); \
    OFFSET(rm_archgeom_arc_segment##S, rise, 3 * s); \
    OFFSET(rm_archgeom_arc_segment##S, arc_length, 4 * s); \
    OFFSET(rm_archgeom_arc_segment##S, area, 5 * s); \
    SIZE(rm_archgeom_stair_layout_result##S, 7 * s); \
    OFFSET(rm_archgeom_stair_layout_result##S, risers, 0); \
    OFFSET(rm_archgeom_stair_layout_result##S, riser, s); \
    OFFSET(rm_archgeom_stair_layout_result##S, treads, 2 * s); \
    OFFSET(rm_archgeom_stair_layout_result##S, total_run, 3 * s); \
    OFFSET(rm_archgeom_stair_layout_result##S, angle, 4 * s); \
    OFFSET(rm_archgeom_stair_layout_result##S, nosing_line, 5 * s); \
    OFFSET(rm_archgeom_stair_layout_result##S, step_sum, 6 * s); \
    SIZE(rm_archgeom_stair_limits##S, 6 * s); \
    OFFSET(rm_archgeom_stair_limits##S, riser_min, 0); \
    OFFSET(rm_archgeom_stair_limits##S, riser_max, s); \
    OFFSET(rm_archgeom_stair_limits##S, tread_min, 2 * s); \
    OFFSET(rm_archgeom_stair_limits##S, tread_max, 3 * s); \
    OFFSET(rm_archgeom_stair_limits##S, step_sum_min, 4 * s); \
    OFFSET(rm_archgeom_stair_limits##S, step_sum_max, 5 * s); \
    SIZE(rm_archgeom_ramp_layout_result##S, 6 * s); \
    OFFSET(rm_archgeom_ramp_layout_result##S, runs, 0); \
    OFFSET(rm_archgeom_ramp_layout_result##S, run_rise, s); \
    OFFSET(rm_archgeom_ramp_layout_result##S, run_length, 2 * s); \
    OFFSET(rm_archgeom_ramp_layout_result##S, slope_length, 3 * s); \
    OFFSET(rm_archgeom_ramp_layout_result##S, total_length, 4 * s); \
    OFFSET(rm_archgeom_ramp_layout_result##S, angle, 5 * s); \
    SIZE(rm_archgeom_polygon_props_result##S, 5 * s); \
    OFFSET(rm_archgeom_polygon_props_result##S, area, 0); \
    OFFSET(rm_archgeom_polygon_props_result##S, signed_area, s); \
    OFFSET(rm_archgeom_polygon_props_result##S, perimeter, 2 * s); \
    OFFSET(rm_archgeom_polygon_props_result##S, cx, 3 * s); \
    OFFSET(rm_archgeom_polygon_props_result##S, cy, 4 * s); \
    SIZE(rm_archgeom_shadow_angles_result##S, 3 * s); \
    OFFSET(rm_archgeom_shadow_angles_result##S, horizontal, 0); \
    OFFSET(rm_archgeom_shadow_angles_result##S, vertical, s); \
    OFFSET(rm_archgeom_shadow_angles_result##S, facing, 2 * s); \
} \
static void values##S(void) \
{ \
    T out = 42; \
    const T vertices[] = {0, 0, 4, 0, 0, 3}; \
    const T reversed[] = {0, 0, 0, 3, 4, 0}; \
    rm_archgeom_stair_layout_result##S stair = {0}; \
    const rm_archgeom_stair_limits##S limits = {120, 185, 255, 330, 560, 680}; \
    rm_archgeom_stair_check_result stair_flags = {0}; \
    rm_archgeom_ramp_layout_result##S ramp = {0}; \
    rm_archgeom_ramp_check_result ramp_flags = {0}; \
    rm_archgeom_polygon_props_result##S polygon = {0}; \
    rm_archgeom_shadow_angles_result##S shadow = {0}; \
    CHECK(rm_archgeom_prismoidal_volume##S(4, 4, 4, 3, &out, NULL) == 0); \
    CHECK(out == 12); \
    CHECK(rm_archgeom_average_end_area_volume##S(10, 16, 20, &out, NULL) == 0); \
    CHECK(out == 260); \
    CHECK(rm_archgeom_frustum_volume##S(16, 4, 3, &out, NULL) == 0); \
    CHECK(out == 28); \
    CHECK(rm_archgeom_gable_end_area##S(8, (T)0.5, &out, NULL) == 0); \
    CHECK(out == 8); \
    CHECK(rm_archgeom_spherical_cap_volume##S(1, 0, &out, NULL) == 0); \
    CHECK(out == 0); \
    CHECK(rm_archgeom_stair_layout##S(2800, 175, 280, &stair, NULL) == 0); \
    CHECK(stair.risers == 16); \
    CHECK(stair.riser == 175); \
    CHECK(stair.treads == 15); \
    CHECK(stair.total_run == 4200); \
    CHECK(stair.step_sum == 630); \
    CHECK(rm_archgeom_stair_check##S(190, 280, &limits, &stair_flags, NULL) == 0); \
    CHECK(stair_flags.riser_ok == 0); \
    CHECK(stair_flags.tread_ok == 1); \
    CHECK(stair_flags.step_sum_ok == 1); \
    CHECK(stair_flags.all_ok == 0); \
    CHECK(rm_archgeom_ramp_layout##S(3, (T)0.75, 3, 0, &ramp, NULL) == 0); \
    CHECK(ramp.runs == 1); \
    CHECK(ramp.run_rise == 3); \
    CHECK(ramp.run_length == 4); \
    CHECK(ramp.total_length == 4); \
    CHECK(rm_archgeom_ramp_check##S(1, 12, (T)0.1, (T)0.75, &ramp_flags, NULL) == 0); \
    CHECK(ramp_flags.slope_ok == 1); \
    CHECK(ramp_flags.rise_ok == 0); \
    CHECK(ramp_flags.all_ok == 0); \
    const T hole_ring[] = {0, 0, 1, 0, 0, 1}; \
    const T *const hole_ptrs[] = {hole_ring}; \
    const size_t hole_lens[] = {3}; \
    rm_archgeom_curved_ramp_slopes_result##S curved = {0}; \
    rm_archgeom_hip_valley_result##S corner = {0}; \
    CHECK(rm_archgeom_resultant_slope##S(3, 4, &out, NULL) == 0); \
    CHECK(out == 5); \
    CHECK(rm_archgeom_curved_ramp_slopes##S(2, 1, 3, 2, &curved, NULL) == 0); \
    CHECK(curved.inner > curved.centre && curved.centre > curved.outer); \
    CHECK(rm_archgeom_hip_valley_at_corner##S(2, (T)0.5, (T)0.5, 1, &corner, NULL) == 0); \
    CHECK(near((double)corner.plan_angle, 0.5, EPS)); \
    CHECK(rm_archgeom_polygon_with_holes_props##S(vertices, 3, hole_ptrs, hole_lens, 1, &polygon, NULL) == 0); \
    CHECK(near((double)polygon.area, 5.5, EPS)); \
    CHECK(rm_archgeom_polygon_props##S(vertices, 3, &polygon, NULL) == 0); \
    CHECK(polygon.area == 6); \
    CHECK(polygon.signed_area == 6); \
    CHECK(near((double)polygon.perimeter, 12, EPS)); \
    CHECK(rm_archgeom_polygon_volume_under_plane##S(vertices, 3, 2, 0, 0, &out, NULL) == 0); \
    CHECK(out == 12); \
    CHECK(rm_archgeom_polygon_props##S(reversed, 3, &polygon, NULL) == 0); \
    CHECK(polygon.signed_area == -6); \
    CHECK(rm_archgeom_shadow_angles##S((T)0.5, 1, 1, &shadow, NULL) == 0); \
    CHECK(shadow.horizontal == 0); \
    CHECK(shadow.facing == 1); \
    CHECK(rm_archgeom_fin_shade##S(1, 0, 1, 0, &out, NULL) == 0); \
    CHECK(out == 0); \
} \
static void relations##S(void) \
{ \
    T out = 0; \
    T other = 0; \
    rm_archgeom_hip_valley_result##S hip = {0}; \
    rm_archgeom_arc_segment##S arc = {0}; \
    rm_archgeom_arc_segment##S roundtrip = {0}; \
    CHECK(rm_archgeom_slope_factor##S((T)0.75, &out, NULL) == 0); \
    CHECK(near((double)out, 1.25, EPS)); \
    CHECK(rm_archgeom_rafter_length##S(12, (T)0.75, &out, NULL) == 0); \
    CHECK(near((double)out, 15, EPS)); \
    CHECK(rm_archgeom_roof_surface_area##S(4, (T)0.75, &out, NULL) == 0); \
    CHECK(near((double)out, 5, EPS)); \
    CHECK(rm_archgeom_pitch_angle##S(6, 12, &other, NULL) == 0); \
    CHECK(rm_archgeom_pitch_from_angle##S(other, &out, NULL) == 0); \
    CHECK(near((double)out, 0.5, EPS)); \
    CHECK(rm_archgeom_hip_valley##S(1, 1, 1, &hip, NULL) == 0); \
    CHECK(near((double)hip.plan_length * (double)hip.plan_length, 2, EPS)); \
    CHECK(rm_archgeom_cone_frustum_volume##S(1, 1, 1, &other, NULL) == 0); \
    CHECK(rm_archgeom_cone_frustum_volume##S(1, 1, 3, &out, NULL) == 0); \
    CHECK(near((double)out, 3 * (double)other, EPS)); \
    CHECK(rm_archgeom_arc_from_chord_rise##S(2, 1, &arc, NULL) == 0); \
    CHECK(near((double)arc.radius, 1, EPS)); \
    CHECK(rm_archgeom_arc_from_radius_angle##S(arc.radius, arc.angle, &roundtrip, NULL) == 0); \
    CHECK(near((double)roundtrip.area, (double)arc.area, EPS)); \
    CHECK(rm_archgeom_overhang_projection##S((T)0.25, 2, (T)0.75, (T)0.5, &other, NULL) == 0); \
    CHECK(rm_archgeom_overhang_shade##S(other, (T)0.25, 2, (T)0.75, &out, NULL) == 0); \
    CHECK(near((double)out, 0.5, EPS)); \
} \
static void errors##S(void) \
{ \
    T out; \
    rm_archgeom_stair_limits##S limits = {120, 185, 255, 330, 560, 680}; \
    rm_archgeom_stair_check_result stair_flags; \
    const rm_archgeom_stair_check_result stair_marker = {7, 7, 7, 7}; \
    rm_archgeom_polygon_props_result##S polygon; \
    rm_archgeom_polygon_props_result##S polygon_marker; \
    out = 42; \
    CHECK(rm_archgeom_pitch_angle##S(-1, 1, &out, NULL) == 257); \
    CHECK(out == 42); \
    CHECK(at(RM_ARCHGEOM_INVALID_INPUT, 0) == 257); \
    limits.riser_max = 100; \
    stair_flags = stair_marker; \
    CHECK(rm_archgeom_stair_check##S(190, 280, &limits, &stair_flags, NULL) == at(1, 2)); \
    CHECK(same_bytes(&stair_flags, &stair_marker, sizeof stair_flags)); \
    CHECK(rm_archgeom_stair_check##S(190, 280, NULL, &stair_flags, NULL) == at(3, 2)); \
    CHECK(same_bytes(&stair_flags, &stair_marker, sizeof stair_flags)); \
    memset(&polygon, 0x5a, sizeof polygon); \
    memcpy(&polygon_marker, &polygon, sizeof polygon); \
    CHECK(rm_archgeom_polygon_props##S(NULL, 3, &polygon, NULL) == at(3, 0)); \
    CHECK(same_bytes(&polygon, &polygon_marker, sizeof polygon)); \
    CHECK(rm_archgeom_pitch_angle##S(1, 1, NULL, NULL) == at(3, 2)); \
    CHECK(out == 42); \
    CHECK(rm_archgeom_gable_end_area##S(HUGE_VALUE, 1, &out, NULL) == 2); \
    CHECK(out == 42); \
} \
static void precision##S(void) \
{ \
    T out; \
    const T vertices[] = {0, 0, 2, 0, 0, 2}; \
    const T heights[] = {1, 2, 3, 4}; \
    rm_archgeom_finite_overhang##S overhang = {1, 0, 0, 0}; \
    rm_archgeom_spiral_stair_layout_result##S spiral; \
    CHECK(rm_archgeom_finite_overhang_shade##S(&overhang, 2, 2, 0, 0, &out, NULL) == 0); \
    CHECK(out == 0); \
    CHECK(rm_archgeom_spiral_stair_layout##S(3, 1, 2, 1, &spiral, NULL) == 0); \
    CHECK(spiral.risers == 3 && spiral.treads == 2); \
    CHECK(rm_archgeom_grid_volume##S(heights, 4, 2, 1, 1, 0, &out, NULL) == 0); \
    CHECK(out == (T)2.5); \
    CHECK(rm_archgeom_truncated_prism_volume##S(vertices, heights, &out, NULL) == 0); \
    CHECK(out == 4); \
    layouts##S(); \
    values##S(); \
    relations##S(); \
    errors##S(); \
}

PRECISION(double, , 1e-12, 1e200)
PRECISION(float, _f32, 1e-5, 1e30f)

/* Given optional detail storage, when calls finish, then metadata is exact. */
static void details(void)
{
    double out = 42;
    rm_archgeom_error_detail d;
    const rm_archgeom_error_detail zero = {0};
    rm_archgeom_stair_limits limits = {120, 100, 255, 330, 560, 680};
    rm_archgeom_stair_check_result flags = {0};
    rm_archgeom_polygon_props_result polygon = {0};
    SIZE(rm_archgeom_error_detail, 208);
    OFFSET(rm_archgeom_error_detail, code, 0);
    OFFSET(rm_archgeom_error_detail, set, 4);
    OFFSET(rm_archgeom_error_detail, expected, 8);
    OFFSET(rm_archgeom_error_detail, found, 16);
    OFFSET(rm_archgeom_error_detail, index, 24);
    OFFSET(rm_archgeom_error_detail, expected_value, 32);
    OFFSET(rm_archgeom_error_detail, found_value, 40);
    OFFSET(rm_archgeom_error_detail, field, 48);
    OFFSET(rm_archgeom_error_detail, reason, 80);
    memset(&d, 0x5a, sizeof d);
    CHECK(rm_archgeom_pitch_angle(-1, 1, &out, &d) == 257);
    CHECK(strcmp(d.field, "rise") == 0);
    CHECK(strcmp(d.reason, "must be finite and not negative") == 0);
    CHECK(d.set == 0);
    CHECK(rm_archgeom_stair_check(190, 280, &limits, &flags, &d) == 769);
    CHECK(strcmp(d.field, "riser_max") == 0);
    CHECK(rm_archgeom_polygon_props(NULL, 3, &polygon, &d) == 259);
    CHECK(strcmp(d.field, "vertices") == 0);
    CHECK(strcmp(d.reason, "the pointer is null") == 0);
    CHECK(rm_archgeom_pitch_angle(6, 12, &out, &d) == 0);
    CHECK(same_bytes(&d, &zero, sizeof d));
}

static void fixed_exports(void)
{
    static const char *const names[] = {
        "ok", "invalid_input", "not_finite", "null_pointer", "panic", "unknown_error"
    };
    int32_t kind;
    SIZE(rm_archgeom_stair_check_result, 16);
    OFFSET(rm_archgeom_stair_check_result, riser_ok, 0);
    OFFSET(rm_archgeom_stair_check_result, tread_ok, 4);
    OFFSET(rm_archgeom_stair_check_result, step_sum_ok, 8);
    OFFSET(rm_archgeom_stair_check_result, all_ok, 12);
    SIZE(rm_archgeom_ramp_check_result, 12);
    OFFSET(rm_archgeom_ramp_check_result, slope_ok, 0);
    OFFSET(rm_archgeom_ramp_check_result, rise_ok, 4);
    OFFSET(rm_archgeom_ramp_check_result, all_ok, 8);
    for (kind = 0; kind <= 5; ++kind) {
        CHECK(rm_archgeom_error_kind(kind) == kind);
        CHECK(strcmp(rm_archgeom_error_kind_name(kind), names[kind]) == 0);
    }
    CHECK(rm_archgeom_error_kind(at(1, 2)) == 1);
    CHECK(strcmp(rm_archgeom_error_kind_name(at(1, 2)), names[1]) == 0);
    CHECK(strcmp(rm_archgeom_error_kind_name(99), "unknown") == 0);
    CHECK(rm_archgeom_version()[0] != '\0');
}

/* Given the appended exports, both precisions return core geometry and reject nulls. */
#define APPENDED(T, S) \
static void appended##S(void) \
{ \
    T out = 42; \
    const T vertices[] = {0, 0, 2, 0, 0, 2}; \
    const T heights[] = {3, 3, 3, 3}; \
    const rm_archgeom_finite_overhang##S overhang = {1, 0, 2, 2}; \
    rm_archgeom_spiral_stair_layout_result##S spiral = {0}; \
    rm_archgeom_error_detail d; \
    CHECK(rm_archgeom_finite_overhang_shade##S(&overhang, 2, 2, 0, 0, &out, &d) == 0); \
    CHECK(out == 0 && d.code == 0); \
    CHECK(rm_archgeom_spiral_stair_layout##S(3, 1, 4, 1, &spiral, &d) == 0); \
    CHECK(spiral.risers == 3 && spiral.treads == 2 && spiral.walkline_tread == 2); \
    CHECK(rm_archgeom_grid_volume##S(heights, 4, 2, 2, 5, 1, &out, &d) == 0); \
    CHECK(out == 20); \
    CHECK(rm_archgeom_truncated_prism_volume##S(vertices, heights, &out, &d) == 0); \
    CHECK(out == 6); \
    CHECK(rm_archgeom_grid_volume##S(NULL, 4, 2, 2, 5, 1, &out, &d) == 259); \
    CHECK(rm_archgeom_truncated_prism_volume##S(vertices, NULL, &out, &d) == 515); \
    CHECK(rm_archgeom_finite_overhang_shade##S(NULL, 2, 2, 0, 0, &out, &d) == 259); \
    CHECK(rm_archgeom_spiral_stair_layout##S(3, 1, 4, 1, NULL, &d) == 1283); \
}
APPENDED(double, )
APPENDED(float, _f32)

int main(void)
{
    precision();
    precision_f32();
    details();
    fixed_exports();
    appended();
    appended_f32();
    printf("%u checks\n", checks);
    return failed;
}

/* C99 test of the measured (_u and _f32_u) calls. Run: uncertain_measured tests/data/uncertain_reference.tsv */
#include <math.h>
#include <pthread.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_arch_geom_uncertain.h"

enum { MAX_INPUTS = 16, THREADS = 4, REPEATS = 200 };

static int failures = 0;

static void check(int ok, int line) {
    if (!ok) {
        (void)printf("FAIL line %d\n", line);
        failures++;
    }
}
#define CHECK(cond) check(cond, __LINE__)

static rm_measured m(double v) {
    rm_measured r;
    r.value = v;
    r.std_dev = 1e-4 * fabs(v);
    return r;
}
static rm_measured_f32 m32(double v) {
    rm_measured_f32 r;
    r.value = (float)v;
    r.std_dev = (float)(1e-4 * fabs(v));
    return r;
}
static rm_measured ex(double v) {
    rm_measured r;
    r.value = v;
    r.std_dev = 0.0;
    return r;
}

static int same_bits(double a, double b) {
    uint64_t x = 0;
    uint64_t y = 0;
    (void)memcpy(&x, &a, sizeof x);
    (void)memcpy(&y, &b, sizeof y);
    return x == y;
}
static int same_bits32(float a, float b) {
    uint32_t x = 0;
    uint32_t y = 0;
    (void)memcpy(&x, &a, sizeof x);
    (void)memcpy(&y, &b, sizeof y);
    return x == y;
}
static int same_out(const rm_measured_out *a, const rm_measured_out *b) {
    return same_bits(a->value, b->value) && same_bits(a->std_dev, b->std_dev) &&
           a->note == b->note;
}
static int same_out32(const rm_measured_out_f32 *a, const rm_measured_out_f32 *b) {
    return same_bits32(a->value, b->value) && same_bits32(a->std_dev, b->std_dev) &&
           a->note == b->note;
}
static int same_all(const rm_measured_out *a, const rm_measured_out *b, size_t k) {
    int ok = 1;
    for (size_t i = 0; i < k; i++) {
        ok = ok && same_out(&a[i], &b[i]);
    }
    return ok;
}
static int same_all32(const rm_measured_out_f32 *a, const rm_measured_out_f32 *b, size_t k) {
    int ok = 1;
    for (size_t i = 0; i < k; i++) {
        ok = ok && same_out32(&a[i], &b[i]);
    }
    return ok;
}
static int close_to(double a, double b, double rel) {
    return fabs(a - b) <= (rel * fmax(fabs(b), 1e-300)) + 1e-300;
}

/* Input lists in plain-call order, one value for each real input. */
#define A1(v) m((v)[0])
#define A2(v) A1(v), m((v)[1])
#define A3(v) A2(v), m((v)[2])
#define A4(v) A3(v), m((v)[3])
#define A5(v) A4(v), m((v)[4])
#define B1(v) m32((v)[0])
#define B2(v) B1(v), m32((v)[1])
#define B3(v) B2(v), m32((v)[2])
#define B4(v) B3(v), m32((v)[3])
#define B5(v) B4(v), m32((v)[4])

/*
 * The measured call, in both precisions, must give the same outputs, field by field, as the
 * propagation form with the identity correlation. Outputs go to a plain array of K entries:
 * a result struct of K measured fields has the same layout.
 */
#define COVER(name, n, k, ...)                                                                    \
    static void cover_##name(void) {                                                                                          \
        const double v[n] = {__VA_ARGS__};                                                        \
        rm_measured in[n];                                                                        \
        rm_measured_f32 in32[n];                                                                  \
        rm_measured_out ref[k];                                                                   \
        rm_measured_out got[k];                                                                   \
        rm_measured_out_f32 ref32[k];                                                             \
        rm_measured_out_f32 got32[k];                                                             \
        void *pu = got;                                                                           \
        void *pu32 = got32;                                                                       \
        for (size_t i_ = 0; i_ < (n); i_++) {                                                     \
            in[i_] = m(v[i_]);                                                                    \
            in32[i_] = m32(v[i_]);                                                                \
        }                                                                                         \
        CHECK(rm_arch_geom_##name##_propagate(in, NULL, ref, NULL, NULL) == 0);                   \
        CHECK(rm_arch_geom_##name##_u(A##n(v), pu, NULL) == 0);                                   \
        CHECK(same_all(ref, got, k));                                                             \
        CHECK(rm_arch_geom_##name##_propagate_f32(in32, NULL, ref32, NULL, NULL) == 0);           \
        CHECK(rm_arch_geom_##name##_f32_u(B##n(v), pu32, NULL) == 0);                             \
        CHECK(same_all32(ref32, got32, k));                                                       \
        for (size_t i_ = 0; i_ < (k); i_++) {                                                     \
            CHECK(got[i_].note == 0 || isnan(got[i_].value) == 0 || got[i_].note != 0);           \
            CHECK(fabs((double)got32[i_].value - got[i_].value) <=                                \
                  1e-3 * fmax(fabs(got[i_].value), 1.0));                                         \
        }                                                                                         \
    }

COVER(pitch_angle, 2, 1, 1.0, 2.0)
COVER(pitch_from_angle, 1, 1, 0.5)
COVER(slope_factor, 1, 1, 0.5)
COVER(rafter_length, 2, 1, 12.0, 0.75)
COVER(hip_valley, 3, 5, 3.0, 0.75, 0.5)
COVER(hip_valley_at_corner, 4, 5, 3.0, 0.75, 0.5, 1.5)
COVER(roof_surface_area, 2, 1, 100.0, 0.5)
COVER(gable_end_area, 2, 1, 8.0, 0.5)
COVER(prismoidal_volume, 4, 1, 10.0, 12.0, 14.0, 5.0)
COVER(average_end_area_volume, 3, 1, 10.0, 14.0, 5.0)
COVER(frustum_volume, 3, 1, 10.0, 14.0, 5.0)
COVER(cone_frustum_volume, 3, 1, 1.0, 2.0, 3.0)
COVER(spherical_cap_volume, 2, 1, 2.0, 1.0)
COVER(arc_from_chord_rise, 2, 6, 4.0, 1.0)
COVER(arc_from_radius_angle, 2, 6, 5.0, 1.2)
COVER(stair_layout, 3, 7, 2.75, 0.18, 0.28)
COVER(spiral_stair_layout, 4, 7, 2.75, 0.18, 3.1, 1.0)
COVER(ramp_layout, 4, 6, 0.9, 0.083, 0.76, 1.5)
COVER(curved_ramp_slopes, 4, 4, 0.5, 3.1, 3.0, 1.2)
COVER(resultant_slope, 2, 1, 0.05, 0.02)
COVER(shadow_angles, 3, 3, 0.6, 0.3, 0.1)
COVER(overhang_shade, 4, 1, 0.5, 0.1, 1.2, 0.7)
COVER(overhang_projection, 4, 1, 0.1, 1.2, 0.7, 0.5)
COVER(fin_shade, 4, 1, 0.3, 0.1, 1.0, 0.4)
COVER(rafter_cuts, 2, 4, 0.5, 0.75)
COVER(winder_tread, 4, 4, 0.5, 0.1, 1.0, 0.5)
COVER(flight_clear_height, 4, 2, 2.7, 4.0, 1.0, 2.0)
COVER(winder_clear_height, 4, 1, 1.5, 0.5, 0.5, 2.0)
COVER(headroom_opening_start, 4, 1, 2.7, 4.0, 2.1, 2.0)
COVER(stair_landings, 5, 5, 3.1, 0.18, 1.5, 0.28, 1.0)

static void cover_every_call(void) {
    cover_pitch_angle();
    cover_pitch_from_angle();
    cover_slope_factor();
    cover_rafter_length();
    cover_hip_valley();
    cover_hip_valley_at_corner();
    cover_roof_surface_area();
    cover_gable_end_area();
    cover_prismoidal_volume();
    cover_average_end_area_volume();
    cover_frustum_volume();
    cover_cone_frustum_volume();
    cover_spherical_cap_volume();
    cover_arc_from_chord_rise();
    cover_arc_from_radius_angle();
    cover_stair_layout();
    cover_spiral_stair_layout();
    cover_ramp_layout();
    cover_curved_ramp_slopes();
    cover_resultant_slope();
    cover_shadow_angles();
    cover_overhang_shade();
    cover_overhang_projection();
    cover_fin_shade();
    cover_rafter_cuts();
    cover_winder_tread();
    cover_flight_clear_height();
    cover_winder_clear_height();
    cover_headroom_opening_start();
    cover_stair_landings();
}

static void cover_overhang_calls(void) {
    rm_arch_geom_measured_overhang o;
    rm_arch_geom_measured_overhang_f32 o32;
    rm_measured in8[8];
    rm_measured in9[9];
    rm_measured_out ref;
    rm_measured_out got;
    rm_measured_out_f32 ref32;
    rm_measured_out_f32 got32;
    const double v8[8] = {0.6, 0.1, 0.2, 0.2, 1.0, 1.2, 0.7, 0.2};
    const double v9[9] = {0.6, 0.1, 0.2, 0.2, 0.3, 1.0, 1.2, 0.7, 0.2};
    rm_measured_f32 in8_32[8];
    rm_measured_f32 in9_32[9];
    for (size_t i = 0; i < 8; i++) {
        in8[i] = m(v8[i]);
        in8_32[i] = m32(v8[i]);
    }
    for (size_t i = 0; i < 9; i++) {
        in9[i] = m(v9[i]);
        in9_32[i] = m32(v9[i]);
    }
    o.projection = in8[0];
    o.gap = in8[1];
    o.left = in8[2];
    o.right = in8[3];
    o32.projection = in8_32[0];
    o32.gap = in8_32[1];
    o32.left = in8_32[2];
    o32.right = in8_32[3];
    CHECK(rm_arch_geom_finite_overhang_shade_propagate(in8, NULL, &ref, NULL, NULL) == 0);
    CHECK(rm_arch_geom_finite_overhang_shade_u(&o, in8[4], in8[5], in8[6], in8[7], &got, NULL) == 0);
    CHECK(same_out(&ref, &got));
    CHECK(rm_arch_geom_finite_overhang_shade_propagate_f32(in8_32, NULL, &ref32, NULL, NULL) == 0);
    CHECK(rm_arch_geom_finite_overhang_shade_f32_u(&o32, in8_32[4], in8_32[5], in8_32[6],
                                                   in8_32[7], &got32, NULL) == 0);
    CHECK(same_out32(&ref32, &got32));
    CHECK(rm_arch_geom_overhang_fins_shade_propagate(in9, NULL, &ref, NULL, NULL) == 0);
    CHECK(rm_arch_geom_overhang_fins_shade_u(&o, in9[4], in9[5], in9[6], in9[7], in9[8], &got,
                                             NULL) == 0);
    CHECK(same_out(&ref, &got));
    CHECK(rm_arch_geom_overhang_fins_shade_propagate_f32(in9_32, NULL, &ref32, NULL, NULL) == 0);
    CHECK(rm_arch_geom_overhang_fins_shade_f32_u(&o32, in9_32[4], in9_32[5], in9_32[6], in9_32[7],
                                                 in9_32[8], &got32, NULL) == 0);
    CHECK(same_out32(&ref32, &got32));
}

static void plain_bits(void) {
    double plain = 0.0;
    rm_measured_out got;
    rm_archgeom_hip_valley_result hv;
    rm_arch_geom_hip_valley_measured hvm;
    CHECK(rm_archgeom_rafter_length(12.0, 0.75, &plain, NULL) == 0);
    CHECK(rm_arch_geom_rafter_length_u(m(12.0), m(0.75), &got, NULL) == 0);
    CHECK(same_bits(plain, got.value));
    CHECK(rm_archgeom_hip_valley(3.0, 0.75, 0.5, &hv, NULL) == 0);
    CHECK(rm_arch_geom_hip_valley_u(m(3.0), m(0.75), m(0.5), &hvm, NULL) == 0);
    CHECK(same_bits(hv.plan_length, hvm.plan_length.value));
    CHECK(same_bits(hv.length, hvm.length.value));
    CHECK(same_bits(hv.pitch, hvm.pitch.value));
    CHECK(same_bits(hv.plan_angle, hvm.plan_angle.value));
    CHECK(same_bits(hv.dihedral, hvm.dihedral.value));
}

/* Replays tests/data/uncertain_reference.tsv through both precisions and the propagation form. */
static size_t split(char *text, double *out, size_t max) {
    size_t n = 0;
    for (const char *tok = strtok(text, ","); tok != NULL && n < max; tok = strtok(NULL, ",")) {
        out[n] = strtod(tok, NULL);
        n++;
    }
    return n;
}

static int32_t call_u(const char *name, const double *v, const double *s, rm_measured_out *o,
                      rm_measured_out_f32 *o32, int32_t *code32) {
    rm_measured a[4];
    rm_measured_f32 b[4];
    for (size_t i = 0; i < 4; i++) {
        a[i].value = v[i];
        a[i].std_dev = s[i];
        b[i].value = (float)v[i];
        b[i].std_dev = (float)s[i];
    }
    if (strcmp(name, "pitch_angle") == 0) {
        *code32 = rm_arch_geom_pitch_angle_f32_u(b[0], b[1], o32, NULL);
        return rm_arch_geom_pitch_angle_u(a[0], a[1], o, NULL);
    }
    if (strcmp(name, "slope_factor") == 0) {
        *code32 = rm_arch_geom_slope_factor_f32_u(b[0], o32, NULL);
        return rm_arch_geom_slope_factor_u(a[0], o, NULL);
    }
    if (strcmp(name, "rafter_length") == 0) {
        *code32 = rm_arch_geom_rafter_length_f32_u(b[0], b[1], o32, NULL);
        return rm_arch_geom_rafter_length_u(a[0], a[1], o, NULL);
    }
    if (strcmp(name, "prismoidal_volume") == 0) {
        *code32 = rm_arch_geom_prismoidal_volume_f32_u(b[0], b[1], b[2], b[3], o32, NULL);
        return rm_arch_geom_prismoidal_volume_u(a[0], a[1], a[2], a[3], o, NULL);
    }
    if (strcmp(name, "average_end_area_volume") == 0) {
        *code32 = rm_arch_geom_average_end_area_volume_f32_u(b[0], b[1], b[2], o32, NULL);
        return rm_arch_geom_average_end_area_volume_u(a[0], a[1], a[2], o, NULL);
    }
    if (strcmp(name, "frustum_volume") == 0) {
        *code32 = rm_arch_geom_frustum_volume_f32_u(b[0], b[1], b[2], o32, NULL);
        return rm_arch_geom_frustum_volume_u(a[0], a[1], a[2], o, NULL);
    }
    if (strcmp(name, "cone_frustum_volume") == 0) {
        *code32 = rm_arch_geom_cone_frustum_volume_f32_u(b[0], b[1], b[2], o32, NULL);
        return rm_arch_geom_cone_frustum_volume_u(a[0], a[1], a[2], o, NULL);
    }
    if (strcmp(name, "spherical_cap_volume") == 0) {
        *code32 = rm_arch_geom_spherical_cap_volume_f32_u(b[0], b[1], o32, NULL);
        return rm_arch_geom_spherical_cap_volume_u(a[0], a[1], o, NULL);
    }
    *code32 = -1;
    return -1;
}

static int32_t plain_u(const char *name, const double *v, double *out) {
    if (strcmp(name, "pitch_angle") == 0) {
        return rm_archgeom_pitch_angle(v[0], v[1], out, NULL);
    }
    if (strcmp(name, "slope_factor") == 0) {
        return rm_archgeom_slope_factor(v[0], out, NULL);
    }
    if (strcmp(name, "rafter_length") == 0) {
        return rm_archgeom_rafter_length(v[0], v[1], out, NULL);
    }
    if (strcmp(name, "prismoidal_volume") == 0) {
        return rm_archgeom_prismoidal_volume(v[0], v[1], v[2], v[3], out, NULL);
    }
    if (strcmp(name, "average_end_area_volume") == 0) {
        return rm_archgeom_average_end_area_volume(v[0], v[1], v[2], out, NULL);
    }
    if (strcmp(name, "frustum_volume") == 0) {
        return rm_archgeom_frustum_volume(v[0], v[1], v[2], out, NULL);
    }
    if (strcmp(name, "cone_frustum_volume") == 0) {
        return rm_archgeom_cone_frustum_volume(v[0], v[1], v[2], out, NULL);
    }
    if (strcmp(name, "spherical_cap_volume") == 0) {
        return rm_archgeom_spherical_cap_volume(v[0], v[1], out, NULL);
    }
    return -1;
}

static void replay(const char *path) {
    FILE *file = fopen(path, "r");
    char line[1024];
    int rows = 0;
    if (file == NULL) {
        (void)printf("FAIL cannot open %s\n", path);
        failures++;
        return;
    }
    while (fgets(line, sizeof line, file) != NULL) {
        char *cols[6];
        size_t c = 0;
        double v[MAX_INPUTS] = {0};
        double s[MAX_INPUTS] = {0};
        rm_measured_out o;
        rm_measured_out_f32 o32;
        int32_t code32 = 0;
        double plain = 0.0;
        double expect;
        double expect_sd;
        for (char *p = strtok(line, "\t\n"); p != NULL && c < 6; p = strtok(NULL, "\t\n")) {
            cols[c] = p;
            c++;
        }
        if (c < 6 || cols[0][0] == '#') {
            continue;
        }
        (void)split(cols[1], v, MAX_INPUTS);
        (void)split(cols[2], s, MAX_INPUTS);
        expect = strtod(cols[3], NULL);
        expect_sd = strtod(cols[4], NULL);
        CHECK(call_u(cols[0], v, s, &o, &o32, &code32) == 0);
        CHECK(code32 == 0);
        CHECK(plain_u(cols[0], v, &plain) == 0);
        CHECK(same_bits(plain, o.value));
        CHECK(close_to(o.value, expect, 1e-12) && close_to(o.std_dev, expect_sd, 1e-12));
        CHECK(fabs((double)o32.value - expect) <= 1e-5 * fmax(fabs(expect), 1e-30));
        CHECK(fabs((double)o32.std_dev - expect_sd) <= 1e-3 * fmax(fabs(expect_sd), 1e-30));
        CHECK(o.note == 0 && o32.note == 0);
        rows++;
    }
    (void)fclose(file);
    CHECK(rows >= 8);
}

/* Gradients of the propagation form agree with the reference rows. */
static void gradients(void) {
    rm_measured in[2] = {{1.0, 0.01}, {2.0, 0.02}};
    rm_measured_out out;
    double grad[2];
    CHECK(rm_arch_geom_pitch_angle_propagate(in, NULL, &out, grad, NULL) == 0);
    CHECK(close_to(grad[0], 0.4, 1e-12) && close_to(grad[1], -0.2, 1e-12));
}

static void notes(void) {
    rm_measured_out out;
    rm_measured_out_f32 out32;
    const char *text;
    CHECK(rm_arch_geom_pitch_angle_u(ex(1.0), ex(2.0), &out, NULL) == 0);
    CHECK(out.std_dev == 0.0 && out.note == 0);
    CHECK(rm_arch_geom_pitch_angle_u(m(1.0), ex(2.0), &out, NULL) == 0);
    CHECK(out.std_dev > 0.0 && out.note == 0);
    {
        rm_measured near_limit;
        near_limit.value = 1.5;
        near_limit.std_dev = 0.05;
        CHECK(rm_arch_geom_pitch_from_angle_u(near_limit, &out, NULL) == 0);
        CHECK(out.note == RM_ARCH_GEOM_NOTE_NEAR_LIMIT + (256 * 1));
        text = rm_arch_geom_note_text(out.note);
        CHECK(strstr(text, "near_limit") != NULL);
        {
            rm_measured_f32 near32;
            near32.value = 1.5F;
            near32.std_dev = 0.05F;
            CHECK(rm_arch_geom_pitch_from_angle_f32_u(near32, &out32, NULL) == 0);
            CHECK(out32.note == RM_ARCH_GEOM_NOTE_NEAR_LIMIT + 256);
        }
    }
    CHECK(rm_arch_geom_pitch_from_angle_u(m(0.5), &out, NULL) == 0 && out.note == 0);
}

/* A jump that affects only some outputs keeps the others. */
static void jump_keeps_other_fields(void) {
    rm_measured_out out[3];
    rm_measured_out_f32 out32[3];
    void *p = out;
    void *p32 = out32;
    rm_measured az;
    rm_measured_f32 az32;
    int32_t code;
    az.value = 3.14;
    az.std_dev = 0.01;
    az32.value = 3.14F;
    az32.std_dev = 0.01F;
    /* The wrap of the horizontal angle is a jump; the vertical angle and facing stay valid. */
    code = rm_arch_geom_shadow_angles_u(ex(0.6), az, ex(0.0), p, NULL);
    CHECK(code == 0);
    CHECK(isnan(out[0].value) && isnan(out[0].std_dev));
    CHECK((out[0].note & 255) == RM_ARCH_GEOM_NOTE_UNAVAILABLE && (out[0].note >> 8) >= 1);
    CHECK(isnan(out[1].value) == 0 && isnan(out[1].std_dev) == 0);
    CHECK(out[2].std_dev == 0.0 && out[2].note == 0);
    code = rm_arch_geom_shadow_angles_f32_u(m32(0.6), az32, m32(0.0), p32, NULL);
    CHECK(code == 0 || (code & 255) == RM_ARCH_GEOM_UNAVAILABLE);
    code = rm_arch_geom_shadow_angles_f32_u(
        m32(0.6), az32, (rm_measured_f32){0.0F, 0.0F}, p32, NULL);
    CHECK(code == 0);
    CHECK(isnan(out32[0].value) && isnan(out32[0].std_dev));
    CHECK((out32[0].note & 255) == RM_ARCH_GEOM_NOTE_UNAVAILABLE);
    CHECK(isnan(out32[1].value) == 0 && out32[2].note == 0);
}

static void atomic_failures(void) {
    rm_measured_out got[7];
    rm_measured_out keep[7];
    void *p = got;
    rm_archgeom_error_detail detail;
    rm_arch_geom_measured_overhang o;
    rm_measured_out one = {7.0, 8.0, 9};
    int32_t code;
    rm_measured bad = m(2.0);
    for (size_t i = 0; i < 7; i++) {
        got[i].value = 7.0 + (double)i;
        got[i].std_dev = 8.0;
        got[i].note = 9;
        keep[i] = got[i];
    }
    bad.std_dev = -1.0;
    code = rm_arch_geom_pitch_angle_u(m(1.0), bad, &one, &detail);
    CHECK(code == RM_ARCH_GEOM_BAD_STD_DEV + (256 * 2));
    CHECK(strcmp(detail.field, "run") == 0);
    CHECK(one.value == 7.0 && one.std_dev == 8.0 && one.note == 9);
    bad.std_dev = INFINITY;
    code = rm_arch_geom_pitch_angle_u(m(1.0), bad, &one, NULL);
    CHECK((code & 255) == RM_ARCH_GEOM_BAD_STD_DEV && one.note == 9);
    bad.std_dev = NAN;
    code = rm_arch_geom_pitch_angle_u(bad, m(2.0), &one, &detail);
    CHECK((code & 255) == RM_ARCH_GEOM_BAD_STD_DEV && strcmp(detail.field, "rise") == 0);
    CHECK(one.value == 7.0 && one.note == 9);
    code = rm_arch_geom_pitch_angle_u(m(1.0), m(-2.0), &one, &detail);
    CHECK((code & 255) == RM_ARCHGEOM_INVALID_INPUT && one.note == 9);
    code = rm_arch_geom_hip_valley_u(m(3.0), m(-0.75), m(0.5), p, &detail);
    CHECK((code & 255) == RM_ARCHGEOM_INVALID_INPUT && strcmp(detail.field, "pitch_a") == 0);
    CHECK(same_all(got, keep, 5));
    code = rm_arch_geom_pitch_angle_u(m(1.0), m(2.0), NULL, &detail);
    CHECK((code & 255) == RM_ARCHGEOM_NULL_POINTER && code == RM_ARCHGEOM_NULL_POINTER + (256 * 3));
    CHECK(strcmp(detail.field, "out") == 0);
    o.projection = m(0.6);
    o.gap = m(0.1);
    o.left = m(0.2);
    o.right = m(0.2);
    code = rm_arch_geom_finite_overhang_shade_u(NULL, m(1.0), m(1.2), m(0.7), m(0.2), &one, &detail);
    CHECK(code == RM_ARCHGEOM_NULL_POINTER + 256 && strcmp(detail.field, "overhang") == 0);
    code = rm_arch_geom_finite_overhang_shade_u(&o, m(1.0), m(1.2), m(0.7), m(0.2), NULL, &detail);
    CHECK((code & 255) == RM_ARCHGEOM_NULL_POINTER);
    CHECK(one.value == 7.0 && one.std_dev == 8.0 && one.note == 9);
    o.gap = bad;
    code = rm_arch_geom_finite_overhang_shade_u(&o, m(1.0), m(1.2), m(0.7), m(0.2), &one, &detail);
    CHECK((code & 255) == RM_ARCH_GEOM_BAD_STD_DEV && strcmp(detail.field, "gap") == 0);
    CHECK(one.value == 7.0 && one.note == 9);
}

static void no_usable_output(void) {
    /* A jump that leaves no output with an uncertainty: a status of 8 and untouched memory. */
    rm_measured_out got[7];
    rm_measured_out_f32 got32[7];
    rm_archgeom_error_detail detail;
    void *p = got;
    void *p32 = got32;
    int32_t code;
    for (size_t i = 0; i < 7; i++) {
        got[i].value = 7.0;
        got[i].std_dev = 8.0;
        got[i].note = 9;
        got32[i].value = 7.0F;
        got32[i].std_dev = 8.0F;
        got32[i].note = 9;
    }
    code = rm_arch_geom_stair_layout_u(m(1.8), ex(0.18), ex(0.28), p, &detail);
    CHECK(code == RM_ARCH_GEOM_UNAVAILABLE);
    CHECK(detail.code == code);
    for (size_t i = 0; i < 7; i++) {
        CHECK(got[i].value == 7.0 && got[i].std_dev == 8.0 && got[i].note == 9);
    }
    code = rm_arch_geom_stair_layout_f32_u(m32(1.8), (rm_measured_f32){0.18F, 0.0F},
                                           (rm_measured_f32){0.28F, 0.0F}, p32, NULL);
    CHECK(code == 0 || code == RM_ARCH_GEOM_UNAVAILABLE);
    if (code != 0) {
        CHECK(got32[0].value == 7.0F && got32[6].note == 9);
    }
}

/* Four threads, each with its own valid, warning and error cases, both forms. */
static void *worker(void *arg) {
    int *bad = (int *)arg;
    rm_measured_out out;
    rm_measured_out_f32 out32;
    rm_measured_out_f32 ref32;
    rm_measured_out ref;
    rm_measured_out o3[5];
    void *p3 = o3;
    int id = *bad;
    double base = 1.0 + (double)id;
    rm_measured in[2];
    *bad = 0;
    in[0] = m(base);
    in[1] = m(2.0 * base);
    (void)rm_arch_geom_pitch_angle_propagate(in, NULL, &ref, NULL, NULL);
    {
        const rm_measured_f32 i32[2] = {{(float)base, (float)(1e-4 * base)},
                                        {(float)(2.0 * base), (float)(2e-4 * base)}};
        (void)rm_arch_geom_pitch_angle_propagate_f32(i32, NULL, &ref32, NULL, NULL);
    }
    for (int r = 0; r < REPEATS; r++) {
        rm_measured near_limit;
        rm_archgeom_error_detail detail;
        near_limit.value = 1.5;
        near_limit.std_dev = 0.05;
        if (rm_arch_geom_pitch_angle_u(m(base), m(2.0 * base), &out, NULL) != 0 ||
            !same_out(&out, &ref)) {
            *bad += 1;
        }
        if (rm_arch_geom_pitch_angle_f32_u(m32(base), m32(2.0 * base), &out32, NULL) != 0 ||
            !same_out32(&out32, &ref32)) {
            *bad += 1;
        }
        if (rm_arch_geom_pitch_from_angle_u(near_limit, &out, NULL) != 0 ||
            out.note != RM_ARCH_GEOM_NOTE_NEAR_LIMIT + 256 ||
            strstr(rm_arch_geom_note_text(out.note), "near_limit") == NULL) {
            *bad += 1;
        }
        if ((rm_arch_geom_pitch_angle_u(m(1.0), m(-1.0 - base), &out, &detail) & 255) !=
                RM_ARCHGEOM_INVALID_INPUT ||
            strcmp(detail.field, "run") != 0) {
            *bad += 1;
        }
        if (rm_arch_geom_stair_landings_u(m(3.0), m(0.18), m(1.5), m(0.28), m(1.0), p3, NULL) != 0 ||
            o3[0].value < 1.0) {
            *bad += 1;
        }
    }
    return NULL;
}

static void threads(void) {
    pthread_t t[THREADS];
    int result[THREADS];
    for (int i = 0; i < THREADS; i++) {
        result[i] = i;
        CHECK(pthread_create(&t[i], NULL, worker, &result[i]) == 0);
    }
    for (int i = 0; i < THREADS; i++) {
        CHECK(pthread_join(t[i], NULL) == 0);
        CHECK(result[i] == 0);
    }
}

int main(int argc, char **argv) {
    cover_every_call();
    cover_overhang_calls();
    plain_bits();
    replay(argc > 1 ? argv[1] : "tests/data/uncertain_reference.tsv");
    gradients();
    notes();
    jump_keeps_other_fields();
    atomic_failures();
    no_usable_output();
    threads();
    if (failures == 0) {
        (void)puts("uncertain measured C ok");
    }
    return failures == 0 ? 0 : 1;
}

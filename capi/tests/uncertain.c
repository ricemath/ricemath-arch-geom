/* C99 test of the optional uncertainty ABI. Run: uncertain tests/data/uncertain_reference.tsv */
#include <math.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "other_measured.h"
#include "ricemath_arch_geom_uncertain.h"

static int failures = 0;
#define CHECK(cond) do { if (!(cond)) { printf("FAIL line %d: %s\n", __LINE__, #cond); failures++; } } while (0)

typedef int32_t (*propagate_fn)(const rm_measured *, const double *, rm_measured_out *, double *,
                                rm_archgeom_error_detail *);
typedef int32_t (*propagate_fn_f32)(const rm_measured_f32 *, const float *, rm_measured_out_f32 *,
                                    float *, rm_archgeom_error_detail *);

static int close_to(double a, double b, double rel) {
    return fabs(a - b) <= rel * fmax(fabs(b), 1e-300) + 1e-300;
}

static size_t split(char *text, double *out, size_t max) {
    size_t n = 0;
    for (char *tok = strtok(text, ","); tok != NULL && n < max; tok = strtok(NULL, ",")) {
        out[n++] = strtod(tok, NULL);
    }
    return n;
}

/* One table row of the reference: the plain call and the propagate call of the same function. */
static int32_t plain_call(const char *name, const double *v, double *out) {
    if (strcmp(name, "pitch_angle") == 0) return rm_archgeom_pitch_angle(v[0], v[1], out, NULL);
    if (strcmp(name, "slope_factor") == 0) return rm_archgeom_slope_factor(v[0], out, NULL);
    if (strcmp(name, "rafter_length") == 0) return rm_archgeom_rafter_length(v[0], v[1], out, NULL);
    if (strcmp(name, "prismoidal_volume") == 0)
        return rm_archgeom_prismoidal_volume(v[0], v[1], v[2], v[3], out, NULL);
    if (strcmp(name, "average_end_area_volume") == 0)
        return rm_archgeom_average_end_area_volume(v[0], v[1], v[2], out, NULL);
    if (strcmp(name, "frustum_volume") == 0) return rm_archgeom_frustum_volume(v[0], v[1], v[2], out, NULL);
    if (strcmp(name, "cone_frustum_volume") == 0)
        return rm_archgeom_cone_frustum_volume(v[0], v[1], v[2], out, NULL);
    if (strcmp(name, "spherical_cap_volume") == 0)
        return rm_archgeom_spherical_cap_volume(v[0], v[1], out, NULL);
    return -1;
}
static propagate_fn propagate_of(const char *name) {
    if (strcmp(name, "pitch_angle") == 0) return rm_arch_geom_pitch_angle_propagate;
    if (strcmp(name, "slope_factor") == 0) return rm_arch_geom_slope_factor_propagate;
    if (strcmp(name, "rafter_length") == 0) return rm_arch_geom_rafter_length_propagate;
    if (strcmp(name, "prismoidal_volume") == 0) return rm_arch_geom_prismoidal_volume_propagate;
    if (strcmp(name, "average_end_area_volume") == 0) return rm_arch_geom_average_end_area_volume_propagate;
    if (strcmp(name, "frustum_volume") == 0) return rm_arch_geom_frustum_volume_propagate;
    if (strcmp(name, "cone_frustum_volume") == 0) return rm_arch_geom_cone_frustum_volume_propagate;
    if (strcmp(name, "spherical_cap_volume") == 0) return rm_arch_geom_spherical_cap_volume_propagate;
    return NULL;
}

static void replay(const char *path) {
    FILE *file = fopen(path, "r");
    char line[1024];
    int rows = 0;
    if (file == NULL) { printf("FAIL cannot open %s\n", path); failures++; return; }
    while (fgets(line, sizeof line, file) != NULL) {
        char *cols[6] = {0};
        size_t c = 0;
        double v[16], s[16], g[16], nominal, sigma;
        rm_measured in[16];
        rm_measured_out out;
        double grad[16], plain;
        size_t n, i;
        for (char *p = strtok(line, "\t\n"); p != NULL && c < 6; p = strtok(NULL, "\t\n")) cols[c++] = p;
        if (c < 6 || cols[0][0] == '#') continue;
        n = split(cols[1], v, 16);
        CHECK(split(cols[2], s, 16) == n);
        nominal = strtod(cols[3], NULL);
        sigma = strtod(cols[4], NULL);
        CHECK(split(cols[5], g, 16) == n);
        for (i = 0; i < n; i++) { in[i].value = v[i]; in[i].std_dev = s[i]; }
        CHECK(propagate_of(cols[0]) != NULL);
        CHECK(propagate_of(cols[0])(in, NULL, &out, grad, NULL) == 0);
        CHECK(plain_call(cols[0], v, &plain) == 0);
        CHECK(memcmp(&plain, &out.value, sizeof plain) == 0); /* nominal bits equal the plain call */
        CHECK(close_to(out.value, nominal, 1e-12));
        CHECK(close_to(out.std_dev, sigma, 1e-12));
        for (i = 0; i < n; i++) CHECK(fabs(grad[i] - g[i]) <= 1e-12 * fmax(fabs(g[i]), 1.0));
        CHECK(out.note == 0);
        rows++;
    }
    fclose(file);
    CHECK(rows >= 8);
}

static void layout(void) {
    CHECK(sizeof(rm_measured) == 16 && offsetof(rm_measured, std_dev) == 8);
    CHECK(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, note) == 16);
    CHECK(sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, std_dev) == 4);
    CHECK(sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, note) == 8);
    CHECK(sizeof(rm_other_probe) == sizeof(rm_measured));
}

static void linked(void) {
    rm_measured in[2] = {{1.0, 0.01}, {2.0, 0.02}};
    rm_measured_out a, b, c;
    double grad[2], eye[4] = {1, 0, 0, 1}, rho[4] = {1, 0.5, 0.5, 1}, exact_grad[2];
    rm_measured exact[2] = {{1.0, 0.0}, {2.0, 0.0}};
    double var;
    CHECK(rm_arch_geom_pitch_angle_propagate(in, NULL, &a, grad, NULL) == 0);
    CHECK(rm_arch_geom_pitch_angle_propagate(in, eye, &b, NULL, NULL) == 0); /* no gradient storage */
    CHECK(memcmp(&a, &b, sizeof a) == 0);
    CHECK(rm_arch_geom_pitch_angle_propagate(in, rho, &c, NULL, NULL) == 0);
    var = grad[0] * grad[0] * 1e-4 + grad[1] * grad[1] * 4e-4 + 2 * 0.5 * grad[0] * grad[1] * 0.01 * 0.02;
    CHECK(close_to(c.std_dev * c.std_dev, var, 1e-12));
    CHECK(rm_arch_geom_pitch_angle_propagate(exact, NULL, &a, exact_grad, NULL) == 0);
    CHECK(a.std_dev == 0.0 && exact_grad[0] != 0.0 && exact_grad[1] != 0.0); /* exact inputs keep gradients */
}

static void errors(void) {
    rm_measured in[2] = {{1.0, 0.01}, {2.0, 0.02}};
    rm_measured_out out = {7.0, 8.0, 9}, keep = {7.0, 8.0, 9};
    double bad[4] = {1, 0.5, 0.4, 1};
    rm_archgeom_error_detail detail;
    int32_t code;
    in[1].std_dev = -1.0;
    code = rm_arch_geom_pitch_angle_propagate(in, NULL, &out, NULL, &detail);
    CHECK(code == RM_ARCH_GEOM_BAD_STD_DEV + 256 * 2 && memcmp(&out, &keep, sizeof out) == 0);
    CHECK(strcmp(detail.field, "run") == 0);
    in[1].std_dev = NAN;
    CHECK((rm_arch_geom_pitch_angle_propagate(in, NULL, &out, NULL, NULL) & 255) == RM_ARCH_GEOM_BAD_STD_DEV);
    in[1].std_dev = 0.02;
    in[1].value = -2.0;
    code = rm_arch_geom_pitch_angle_propagate(in, NULL, &out, NULL, NULL);
    CHECK((code & 255) == RM_ARCHGEOM_INVALID_INPUT && memcmp(&out, &keep, sizeof out) == 0);
    in[1].value = 2.0;
    code = rm_arch_geom_pitch_angle_propagate(in, bad, &out, NULL, NULL);
    CHECK((code & 255) == RM_ARCH_GEOM_BAD_CORRELATION && memcmp(&out, &keep, sizeof out) == 0);
    CHECK((rm_arch_geom_pitch_angle_propagate(NULL, NULL, &out, NULL, NULL) & 255) == RM_ARCHGEOM_NULL_POINTER);
    CHECK((rm_arch_geom_pitch_angle_propagate(in, NULL, NULL, NULL, NULL) & 255) == RM_ARCHGEOM_NULL_POINTER);
    CHECK(strlen(rm_arch_geom_note_text(1 + 256)) > 0 && strlen(rm_arch_geom_note_text(2)) > 0);
    CHECK(strlen(rm_arch_geom_note_text(0)) > 0);
}

static void limits(void) {
    rm_measured in[1] = {{1.5, 0.05}};
    rm_measured_out out;
    CHECK(rm_arch_geom_pitch_from_angle_propagate(in, NULL, &out, NULL, NULL) == 0);
    CHECK(out.note == RM_ARCH_GEOM_NOTE_NEAR_LIMIT + 256);
    in[0].value = 0.5;
    CHECK(rm_arch_geom_pitch_from_angle_propagate(in, NULL, &out, NULL, NULL) == 0 && out.note == 0);
}

static void seam(void) {
    rm_measured in[3] = {{1.8, 0.05}, {0.18, 0.0}, {0.28, 0.0}};
    rm_measured_out out[7];
    int32_t code = rm_arch_geom_stair_layout_propagate(in, NULL, out, NULL, NULL);
    CHECK(code == 0 || (code & 255) == RM_ARCH_GEOM_UNAVAILABLE);
    if (code == 0) {
        CHECK(out[0].std_dev == 0.0 && out[0].note == 0); /* a count is exact */
        CHECK(isnan(out[1].value) ? (out[1].note & 255) == RM_ARCH_GEOM_NOTE_UNAVAILABLE : 1);
    }
}

static void single(void) {
    rm_measured_f32 in[2] = {{1.0f, 0.01f}, {2.0f, 0.02f}};
    rm_measured_out_f32 out;
    float grad[2];
    CHECK(rm_arch_geom_pitch_angle_propagate_f32(in, NULL, &out, grad, NULL) == 0);
    CHECK(fabsf(out.value - 0.4636476f) < 1e-6f && out.std_dev > 0.0f && out.note == 0);
}

int main(int argc, char **argv) {
    layout();
    replay(argc > 1 ? argv[1] : "tests/data/uncertain_reference.tsv");
    linked();
    errors();
    limits();
    seam();
    single();
    if (failures == 0) puts("uncertain C ok");
    return failures == 0 ? 0 : 1;
}

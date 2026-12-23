/* C99 test of the optional uncertainty ABI. Run: uncertain tests/data/uncertain_reference.tsv */
#include <math.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "other_measured.h"
#include "ricemath_arch_geom_uncertain.h"

enum { MAX_INPUTS = 16 };

static int failures = 0;

static void check(int ok, int line) {
    if (!ok) {
        (void)printf("FAIL line %d\n", line);
        failures++;
    }
}
#define CHECK(cond) check((cond) ? 1 : 0, __LINE__)

typedef int32_t (*propagate_fn)(const rm_measured *, const double *, rm_measured_out *, double *,
                                rm_archgeom_error_detail *);

typedef struct {
    const char *name;
    propagate_fn propagate;
} entry;

static const entry TABLE[] = {
    {"pitch_angle", rm_arch_geom_pitch_angle_propagate},
    {"slope_factor", rm_arch_geom_slope_factor_propagate},
    {"rafter_length", rm_arch_geom_rafter_length_propagate},
    {"prismoidal_volume", rm_arch_geom_prismoidal_volume_propagate},
    {"average_end_area_volume", rm_arch_geom_average_end_area_volume_propagate},
    {"frustum_volume", rm_arch_geom_frustum_volume_propagate},
    {"cone_frustum_volume", rm_arch_geom_cone_frustum_volume_propagate},
    {"spherical_cap_volume", rm_arch_geom_spherical_cap_volume_propagate},
};

static propagate_fn propagate_of(const char *name) {
    for (size_t i = 0; i < sizeof TABLE / sizeof TABLE[0]; i++) {
        if (strcmp(name, TABLE[i].name) == 0) {
            return TABLE[i].propagate;
        }
    }
    return NULL;
}

static int32_t plain_call(const char *name, const double *v, double *out) {
    int32_t code = -1;
    if (strcmp(name, "pitch_angle") == 0) {
        code = rm_archgeom_pitch_angle(v[0], v[1], out, NULL);
    } else if (strcmp(name, "slope_factor") == 0) {
        code = rm_archgeom_slope_factor(v[0], out, NULL);
    } else if (strcmp(name, "rafter_length") == 0) {
        code = rm_archgeom_rafter_length(v[0], v[1], out, NULL);
    } else if (strcmp(name, "prismoidal_volume") == 0) {
        code = rm_archgeom_prismoidal_volume(v[0], v[1], v[2], v[3], out, NULL);
    } else if (strcmp(name, "average_end_area_volume") == 0) {
        code = rm_archgeom_average_end_area_volume(v[0], v[1], v[2], out, NULL);
    } else if (strcmp(name, "frustum_volume") == 0) {
        code = rm_archgeom_frustum_volume(v[0], v[1], v[2], out, NULL);
    } else if (strcmp(name, "cone_frustum_volume") == 0) {
        code = rm_archgeom_cone_frustum_volume(v[0], v[1], v[2], out, NULL);
    } else if (strcmp(name, "spherical_cap_volume") == 0) {
        code = rm_archgeom_spherical_cap_volume(v[0], v[1], out, NULL);
    }
    return code;
}

static int close_to(double a, double b, double rel) {
    return fabs(a - b) <= (rel * fmax(fabs(b), 1e-300)) + 1e-300;
}

static int same_bits(double a, double b) {
    uint64_t x = 0;
    uint64_t y = 0;
    (void)memcpy(&x, &a, sizeof x);
    (void)memcpy(&y, &b, sizeof y);
    return x == y;
}

static int same_out(const rm_measured_out *a, const rm_measured_out *b) {
    return same_bits(a->value, b->value) && same_bits(a->std_dev, b->std_dev) &&
           a->note == b->note;
}

static size_t split(char *text, double *out, size_t max) {
    size_t n = 0;
    for (const char *tok = strtok(text, ","); tok != NULL && n < max; tok = strtok(NULL, ",")) {
        out[n] = strtod(tok, NULL);
        n++;
    }
    return n;
}

typedef struct {
    char *cols[6];
    double v[MAX_INPUTS];
    double s[MAX_INPUTS];
    double g[MAX_INPUTS];
    size_t n;
} row;

static int parse_row(char *line, row *r) {
    size_t c = 0;
    for (char *p = strtok(line, "\t\n"); p != NULL && c < 6; p = strtok(NULL, "\t\n")) {
        r->cols[c] = p;
        c++;
    }
    if (c < 6 || r->cols[0][0] == '#') {
        return 0;
    }
    r->n = split(r->cols[1], r->v, MAX_INPUTS);
    CHECK(split(r->cols[2], r->s, MAX_INPUTS) == r->n);
    CHECK(split(r->cols[5], r->g, MAX_INPUTS) == r->n);
    return 1;
}

static void check_row(const row *r) {
    rm_measured in[MAX_INPUTS];
    rm_measured_out out;
    double grad[MAX_INPUTS];
    double plain = 0.0;
    propagate_fn fn = propagate_of(r->cols[0]);
    for (size_t i = 0; i < r->n; i++) {
        in[i].value = r->v[i];
        in[i].std_dev = r->s[i];
    }
    CHECK(fn != NULL);
    if (fn == NULL) {
        return;
    }
    CHECK(fn(in, NULL, &out, grad, NULL) == 0);
    CHECK(plain_call(r->cols[0], r->v, &plain) == 0);
    CHECK(same_bits(plain, out.value));
    CHECK(close_to(out.value, strtod(r->cols[3], NULL), 1e-12));
    CHECK(close_to(out.std_dev, strtod(r->cols[4], NULL), 1e-12));
    for (size_t i = 0; i < r->n; i++) {
        CHECK(fabs(grad[i] - r->g[i]) <= 1e-12 * fmax(fabs(r->g[i]), 1.0));
    }
    CHECK(out.note == 0);
}

static void replay(const char *path) {
    FILE *file = fopen(path, "r");
    char line[1024];
    int rows = 0;
    row r;
    if (file == NULL) {
        (void)printf("FAIL cannot open %s\n", path);
        failures++;
        return;
    }
    while (fgets(line, sizeof line, file) != NULL) {
        if (parse_row(line, &r) != 0) {
            check_row(&r);
            rows++;
        }
    }
    (void)fclose(file);
    CHECK(rows >= 8);
}

static void layout(void) {
    CHECK(sizeof(rm_measured) == 16 && offsetof(rm_measured, std_dev) == 8);
    CHECK(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, note) == 16);
    CHECK(sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, std_dev) == 4);
    CHECK(sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, note) == 8);
    CHECK(sizeof(rm_other_probe) == sizeof(rm_measured));
}

static void linked_identity(void) {
    rm_measured in[2] = {{1.0, 0.01}, {2.0, 0.02}};
    rm_measured_out a;
    rm_measured_out b;
    double grad[2];
    const double eye[4] = {1, 0, 0, 1};
    CHECK(rm_arch_geom_pitch_angle_propagate(in, NULL, &a, grad, NULL) == 0);
    CHECK(rm_arch_geom_pitch_angle_propagate(in, eye, &b, NULL, NULL) == 0);
    CHECK(same_out(&a, &b));
}

static void linked_covariance(void) {
    rm_measured in[2] = {{1.0, 0.01}, {2.0, 0.02}};
    rm_measured_out c;
    double grad[2];
    const double rho[4] = {1, 0.5, 0.5, 1};
    double var;
    CHECK(rm_arch_geom_pitch_angle_propagate(in, rho, &c, grad, NULL) == 0);
    var = (grad[0] * grad[0] * 1e-4) + (grad[1] * grad[1] * 4e-4) +
          (2 * 0.5 * grad[0] * grad[1] * 0.01 * 0.02);
    CHECK(close_to(c.std_dev * c.std_dev, var, 1e-12));
}

static void all_exact(void) {
    rm_measured exact[2] = {{1.0, 0.0}, {2.0, 0.0}};
    rm_measured_out a;
    double grad[2];
    CHECK(rm_arch_geom_pitch_angle_propagate(exact, NULL, &a, grad, NULL) == 0);
    CHECK(a.std_dev == 0.0 && grad[0] != 0.0 && grad[1] != 0.0);
}

static void bad_std_dev(void) {
    rm_measured in[2] = {{1.0, 0.01}, {2.0, -1.0}};
    rm_measured_out out = {7.0, 8.0, 9};
    rm_measured_out keep = {7.0, 8.0, 9};
    rm_archgeom_error_detail detail;
    int32_t code = rm_arch_geom_pitch_angle_propagate(in, NULL, &out, NULL, &detail);
    CHECK(code == RM_ARCH_GEOM_BAD_STD_DEV + (256 * 2));
    CHECK(same_out(&out, &keep));
    CHECK(strcmp(detail.field, "run") == 0);
    in[1].std_dev = NAN;
    code = rm_arch_geom_pitch_angle_propagate(in, NULL, &out, NULL, NULL);
    CHECK((code & 255) == RM_ARCH_GEOM_BAD_STD_DEV);
}

static void bad_nominal_and_correlation(void) {
    rm_measured in[2] = {{1.0, 0.01}, {-2.0, 0.02}};
    rm_measured_out out = {7.0, 8.0, 9};
    rm_measured_out keep = {7.0, 8.0, 9};
    const double bad[4] = {1, 0.5, 0.4, 1};
    int32_t code = rm_arch_geom_pitch_angle_propagate(in, NULL, &out, NULL, NULL);
    CHECK((code & 255) == RM_ARCHGEOM_INVALID_INPUT && same_out(&out, &keep));
    in[1].value = 2.0;
    code = rm_arch_geom_pitch_angle_propagate(in, bad, &out, NULL, NULL);
    CHECK((code & 255) == RM_ARCH_GEOM_BAD_CORRELATION && same_out(&out, &keep));
}

static void null_pointers(void) {
    rm_measured in[2] = {{1.0, 0.01}, {2.0, 0.02}};
    rm_measured_out out;
    int32_t code = rm_arch_geom_pitch_angle_propagate(NULL, NULL, &out, NULL, NULL);
    CHECK((code & 255) == RM_ARCHGEOM_NULL_POINTER);
    code = rm_arch_geom_pitch_angle_propagate(in, NULL, NULL, NULL, NULL);
    CHECK((code & 255) == RM_ARCHGEOM_NULL_POINTER);
    CHECK(strlen(rm_arch_geom_note_text(1 + 256)) > 0);
    CHECK(strlen(rm_arch_geom_note_text(2)) > 0);
    CHECK(strlen(rm_arch_geom_note_text(0)) > 0);
}

static void limits(void) {
    rm_measured in[1] = {{1.5, 0.05}};
    rm_measured_out out;
    CHECK(rm_arch_geom_pitch_from_angle_propagate(in, NULL, &out, NULL, NULL) == 0);
    CHECK(out.note == RM_ARCH_GEOM_NOTE_NEAR_LIMIT + 256);
    in[0].value = 0.5;
    CHECK(rm_arch_geom_pitch_from_angle_propagate(in, NULL, &out, NULL, NULL) == 0);
    CHECK(out.note == 0);
}

static void seam(void) {
    rm_measured in[3] = {{1.8, 0.05}, {0.18, 0.0}, {0.28, 0.0}};
    rm_measured_out out[7];
    int32_t code = rm_arch_geom_stair_layout_propagate(in, NULL, out, NULL, NULL);
    CHECK(code == 0 || (code & 255) == RM_ARCH_GEOM_UNAVAILABLE);
    if (code == 0) {
        CHECK(out[0].std_dev == 0.0 && out[0].note == 0);
        CHECK(isnan(out[1].value) == 0 || (out[1].note & 255) == RM_ARCH_GEOM_NOTE_UNAVAILABLE);
    }
}

static void single_precision(void) {
    rm_measured_f32 in[2] = {{1.0F, 0.01F}, {2.0F, 0.02F}};
    rm_measured_out_f32 out;
    float grad[2];
    CHECK(rm_arch_geom_pitch_angle_propagate_f32(in, NULL, &out, grad, NULL) == 0);
    CHECK(fabsf(out.value - 0.4636476F) < 1e-6F);
    CHECK(out.std_dev > 0.0F && out.note == 0);
}

int main(int argc, char **argv) {
    layout();
    replay(argc > 1 ? argv[1] : "tests/data/uncertain_reference.tsv");
    linked_identity();
    linked_covariance();
    all_exact();
    bad_std_dev();
    bad_nominal_and_correlation();
    null_pointers();
    limits();
    seam();
    single_precision();
    if (failures == 0) {
        (void)puts("uncertain C ok");
    }
    return failures == 0 ? 0 : 1;
}

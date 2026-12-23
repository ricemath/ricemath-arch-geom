/* Given native R/END records, compare every f64 UDF result and require coverage. */
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdio.h>
#include <stdint.h>
#include <string.h>
#include "xll_abi.h"
#include "ricemath_archgeom.h"
#define UDF(name, id, shape, help)
#include "udf_list.h"
#undef UDF
#include <stdlib.h>
#include <errno.h>
static const char *const functions[] = {
    "pitch_angle", "pitch_from_angle", "slope_factor", "rafter_length", "hip_valley", "roof_surface_area", "gable_end_area", "prismoidal_volume",
    "average_end_area_volume", "frustum_volume", "cone_frustum_volume", "spherical_cap_volume", "arc_from_chord_rise", "arc_from_radius_angle", "stair_layout", "stair_check",
    "ramp_layout", "ramp_check", "polygon_props", "polygon_volume_under_plane", "shadow_angles", "overhang_shade", "overhang_projection", "fin_shade",
    "polygon_with_holes_props", "curved_ramp_slopes", "resultant_slope", "hip_valley_at_corner", "finite_overhang_shade", "spiral_stair_layout", "grid_volume", "truncated_prism_volume", "winder_tread", "flight_clear_height", "winder_clear_height", "headroom_opening_start", "stair_landings", "rafter_cuts", "hip_roof_framing", "overhang_fins_shade", "window_grid_shade"
};
unsigned xll_coverage(HMODULE module);
unsigned xll_replay(HMODULE module, const char *path);
typedef struct { const double *a; XLOPER12 first; XLOPER12 second; } Inputs;
static XLOPER12 operand(const double *values, size_t count) {
    XLOPER12 value = {.xltype = xltypeMulti};
    value.val.array.rows = 1; value.val.array.columns = (int32_t)count;
    value.val.array.lparray = calloc(count + 1, sizeof(XLOPER12));
    if (value.val.array.lparray == NULL) { value.xltype = xltypeErr; return value; }
    for (size_t i = 0; i < count; ++i) { value.val.array.lparray[i].xltype = xltypeNum; value.val.array.lparray[i].val.num = values[i]; }
    return value;
}
static Inputs inputs(size_t id, const double *a, size_t count) {
    Inputs in = {.a = a}; size_t start = count; size_t length = 0; size_t second = count;
    switch (id) {
        case 18: start = 0; length = count; break;
        case 19: start = 3; length = count - 3; break;
        case 15: start = 2; length = 6; break;
        case 24: start = 1; length = (size_t)a[0] * 2; second = start + length; break;
        case 28: start = 0; length = 4; break;
        case 30: start = 4; length = count - 4; break;
        case 39: start = 0; length = 4; break;
        case 40: start = 0; length = 4; second = 5; break;
        case 31: start = 0; length = 6; second = 6; break;
        default: break;
    }
    in.first = operand(a + start, length); in.second = operand(a + second, id == 40 ? 6 : count - second); return in;
}
static XLOPER12 *invoke_ONE(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_ONE); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(a[0]); }
static XLOPER12 *invoke_TWO(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_TWO); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(a[0], a[1]); }
static XLOPER12 *invoke_THREE(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_THREE); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(a[0], a[1], a[2]); }
static XLOPER12 *invoke_FOUR(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_FOUR); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(a[0], a[1], a[2], a[3]); }
static XLOPER12 *invoke_POLYGON(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_POLYGON); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); return fn(&in->first); }
static XLOPER12 *invoke_PLANE(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_PLANE); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(&in->first, a[0], a[1], a[2]); }
static XLOPER12 *invoke_HOLES(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_HOLES); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); return fn(&in->first, &in->second); }
static XLOPER12 *invoke_LIMITS(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_LIMITS); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(a[0], a[1], &in->first); }
static XLOPER12 *invoke_OVERHANG(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_OVERHANG); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(&in->first, a[4], a[5], a[6], a[7]); }
static XLOPER12 *invoke_GRID(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_GRID); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(&in->first, a[0], a[1], a[2], a[3]); }
static XLOPER12 *invoke_PRISM(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_PRISM); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); return fn(&in->first, &in->second); }
static XLOPER12 *invoke_ARC(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_ARC); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(a[0], a[1]); }
static XLOPER12 *invoke_HIP(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_HIP); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(a[0], a[1], a[2]); }
static XLOPER12 *invoke_CORNER(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_CORNER); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(a[0], a[1], a[2], a[3]); }
static XLOPER12 *invoke_STAIR(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_STAIR); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(a[0], a[1], a[2]); }
static XLOPER12 *invoke_RAMP(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_RAMP); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(a[0], a[1], a[2], a[3]); }
static XLOPER12 *invoke_CHECK(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_CHECK); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(a[0], a[1], a[2], a[3]); }
static XLOPER12 *invoke_CURVED(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_CURVED); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(a[0], a[1], a[2], a[3]); }
static XLOPER12 *invoke_SPIRAL(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_SPIRAL); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(a[0], a[1], a[2], a[3]); }
static XLOPER12 *invoke_SHADOW(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_SHADOW); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(a[0], a[1], a[2]); }
static XLOPER12 *invoke_WINDER(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_WINDER); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(a[0], a[1], a[2], a[3]); }
static XLOPER12 *invoke_CLEAR(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_CLEAR); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(a[0], a[1], a[2], a[3]); }
static XLOPER12 *invoke_CUTS(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_CUTS); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(a[0], a[1]); }
static XLOPER12 *invoke_FRAMING(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_FRAMING); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(a[0], a[1], a[2], a[3]); }
static XLOPER12 *invoke_LANDINGS(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_LANDINGS); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(a[0], a[1], a[2], a[3], a[4]); }
static XLOPER12 *invoke_FINS(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_FINS); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(&in->first,a[4],a[5],a[6],a[7],a[8]); }
static XLOPER12 *invoke_WINDOWS(FARPROC address, const Inputs *in) { typedef XLOPER12 *(*Function)(PARAMS_WINDOWS); Function fn = NULL; memcpy((void *)&fn, (const void *)&address, sizeof fn); const double *a = in->a; return fn(&in->first,a[4],&in->second,a[11],a[12]); }
typedef struct { const char *name; XLOPER12 *(*invoke)(FARPROC, const Inputs *); unsigned good; } ReplayRow;
#define UDF(name, id, shape, help) {#name, invoke_##shape, 0},
static ReplayRow replay_rows[] = {
#include "udf_list.h"
};
#undef UDF
unsigned xll_coverage(HMODULE module) {
    FILE *header = fopen("capi/include/ricemath_archgeom.h", "r");
    if (header == NULL) { return 1; }
    unsigned missing = 0; char line[2048]; const char prefix[] = "int32_t rm_archgeom_";
    while (fgets(line, sizeof line, header) != NULL) {
        if (strncmp(line, prefix, sizeof prefix - 1) != 0) { continue; }
        char *name = line + sizeof prefix - 1; char *end = strchr(name, '('); if (end == NULL) { continue; } *end = '\0';
        if (strstr(name, "_f32") != NULL || strcmp(name, "error_kind") == 0) { continue; }
        char proc[2052]; (void)snprintf(proc, sizeof proc, "xll_%s", name); unsigned found = 0;
        for (size_t j = 0; j < sizeof replay_rows / sizeof replay_rows[0]; ++j) { found += (unsigned)(strcmp(replay_rows[j].name, name) == 0); }
        if (found != 1 || GetProcAddress(module, proc) == NULL) { ++missing; (void)printf("missing UDF: rm_archgeom_%s\n", name); }
    }
    (void)fclose(header); return missing;
}
static int decode(const char *text, double *values, size_t *count) {
    *count = 0; if (strcmp(text, "-") == 0) { return 1; }
    const char *cursor = text;
    while (*cursor != '\0') {
        char *end = NULL; errno = 0; uint64_t bits = strtoull(cursor, &end, 16);
        if (errno != 0 || end - cursor != 16 || (*end != ',' && *end != '\0') || *count == 8192) { return 0; }
        memcpy(values + (*count)++, &bits, sizeof bits);
        if (*end == '\0') { return 1; } cursor = end + 1;
    }
    return 0;
}
static int same(const XLOPER12 *value, const double *expected, size_t count, int32_t code) {
    if (value == NULL) { return 0; }
    if (code != 0) { int32_t kind = rm_archgeom_error_kind(code); return value->xltype == xltypeErr && value->val.err == (kind == 1 || kind == 2 ? xlerrNum : xlerrValue); }
    const XLOPER12 *cells = value;
    if (count != 1) {
        if (value->xltype != xltypeMulti || value->val.array.rows != 1 || value->val.array.columns != (int32_t)count) { return 0; }
        cells = value->val.array.lparray;
    }
    if (count == 0 || cells == NULL) { return 0; }
    for (size_t i = 0; i < count; ++i) {
        uint64_t actual = 0; uint64_t wanted = 0;
        memcpy(&actual, &cells[i].val.num, sizeof actual); memcpy(&wanted, expected + i, sizeof wanted);
        if (cells[i].xltype != xltypeNum || actual != wanted) { return 0; }
    }
    return 1;
}
static int valid_args(size_t id, const double *a, size_t count) {
    switch (id) {
        case 32: case 33: case 34: case 35: case 38: return count == 4;
        case 36: return count == 5;
        case 37: return count == 2;
        case 39: return count == 9;
        case 40: return count == 13;
        case 15: return count == 8;
        case 19: return count >= 3;
        case 24: return count > 0 && a[0] >= 0 && a[0] <= ((double)count - 1) / 2;
        case 28: return count == 8;
        case 30: return count >= 4;
        case 31: return count == 9;
        default: return 1;
    }
}
static ReplayRow *find_row(size_t id) {
    for (size_t i = 0; i < sizeof replay_rows / sizeof replay_rows[0]; ++i) { if (strcmp(replay_rows[i].name, functions[id]) == 0) { return &replay_rows[i]; } }
    return NULL;
}
static int record(HMODULE module, char **fields) {
    char *end = NULL; unsigned long id = strtoul(fields[2], &end, 10);
    if (*end != '\0' || id >= sizeof functions / sizeof functions[0]) { return -1; }
    ReplayRow *row = find_row(id);
    if (row == NULL) { return 2; }
    double a[8192] = {0}; double expected[8192] = {0}; size_t count = 0; size_t outputs = 0;
    if (!decode(fields[4], a, &count) || !decode(fields[5], expected, &outputs)) { return -1; }
    errno = 0; long status = strtol(fields[6], &end, 10);
    if (*end != '\0' || errno != 0 || status < 0) { return -1; }
    if (!valid_args(id, a, count)) { return -1; }
    Inputs in = inputs(id, a, count); char proc[128]; (void)snprintf(proc, sizeof proc, "xll_%s", row->name);
    FARPROC address = GetProcAddress(module, proc); int ok = 0;
    if (address != NULL) { ok = same(row->invoke(address, &in), expected, outputs, (int32_t)status); }
    free(in.first.val.array.lparray); free(in.second.val.array.lparray);
    if (ok && status == 0) { ++row->good; } return ok;
}
static int split_record(char *line, char **fields) {
    unsigned columns = 1; fields[0] = line;
    for (char *cursor = line; *cursor != '\0'; ++cursor) { if (*cursor == '\t' && columns < 8) { *cursor = '\0'; fields[columns++] = cursor + 1; } }
    return columns == 8 && strcmp(fields[0], "R") == 0;
}
static void difference(unsigned *count, char **fields) {
    if ((*count)++ < 10) { (void)printf("difference: id %s case %s\n", fields[2], fields[3]); }
}
unsigned xll_replay(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)printf("missing results file: %s\n", path); return 1; }
    char line[262144]; unsigned total = 0; unsigned wide = 0; unsigned skipped = 0; unsigned differences = 0; unsigned long end_count = 0; int ended = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { char *end = NULL; errno = 0; end_count = strtoul(line + 4, &end, 10); ended = errno == 0 && (*end == '\n' || *end == '\0'); break; }
        char *fields[8] = {0}; ++total;
        if (!split_record(line, fields)) { ++differences; continue; }
        if (strcmp(fields[1], "f32") == 0) { continue; }
        int outcome = strcmp(fields[1], "f64") == 0 ? record(module, fields) : -1; ++wide;
        if (outcome == 2) { ++skipped; }
        else if (outcome != 1) { difference(&differences, fields); }
    }
    if (ferror(file) != 0 || !ended || total != end_count || wide == 0) { ++differences; }
    (void)fclose(file);
    for (size_t i = 0; i < sizeof replay_rows / sizeof replay_rows[0]; ++i) {
        if (replay_rows[i].good == 0) { ++differences; (void)printf("no valid replay: %s\n", replay_rows[i].name); }
    }
    (void)printf("XLL replay: %u f64 rows, %u unregistered, %u differences (%u total records)\n", wide, skipped, differences, total); return differences;
}

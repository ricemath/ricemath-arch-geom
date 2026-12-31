#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include "xll_abi.h"
#include "ricemath_archgeom.h"
#include "ricemath_arch_geom_uncertain.h"
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#define UDF(name, id, shape, help)
#include "udf_list.h"
#undef UDF
#define UDFU(name, id, types, help)
#include "udf_u_list.h"
#undef UDFU

static ExcelCallback callback;
static _Thread_local XLOPER12 result;
static XLOPER12 *finish(int32_t code, double value) {
    int32_t kind = rm_archgeom_error_kind(code);
    result = (XLOPER12){0};
    if (code == RM_ARCHGEOM_OK) { result.xltype = xltypeNum; result.val.num = value; }
    else {
        result.xltype = xltypeErr;
        result.val.err = kind == RM_ARCHGEOM_INVALID_INPUT || kind == RM_ARCHGEOM_NOT_FINITE ? xlerrNum : xlerrValue;
    }
    return &result;
}
/* Slice operands are coerced and copied before Excel releases its storage. */
typedef struct { double *data; size_t length; } Slice;
static int slice(const XLOPER12 *input, Slice *out) {
    XLOPER12 converted = {0}; XLOPER12 type = {.xltype = xltypeNum}; type.val.num = xltypeMulti;
    XLOPER12 original = {0}; if (input != NULL) { original = *input; }
    XLOPER12 *args[] = {&original, &type};
    if (input == NULL || callback == NULL || callback(xlCoerce, 2, args, &converted) != xlretSuccess) { return 0; }
    int ok = 0;
    if (converted.xltype == xltypeMulti && converted.val.array.rows >= 0 && converted.val.array.columns >= 0) {
        size_t rows = (size_t)converted.val.array.rows; size_t columns = (size_t)converted.val.array.columns;
        if (columns == 0 || rows <= (SIZE_MAX / sizeof(double) - 1) / columns) {
            out->length = rows * columns; out->data = malloc((out->length + 1) * sizeof(double));
            ok = out->data != NULL && (out->length == 0 || converted.val.array.lparray != NULL);
            for (size_t i = 0; ok != 0 && i < out->length; ++i) {
                if (converted.val.array.lparray[i].xltype != xltypeNum) { ok = 0; }
                else { out->data[i] = converted.val.array.lparray[i].val.num; }
            }
        }
    }
    XLOPER12 *release[] = {&converted}; (void)callback(xlFree, 1, release, NULL); return ok;
}
static XLOPER12 *vector(int32_t code, const double *values, size_t count) {
    static _Thread_local XLOPER12 cells[8192];
    if (count > 8192) { return finish(RM_ARCHGEOM_INVALID_INPUT, 0); }
    if (code != 0 || count == 1) { return finish(code, values[0]); }
    for (size_t i = 0; i < count; ++i) { cells[i] = (XLOPER12){.xltype = xltypeNum}; cells[i].val.num = values[i]; }
    result = (XLOPER12){.xltype = xltypeMulti}; result.val.array.lparray = cells;
    result.val.array.rows = 1; result.val.array.columns = (int32_t)count; return &result;
}
static int integer(double value, size_t *out) {
    if (!(value >= 0 && value <= 2147483647.0)) { return 0; }
    *out = (size_t)value; return (double)*out == value;
}
static int rings(Slice packed, const double **holes, size_t *lengths, size_t *count) {
    size_t offset = 0; *count = 0;
    while (offset < packed.length) {
        size_t length = 0;
        if (*count == 64 || !integer(packed.data[offset], &length) || length > (packed.length - offset - 1) / 2) { return 0; }
        ++offset; holes[*count] = packed.data + offset; lengths[(*count)++] = length; offset += 2 * length;
    }
    return 1;
}
/* Result shapes share invocation and conversion to Excel numbers or arrays. */
#define RESULT_CALL(shape, type, ...) \
    typedef int32_t (*Core_##shape)(PARAMS_##shape, type *, rm_archgeom_error_detail *); \
    static XLOPER12 *call_##shape(Core_##shape function, PARAMS_##shape) { \
        type r = {0}; int32_t code = function(FORWARD_##shape, &r, NULL); \
        double values[] = {__VA_ARGS__}; return vector(code, values, sizeof values / sizeof values[0]); }
RESULT_CALL(ONE, double, r)
RESULT_CALL(TWO, double, r)
RESULT_CALL(THREE, double, r)
RESULT_CALL(FOUR, double, r)
RESULT_CALL(ARC, rm_archgeom_arc_segment, r.radius, r.angle, r.chord, r.rise, r.arc_length, r.area)
RESULT_CALL(HIP, rm_archgeom_hip_valley_result, r.plan_length, r.length, r.pitch, r.plan_angle, r.dihedral)
RESULT_CALL(CORNER, rm_archgeom_hip_valley_result, r.plan_length, r.length, r.pitch, r.plan_angle, r.dihedral)
RESULT_CALL(STAIR, rm_archgeom_stair_layout_result, r.risers, r.riser, r.treads, r.total_run, r.angle, r.nosing_line, r.step_sum)
RESULT_CALL(RAMP, rm_archgeom_ramp_layout_result, r.runs, r.run_rise, r.run_length, r.slope_length, r.total_length, r.angle)
RESULT_CALL(CHECK, rm_archgeom_ramp_check_result, r.slope_ok, r.rise_ok, r.all_ok)
RESULT_CALL(CURVED, rm_archgeom_curved_ramp_slopes_result, r.inner, r.centre, r.outer, r.centre_length)
RESULT_CALL(SPIRAL, rm_archgeom_spiral_stair_layout_result, r.risers, r.riser, r.treads, r.tread_angle, r.walkline_tread, r.walkline_angle, r.rise_per_turn)
RESULT_CALL(SHADOW, rm_archgeom_shadow_angles_result, r.horizontal, r.vertical, r.facing)
RESULT_CALL(WINDER, rm_archgeom_winder_tread_result, r.narrow_width, r.walkline_width, r.wide_width, r.area)
RESULT_CALL(CLEAR, rm_archgeom_flight_clearance_result, r.vertical, r.normal)
RESULT_CALL(CUTS, rm_archgeom_rafter_cuts_result, r.backing_a, r.backing_b, r.side_cut_a, r.side_cut_b)
RESULT_CALL(LANDINGS, rm_archgeom_landing_layout_result, r.risers, r.flights, r.landings, r.risers_longest, r.risers_shortest, r.riser, r.landing_height, r.total_run)
#undef RESULT_CALL
typedef int32_t (*Core_POLYGON)(const double *, size_t, rm_archgeom_polygon_props_result *, rm_archgeom_error_detail *);
static XLOPER12 *call_POLYGON(Core_POLYGON function, const XLOPER12 *a) {
    Slice first = {0}; Slice second = {0}; int ok = slice(a, &first); ok = ok && first.length % 2 == 0; rm_archgeom_polygon_props_result r = {0}; int32_t code = ok ? function(first.data, first.length / 2, &r, NULL) : RM_ARCHGEOM_INVALID_INPUT; free(first.data); free(second.data); double values[] = {r.area, r.signed_area, r.perimeter, r.cx, r.cy}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_PLANE)(const double *, size_t, double, double, double, double *, rm_archgeom_error_detail *);
static XLOPER12 *call_PLANE(Core_PLANE function, const XLOPER12 *a, double b, double c, double d) {
    Slice first = {0}; Slice second = {0}; int ok = slice(a, &first); ok = ok && first.length % 2 == 0; double r = {0}; int32_t code = ok ? function(first.data, first.length / 2, b, c, d, &r, NULL) : RM_ARCHGEOM_INVALID_INPUT; free(first.data); free(second.data); double values[] = {r}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_HOLES)(const double *, size_t, const double *const *, const size_t *, size_t, rm_archgeom_polygon_props_result *, rm_archgeom_error_detail *);
static XLOPER12 *call_HOLES(Core_HOLES function, const XLOPER12 *a, const XLOPER12 *b) {
    Slice first = {0}; Slice second = {0}; int ok = slice(a, &first); ok = slice(b, &second) && ok; ok = ok && first.length % 2 == 0; const double *holes[64] = {0}; size_t lengths[64] = {0}; size_t count = 0; ok = ok && rings(second, holes, lengths, &count); rm_archgeom_polygon_props_result r = {0}; int32_t code = ok ? function(first.data, first.length / 2, holes, lengths, count, &r, NULL) : RM_ARCHGEOM_INVALID_INPUT; free(first.data); free(second.data); double values[] = {r.area, r.signed_area, r.perimeter, r.cx, r.cy}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_LIMITS)(double, double, const rm_archgeom_stair_limits *, rm_archgeom_stair_check_result *, rm_archgeom_error_detail *);
static XLOPER12 *call_LIMITS(Core_LIMITS function, double a, double b, const XLOPER12 *c) {
    Slice first = {0}; Slice second = {0}; int ok = slice(c, &first); rm_archgeom_stair_limits limits = {0}; ok = ok && first.length == 6; if (ok) { limits = (rm_archgeom_stair_limits){first.data[0], first.data[1], first.data[2], first.data[3], first.data[4], first.data[5]}; } rm_archgeom_stair_check_result r = {0}; int32_t code = ok ? function(a, b, &limits, &r, NULL) : RM_ARCHGEOM_INVALID_INPUT; free(first.data); free(second.data); double values[] = {r.riser_ok, r.tread_ok, r.step_sum_ok, r.all_ok}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_OVERHANG)(const rm_archgeom_finite_overhang *, double, double, double, double, double *, rm_archgeom_error_detail *);
static XLOPER12 *call_OVERHANG(Core_OVERHANG function, const XLOPER12 *a, double b, double c, double d, double e) {
    Slice first = {0}; Slice second = {0}; int ok = slice(a, &first); rm_archgeom_finite_overhang overhang = {0}; ok = ok && first.length == 4; if (ok) { overhang = (rm_archgeom_finite_overhang){first.data[0], first.data[1], first.data[2], first.data[3]}; } double r = {0}; int32_t code = ok ? function(&overhang, b, c, d, e, &r, NULL) : RM_ARCHGEOM_INVALID_INPUT; free(first.data); free(second.data); double values[] = {r}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_GRID)(const double *, size_t, size_t, double, double, double, double *, rm_archgeom_error_detail *);
static XLOPER12 *call_GRID(Core_GRID function, const XLOPER12 *a, double b, double c, double d, double e) {
    Slice first = {0}; Slice second = {0}; int ok = slice(a, &first); size_t columns = 0; ok = ok && integer(b, &columns); double r = {0}; int32_t code = ok ? function(first.data, first.length, columns, c, d, e, &r, NULL) : RM_ARCHGEOM_INVALID_INPUT; free(first.data); free(second.data); double values[] = {r}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_PRISM)(const double *, const double *, double *, rm_archgeom_error_detail *);
static XLOPER12 *call_PRISM(Core_PRISM function, const XLOPER12 *a, const XLOPER12 *b) {
    Slice first = {0}; Slice second = {0}; int ok = slice(a, &first); ok = slice(b, &second) && ok; ok = ok && first.length == 6 && second.length == 3; double r = {0}; int32_t code = ok ? function(first.data, second.data, &r, NULL) : RM_ARCHGEOM_INVALID_INPUT; free(first.data); free(second.data); double values[] = {r}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_FRAMING)(double, double, double, double, rm_archgeom_rafter_group *, size_t, size_t *, rm_archgeom_error_detail *);
static XLOPER12 *call_FRAMING(Core_FRAMING function, PARAMS_FRAMING) {
    rm_archgeom_rafter_group groups[1024] = {{0}}; size_t count = 0;
    int32_t code = function(a, b, c, d, groups, 1024, &count, NULL);
    double values[3072] = {0};
    if (code == 0) { for (size_t i = 0; i < count; ++i) {
        values[3*i] = groups[i].kind; values[3*i+1] = groups[i].count; values[3*i+2] = groups[i].length;
    } }
    return vector(code, values, code == 0 ? 3*count : 1);
}
typedef int32_t (*Core_FINS)(const rm_archgeom_finite_overhang *, double, double, double, double, double, double *, rm_archgeom_error_detail *);
static XLOPER12 *call_FINS(Core_FINS function, PARAMS_FINS) {
    Slice first = {0}; int ok = slice(a, &first) && first.length == 4;
    rm_archgeom_finite_overhang plate = {0};
    if (ok) { plate = (rm_archgeom_finite_overhang){first.data[0], first.data[1], first.data[2], first.data[3]}; }
    double value = 0; int32_t code = ok ? function(&plate,b,c,d,e,f,&value,NULL) : RM_ARCHGEOM_INVALID_INPUT;
    free(first.data); return finish(code,value);
}
typedef int32_t (*Core_WINDOWS)(const rm_archgeom_finite_overhang *, double, const rm_archgeom_window_grid *, double, double, double *, size_t, double *, rm_archgeom_error_detail *);
static XLOPER12 *call_WINDOWS(Core_WINDOWS function, PARAMS_WINDOWS) {
    Slice first = {0}; Slice second = {0}; int ok = slice(a,&first); ok = slice(c,&second) && ok;
    ok = ok && first.length == 4 && second.length == 6;
    rm_archgeom_finite_overhang plate = {0}; rm_archgeom_window_grid grid = {0};
    size_t columns = 0; size_t rows = 0;
    if (ok) {
        plate = (rm_archgeom_finite_overhang){first.data[0],first.data[1],first.data[2],first.data[3]};
        ok = integer(second.data[4],&columns) && integer(second.data[5],&rows);
        if (ok) { grid = (rm_archgeom_window_grid){second.data[0],second.data[1],second.data[2],second.data[3],(uint32_t)columns,(uint32_t)rows}; }
    }
    ok = ok && columns <= 8191 && rows <= 8191 && (columns == 0 || rows <= 8191/columns);
    size_t count = ok ? rows*columns : 0; double values[8192] = {0};
    int32_t code = ok ? function(&plate,b,&grid,d,e,values,count,values+count,NULL) : RM_ARCHGEOM_INVALID_INPUT;
    free(first.data); free(second.data); return vector(code,values,code == 0 ? count+1 : 1);
}
typedef int32_t (*Core_TRI)(const double *, size_t, size_t *, size_t, size_t *, size_t, size_t *, rm_archgeom_error_detail *);
static XLOPER12 *call_TRI(Core_TRI function, PARAMS_TRI) {
    Slice input = {0}; size_t indices[8190] = {0}; size_t scratch[4096] = {0};
    size_t count = 0; double values[8192] = {0};
    int ok = slice(a, &input) && input.length % 2 == 0 && input.length <= 8192;
    int32_t code = ok ? function(input.data, input.length/2, indices, 2730, scratch, 4096, &count, NULL) : RM_ARCHGEOM_INVALID_INPUT;
    if (code == 0) {
        values[0] = (double)count;
        for (size_t i = 0; i < 3*count; ++i) { values[i+1] = (double)indices[i]; }
    }
    free(input.data); return vector(code, values, code == 0 ? 3*count+1 : 1);
}
typedef int32_t (*Core_OFFSET)(const double *, size_t, double, double, double *, size_t, size_t *, rm_archgeom_error_detail *);
static XLOPER12 *call_OFFSET(Core_OFFSET function, PARAMS_OFFSET) {
    Slice input = {0}; double values[8192] = {0}; size_t count = 0;
    int ok = slice(a, &input) && input.length % 2 == 0;
    int32_t code = ok ? function(input.data, input.length/2, b, c, values+1, 4095, &count, NULL) : RM_ARCHGEOM_INVALID_INPUT;
    values[0] = (double)count; free(input.data);
    return vector(code, values, code == 0 ? 2*count+1 : 1);
}
typedef int32_t (*Core_HALF)(const double *, size_t, const double *, const double *, double *, size_t, size_t *, rm_archgeom_error_detail *);
static XLOPER12 *call_HALF(Core_HALF function, PARAMS_HALF) {
    Slice input = {0}; Slice line = {0}; double values[8192] = {0}; size_t count = 0;
    int ok = slice(a, &input); ok = slice(b, &line) && ok;
    ok = ok && input.length % 2 == 0 && line.length == 4;
    int32_t code = ok ? function(input.data, input.length/2, line.data, line.data+2, values+1, 4095, &count, NULL) : RM_ARCHGEOM_INVALID_INPUT;
    values[0] = (double)count; free(input.data); free(line.data);
    return vector(code, values, code == 0 ? 2*count+1 : 1);
}
typedef int32_t (*Core_CONV)(const double *, size_t, const double *, size_t, double *, size_t, double *, size_t, double *, size_t, size_t *, rm_archgeom_error_detail *);
static XLOPER12 *call_CONV(Core_CONV function, PARAMS_CONV) {
    Slice input = {0}; Slice clip = {0}; double values[8192] = {0};
    double first[8190] = {0}; double second[8190] = {0}; size_t count = 0;
    int ok = slice(a, &input); ok = slice(b, &clip) && ok;
    ok = ok && input.length % 2 == 0 && clip.length % 2 == 0;
    int32_t code = ok ? function(input.data, input.length/2, clip.data, clip.length/2, values+1, 4095, first, 4095, second, 4095, &count, NULL) : RM_ARCHGEOM_INVALID_INPUT;
    values[0] = (double)count; free(input.data); free(clip.data);
    return vector(code, values, code == 0 ? 2*count+1 : 1);
}
#define UDF(name, id, shape, help) __declspec(dllexport) XLOPER12 *xll_##name(PARAMS_##shape); \
    XLOPER12 *xll_##name(PARAMS_##shape) { return call_##shape(rm_archgeom_##name, FORWARD_##shape); }
#include "udf_list.h"
#undef UDF

/* Uncertainty calls: one row for each output with value, std_dev and note (empty, or a near_limit text). */
typedef int32_t (*Propagate)(const rm_measured *, const double *, rm_measured_out *, double *, rm_archgeom_error_detail *);
static void put_text(XLOPER12 *cell, XCHAR *buffer, const char *ascii) {
    size_t length = strlen(ascii);
    if (length > 254) { length = 254; }
    buffer[0] = (XCHAR)length;
    for (size_t i = 0; i < length; ++i) { buffer[i + 1] = (XCHAR)(unsigned char)ascii[i]; }
    *cell = (XLOPER12){.xltype = xltypeStr}; cell->val.str = buffer;
}
__declspec(dllexport) XLOPER12 *xll_version(void);
XLOPER12 *xll_version(void) {
    static _Thread_local XLOPER12 version_cell;
    static _Thread_local XCHAR buffer[256];
    put_text(&version_cell, buffer, rm_archgeom_version());
    return &version_cell;
}
static int32_t u_error_cell(int32_t code) {
    int32_t kind = rm_archgeom_error_kind(code);
    if (kind == RM_ARCH_GEOM_UNAVAILABLE) { return xlerrNA; }
    int bad_input = kind == RM_ARCHGEOM_INVALID_INPUT || kind == RM_ARCHGEOM_NOT_FINITE;
    int bad_spread = kind == RM_ARCH_GEOM_BAD_STD_DEV || kind == RM_ARCH_GEOM_BAD_CORRELATION;
    return bad_input || bad_spread ? xlerrNum : xlerrValue;
}
static void u_fill(XLOPER12 *row, const rm_measured_out *out, size_t inputs, const char *const *names, char *text, size_t room) {
    int32_t kind = out->note & 255; int32_t place = (out->note >> 8) - 1;
    if (kind == RM_ARCH_GEOM_NOTE_UNAVAILABLE) {
        (void)snprintf(text, room, "%s", rm_arch_geom_note_text(out->note));
        row[0] = (XLOPER12){.xltype = xltypeErr}; row[0].val.err = xlerrNA;
        row[1] = row[0];
        return;
    }
    row[0] = (XLOPER12){.xltype = xltypeNum}; row[0].val.num = out->value;
    row[1] = (XLOPER12){.xltype = xltypeNum}; row[1].val.num = out->std_dev;
    if (kind != RM_ARCH_GEOM_NOTE_NEAR_LIMIT) { return; }
    if (place >= 0 && (size_t)place < inputs) { (void)snprintf(text, room, "near_limit: input %s is within two standard deviations of a limit or seam", names[place]); }
    else { (void)snprintf(text, room, "%s", rm_arch_geom_note_text(out->note)); }
}
static XLOPER12 *u_call(Propagate function, size_t inputs, size_t outputs, const double *values, const double *deviations, const char *const *names) {
    static _Thread_local XLOPER12 cells[24];
    static _Thread_local XCHAR notes[8][256];
    rm_measured in[9] = {{0, 0}}; rm_measured_out out[8] = {{0, 0, 0}};
    for (size_t i = 0; i < inputs; ++i) { in[i].value = values[i]; in[i].std_dev = deviations[i]; }
    int32_t code = function(in, NULL, out, NULL, NULL);
    if (code != RM_ARCHGEOM_OK) {
        result = (XLOPER12){0}; result.xltype = xltypeErr; result.val.err = u_error_cell(code);
        return &result;
    }
    for (size_t j = 0; j < outputs; ++j) {
        char text[200] = "";
        u_fill(&cells[3 * j], &out[j], inputs, names, text, sizeof text);
        put_text(&cells[3 * j + 2], notes[j], text);
    }
    result = (XLOPER12){.xltype = xltypeMulti}; result.val.array.lparray = cells;
    result.val.array.rows = (int32_t)outputs; result.val.array.columns = 3; return &result;
}
#include "udf_u_defs.h"

typedef struct { const char *proc; const char *types; const char *name; const char *help; } Registration;
#define UDF(name, id, shape, help) {"xll_" #name, TYPES_##shape, "ARCHGEOM." #id, help},
#define UDFU(name, id, types, help) {"xll_" #name "_u", types, "ARCHGEOM." #id "_U", help},
static const Registration registrations[] = {
    {"xll_version", "Q$", "ARCHGEOM.VERSION", "Library release version as text"},
#include "udf_list.h"
#include "udf_u_list.h"
};
#undef UDF
#undef UDFU
/* Convert bounded ASCII metadata to Excel length-prefixed UTF-16 strings. */
static int text(XLOPER12 *operand, XCHAR *buffer, const char *ascii) {
    size_t length = strlen(ascii);
    if (length > 255) { return 0; }
    buffer[0] = (XCHAR)length;
    for (size_t i = 0; i < length; ++i) { buffer[i + 1] = (XCHAR)(unsigned char)ascii[i]; }
    operand->xltype = xltypeStr; operand->val.str = buffer; return 1;
}
static int register_one(const Registration *row, XLOPER12 *module) {
    XLOPER12 values[9] = {0}; XCHAR strings[9][256] = {{0}};
    const char *metadata[] = {row->proc, row->types, row->name, "", "", "ricemath archgeom", "", "", row->help};
    XLOPER12 *args[10] = {module}; XLOPER12 registered = {0};
    for (size_t i = 0; i < 9; ++i) {
        if (i == 4) { values[i].xltype = xltypeNum; values[i].val.num = 1; }
        else if (!text(&values[i], strings[i], metadata[i])) { return 0; }
        args[i + 1] = &values[i];
    }
    return callback(xlfRegister, 10, args, &registered) == xlretSuccess && registered.xltype == xltypeNum;
}
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof address == sizeof callback, "function pointer size");
    memcpy((void *)&callback, (const void *)&address, sizeof callback);
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (callback(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t i = 0; i < sizeof registrations / sizeof registrations[0]; ++i) {
        if (!register_one(&registrations[i], &module)) { ok = 0; break; }
    }
    XLOPER12 *args[] = {&module};
    (void)callback(xlFree, 1, args, NULL); return ok;
}
int WINAPI xlAutoClose(void) { return 1; }
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) {
        result.xltype = xltypeErr; result.val.err = xlerrValue;
    } else { (void)text(&result, name, "ricemath archgeom"); }
    return &result;
}

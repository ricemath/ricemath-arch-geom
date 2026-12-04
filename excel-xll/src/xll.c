#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include "xll_abi.h"
#include "ricemath_archgeom.h"
#include <string.h>
#include <stdlib.h>
#define UDF(name, id, shape, help)
#include "udf_list.h"
#undef UDF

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
    const XLOPER12 original = {0}; if (input != NULL) { original = *input; }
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
    static _Thread_local XLOPER12 cells[7];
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
typedef int32_t (*Core_ONE)(double a, double *, rm_archgeom_error_detail *);
static const XLOPER12 *call_ONE(Core_ONE function, double a) {
    double r = {0}; int32_t code = function(a, &r, NULL); double values[] = {r}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_TWO)(double a, double b, double *, rm_archgeom_error_detail *);
static const XLOPER12 *call_TWO(Core_TWO function, double a, double b) {
    double r = {0}; int32_t code = function(a, b, &r, NULL); double values[] = {r}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_THREE)(double a, double b, double c, double *, rm_archgeom_error_detail *);
static const XLOPER12 *call_THREE(Core_THREE function, double a, double b, double c) {
    double r = {0}; int32_t code = function(a, b, c, &r, NULL); double values[] = {r}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_FOUR)(double a, double b, double c, double d, double *, rm_archgeom_error_detail *);
static const XLOPER12 *call_FOUR(Core_FOUR function, double a, double b, double c, double d) {
    double r = {0}; int32_t code = function(a, b, c, d, &r, NULL); double values[] = {r}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_ARC)(double a, double b, rm_archgeom_arc_segment *, rm_archgeom_error_detail *);
static const XLOPER12 *call_ARC(Core_ARC function, double a, double b) {
    rm_archgeom_arc_segment r = {0}; int32_t code = function(a, b, &r, NULL); double values[] = {r.radius, r.angle, r.chord, r.rise, r.arc_length, r.area}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_HIP)(double a, double b, double c, rm_archgeom_hip_valley_result *, rm_archgeom_error_detail *);
static const XLOPER12 *call_HIP(Core_HIP function, double a, double b, double c) {
    rm_archgeom_hip_valley_result r = {0}; int32_t code = function(a, b, c, &r, NULL); double values[] = {r.plan_length, r.length, r.pitch, r.plan_angle, r.dihedral}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_CORNER)(double a, double b, double c, double d, rm_archgeom_hip_valley_result *, rm_archgeom_error_detail *);
static const XLOPER12 *call_CORNER(Core_CORNER function, double a, double b, double c, double d) {
    rm_archgeom_hip_valley_result r = {0}; int32_t code = function(a, b, c, d, &r, NULL); double values[] = {r.plan_length, r.length, r.pitch, r.plan_angle, r.dihedral}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_STAIR)(double a, double b, double c, rm_archgeom_stair_layout_result *, rm_archgeom_error_detail *);
static const XLOPER12 *call_STAIR(Core_STAIR function, double a, double b, double c) {
    rm_archgeom_stair_layout_result r = {0}; int32_t code = function(a, b, c, &r, NULL); double values[] = {r.risers, r.riser, r.treads, r.total_run, r.angle, r.nosing_line, r.step_sum}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_RAMP)(double a, double b, double c, double d, rm_archgeom_ramp_layout_result *, rm_archgeom_error_detail *);
static const XLOPER12 *call_RAMP(Core_RAMP function, double a, double b, double c, double d) {
    rm_archgeom_ramp_layout_result r = {0}; int32_t code = function(a, b, c, d, &r, NULL); double values[] = {r.runs, r.run_rise, r.run_length, r.slope_length, r.total_length, r.angle}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_CHECK)(double a, double b, double c, double d, rm_archgeom_ramp_check_result *, rm_archgeom_error_detail *);
static const XLOPER12 *call_CHECK(Core_CHECK function, double a, double b, double c, double d) {
    rm_archgeom_ramp_check_result r = {0}; int32_t code = function(a, b, c, d, &r, NULL); double values[] = {r.slope_ok, r.rise_ok, r.all_ok}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_CURVED)(double a, double b, double c, double d, rm_archgeom_curved_ramp_slopes_result *, rm_archgeom_error_detail *);
static const XLOPER12 *call_CURVED(Core_CURVED function, double a, double b, double c, double d) {
    rm_archgeom_curved_ramp_slopes_result r = {0}; int32_t code = function(a, b, c, d, &r, NULL); double values[] = {r.inner, r.centre, r.outer, r.centre_length}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_SPIRAL)(double a, double b, double c, double d, rm_archgeom_spiral_stair_layout_result *, rm_archgeom_error_detail *);
static const XLOPER12 *call_SPIRAL(Core_SPIRAL function, double a, double b, double c, double d) {
    rm_archgeom_spiral_stair_layout_result r = {0}; int32_t code = function(a, b, c, d, &r, NULL); double values[] = {r.risers, r.riser, r.treads, r.tread_angle, r.walkline_tread, r.walkline_angle, r.rise_per_turn}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_SHADOW)(double a, double b, double c, rm_archgeom_shadow_angles_result *, rm_archgeom_error_detail *);
static const XLOPER12 *call_SHADOW(Core_SHADOW function, double a, double b, double c) {
    rm_archgeom_shadow_angles_result r = {0}; int32_t code = function(a, b, c, &r, NULL); double values[] = {r.horizontal, r.vertical, r.facing}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_POLYGON)(const double *, size_t, rm_archgeom_polygon_props_result *, rm_archgeom_error_detail *);
static const XLOPER12 *call_POLYGON(Core_POLYGON function, const XLOPER12 *a) {
    Slice first = {0}; Slice second = {0}; int ok = slice(a, &first); ok = ok && first.length % 2 == 0; rm_archgeom_polygon_props_result r = {0}; int32_t code = ok ? function(first.data, first.length / 2, &r, NULL) : RM_ARCHGEOM_INVALID_INPUT; free(first.data); free(second.data); double values[] = {r.area, r.signed_area, r.perimeter, r.cx, r.cy}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_PLANE)(const double *, size_t, double, double, double, double *, rm_archgeom_error_detail *);
static const XLOPER12 *call_PLANE(Core_PLANE function, const XLOPER12 *a, double b, double c, double d) {
    Slice first = {0}; Slice second = {0}; int ok = slice(a, &first); ok = ok && first.length % 2 == 0; double r = {0}; int32_t code = ok ? function(first.data, first.length / 2, b, c, d, &r, NULL) : RM_ARCHGEOM_INVALID_INPUT; free(first.data); free(second.data); double values[] = {r}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_HOLES)(const double *, size_t, const double *const *, const size_t *, size_t, rm_archgeom_polygon_props_result *, rm_archgeom_error_detail *);
static const XLOPER12 *call_HOLES(Core_HOLES function, const XLOPER12 *a, const XLOPER12 *b) {
    Slice first = {0}; Slice second = {0}; int ok = slice(a, &first); ok = slice(b, &second) && ok; ok = ok && first.length % 2 == 0; const double *holes[64] = {0}; size_t lengths[64] = {0}; size_t count = 0; ok = ok && rings(second, holes, lengths, &count); rm_archgeom_polygon_props_result r = {0}; int32_t code = ok ? function(first.data, first.length / 2, holes, lengths, count, &r, NULL) : RM_ARCHGEOM_INVALID_INPUT; free(first.data); free(second.data); double values[] = {r.area, r.signed_area, r.perimeter, r.cx, r.cy}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_LIMITS)(double, double, const rm_archgeom_stair_limits *, rm_archgeom_stair_check_result *, rm_archgeom_error_detail *);
static const XLOPER12 *call_LIMITS(Core_LIMITS function, double a, double b, const XLOPER12 *c) {
    Slice first = {0}; Slice second = {0}; int ok = slice(c, &first); rm_archgeom_stair_limits limits = {0}; ok = ok && first.length == 6; if (ok) { limits = (rm_archgeom_stair_limits){first.data[0], first.data[1], first.data[2], first.data[3], first.data[4], first.data[5]}; } rm_archgeom_stair_check_result r = {0}; int32_t code = ok ? function(a, b, &limits, &r, NULL) : RM_ARCHGEOM_INVALID_INPUT; free(first.data); free(second.data); double values[] = {r.riser_ok, r.tread_ok, r.step_sum_ok, r.all_ok}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_OVERHANG)(const rm_archgeom_finite_overhang *, double, double, double, double, double *, rm_archgeom_error_detail *);
static const XLOPER12 *call_OVERHANG(Core_OVERHANG function, const XLOPER12 *a, double b, double c, double d, double e) {
    Slice first = {0}; Slice second = {0}; int ok = slice(a, &first); rm_archgeom_finite_overhang overhang = {0}; ok = ok && first.length == 4; if (ok) { overhang = (rm_archgeom_finite_overhang){first.data[0], first.data[1], first.data[2], first.data[3]}; } double r = {0}; int32_t code = ok ? function(&overhang, b, c, d, e, &r, NULL) : RM_ARCHGEOM_INVALID_INPUT; free(first.data); free(second.data); double values[] = {r}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_GRID)(const double *, size_t, size_t, double, double, double, double *, rm_archgeom_error_detail *);
static const XLOPER12 *call_GRID(Core_GRID function, const XLOPER12 *a, double b, double c, double d, double e) {
    Slice first = {0}; Slice second = {0}; int ok = slice(a, &first); size_t columns = 0; ok = ok && integer(b, &columns); double r = {0}; int32_t code = ok ? function(first.data, first.length, columns, c, d, e, &r, NULL) : RM_ARCHGEOM_INVALID_INPUT; free(first.data); free(second.data); double values[] = {r}; return vector(code, values, sizeof values / sizeof values[0]);
}
typedef int32_t (*Core_PRISM)(const double *, const double *, double *, rm_archgeom_error_detail *);
static const XLOPER12 *call_PRISM(Core_PRISM function, const XLOPER12 *a, const XLOPER12 *b) {
    Slice first = {0}; Slice second = {0}; int ok = slice(a, &first); ok = slice(b, &second) && ok; ok = ok && first.length == 6 && second.length == 3; double r = {0}; int32_t code = ok ? function(first.data, second.data, &r, NULL) : RM_ARCHGEOM_INVALID_INPUT; free(first.data); free(second.data); double values[] = {r}; return vector(code, values, sizeof values / sizeof values[0]);
}
#define UDF(name, id, shape, help) __declspec(dllexport) XLOPER12 *xll_##name(PARAMS_##shape); \
    XLOPER12 *xll_##name(PARAMS_##shape) { return call_##shape(rm_archgeom_##name, FORWARD_##shape); }
#include "udf_list.h"
#undef UDF

typedef struct { const char *proc; const char *types; const char *name; const char *help; } Registration;
#define UDF(name, id, shape, help) {"xll_" #name, TYPES_##shape, "ARCHGEOM." #id, help},
static const Registration registrations[] = {
#include "udf_list.h"
};
#undef UDF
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
    const XLOPER12 *args[10] = {module}; XLOPER12 registered = {0};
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
    const XLOPER12 *args[] = {&module};
    (void)callback(xlFree, 1, args, NULL); return ok;
}
int WINAPI xlAutoClose(void) { return 1; }
XLOPER12 *WINAPI xlAddInManagerInfo12(const const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) {
        result.xltype = xltypeErr; result.val.err = xlerrValue;
    } else { (void)text(&result, name, "ricemath archgeom"); }
    return &result;
}

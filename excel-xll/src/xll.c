#include "xll_abi.h"
#include "ricemath_archgeom.h"
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include <windows.h>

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
typedef int32_t (*ScalarOne)(double, double *, rm_archgeom_error_detail *);
typedef int32_t (*ScalarTwo)(double, double, double *, rm_archgeom_error_detail *);
static XLOPER12 *scalar_one(ScalarOne function, double input) {
    double value = 0; int32_t code = function(input, &value, NULL); return finish(code, value);
}
static XLOPER12 *scalar_two(ScalarTwo function, double first, double second) {
    double value = 0; int32_t code = function(first, second, &value, NULL); return finish(code, value);
}
#define DECL_ONE(name) __declspec(dllexport) XLOPER12 *xll_##name(double input)
#define DECL_TWO(name) __declspec(dllexport) XLOPER12 *xll_##name(double first, double second)
#define BODY_ONE(name) { return scalar_one(rm_archgeom_##name, input); }
#define BODY_TWO(name) { return scalar_two(rm_archgeom_##name, first, second); }
#define UDF(name, id, shape, help) DECL_##shape(name); DECL_##shape(name) BODY_##shape(name)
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
    XLOPER12 *args[10] = {module}; XLOPER12 registered = {0};
    for (size_t i = 0; i < 9; ++i) {
        if (!text(&values[i], strings[i], metadata[i])) { return 0; }
        args[i + 1] = &values[i];
    }
    values[4].xltype = xltypeNum; values[4].val.num = 1;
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

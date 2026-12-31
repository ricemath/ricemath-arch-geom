#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <winnt.h>
#include <errhandlingapi.h>
#include <stddef.h>
#include <stdint.h>
/* Given the XLL, verify registration, C result bits and invalid-input mapping. */
#include "xll_abi.h"
#include "ricemath_archgeom.h"
#include <stdio.h>
#include <string.h>
#include <stringapiset.h>
#include <winnls.h>

typedef struct { const char *proc; const char *id; const char *types; unsigned seen; } Row;
#define UDF(name, id, shape, help) {"xll_" #name, "ARCHGEOM." #id, TYPES_##shape, 0},
#define UDFU(name, id, types, help) {"xll_" #name "_u", "ARCHGEOM." #id "_U", types, 0},
static Row rows[] = {
    {"xll_version", "ARCHGEOM.VERSION", "Q$", 0},
#include "udf_list.h"
#include "udf_u_list.h"
};
#undef UDF
#undef UDFU
unsigned xll_docs(HMODULE module);
unsigned xll_uncertain(HMODULE module);

static unsigned failures;
static int reject_registration;
static void check(int ok) { if (!ok) { ++failures; } }
static int equals(const XLOPER12 *value, const char *text) {
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL) { return 0; }
    size_t length = strlen(text);
    if ((size_t)value->val.str[0] != length) { return 0; }
    for (size_t i = 0; i < length; ++i) {
        if (value->val.str[i + 1] != (XCHAR)(unsigned char)text[i]) { return 0; }
    }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR name[] = {7, 't', 'e', 's', 't', '.', 'x', 'l'};
    if (fn == xlGetName && count == 0) {
        result->xltype = xltypeStr; result->val.str = name; return xlretSuccess;
    }
    if (fn == xlFree && count == 1) { return xlretSuccess; }
    if (fn == xlCoerce && count == 2) { *result = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count != 10) { ++failures; return 1; }
    if (reject_registration != 0) { return 1; }
    unsigned found = 0;
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (equals(args[1], rows[i].proc)) {
            ++rows[i].seen; ++found;
            check(equals(args[2], rows[i].types)); check(equals(args[3], rows[i].id));
            check(equals(args[6], "ricemath archgeom"));
            check(args[9]->xltype == xltypeStr && args[9]->val.str[0] > 0);
        }
    }
    check(found == 1); result->xltype = xltypeNum; result->val.num = 1; return xlretSuccess;
}
typedef int32_t (*CoreOne)(double, double *, rm_archgeom_error_detail *);
typedef int32_t (*CoreTwo)(double, double, double *, rm_archgeom_error_detail *);
static void check_number(const XLOPER12 *value, double expected) {
    uint64_t actual_bits = 0; uint64_t expected_bits = 0;
    memcpy(&actual_bits, &value->val.num, sizeof actual_bits);
    memcpy(&expected_bits, &expected, sizeof expected_bits);
    check(value->xltype == xltypeNum); check(actual_bits == expected_bits);
}
static void test_one(HMODULE module, const char *name, CoreOne core) {
    typedef XLOPER12 *(*Function)(double);
    FARPROC address = GetProcAddress(module, name); Function udf = NULL;
    memcpy((void *)&udf, (const void *)&address, sizeof udf); check(udf != NULL);
    if (udf == NULL) { return; }
    double expected = 0; check(core(0.5, &expected, NULL) == 0); check_number(udf(0.5), expected);
    const XLOPER12 *value = udf(-1); check(value->xltype == xltypeErr); check(value->val.err == xlerrNum);
    check(core(0, &expected, NULL) == 0); check_number(udf(0), expected);
}
static void test_two(HMODULE module, const char *name, CoreTwo core) {
    typedef XLOPER12 *(*Function)(double, double);
    FARPROC address = GetProcAddress(module, name); Function udf = NULL;
    memcpy((void *)&udf, (const void *)&address, sizeof udf); check(udf != NULL);
    if (udf == NULL) { return; }
    double expected = 0; check(core(6, 12, &expected, NULL) == 0); check_number(udf(6, 12), expected);
    const XLOPER12 *value = udf(-1, 0); check(value->xltype == xltypeErr); check(value->val.err == xlerrNum);
}
static void test_udfs(HMODULE module) {
    typedef XLOPER12 *(*VersionFunction)(void);
    FARPROC address = GetProcAddress(module, "xll_version");
    VersionFunction version = NULL;
    memcpy((void *)&version, (const void *)&address, sizeof version);
    check(version != NULL);
    if (version != NULL) { check(equals(version(), rm_archgeom_version())); }
    test_one(module, "xll_pitch_from_angle", rm_archgeom_pitch_from_angle);
    test_one(module, "xll_slope_factor", rm_archgeom_slope_factor);
    test_two(module, "xll_pitch_angle", rm_archgeom_pitch_angle);
    test_two(module, "xll_rafter_length", rm_archgeom_rafter_length);
}
unsigned xll_coverage(HMODULE module);
unsigned xll_replay(HMODULE module, const char *path);
int main(int argc, char **argv) {
    if (argc < 2) { return 2; }
    WCHAR path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 2; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { (void)printf("LoadLibrary failed: %lu\n", GetLastError()); return 1; }
    typedef int (WINAPI *Lifecycle)(void);
    Lifecycle open = NULL; FARPROC address = GetProcAddress(module, "xlAutoOpen");
    memcpy((void *)&open, (const void *)&address, sizeof open); check(open != NULL);
    if (open != NULL) { check(open() == 1); }
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) { check(rows[i].seen == 1); }
    test_udfs(module);
    failures += xll_docs(module);
    failures += xll_uncertain(module);
    failures += xll_coverage(module);
    failures += xll_replay(module, argc > 2 ? argv[2] : "");
    reject_registration = 1; if (open != NULL) { check(open() == 0); }
    Lifecycle close = NULL; address = GetProcAddress(module, "xlAutoClose");
    memcpy((void *)&close, (const void *)&address, sizeof close); check(close != NULL);
    if (close != NULL) { check(close() == 1); }
    check(FreeLibrary(module) != 0);
    (void)printf("XLL: %u UDFs, %u failures\n", (unsigned)(sizeof rows / sizeof rows[0]), failures);
    return failures == 0 ? 0 : 1;
}

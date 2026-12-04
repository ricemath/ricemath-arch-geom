/* Given the XLL, verify registration, C result bits and invalid-input mapping. */
#include "xll_abi.h"
#include "ricemath_archgeom.h"
#include <float.h>
#include <stdio.h>
#include <string.h>

typedef struct { const char *proc; const char *id; const char *types; unsigned seen; } Row;
#define UDF(name, id, shape, help) {"xll_" #name, "ARCHGEOM." #id, TYPES_##shape, 0},
static Row rows[] = {
#include "udf_list.h"
};
#undef UDF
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
#define TEST_ONE(name) do { \
    typedef XLOPER12 *(*Function)(double); \
    Function udf = NULL; FARPROC udf_address = GetProcAddress(module, "xll_" #name); \
    memcpy(&udf, &udf_address, sizeof udf); check(udf != NULL); \
    if (udf != NULL) { \
        double expected = 0; check(rm_archgeom_##name(0.5, &expected, NULL) == 0); \
        XLOPER12 *value = udf(0.5); \
        check(value->xltype == xltypeNum && memcmp(&value->val.num, &expected, sizeof expected) == 0); \
        value = udf(-1); check(value->xltype == xltypeErr && value->val.err == xlerrNum); \
    } \
} while (0)
#define TEST_TWO(name) do { \
    typedef XLOPER12 *(*Function)(double, double); \
    Function udf = NULL; FARPROC udf_address = GetProcAddress(module, "xll_" #name); \
    memcpy(&udf, &udf_address, sizeof udf); check(udf != NULL); \
    if (udf != NULL) { \
        double expected = 0; check(rm_archgeom_##name(6, 12, &expected, NULL) == 0); \
        XLOPER12 *value = udf(6, 12); \
        check(value->xltype == xltypeNum && memcmp(&value->val.num, &expected, sizeof expected) == 0); \
        value = udf(-1, 0); check(value->xltype == xltypeErr && value->val.err == xlerrNum); \
    } \
} while (0)
int main(int argc, char **argv) {
    if (argc < 2) { return 2; }
    WCHAR path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 2; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { (void)printf("LoadLibrary failed: %lu\n", GetLastError()); return 1; }
    typedef int (WINAPI *Lifecycle)(void);
    Lifecycle open = NULL; FARPROC address = GetProcAddress(module, "xlAutoOpen");
    memcpy(&open, &address, sizeof open); check(open != NULL);
    if (open != NULL) { check(open() == 1); }
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) { check(rows[i].seen == 1); }
#define UDF(name, id, shape, help) TEST_##shape(name);
#include "udf_list.h"
#undef UDF
    reject_registration = 1; if (open != NULL) { check(open() == 0); }
    Lifecycle close = NULL; address = GetProcAddress(module, "xlAutoClose");
    memcpy(&close, &address, sizeof close); check(close != NULL);
    if (close != NULL) { check(close() == 1); }
    check(FreeLibrary(module) != 0);
    (void)printf("XLL: %zu UDFs, %u failures\n", sizeof rows / sizeof rows[0], failures);
    return failures == 0 ? 0 : 1;
}

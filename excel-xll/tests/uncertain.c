/* Given the reference table, run the _U functions of the XLL and compare value and std_dev with it. */
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "xll_abi.h"

typedef XLOPER12 *(*F2)(double, double);
typedef XLOPER12 *(*F4)(double, double, double, double);
typedef XLOPER12 *(*F6)(double, double, double, double, double, double);
typedef XLOPER12 *(*F8)(double, double, double, double, double, double, double, double);
static void *lookup(HMODULE module, const char *name) {
    FARPROC address = GetProcAddress(module, name); void *function = NULL;
    memcpy(&function, (const void *)&address, sizeof function); return function;
}
static size_t parse(const char *text, double *out) {
    size_t count = 0; const char *cursor = text;
    while (*cursor != '\0' && count < 4) {
        char *end = NULL; out[count++] = strtod(cursor, &end);
        cursor = *end == ',' ? end + 1 : end;
    }
    return count;
}
static XLOPER12 *run(void *function, size_t count, const double *x, const double *u) {
    switch (count) {
        case 1: return ((F2)function)(x[0], u[0]);
        case 2: return ((F4)function)(x[0], x[1], u[0], u[1]);
        case 3: return ((F6)function)(x[0], x[1], x[2], u[0], u[1], u[2]);
        case 4: return ((F8)function)(x[0], x[1], x[2], x[3], u[0], u[1], u[2], u[3]);
        default: return NULL;
    }
}
static int near(double got, double want) { return fabs(got - want) <= 1e-9 * fabs(want); }
unsigned xll_uncertain(HMODULE module);
unsigned xll_uncertain(HMODULE module) {
    FILE *file = fopen("tests/data/uncertain_reference.tsv", "r");
    if (file == NULL) { (void)puts("XLL uncertain: cannot open the reference table"); return 1; }
    unsigned failures = 0; unsigned rows = 0; char line[4096];
    while (fgets(line, sizeof line, file) != NULL) {
        char *fields[6] = {0}; size_t n = 0; char *cursor = line;
        while (n < 6) { fields[n++] = cursor; char *tab = strchr(cursor, '\t'); if (tab == NULL) { break; } *tab = '\0'; cursor = tab + 1; }
        if (n < 5) { continue; }
        char proc[128]; double x[4] = {0}; double u[4] = {0};
        size_t count = parse(fields[1], x); (void)parse(fields[2], u);
        (void)snprintf(proc, sizeof proc, "xll_%s_u", fields[0]);
        void *function = lookup(module, proc); char plain[128]; (void)snprintf(plain, sizeof plain, "xll_%s", fields[0]);
        if (function == NULL) { (void)printf("XLL uncertain: missing %s\n", proc); ++failures; continue; }
        const XLOPER12 *r = run(function, count, x, u); ++rows;
        if (r == NULL || r->xltype != xltypeMulti || r->val.array.rows != 1 || r->val.array.columns != 3) { ++failures; continue; }
        const XLOPER12 *cells = r->val.array.lparray;
        double want = strtod(fields[3], NULL); double want_sd = strtod(fields[4], NULL);
        if (cells[0].xltype != xltypeNum || cells[1].xltype != xltypeNum || !near(cells[0].val.num, want) || !near(cells[1].val.num, want_sd)) {
            (void)printf("XLL uncertain: %s differs from the reference\n", proc); ++failures;
        }
        if (cells[2].xltype != xltypeStr || cells[2].val.str[0] != 0) { (void)printf("XLL uncertain: %s note not empty\n", proc); ++failures; }
        double zero[4] = {0}; const XLOPER12 *exact = run(function, count, x, zero);
        if (exact == NULL || exact->xltype != xltypeMulti || exact->val.array.lparray[1].val.num != 0) { ++failures; }
        double bad[4] = {-1, -1, -1, -1}; const XLOPER12 *refused = run(function, count, x, bad);
        if (refused == NULL || refused->xltype != xltypeErr || refused->val.err != xlerrNum) { (void)printf("XLL uncertain: %s accepted a negative std_dev\n", proc); ++failures; }
    }
    (void)fclose(file);
    if (rows == 0) { ++failures; }
    return failures;
}

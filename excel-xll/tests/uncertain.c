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
typedef struct { F2 two; F4 four; F6 six; F8 eight; } Entry;
static Entry lookup(HMODULE module, const char *name, size_t count) {
    FARPROC address = GetProcAddress(module, name); Entry entry = {0};
    if (count == 1) { memcpy((void *)&entry.two, (const void *)&address, sizeof address); }
    if (count == 2) { memcpy((void *)&entry.four, (const void *)&address, sizeof address); }
    if (count == 3) { memcpy((void *)&entry.six, (const void *)&address, sizeof address); }
    if (count == 4) { memcpy((void *)&entry.eight, (const void *)&address, sizeof address); }
    return entry;
}
static size_t parse(const char *text, double *out) {
    size_t count = 0; const char *cursor = text;
    while (*cursor != '\0' && count < 4) {
        char *end = NULL; out[count++] = strtod(cursor, &end);
        cursor = *end == ',' ? end + 1 : end;
    }
    return count;
}
static XLOPER12 *run(const Entry *f, size_t count, const double *x, const double *u) {
    switch (count) {
        case 1: return f->two == NULL ? NULL : f->two(x[0], u[0]);
        case 2: return f->four == NULL ? NULL : f->four(x[0], x[1], u[0], u[1]);
        case 3: return f->six == NULL ? NULL : f->six(x[0], x[1], x[2], u[0], u[1], u[2]);
        case 4: return f->eight == NULL ? NULL : f->eight(x[0], x[1], x[2], x[3], u[0], u[1], u[2], u[3]);
        default: return NULL;
    }
}
static int close_to(double got, double want) { return fabs(got - want) <= 1e-9 * fabs(want); }
static unsigned check_row(const Entry *function, size_t count, const char *proc, char **fields,
                          const double *x, const double *u) {
    unsigned failures = 0;
    const XLOPER12 *r = run(function, count, x, u);
    if (r == NULL || r->xltype != xltypeMulti || r->val.array.rows != 1 || r->val.array.columns != 3) { return 1; }
    const XLOPER12 *cells = r->val.array.lparray;
    double want = strtod(fields[3], NULL); double want_sd = strtod(fields[4], NULL);
    int numeric = cells[0].xltype == xltypeNum && cells[1].xltype == xltypeNum;
    if (!numeric || !close_to(cells[0].val.num, want) || !close_to(cells[1].val.num, want_sd)) {
        (void)printf("XLL uncertain: %s differs from the reference\n", proc); ++failures;
    }
    if (cells[2].xltype != xltypeStr || cells[2].val.str[0] != 0) { (void)printf("XLL uncertain: %s note not empty\n", proc); ++failures; }
    const double zero[4] = {0}; const XLOPER12 *exact = run(function, count, x, zero);
    if (exact == NULL || exact->xltype != xltypeMulti || exact->val.array.lparray[1].val.num != 0) { ++failures; }
    const double bad[4] = {-1, -1, -1, -1}; const XLOPER12 *refused = run(function, count, x, bad);
    if (refused == NULL || refused->xltype != xltypeErr || refused->val.err != xlerrNum) { (void)printf("XLL uncertain: %s accepted a negative std_dev\n", proc); ++failures; }
    return failures;
}
static size_t split_fields(char *line, char **fields) {
    size_t n = 0; char *cursor = line;
    while (n < 6) { fields[n++] = cursor; char *tab = strchr(cursor, '\t'); if (tab == NULL) { break; } *tab = '\0'; cursor = tab + 1; }
    return n;
}
unsigned xll_uncertain(HMODULE module);
unsigned xll_uncertain(HMODULE module) {
    FILE *file = fopen("tests/data/uncertain_reference.tsv", "r");
    if (file == NULL) { (void)puts("XLL uncertain: cannot open the reference table"); return 1; }
    unsigned failures = 0; unsigned rows = 0; char line[4096];
    while (fgets(line, sizeof line, file) != NULL) {
        char *fields[6] = {0};
        if (split_fields(line, fields) < 5) { continue; }
        char proc[128]; double x[4] = {0}; double u[4] = {0};
        size_t count = parse(fields[1], x); (void)parse(fields[2], u);
        (void)snprintf(proc, sizeof proc, "xll_%s_u", fields[0]);
        Entry function = lookup(module, proc, count);
        if (run(&function, count, x, u) == NULL) { (void)printf("XLL uncertain: missing %s\n", proc); ++failures; continue; }
        ++rows; failures += check_row(&function, count, proc, fields, x, u);
    }
    (void)fclose(file);
    if (rows == 0) { ++failures; }
    return failures;
}

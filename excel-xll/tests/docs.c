/* Given the guide, require every registered ID and exact exported example output.
 * Built as a separate translation unit in the gate harness. */
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdio.h>
#include <string.h>
#include "xll_abi.h"

static const char *const documented_ids[] = {
    "| `ARCHGEOM.VERSION` |",
#define UDF(name, id, shape, help) "| `ARCHGEOM." #id "` |",
#define UDFU(name, id, types, help) "| `ARCHGEOM." #id "_U` |",
#include "udf_list.h"
#include "udf_u_list.h"
#undef UDF
#undef UDFU
};

typedef struct { const char *proc; const char *formula; double a; double b; } DocExample;
static const DocExample doc_examples[] = {
    {"xll_rafter_length", "ARCHGEOM.RAFTER_LENGTH(12,0.5)", 12, 0.5},
    {"xll_roof_surface_area", "ARCHGEOM.ROOF_SURFACE_AREA(80,0.75)", 80, 0.75},
    {"xll_spherical_cap_volume", "ARCHGEOM.SPHERICAL_CAP_VOLUME(3,1)", 3, 1},
    {"xll_rafter_length", "ARCHGEOM.RAFTER_LENGTH(0,0.5)", 0, 0.5}
};

static int doc_example(HMODULE module, size_t index, char *line, size_t capacity) {
    const DocExample *example = &doc_examples[index];
    typedef XLOPER12 *(*Function)(double, double);
    FARPROC address = GetProcAddress(module, example->proc); Function function = NULL;
    _Static_assert(sizeof address == sizeof function, "function pointer size");
    memcpy((void *)&function, (const void *)&address, sizeof function);
    if (function == NULL) { (void)printf("XLL docs: missing export %s\n", example->proc); return 0; }
    const XLOPER12 *value = function(example->a, example->b);
    if (value == NULL) { return 0; }
    int written = -1;
    if (index < 3 && value->xltype == xltypeNum) {
        written = snprintf(line, capacity, "%s = %.12g", example->formula, value->val.num);
    } else if (index == 3 && value->xltype == xltypeErr && value->val.err == xlerrNum) {
        written = snprintf(line, capacity, "%s = #NUM!", example->formula);
    }
    return written >= 0 && (size_t)written < capacity;
}

static int doc_line(FILE *file, char *line, size_t capacity) {
    line[0] = '\0';
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    size_t length = strlen(line);
    if (length == 0 || (line[length - 1] != '\n' && !feof(file))) { return 0; }
    size_t end = strcspn(line, "\r\n");
    if (end >= capacity) { return 0; }
    line[end] = '\0'; return 1;
}

static unsigned doc_output(FILE *file, HMODULE module, unsigned *number) {
    char actual[256]; char expected[256];
    /* Given a changed example line, report its document line and both values. */
    for (size_t i = 0; i < sizeof doc_examples / sizeof doc_examples[0]; ++i) {
        ++*number;
        if (!doc_example(module, i, actual, sizeof actual)) {
            (void)printf("XLL docs: example %u returned an unexpected type or error\n", (unsigned)i + 1); return 1;
        }
        (void)puts(actual);
        if (!doc_line(file, expected, sizeof expected) || strcmp(actual, expected) != 0) {
            (void)printf("XLL docs: line %u differs: expected [%s], got [%s]\n", *number, actual, expected); return 1;
        }
    }
    ++*number;
    if (!doc_line(file, expected, sizeof expected) || strcmp(expected, "```") != 0) {
        (void)printf("XLL docs: line %u: expected closing fence, got [%s]\n", *number, expected); return 1;
    }
    return 0;
}

static unsigned doc_scan(FILE *file, HMODULE module) {
    unsigned seen[sizeof documented_ids / sizeof documented_ids[0]] = {0};
    unsigned number = 0; unsigned blocks = 0; unsigned differences = 0; char line[2048];
    while (doc_line(file, line, sizeof line)) {
        ++number;
        for (size_t i = 0; i < sizeof documented_ids / sizeof documented_ids[0]; ++i) {
            if (strncmp(line, documented_ids[i], strlen(documented_ids[i])) == 0) { ++seen[i]; }
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") != 0) { continue; }
        ++blocks; ++number;
        if (!doc_line(file, line, sizeof line) || strcmp(line, "```text") != 0) {
            (void)printf("XLL docs: line %u: expected text fence, got [%s]\n", number, line); return 1;
        }
        differences += doc_output(file, module, &number);
        if (differences != 0) { return differences; }
    }
    if (!feof(file) || ferror(file)) { (void)puts("XLL docs: unreadable or overlong line"); ++differences; }
    if (blocks != 1) { (void)printf("XLL docs: expected one example block, found %u\n", blocks); ++differences; }
    for (size_t i = 0; i < sizeof documented_ids / sizeof documented_ids[0]; ++i) {
        if (seen[i] != 1) { (void)printf("XLL docs: expected one function row %s found %u\n", documented_ids[i], seen[i]); ++differences; }
    }
    return differences;
}

unsigned xll_docs(HMODULE module);
unsigned xll_docs(HMODULE module) {
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { (void)puts("XLL docs: cannot open docs/excel-xll.md"); return 1; }
    unsigned differences = doc_scan(file, module);
    if (fclose(file) != 0) { ++differences; }
    return differences;
}

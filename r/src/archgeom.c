/* .Call glue between R and the C library of the repository (header ricemath_archgeom.h).
 * One entry point takes a call number and a flat numeric vector; the R code gives each
 * function its own name, argument checks and result names. */
#include <math.h>
#include <string.h>

#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>

#include "ricemath_archgeom.h"

#define NEED(k) do { if (n != (size_t)(k)) { return -1; } } while (0)
#define ONE(v) do { if (st == 0) { out[0] = (double)(v); *nout = 1U; } } while (0)
#define HIPV(r) do { \
    out[0] = (r).plan_length; out[1] = (r).length; out[2] = (r).pitch; \
    out[3] = (r).plan_angle; out[4] = (r).dihedral; *nout = 5U; } while (0)
#define POLY(r) do { \
    out[0] = (r).area; out[1] = (r).signed_area; out[2] = (r).perimeter; \
    out[3] = (r).cx; out[4] = (r).cy; *nout = 5U; } while (0)

#define T double
#define F(name) rm_archgeom_##name
#define SR(name) rm_archgeom_##name
#define DISPATCH dispatch_f64
#include "dispatch.inc"
#undef T
#undef F
#undef SR
#undef DISPATCH

#define T float
#define F(name) rm_archgeom_##name##_f32
#define SR(name) rm_archgeom_##name##_f32
#define DISPATCH dispatch_f32
#include "dispatch.inc"
#undef T
#undef F
#undef SR
#undef DISPATCH

static SEXP text_or_empty(const char *text)
{
    return mkString(text != NULL ? text : "");
}

/* Returns list(status, values, field, reason). Wrong argument shape is an R error. */
static SEXP ag_call(SEXP id, SEXP args, SEXP single)
{
    double out[8192];
    size_t nout = 0;
    int status;
    SEXP result;
    SEXP values;
    SEXP names;
    rm_archgeom_error_detail detail;
    if (TYPEOF(args) != REALSXP || TYPEOF(id) != INTSXP || LENGTH(id) != 1 ||
        TYPEOF(single) != LGLSXP || LENGTH(single) != 1) {
        error("internal call has wrong argument types");
    }
    (void)memset(&detail, 0, sizeof detail);
    (void)memset(out, 0, sizeof out);
    detail.field[sizeof detail.field - 1U] = '\0';
    if (LOGICAL(single)[0] != 0) {
        status = dispatch_f32(INTEGER(id)[0], REAL(args), (size_t)XLENGTH(args), out, &nout,
                              &detail);
    } else {
        status = dispatch_f64(INTEGER(id)[0], REAL(args), (size_t)XLENGTH(args), out, &nout,
                              &detail);
    }
    if (status < 0) {
        error("wrong number or shape of arguments");
    }
    PROTECT(result = allocVector(VECSXP, 4));
    PROTECT(values = allocVector(REALSXP, (R_xlen_t)nout));
    if (nout > 0U) {
        (void)memcpy(REAL(values), out, nout * sizeof(double));
    }
    SET_VECTOR_ELT(result, 0, ScalarInteger(status));
    SET_VECTOR_ELT(result, 1, values);
    SET_VECTOR_ELT(result, 2, text_or_empty(detail.field));
    SET_VECTOR_ELT(result, 3, text_or_empty(detail.reason));
    PROTECT(names = allocVector(STRSXP, 4));
    SET_STRING_ELT(names, 0, mkChar("status"));
    SET_STRING_ELT(names, 1, mkChar("values"));
    SET_STRING_ELT(names, 2, mkChar("field"));
    SET_STRING_ELT(names, 3, mkChar("reason"));
    setAttrib(result, R_NamesSymbol, names);
    UNPROTECT(3);
    return result;
}

static SEXP ag_version(void)
{
    return text_or_empty(rm_archgeom_version());
}

static SEXP ag_kind_name(SEXP code)
{
    if (TYPEOF(code) != INTSXP || LENGTH(code) != 1) {
        error("internal call has wrong argument types");
    }
    return text_or_empty(rm_archgeom_error_kind_name(INTEGER(code)[0]));
}

SEXP ag_propagate(SEXP index, SEXP nominal, SEXP deviation, SEXP corr, SEXP nout, SEXP single);
SEXP ag_note_text(SEXP note);

static const R_CallMethodDef call_methods[] = {
    {"ag_propagate", (DL_FUNC)&ag_propagate, 6},
    {"ag_note_text", (DL_FUNC)&ag_note_text, 1},
    {"ag_call", (DL_FUNC)&ag_call, 3},
    {"ag_version", (DL_FUNC)&ag_version, 0},
    {"ag_kind_name", (DL_FUNC)&ag_kind_name, 1},
    {NULL, NULL, 0}
};

void R_init_archgeom(DllInfo *info);

void R_init_archgeom(DllInfo *info)
{
    (void)R_registerRoutines(info, NULL, call_methods, NULL, NULL);
    (void)R_useDynamicSymbols(info, FALSE);
}

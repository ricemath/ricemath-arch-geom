/* .Call glue for the _propagate exports of the C library (header
 * ricemath_arch_geom_uncertain.h). The R code gives the function index (the position in
 * the list below), nominal values, deviations, an optional correlation matrix and the
 * number of outputs; this file calls the export and returns plain vectors. */
#include <string.h>

#include <R.h>
#include <Rinternals.h>

#include "ricemath_arch_geom_uncertain.h"

#define LIST(X) \
    X(pitch_angle) X(pitch_from_angle) X(slope_factor) X(rafter_length) X(hip_valley) \
    X(hip_valley_at_corner) X(roof_surface_area) X(gable_end_area) X(prismoidal_volume) \
    X(average_end_area_volume) X(frustum_volume) X(cone_frustum_volume) \
    X(spherical_cap_volume) X(arc_from_chord_rise) X(arc_from_radius_angle) X(stair_layout) \
    X(spiral_stair_layout) X(ramp_layout) X(curved_ramp_slopes) X(resultant_slope) \
    X(shadow_angles) X(overhang_shade) X(overhang_projection) X(fin_shade) \
    X(finite_overhang_shade) X(overhang_fins_shade) X(rafter_cuts) X(winder_tread) \
    X(flight_clear_height) X(winder_clear_height) X(headroom_opening_start) X(stair_landings)

typedef int32_t (*fn64)(const rm_measured *, const double *, rm_measured_out *, double *,
                        rm_archgeom_error_detail *);
typedef int32_t (*fn32)(const rm_measured_f32 *, const float *, rm_measured_out_f32 *, float *,
                        rm_archgeom_error_detail *);

#define X64(n) rm_arch_geom_##n##_propagate,
#define X32(n) rm_arch_geom_##n##_propagate_f32,
static const fn64 table64[] = {LIST(X64)};
static const fn32 table32[] = {LIST(X32)};
#define COUNT (sizeof table64 / sizeof table64[0])

#define MAXIN 16
#define MAXOUT 16

static SEXP text_of(const char *text)
{
    return mkString(text != NULL ? text : "");
}

/* Returns list(status, field, reason, value, std_dev, note, gradient). */
SEXP ag_propagate(SEXP index, SEXP nominal, SEXP deviation, SEXP corr, SEXP nout_, SEXP single)
{
    rm_measured in64[MAXIN];
    rm_measured_f32 in32[MAXIN];
    rm_measured_out o64[MAXOUT];
    rm_measured_out_f32 o32[MAXOUT];
    double g64[MAXIN * MAXOUT];
    float g32[MAXIN * MAXOUT];
    double c64[MAXIN * MAXIN];
    float c32[MAXIN * MAXIN];
    rm_archgeom_error_detail detail;
    int status;
    int k;
    int i;
    int n;
    int m;
    int use32;
    SEXP result, value, dev, note, grad;
    if (TYPEOF(index) != INTSXP || LENGTH(index) != 1 || TYPEOF(nominal) != REALSXP ||
        TYPEOF(deviation) != REALSXP || LENGTH(deviation) != LENGTH(nominal) ||
        TYPEOF(nout_) != INTSXP || LENGTH(nout_) != 1 || TYPEOF(single) != LGLSXP ||
        LENGTH(single) != 1) {
        error("internal call has wrong argument types");
    }
    k = INTEGER(index)[0];
    n = LENGTH(nominal);
    m = INTEGER(nout_)[0];
    use32 = LOGICAL(single)[0] != 0;
    if (k < 0 || (size_t)k >= COUNT || n < 1 || n > MAXIN || m < 1 || m > MAXOUT) {
        error("internal call has wrong argument values");
    }
    if (corr != R_NilValue && (TYPEOF(corr) != REALSXP || LENGTH(corr) != n * n)) {
        error("internal call has wrong correlation");
    }
    (void)memset(&detail, 0, sizeof detail);
    (void)memset(o64, 0, sizeof o64);
    (void)memset(o32, 0, sizeof o32);
    (void)memset(g64, 0, sizeof g64);
    (void)memset(g32, 0, sizeof g32);
    for (i = 0; i < n; i++) {
        in64[i].value = REAL(nominal)[i];
        in64[i].std_dev = REAL(deviation)[i];
        in32[i].value = (float)REAL(nominal)[i];
        in32[i].std_dev = (float)REAL(deviation)[i];
    }
    if (corr != R_NilValue) {
        for (i = 0; i < n * n; i++) {
            c64[i] = REAL(corr)[i];
            c32[i] = (float)REAL(corr)[i];
        }
    }
    if (use32) {
        status = table32[k](in32, corr == R_NilValue ? NULL : c32, o32, g32, &detail);
    } else {
        status = table64[k](in64, corr == R_NilValue ? NULL : c64, o64, g64, &detail);
    }
    PROTECT(result = allocVector(VECSXP, 7));
    PROTECT(value = allocVector(REALSXP, m));
    PROTECT(dev = allocVector(REALSXP, m));
    PROTECT(note = allocVector(INTSXP, m));
    PROTECT(grad = allocVector(REALSXP, m * n));
    for (i = 0; i < m; i++) {
        REAL(value)[i] = use32 ? (double)o32[i].value : o64[i].value;
        REAL(dev)[i] = use32 ? (double)o32[i].std_dev : o64[i].std_dev;
        INTEGER(note)[i] = use32 ? o32[i].note : o64[i].note;
    }
    for (i = 0; i < m * n; i++) {
        REAL(grad)[i] = use32 ? (double)g32[i] : g64[i];
    }
    detail.field[sizeof detail.field - 1U] = '\0';
    SET_VECTOR_ELT(result, 0, ScalarInteger(status));
    SET_VECTOR_ELT(result, 1, text_of(detail.field));
    SET_VECTOR_ELT(result, 2, text_of(detail.reason));
    SET_VECTOR_ELT(result, 3, value);
    SET_VECTOR_ELT(result, 4, dev);
    SET_VECTOR_ELT(result, 5, note);
    SET_VECTOR_ELT(result, 6, grad);
    UNPROTECT(5);
    return result;
}

SEXP ag_note_text(SEXP note)
{
    if (TYPEOF(note) != INTSXP || LENGTH(note) != 1) {
        error("internal call has wrong argument types");
    }
    return text_of(rm_arch_geom_note_text(INTEGER(note)[0]));
}

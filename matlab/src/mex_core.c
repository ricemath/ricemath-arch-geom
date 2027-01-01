/*
 * MEX gateway over the C library of ricemath-arch-geom.
 *
 * One translation unit. The first argument is a command ("version", "functions") or the name of
 * a bound function; the other arguments are real full double or single arrays. A scalar argument
 * broadcasts; all other arguments must have the same size. The table of functions is generated
 * by tools/matlab/gen_mex.py. Copyright (c) 2026 Kevin J. Rice
 */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_archgeom.h"
#include "ricemath_arch_geom_uncertain.h"
#include "ricemath_archgeom_mex_table.h"

#define RM_MAX_ARGS 13U
#define RM_MAX_OUT 13U
#define RM_MAX_UNC_IN 9U
#define RM_MAX_UNC_GRAD 128U
#define RM_ID_PREFIX "ricemath:archgeom:"

typedef struct {
    const mxArray *arg[RM_MAX_ARGS];
    size_t stride[RM_MAX_ARGS];
    size_t nargs;
    size_t count;
    int single;
    mwSize ndims;
    const mwSize *dims;
    int shape;
    size_t lengths[RM_MAX_ARGS];
    const void *data[RM_MAX_ARGS];
    const double *holes64[64];
    const float *holes32[64];
    size_t hole_lens[64];
} rm_job;

static const rm_mex_entry *rm_find(const char *name)
{
    const rm_mex_entry *found = NULL;
    for (size_t i = 0; i < RM_MEX_TABLE_LEN; i++) {
        if (strcmp(rm_mex_table[i].name, name) == 0) {
            found = &rm_mex_table[i];
        }
    }
    return found;
}

/* Kinds 6 (bad std_dev) and 8 (no usable output) come from the uncertainty calls only. */
static const char *rm_kind_name(int32_t code)
{
    const int32_t kind = code & 255;
    if (kind == RM_ARCH_GEOM_BAD_STD_DEV) {
        return "invalid_input";
    }
    if (kind == RM_ARCH_GEOM_BAD_CORRELATION) {
        return "bad_correlation";
    }
    if (kind == RM_ARCH_GEOM_UNAVAILABLE) {
        return "unavailable";
    }
    return rm_archgeom_error_kind_name(code);
}

static mxArray *rm_error(int32_t code, const rm_archgeom_error_detail *d)
{
    const char *fields[] = {"status", "kind_name", "field", "reason"};
    mxArray *err = mxCreateStructMatrix(1, 1, 4, fields);
    mxSetField(err, 0, "status", mxCreateDoubleScalar((double)code));
    mxSetField(err, 0, "kind_name", mxCreateString(rm_kind_name(code)));
    mxSetField(err, 0, "field", mxCreateString(d->field));
    mxSetField(err, 0, "reason", mxCreateString(d->reason));
    const char *numbers[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t integers[] = {d->expected, d->found, d->index};
    for (size_t k = 0; k < 5U; k++) {
        if ((d->set & (1U << k)) != 0U) {
            mxArray *value;
            if (k < 3U) {
                value = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
                *(uint64_t *)mxGetData(value) = integers[k];
            } else {
                value = mxCreateDoubleScalar(k == 3U ? d->expected_value : d->found_value);
            }
            const int field = mxAddField(err, numbers[k]);
            mxSetFieldByNumber(err, 0, field, value);
        }
    }
    return err;
}

static void rm_check_arg(const mxArray *arg)
{
    if ((!mxIsDouble(arg) && !mxIsSingle(arg)) || mxIsComplex(arg) || mxIsSparse(arg)) {
        mexErrMsgIdAndTxt(RM_ID_PREFIX "invalid_input",
                          "arguments must be real full double or single arrays");
    }
}

static int rm_same_dims(const mxArray *arg, const rm_job *job)
{
    int same = mxGetNumberOfDimensions(arg) == job->ndims;
    if (same) {
        const mwSize *dims = mxGetDimensions(arg);
        for (mwSize d = 0; d < job->ndims; d++) {
            same = same && dims[d] == job->dims[d];
        }
    }
    return same;
}

static int rm_vector_shape(const mxArray *arg)
{
    const size_t rows = mxGetM(arg);
    const size_t columns = mxGetN(arg);
    return mxGetNumberOfDimensions(arg) == 2U &&
           (rows == 1U || columns == 1U || (rows == 0U && columns == 0U));
}

static size_t rm_vector(const mxArray *arg, int single)
{
    rm_check_arg(arg);
    const size_t n = mxGetNumberOfElements(arg);
    if (mxIsSingle(arg) != single) {
        mexErrMsgIdAndTxt(RM_ID_PREFIX "invalid_input", "mixed double and single arguments");
    }
    if (!rm_vector_shape(arg)) {
        mexErrMsgIdAndTxt(RM_ID_PREFIX "size", "expected a vector");
    }
    return n;
}

static const void *rm_data(const mxArray *arg, int single)
{
    static const double zero64 = 0.0;
    static const float zero32 = 0.0F;
    const void *zero = single ? (const void *)&zero32 : (const void *)&zero64;
    return mxGetNumberOfElements(arg) != 0U ? mxGetData(arg) : zero;
}

static void rm_holes_plan(rm_job *job, const mxArray *holes)
{
    const size_t n = mxGetNumberOfElements(holes);
    if (!mxIsCell(holes) || n > 64U || !rm_vector_shape(holes)) {
        mexErrMsgIdAndTxt(RM_ID_PREFIX "size", "holes must be a cell vector of at most 64 rings");
    }
    for (size_t k = 0; k < n; k++) {
        const mxArray *ring = mxGetCell(holes, (mwIndex)k);
        if (ring == NULL) {
            mexErrMsgIdAndTxt(RM_ID_PREFIX "invalid_input", "missing hole ring");
            return;
        }
        const size_t len = rm_vector(ring, job->single);
        if (len % 2U != 0U) {
            mexErrMsgIdAndTxt(RM_ID_PREFIX "size", "hole coordinates must be pairs");
        }
        job->hole_lens[k] = len / 2U;
        job->holes64[k] = rm_data(ring, 0);
        job->holes32[k] = rm_data(ring, 1);
    }
    job->lengths[1] = n;
    job->data[1] = job->single ? (const void *)job->holes32 : (const void *)job->holes64;
    job->data[2] = job->hole_lens;
}

static void rm_shape_arg(rm_job *job, const mxArray *arg, size_t k)
{
    const size_t n = rm_vector(arg, job->single);
    const int slice = k == 0U || (job->shape == 5 && k == 1U);
    const size_t prism_len = k == 0U ? 6U : 3U;
    if ((!slice && n != 1U) || (job->shape != 4 && k == 0U && n % 2U != 0U) ||
        (job->shape == 5 && n != prism_len)) {
        mexErrMsgIdAndTxt(RM_ID_PREFIX "size", "incorrect argument length");
    }
    job->lengths[k] = n;
    job->data[k] = rm_data(arg, job->single);
}

static void rm_shape_plan(rm_job *job, const mxArray *const *args, const rm_mex_entry *entry)
{
    static const mwSize dims[2] = {1, 1};
    job->single = mxIsSingle(args[0]);
    job->shape = entry->shape;
    job->nargs = entry->nargs;
    job->count = 1;
    job->ndims = 2;
    job->dims = dims;
    for (size_t k = 0; k < entry->nargs; k++) {
        if (entry->shape == 3 && k == 1U) {
            rm_holes_plan(job, args[k]);
        } else {
            rm_shape_arg(job, args[k], k);
        }
    }
    if (entry->shape == 4) {
        const double columns = mxGetScalar(args[1]);
        if (!isfinite(columns) || columns < 0.0 || columns >= (double)SIZE_MAX ||
            floor(columns) != columns) {
            mexErrMsgIdAndTxt(RM_ID_PREFIX "invalid_input", "columns must be an integer count");
        }
    }
}

static void rm_plan(rm_job *job, const mxArray *const *args, size_t nargs)
{
    size_t lead = 0;
    job->shape = 0;
    job->nargs = nargs;
    job->single = 0;
    for (size_t k = 0; k < nargs; k++) {
        rm_check_arg(args[k]);
        job->arg[k] = args[k];
        job->single = job->single || mxIsSingle(args[k]);
        if (mxGetNumberOfElements(args[k]) != 1U && mxGetNumberOfElements(args[lead]) == 1U) {
            lead = k;
        }
    }
    job->ndims = mxGetNumberOfDimensions(args[lead]);
    job->dims = mxGetDimensions(args[lead]);
    job->count = mxGetNumberOfElements(args[lead]);
    for (size_t k = 0; k < nargs; k++) {
        const int scalar = mxGetNumberOfElements(args[k]) == 1U;
        job->stride[k] = scalar ? 0U : 1U;
        if (mxIsSingle(args[k]) != job->single) {
            mexErrMsgIdAndTxt(RM_ID_PREFIX "invalid_input",
                              "mixed double and single arguments");
        }
        if (!scalar && !rm_same_dims(args[k], job)) {
            mexErrMsgIdAndTxt(RM_ID_PREFIX "size", "arguments have different sizes");
        }
    }
}

static int32_t rm_eval64(const rm_mex_entry *entry, const rm_job *job, size_t i, double *vals, rm_archgeom_error_detail *detail)
{
    const void *in[RM_MAX_ARGS] = {NULL};
    double out[RM_MAX_OUT] = {0.0};
    for (size_t k = 0; k < job->nargs; k++) {
        if (job->shape != 0) {
            in[k] = job->data[k];
        } else {
            const double *data = mxGetData(job->arg[k]);
            in[k] = data + i * job->stride[k];
        }
    }
    if (job->shape == 3) {
        in[2] = job->data[2];
    }
    const int32_t code = entry->call64(in, job->lengths, out, detail);
    if (code != 0) {
        return code;
    }
    for (size_t k = 0; k < entry->nout; k++) {
        vals[k] = out[k];
    }
    return 0;
}

static int32_t rm_eval32(const rm_mex_entry *entry, const rm_job *job, size_t i, double *vals, rm_archgeom_error_detail *detail)
{
    const void *in[RM_MAX_ARGS] = {NULL};
    float out[RM_MAX_OUT] = {0.0F};
    for (size_t k = 0; k < job->nargs; k++) {
        if (job->shape != 0) {
            in[k] = job->data[k];
        } else {
            const float *data = mxGetData(job->arg[k]);
            in[k] = data + i * job->stride[k];
        }
    }
    if (job->shape == 3) {
        in[2] = job->data[2];
    }
    const int32_t code = entry->call32(in, job->lengths, out, detail);
    if (code != 0) {
        return code;
    }
    for (size_t k = 0; k < entry->nout; k++) {
        vals[k] = (double)out[k];
    }
    return 0;
}

static void rm_store(mxArray *const *outs, size_t nout, int single, size_t i, const double *vals)
{
    for (size_t k = 0; k < nout; k++) {
        if (single) {
            float *data = mxGetData(outs[k]);
            data[i] = (float)vals[k];
        } else {
            double *data = mxGetData(outs[k]);
            data[i] = vals[k];
        }
    }
}

static mxArray *rm_pack(const rm_mex_entry *entry, mxArray *const *outs)
{
    if (!entry->is_struct) {
        return outs[0];
    }
    const char *names[RM_MAX_OUT];
    for (size_t k = 0; k < entry->nout; k++) {
        names[k] = entry->fields[k];
    }
    mxArray *result = mxCreateStructMatrix(1, 1, (int)entry->nout, names);
    for (size_t k = 0; k < entry->nout; k++) {
        mxSetFieldByNumber(result, 0, (int)k, outs[k]);
    }
    return result;
}

/* Variable-length results use dedicated buffers instead of the scalar broadcast path. */
static mxArray *rm_buffers(const rm_mex_entry *entry, const mxArray *const *args, mxArray **err)
{
    const int single = mxIsSingle(args[0]);
    double v[13] = {0};
    for (size_t i = 0; i < entry->nargs; ++i) {
        rm_check_arg(args[i]);
        if (mxGetNumberOfElements(args[i]) != 1 || mxIsSingle(args[i]) != single) {
            mexErrMsgIdAndTxt(RM_ID_PREFIX "size", "buffer calls need scalar inputs of one type");
        }
        v[i] = mxGetScalar(args[i]);
    }
    rm_archgeom_error_detail detail = {0};
    int32_t code = 0;
    mxArray *result;
    const mxClassID cls = single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    if (strcmp(entry->name, "hip_roof_framing") == 0) {
        rm_archgeom_rafter_group groups[1024] = {{0}};
        rm_archgeom_rafter_group_f32 narrow[1024] = {{0}};
        size_t written = 0;
        code = single ? rm_archgeom_hip_roof_framing_f32((float)v[0],(float)v[1],(float)v[2],(float)v[3],narrow,1024,&written,&detail)
                      : rm_archgeom_hip_roof_framing(v[0],v[1],v[2],v[3],groups,1024,&written,&detail);
        const char *fields[] = {"kind","count","length"};
        result = mxCreateStructMatrix(1,1,3,fields);
        if (code == 0) {
            for (int k=0; k<3; ++k) {
                mxArray *values = mxCreateNumericMatrix(1,written,cls,mxREAL);
                for (size_t i=0; i<written; ++i) {
                    if (single) {
                        float value = k == 0 ? (float)narrow[i].kind : k == 1 ? (float)narrow[i].count : narrow[i].length;
                        ((float *)mxGetData(values))[i] = value;
                    } else {
                        double value = k == 0 ? (double)groups[i].kind : k == 1 ? (double)groups[i].count : groups[i].length;
                        ((double *)mxGetData(values))[i] = value;
                    }
                }
                mxSetFieldByNumber(result,0,k,values);
            }
        }
    } else {
        if (!isfinite(v[9]) || !isfinite(v[10]) || v[9] < 0 || v[10] < 0 ||
            v[9] > 4294967295.0 || v[10] > 4294967295.0 || floor(v[9]) != v[9] || floor(v[10]) != v[10]) {
            mexErrMsgIdAndTxt(RM_ID_PREFIX "invalid_input", "grid counts must be whole u32 values");
        }
        const uint32_t columns = (uint32_t)v[9];
        const uint32_t rows = (uint32_t)v[10];
        const uint64_t count = (uint64_t)columns * rows;
        if (count > 8191) { mexErrMsgIdAndTxt(RM_ID_PREFIX "size", "at most 8191 window cells"); }
        const char *fields[] = {"cells","total"};
        result = mxCreateStructMatrix(1,1,2,fields);
        mxArray *cells = mxCreateNumericMatrix(1,(size_t)count,cls,mxREAL);
        mxArray *total = mxCreateNumericMatrix(1,1,cls,mxREAL);
        rm_archgeom_finite_overhang plate = {v[0],v[1],v[2],v[3]};
        rm_archgeom_finite_overhang_f32 plate32 = {(float)v[0],(float)v[1],(float)v[2],(float)v[3]};
        rm_archgeom_window_grid grid = {v[5],v[6],v[7],v[8],columns,rows};
        rm_archgeom_window_grid_f32 grid32 = {(float)v[5],(float)v[6],(float)v[7],(float)v[8],columns,rows};
        float empty32 = 0; double empty64 = 0;
        void *data = count == 0 ? (single ? (void *)&empty32 : (void *)&empty64) : mxGetData(cells);
        code = single ? rm_archgeom_window_grid_shade_f32(&plate32,(float)v[4],&grid32,(float)v[11],(float)v[12],data,(size_t)count,mxGetData(total),&detail)
                      : rm_archgeom_window_grid_shade(&plate,v[4],&grid,v[11],v[12],data,(size_t)count,mxGetData(total),&detail);
        mxSetField(result,0,"cells",cells); mxSetField(result,0,"total",total);
    }
    if (code != 0) {
        mxDestroyArray(result); mxDestroyArray(*err); *err = rm_error(code,&detail);
        return mxCreateDoubleMatrix(0,0,mxREAL);
    }
    return result;
}


static int rm_is_polygon_tool(const char *name)
{
    return strncmp(name, "polygon_clip_", 13) == 0 || strcmp(name, "polygon_offset") == 0 ||
           strcmp(name, "polygon_triangulate") == 0;
}

/* Reads a real scalar of the same class as the ring; any other shape is a size error. */
static const void *rm_tool_scalar(const mxArray *arg, int single, size_t need)
{
    const size_t n = rm_vector(arg, single);
    if (n != need) {
        mexErrMsgIdAndTxt(RM_ID_PREFIX "size", "incorrect argument length");
    }
    return rm_data(arg, single);
}

/* One call of a polygon tool; the C call gets buffers from mxMalloc and is retried once with
 * the needed length. The error struct never leaves a C callback: only C codes are returned. */
static int32_t rm_tool_run(const char *name, int single, const void *const *in, const size_t *len,
                           size_t cap, void **buf, size_t *count, rm_archgeom_error_detail *detail)
{
    const size_t w = single ? sizeof(float) : sizeof(double);
    const size_t n = len[0];
    size_t k = (cap == 0U ? 1U : cap);
    int32_t code = 0;
    for (int attempt = 0; attempt < 2; attempt++) {
        *count = 0U;
        const size_t ints = 3U * k;
        void *out = mxMalloc(2U * k * w + 1U);
        void *a = mxMalloc(2U * k * w + 1U);
        void *b = mxMalloc(2U * k * w + 1U);
        size_t *tri = mxMalloc(ints * sizeof(size_t) + 1U);
        size_t *scratch = mxMalloc(k * sizeof(size_t) + 1U);
        if (strcmp(name, "polygon_clip_half_plane") == 0) {
            code = single ? rm_archgeom_polygon_clip_half_plane_f32(in[0], n, in[1], in[2], out, k, count, detail)
                          : rm_archgeom_polygon_clip_half_plane(in[0], n, in[1], in[2], out, k, count, detail);
        } else if (strcmp(name, "polygon_clip_convex") == 0) {
            code = single ? rm_archgeom_polygon_clip_convex_f32(in[0], n, in[1], len[1], out, k, a, k, b, k, count, detail)
                          : rm_archgeom_polygon_clip_convex(in[0], n, in[1], len[1], out, k, a, k, b, k, count, detail);
        } else if (strcmp(name, "polygon_offset") == 0) {
            code = single ? rm_archgeom_polygon_offset_f32(in[0], n, *(const float *)in[1], *(const float *)in[2], out, k, count, detail)
                          : rm_archgeom_polygon_offset(in[0], n, *(const double *)in[1], *(const double *)in[2], out, k, count, detail);
        } else {
            code = single ? rm_archgeom_polygon_triangulate_f32(in[0], n, tri, k, scratch, k, count, detail)
                          : rm_archgeom_polygon_triangulate(in[0], n, tri, k, scratch, k, count, detail);
        }
        if (code == 0 || attempt == 1 || *count <= k || *count > 100000000U) {
            *buf = (strcmp(name, "polygon_triangulate") == 0) ? (void *)tri : out;
            return code;
        }
        k = *count;
        mxFree(out); mxFree(a); mxFree(b); mxFree(tri); mxFree(scratch);
    }
    return code;
}

static mxArray *rm_polygon_tool(const rm_mex_entry *entry, const mxArray *const *args, mxArray **err)
{
    const int single = mxIsSingle(args[0]);
    const void *in[3] = {NULL};
    size_t len[3] = {0};
    for (size_t k = 0; k < entry->nargs; k++) {
        rm_check_arg(args[k]);
        const int scalar = k >= 1U && (strcmp(entry->name, "polygon_offset") == 0);
        len[k] = scalar ? 1U : rm_vector(args[k], single);
        if (scalar) {
            if (mxGetNumberOfElements(args[k]) != 1U || mxIsSingle(args[k]) != single) {
                mexErrMsgIdAndTxt(RM_ID_PREFIX "size", "incorrect argument length");
            }
            in[k] = mxGetData(args[k]);
        } else {
            in[k] = rm_data(args[k], single);
        }
    }
    if (len[0] % 2U != 0U) {
        mexErrMsgIdAndTxt(RM_ID_PREFIX "size", "incorrect argument length");
    }
    if (strcmp(entry->name, "polygon_clip_half_plane") == 0) {
        in[1] = rm_tool_scalar(args[1], single, 2U);
        in[2] = rm_tool_scalar(args[2], single, 2U);
    } else if (strcmp(entry->name, "polygon_clip_convex") == 0) {
        if (len[1] % 2U != 0U) {
            mexErrMsgIdAndTxt(RM_ID_PREFIX "size", "incorrect argument length");
        }
        len[1] /= 2U;
    }
    len[0] /= 2U;
    const int tri = strcmp(entry->name, "polygon_triangulate") == 0;
    size_t cap = 2U * len[0] + len[1] * 2U + 8U;
    if (tri) {
        cap = len[0] + 8U;
    }
    void *buf = NULL;
    size_t count = 0;
    rm_archgeom_error_detail detail = {0};
    const int32_t code = rm_tool_run(entry->name, single, in, len, cap, &buf, &count, &detail);
    if (code != 0) {
        mxDestroyArray(*err);
        *err = rm_error(code, &detail);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    if (tri) {
        mxArray *result = mxCreateDoubleMatrix(count, 3, mxREAL);
        double *data = mxGetData(result);
        const size_t *idx = buf;
        for (size_t t = 0; t < count; t++) {
            for (size_t c = 0; c < 3U; c++) {
                data[c * count + t] = (double)idx[3U * t + c] + 1.0;
            }
        }
        return result;
    }
    mxArray *result = mxCreateNumericMatrix(1, 2U * count, single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    if (count != 0U) {
        memcpy(mxGetData(result), buf, 2U * count * (single ? sizeof(float) : sizeof(double)));
    }
    return result;
}

/* An argument that is not a number: the numeric path found it first. */
static int rm_has_record(const mxArray *const *args, size_t n)
{
    int found = 0;
    for (size_t k = 0; k < n; k++) {
        if (!mxIsDouble(args[k]) && !mxIsSingle(args[k]) && mxIsStruct(args[k])) {
            found = 1;
        }
    }
    return found;
}

#define RM_RECORD_TEXT "an uncertain input must be a scalar struct with the fields value and std_dev"

static double rm_unc_number(const mxArray *arg, int *single, int first)
{
    rm_check_arg(arg);
    if (mxGetNumberOfElements(arg) != 1U) {
        mexErrMsgIdAndTxt(RM_ID_PREFIX "size", "uncertain calls need scalar arguments");
    }
    if (!first && mxIsSingle(arg) != *single) {
        mexErrMsgIdAndTxt(RM_ID_PREFIX "invalid_input", "mixed double and single arguments");
    }
    *single = mxIsSingle(arg);
    return mxGetScalar(arg);
}

static void rm_unc_read(const mxArray *arg, size_t k, double *v, double *s, int *single)
{
    const int first = k == 0U;
    if (mxIsStruct(arg)) {
        const mxArray *value = mxGetNumberOfElements(arg) == 1U ? mxGetField(arg, 0, "value") : NULL;
        const mxArray *dev = mxGetNumberOfElements(arg) == 1U ? mxGetField(arg, 0, "std_dev") : NULL;
        if (value == NULL || dev == NULL) {
            mexErrMsgIdAndTxt(RM_ID_PREFIX "invalid_input", RM_RECORD_TEXT);
            return;
        }
        v[k] = rm_unc_number(value, single, first);
        s[k] = rm_unc_number(dev, single, 0);
    } else {
        v[k] = rm_unc_number(arg, single, first);
        s[k] = 0.0;
    }
}

/* Array forms: the plain call takes arrays, so the uncertain call takes the same arrays. Each is a
 * number array (exact inputs) or a struct array with the fields value and std_dev. */
static void rm_unc_read_array(const mxArray *arg, size_t want, size_t at, double *v, double *s,
                              int *single)
{
    if (mxGetNumberOfElements(arg) != want) {
        mexErrMsgIdAndTxt(RM_ID_PREFIX "size", "an array argument has the wrong number of elements");
    }
    for (size_t i = 0; i < want; i++) {
        if (mxIsStruct(arg)) {
            const mxArray *value = mxGetField(arg, i, "value");
            const mxArray *dev = mxGetField(arg, i, "std_dev");
            if (value == NULL || dev == NULL) {
                mexErrMsgIdAndTxt(RM_ID_PREFIX "invalid_input", RM_RECORD_TEXT);
                return;
            }
            v[at + i] = rm_unc_number(value, single, at + i == 0U);
            s[at + i] = rm_unc_number(dev, single, 0);
        } else {
            rm_check_arg(arg);
            if (at + i != 0U && mxIsSingle(arg) != *single) {
                mexErrMsgIdAndTxt(RM_ID_PREFIX "invalid_input", "mixed double and single arguments");
            }
            *single = mxIsSingle(arg);
            v[at + i] = *single ? (double)((const float *)mxGetData(arg))[i] : mxGetPr(arg)[i];
            s[at + i] = 0.0;
        }
    }
}

static mxArray *rm_unc_scalar(double value, int single)
{
    mxArray *out = mxCreateNumericMatrix(1, 1, single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    rm_store(&out, 1U, single, 0U, &value);
    return out;
}

static mxArray *rm_unc_row(const double *values, size_t n, int single)
{
    mxArray *out = mxCreateNumericMatrix(1, n, single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    for (size_t j = 0; j < n; j++) {
        mxArray *cell = out;
        rm_store(&cell, 1U, single, j, &values[j]);
    }
    return out;
}

static mxArray *rm_unc_group(const rm_mex_entry *entry, mxArray *const *items)
{
    if (!entry->is_struct) {
        return items[0];
    }
    mxArray *group = mxCreateStructMatrix(1, 1, 0, NULL);
    for (size_t k = 0; k < entry->nout_u; k++) {
        const int field = mxAddField(group, entry->out_names[k]);
        mxSetFieldByNumber(group, 0, field, items[k]);
    }
    return group;
}

/* Warnings and the reason map of one finished uncertain call. */
static mxArray *rm_unc_notes(const rm_mex_entry *entry, const int32_t *note)
{
    mxArray *reasons = mxCreateStructMatrix(1, 1, 0, NULL);
    for (size_t k = 0; k < entry->nout_u; k++) {
        const int32_t kind = note[k] & 255;
        const int32_t pos = (note[k] >> 8) - 1;
        const char *input = pos >= 0 && (size_t)pos < entry->nin_u ? entry->in_names[pos] : "";
        char text[256];
        (void)snprintf(text, sizeof text, "%s%s%s", rm_arch_geom_note_text(note[k]),
                       *input != '\0' ? ": input " : "", input);
        if (kind == RM_ARCH_GEOM_NOTE_UNAVAILABLE) {
            const int field = mxAddField(reasons, entry->out_names[k]);
            mxSetFieldByNumber(reasons, 0, field, mxCreateString(text));
        } else if (kind == RM_ARCH_GEOM_NOTE_NEAR_LIMIT) {
            int seen = 0;
            for (size_t j = 0; j < k; j++) {
                seen = seen || note[j] == note[k];
            }
            if (!seen) {
                mexWarnMsgIdAndTxt(RM_ID_PREFIX "near_limit", "%s (output %s)", text,
                                   entry->out_names[k]);
            }
        }
    }
    return reasons;
}

/* Scalar struct inputs mixed with plain numbers: value, std_dev, gradient and the reason map. */
static mxArray *rm_uncertain(const rm_mex_entry *entry, const mxArray *const *args, mxArray **err)
{
    double v[RM_MAX_UNC_IN] = {0.0};
    double s[RM_MAX_UNC_IN] = {0.0};
    double val[RM_MAX_OUT] = {0.0};
    double sd[RM_MAX_OUT] = {0.0};
    double grad[RM_MAX_UNC_GRAD] = {0.0};
    int32_t note[RM_MAX_OUT] = {0};
    int single = 0;
    if (entry->nin_u != entry->nargs) {
        /* truncated_prism_volume: 6 vertex numbers, then 3 heights. */
        rm_unc_read_array(args[0], 6U, 0U, v, s, &single);
        rm_unc_read_array(args[1], 3U, 6U, v, s, &single);
    } else {
        for (size_t k = 0; k < entry->nin_u; k++) {
            rm_unc_read(args[k], k, v, s, &single);
        }
    }
    rm_archgeom_error_detail detail = {0};
    const int32_t code = entry->unc(single, v, s, val, sd, note, grad, &detail);
    if (code != 0) {
        mxDestroyArray(*err);
        *err = rm_error(code, &detail);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    mxArray *values[RM_MAX_OUT] = {NULL};
    mxArray *devs[RM_MAX_OUT] = {NULL};
    mxArray *rows[RM_MAX_OUT] = {NULL};
    for (size_t k = 0; k < entry->nout_u; k++) {
        values[k] = rm_unc_scalar(val[k], single);
        devs[k] = rm_unc_scalar(sd[k], single);
        rows[k] = rm_unc_row(&grad[k * entry->nin_u], entry->nin_u, single);
    }
    const char *names[] = {"value", "std_dev", "gradient", "unavailable"};
    mxArray *result = mxCreateStructMatrix(1, 1, 4, names);
    mxSetFieldByNumber(result, 0, 0, rm_unc_group(entry, values));
    mxSetFieldByNumber(result, 0, 1, rm_unc_group(entry, devs));
    mxSetFieldByNumber(result, 0, 2, rm_unc_group(entry, rows));
    mxSetFieldByNumber(result, 0, 3, rm_unc_notes(entry, note));
    return result;
}

static mxArray *rm_call(const rm_mex_entry *entry, const mxArray *const *args, mxArray **err)
{
    if (entry->unc != NULL && rm_has_record(args, entry->nargs)) {
        return rm_uncertain(entry, args, err);
    }
    if (strcmp(entry->name,"hip_roof_framing") == 0 || strcmp(entry->name,"window_grid_shade") == 0) {
        return rm_buffers(entry,args,err);
    }
    if (rm_is_polygon_tool(entry->name)) {
        return rm_polygon_tool(entry, args, err);
    }
    rm_job job = {0};
    mxArray *outs[RM_MAX_OUT] = {NULL};
    if (entry->shape != 0) {
        rm_shape_plan(&job, args, entry);
    } else {
        rm_plan(&job, args, entry->nargs);
    }
    const mxClassID cls = job.single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    for (size_t k = 0; k < entry->nout; k++) {
        outs[k] = mxCreateNumericArray(job.ndims, job.dims, cls, mxREAL);
    }
    for (size_t i = 0; i < job.count; i++) {
        double vals[RM_MAX_OUT] = {0.0};
        rm_archgeom_error_detail detail;
        const int32_t code = job.single ? rm_eval32(entry, &job, i, vals, &detail) :
                                         rm_eval64(entry, &job, i, vals, &detail);
        if (code != 0) {
            for (size_t k = 0; k < entry->nout; k++) {
                mxDestroyArray(outs[k]);
            }
            mxDestroyArray(*err);
            *err = rm_error(code, &detail);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        rm_store(outs, entry->nout, job.single, i, vals);
    }
    return rm_pack(entry, outs);
}

static mxArray *rm_function_names(void)
{
    mxArray *names = mxCreateCellMatrix(RM_MEX_TABLE_LEN, 1);
    for (size_t i = 0; i < RM_MEX_TABLE_LEN; i++) {
        mxSetCell(names, (mwIndex)i,mxCreateString(rm_mex_table[i].name));
    }
    return names;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[64];
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof name) != 0) {
        mexErrMsgIdAndTxt(RM_ID_PREFIX "usage", "usage: result = mex(name, arguments...)");
        return;
    }
    mxArray *err = mxCreateDoubleMatrix(0, 0, mxREAL);
    const rm_mex_entry *entry = rm_find(name);
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_archgeom_version());
    } else if (strcmp(name, "functions") == 0) {
        plhs[0] = rm_function_names();
    } else if (entry == NULL) {
        mexErrMsgIdAndTxt(RM_ID_PREFIX "usage", "unknown function or command");
    } else if ((size_t)(nrhs - 1) != entry->nargs) {
        mexErrMsgIdAndTxt(RM_ID_PREFIX "usage", "wrong number of arguments");
    } else {
        plhs[0] = rm_call(entry, &prhs[1], &err);
    }
    if (nlhs == 2) {
        plhs[1] = err;
    } else {
        mxDestroyArray(err);
    }
}

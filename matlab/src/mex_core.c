/*
 * MEX gateway over the C library of ricemath-arch-geom.
 *
 * One translation unit. The first argument is a command ("version", "functions") or the name of
 * a bound function; the other arguments are real full double or single arrays. A scalar argument
 * broadcasts; all other arguments must have the same size. The table of functions is generated
 * by tools/matlab/gen_mex.py. Copyright (c) 2026 Kevin J. Rice
 */
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_archgeom.h"
#include "ricemath_archgeom_mex_table.h"

#define RM_MAX_ARGS 8U
#define RM_MAX_OUT 8U
#define RM_ID_PREFIX "ricemath:archgeom:"

typedef struct {
    const mxArray *arg[RM_MAX_ARGS];
    size_t stride[RM_MAX_ARGS];
    size_t nargs;
    size_t count;
    int single;
    mwSize ndims;
    const mwSize *dims;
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

static void rm_raise(int32_t code, const rm_archgeom_error_detail *detail)
{
    char id[96];
    (void)snprintf(id, sizeof id, "%s%s", RM_ID_PREFIX, rm_archgeom_error_kind_name(code));
    mexErrMsgIdAndTxt(id, "%s: %s", detail->field, detail->reason);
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

static void rm_plan(rm_job *job, const mxArray *const *args, size_t nargs)
{
    size_t lead = 0;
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

static void rm_eval64(const rm_mex_entry *entry, const rm_job *job, size_t i, double *vals)
{
    double in[RM_MAX_ARGS] = {0.0};
    double out[RM_MAX_OUT] = {0.0};
    rm_archgeom_error_detail detail;
    for (size_t k = 0; k < job->nargs; k++) {
        const double *data = mxGetData(job->arg[k]);
        in[k] = data[i * job->stride[k]];
    }
    const int32_t code = entry->call64(in, out, &detail);
    if (code != 0) {
        rm_raise(code, &detail);
    }
    for (size_t k = 0; k < entry->nout; k++) {
        vals[k] = out[k];
    }
}

static void rm_eval32(const rm_mex_entry *entry, const rm_job *job, size_t i, double *vals)
{
    float in[RM_MAX_ARGS] = {0.0F};
    float out[RM_MAX_OUT] = {0.0F};
    rm_archgeom_error_detail detail;
    for (size_t k = 0; k < job->nargs; k++) {
        const float *data = mxGetData(job->arg[k]);
        in[k] = data[i * job->stride[k]];
    }
    const int32_t code = entry->call32(in, out, &detail);
    if (code != 0) {
        rm_raise(code, &detail);
    }
    for (size_t k = 0; k < entry->nout; k++) {
        vals[k] = (double)out[k];
    }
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

static mxArray *rm_call(const rm_mex_entry *entry, const mxArray *const *args)
{
    rm_job job;
    mxArray *outs[RM_MAX_OUT] = {NULL};
    rm_plan(&job, args, entry->nargs);
    const mxClassID cls = job.single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    for (size_t k = 0; k < entry->nout; k++) {
        outs[k] = mxCreateNumericArray(job.ndims, job.dims, cls, mxREAL);
    }
    for (size_t i = 0; i < job.count; i++) {
        double vals[RM_MAX_OUT] = {0.0};
        if (job.single) {
            rm_eval32(entry, &job, i, vals);
        } else {
            rm_eval64(entry, &job, i, vals);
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
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof name) != 0) {
        mexErrMsgIdAndTxt(RM_ID_PREFIX "usage", "usage: result = mex(name, arguments...)");
        return;
    }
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
        plhs[0] = rm_call(entry, &prhs[1]);
    }
}

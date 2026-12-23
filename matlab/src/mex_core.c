/* MEX gateway of the ricemath.spectralest functions over the C library.
 * One translation unit. The table comes from tools/matlab/gen_mex.py.
 * Calls: mex('version'), mex('functions'), mex(name, input, ...).
 * Inputs are real double or single arrays; scalars broadcast. */
#include <math.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_spectralest_mex_table.h"

#define RM_MEX_NAME_MAX 64
#define RM_MEX_MAX_INTEGER 9007199254740992.0

static const char *const rm_mex_kinds[] = {"ok",          "invalid_input", "length",
                                           "overflow",    "null_pointer",  "internal"};

typedef struct {
    const mxArray *array;
    int single;
    size_t count;
} rm_mex_arg;

static void rm_mex_fail_text(const char *kind, const char *text)
{
    char id[96];
    (void)snprintf(id, sizeof id, "ricemath:spectralest:%s", kind);
    mexErrMsgIdAndTxt(id, "%s", text);
}

static void rm_mex_fail_status(int32_t status, const rm_detail *detail)
{
    const char *kind = "internal";
    if (status > 0 && status <= RM_INTERNAL) {
        kind = rm_mex_kinds[status];
    }
    char text[400];
    (void)snprintf(text, sizeof text, "%s: %.*s", (const char *)detail->argument, 256,
                   (const char *)detail->reason);
    rm_mex_fail_text(kind, text);
}

static const rm_mex_entry *rm_mex_find(const char *name)
{
    for (int i = 0; i < RM_MEX_COUNT; i++) {
        if (strcmp(rm_mex_table[i].name, name) == 0) {
            return &rm_mex_table[i];
        }
    }
    return NULL;
}

static double rm_mex_value(const rm_mex_arg *arg, size_t k)
{
    const size_t index = (arg->count == 1) ? 0 : k;
    if (arg->single) {
        const float *data = mxGetData(arg->array);
        return (double)data[index];
    }
    const double *data = mxGetData(arg->array);
    return data[index];
}

static void rm_mex_check_integer(const char *name, double value)
{
    if (!(value >= 0.0 && value <= RM_MEX_MAX_INTEGER && floor(value) == value)) {
        char text[RM_MEX_NAME_MAX + 64];
        (void)snprintf(text, sizeof text, "%s must be a nonnegative integer", name);
        rm_mex_fail_text("invalid_input", text);
    }
}

/* Check one input array and return its element count. */
static size_t rm_mex_check_arg(const mxArray *array, const char *name)
{
    if (!(mxIsDouble(array) || mxIsSingle(array)) || mxIsComplex(array) || mxIsSparse(array)) {
        char text[RM_MEX_NAME_MAX + 48];
        (void)snprintf(text, sizeof text, "%s must be a real double or single array", name);
        rm_mex_fail_text("invalid_input", text);
    }
    return (size_t)mxGetNumberOfElements(array);
}

/* Find the array that sets the output size; check that all other non-scalars match. */
static const mxArray *rm_mex_shape(const rm_mex_arg *args, int count, const char *name)
{
    const mxArray *shape = NULL;
    for (int i = 0; i < count; i++) {
        if (args[i].count == 1) {
            continue;
        }
        if (shape == NULL) {
            shape = args[i].array;
            continue;
        }
        const mwSize ndims = mxGetNumberOfDimensions(shape);
        const mwSize *dims = mxGetDimensions(shape);
        const mwSize *other = mxGetDimensions(args[i].array);
        if (mxGetNumberOfDimensions(args[i].array) != ndims ||
            memcmp(dims, other, (size_t)ndims * sizeof *dims) != 0) {
            char text[RM_MEX_NAME_MAX + 48];
            (void)snprintf(text, sizeof text, "%s: inputs must be scalars or have one size", name);
            rm_mex_fail_text("invalid_input", text);
        }
    }
    return shape;
}

static mxArray *rm_mex_new_array(const mxArray *shape, int single)
{
    const mxClassID cls = single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    if (shape == NULL) {
        const mwSize one[2] = {1, 1};
        return mxCreateNumericArray(2, one, cls, mxREAL);
    }
    return mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape), cls,
                                mxREAL);
}

static void rm_mex_store(mxArray *array, int single, size_t k, double value)
{
    if (single) {
        float *data = mxGetData(array);
        data[k] = (float)value;
    } else {
        double *data = mxGetData(array);
        data[k] = value;
    }
}

static void rm_mex_call(const rm_mex_entry *entry, int nrhs, const mxArray *prhs[],
                        mxArray *plhs[])
{
    rm_mex_arg args[RM_MEX_MAX_IN];
    int single = 0;
    size_t total = 1;
    for (int i = 0; i < entry->n_in; i++) {
        args[i].array = prhs[i + 1];
        args[i].count = rm_mex_check_arg(prhs[i + 1], entry->in[i].name);
        args[i].single = mxIsSingle(prhs[i + 1]) ? 1 : 0;
        single |= args[i].single;
        if (args[i].count != 1) {
            total = args[i].count;
        }
    }
    (void)nrhs;
    const mxArray *shape = rm_mex_shape(args, entry->n_in, entry->name);
    mxArray *outs[RM_MEX_MAX_OUT];
    for (int j = 0; j < entry->n_out; j++) {
        outs[j] = rm_mex_new_array(shape, single);
    }
    for (size_t k = 0; k < total; k++) {
        double in[RM_MEX_MAX_IN];
        double out[RM_MEX_MAX_OUT];
        rm_detail detail;
        (void)memset(&detail, 0, sizeof detail);
        for (int i = 0; i < entry->n_in; i++) {
            in[i] = rm_mex_value(&args[i], k);
            if (entry->in[i].integer != 0) {
                rm_mex_check_integer(entry->in[i].name, in[i]);
            }
        }
        const int32_t status = single ? entry->call32(in, out, &detail)
                                      : entry->call64(in, out, &detail);
        if (status != RM_OK) {
            rm_mex_fail_status(status, &detail);
        }
        for (int j = 0; j < entry->n_out; j++) {
            rm_mex_store(outs[j], single, k, out[j]);
        }
    }
    if (entry->is_struct != 0) {
        mxArray *result = mxCreateStructMatrix(1, 1, entry->n_out, entry->out_names);
        for (int j = 0; j < entry->n_out; j++) {
            mxSetFieldByNumber(result, 0, j, outs[j]);
        }
        plhs[0] = result;
    } else {
        plhs[0] = outs[0];
    }
}

static void rm_mex_list(mxArray *plhs[])
{
    mxArray *cell = mxCreateCellMatrix(RM_MEX_COUNT, 1);
    for (int i = 0; i < RM_MEX_COUNT; i++) {
        mxSetCell(cell, i, mxCreateString(rm_mex_table[i].name));
    }
    plhs[0] = cell;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[RM_MEX_NAME_MAX];
    if (nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof name) != 0) {
        rm_mex_fail_text("invalid_input", "the first argument must be a function name");
    }
    if (nlhs > 1) {
        rm_mex_fail_text("invalid_input", "at most one output");
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(RM_MEX_VERSION);
        return;
    }
    if (strcmp(name, "functions") == 0) {
        rm_mex_list(plhs);
        return;
    }
    const rm_mex_entry *entry = rm_mex_find(name);
    if (entry == NULL) {
        rm_mex_fail_text("invalid_input", "unknown function name");
    } else if (nrhs - 1 != entry->n_in) {
        rm_mex_fail_text("invalid_input", "wrong number of inputs");
    } else {
        rm_mex_call(entry, nrhs, prhs, plhs);
    }
}

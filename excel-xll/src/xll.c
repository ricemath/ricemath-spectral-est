/* Excel add-in (XLL) over the static C library of capi/. 64-bit Windows only.
 * Each user function takes cells, fills the argument structure of the C function with
 * checked lengths and buffers, and gives back a number, a row, or an error value. */
#include <windows.h>
#include <math.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#include "ricemath_spectral_est.h"
#include "xll_abi.h"

/* The most cells that one range argument may have. */
enum { XLL_MAX_CELLS = 1048576, XLL_MAX_TEXT = 255, XLL_MAX_ARGS = 7 };
/* The largest whole number that a double holds exactly. */
#define XLL_MAX_EXACT 9007199254740992.0

static xll_callback12 g_excel12 = NULL;

static int excel12v(int function, XLOPER12 *result, int count, XLOPER12 **arguments)
{
    if (g_excel12 == NULL) {
        return -1;
    }
    return g_excel12(function, count, arguments, result);
}

/* ---- results: one value for each thread, no flag for Excel to free ---- */

static _Thread_local XLOPER12 t_result;

static XLOPER12 *result_error(int code)
{
    t_result.xltype = xltypeErr;
    t_result.val.err = code;
    return &t_result;
}

static XLOPER12 *result_number(double value)
{
    t_result.xltype = xltypeNum;
    t_result.val.num = value;
    return &t_result;
}

/* The C status to the error value: invalid input and no value give #NUM!, the rest #VALUE!. */
static XLOPER12 *result_status(int32_t status)
{
    if (status == RM_INVALID_INPUT || status == RM_LENGTH) {
        return result_error(xlerrNum);
    }
    return result_error(xlerrValue);
}

/* ---- arguments ---- */

/* A whole number of 0 to 2^53 in a double. */
static bool to_count(double value, size_t *count)
{
    if (!(value >= 0.0) || value > XLL_MAX_EXACT || floor(value) != value) {
        return false;
    }
    *count = (size_t)value;
    return true;
}

/* Copy the cells of a Multi value to a new array of doubles. Returns 0 or an error code. */
static int copy_cells(const XLOPER12 *multi, double **data, size_t *len)
{
    const int32_t rows = multi->val.array.rows;
    const int32_t columns = multi->val.array.columns;
    if (rows < 0 || columns < 0) {
        return xlerrValue;
    }
    const int64_t total = (int64_t)rows * (int64_t)columns;
    if (total == 0) { *data = NULL; *len = 0; return 0; }
    if (multi->val.array.lparray == NULL || total > XLL_MAX_CELLS) {
        return xlerrValue;
    }
    double *out = malloc((size_t)total * sizeof *out);
    if (out == NULL) {
        return xlerrValue;
    }
    for (int64_t i = 0; i < total; i++) {
        const XLOPER12 *cell = &multi->val.array.lparray[i];
        if (cell->xltype != xltypeNum) {
            free(out);
            return xlerrValue;
        }
        out[i] = cell->val.num;
    }
    *data = out;
    *len = (size_t)total;
    return 0;
}

/* Load a range argument as an array of doubles that the caller frees.
 * Returns 0 or an error code. */
static int slice_load(XLOPER12 *cells, double **data, size_t *len)
{
    if (cells == NULL) {
        return xlerrValue;
    }
    if (cells->xltype == xltypeMulti) {
        return copy_cells(cells, data, len);
    }
    if (cells->xltype == xltypeNum) {
        double *one = malloc(sizeof *one);
        if (one == NULL) {
            return xlerrValue;
        }
        *one = cells->val.num;
        *data = one;
        *len = 1;
        return 0;
    }
    if (cells->xltype == xltypeRef || cells->xltype == xltypeSRef) {
        XLOPER12 target;
        XLOPER12 coerced;
        XLOPER12 *arguments[2] = {cells, &target};
        memset(&target, 0, sizeof target);
        memset(&coerced, 0, sizeof coerced);
        target.xltype = xltypeInt;
        target.val.w = xltypeMulti;
        if (excel12v(xlCoerce, &coerced, 2, arguments) != xlretSuccess) {
            return xlerrValue;
        }
        const int code = coerced.xltype == xltypeMulti ? copy_cells(&coerced, data, len) : xlerrValue;
        XLOPER12 *to_free[1] = {&coerced};
        (void)excel12v(xlFree, NULL, 1, to_free);
        return code;
    }
    return xlerrValue;
}


/* Call storage owns input copies and both buffers required by the C ABI. */
enum { CALL_BLOCKS = 48, RESULT_LIMIT = 1048576, WORK_LIMIT = 67108864 };
typedef struct { void *blocks[CALL_BLOCKS]; size_t used; int error; } call_storage;
static void *call_alloc(call_storage *call, size_t count, size_t width)
{
    if (call->error != 0 || count > WORK_LIMIT || call->used >= CALL_BLOCKS) {
        call->error = call->error == 0 ? xlerrNum : call->error;
        return NULL;
    }
    void *block = calloc(count == 0 ? 1 : count, width);
    if (block == NULL) { call->error = xlerrValue; return NULL; }
    call->blocks[call->used++] = block;
    return block;
}
static void call_release(call_storage *call)
{
    for (size_t i = 0; i < call->used; i++) { free(call->blocks[i]); }
}
static size_t call_count(call_storage *call, double value)
{
    size_t count = 0;
    if (!to_count(value, &count)) { call->error = xlerrNum; }
    return count;
}
/* Bound dimension arguments before multiplying output or scratch sizes. */
static size_t call_dimension(call_storage *call, double value)
{
    const size_t count = call_count(call, value);
    if (count > RESULT_LIMIT) { call->error = xlerrNum; return 0; }
    return count;
}
static void call_shape(call_storage *call, size_t rows, size_t columns)
{
    if (rows == 0 || columns == 0 || rows > RESULT_LIMIT / columns) { call->error = xlerrNum; }
}
static uint32_t call_enum(call_storage *call, double value)
{
    const size_t count = call_count(call, value);
    if (count > UINT32_MAX) { call->error = xlerrNum; return UINT32_MAX; }
    return (uint32_t)count;
}
static rm_view_f64 call_view(call_storage *call, XLOPER12 *range)
{
    rm_view_f64 view = {NULL, 0};
    double *data = NULL;
    if (call->error == 0) { call->error = slice_load(range, &data, &view.len); }
    if (data != NULL) { call->blocks[call->used++] = data; view.data = data; }
    return view;
}
static rm_view_complex_f64 call_complex(call_storage *call, XLOPER12 *range)
{
    const rm_view_f64 flat = call_view(call, range);
    rm_view_complex_f64 view = {NULL, flat.len / 2};
    if (flat.len % 2 != 0) { call->error = xlerrNum; }
    rm_complex_f64 *data = call_alloc(call, view.len, sizeof *data);
    if (data != NULL) {
        for (size_t i = 0; i < view.len; i++) {
            data[i].re = flat.data[2 * i]; data[i].im = flat.data[2 * i + 1];
        }
    }
    view.data = data;
    return view;
}
/* Select a field without aliasing a C structure as an array of doubles. */
typedef struct { const void *data; size_t stride; size_t offset; int integer; } result_column;
static double column_value(const result_column *column, size_t row)
{
    const unsigned char *at = column->data;
    if (at == NULL) { return NAN; }
    at += row * column->stride + column->offset;
    if (column->integer == 1) {
        size_t value = 0; memcpy(&value, at, sizeof value); return (double)value;
    }
    if (column->integer == 2) {
        uint64_t value = 0; memcpy(&value, at, sizeof value); return (double)value;
    }
    double value = 0.0; memcpy(&value, at, sizeof value); return value;
}
static _Thread_local XLOPER12 *t_matrix;
static XLOPER12 *call_finish(call_storage *call, int32_t status, size_t rows,
                           size_t columns, const result_column *fields)
{
    if (call->error != 0 || status != RM_OK) {
        const int error = call->error; call_release(call);
        return error != 0 ? result_error(error) : result_status(status);
    }
    if (rows == 0 || columns == 0 || rows > RESULT_LIMIT / columns) {
        call_release(call); return result_error(xlerrNum);
    }
    XLOPER12 *cells = realloc(t_matrix, rows * columns * sizeof *cells);
    if (cells == NULL) { call_release(call); return result_error(xlerrValue); }
    t_matrix = cells;
    for (size_t row = 0; row < rows; row++) {
        for (size_t col = 0; col < columns; col++) {
            cells[row * columns + col].xltype = xltypeNum;
            cells[row * columns + col].val.num = column_value(&fields[col], row);
        }
    }
    call_release(call);
    if (rows == 1 && columns == 1) { return result_number(cells[0].val.num); }
    t_result.xltype = xltypeMulti; t_result.val.array.lparray = cells;
    t_result.val.array.rows = (int32_t)rows; t_result.val.array.columns = (int32_t)columns;
    return &t_result;
}

static rm_buffer_f64 buffer_f64(call_storage *call, size_t count)
{
    rm_buffer_f64 out = {NULL, count, NULL};
    out.data = call_alloc(call, count, sizeof *out.data);
    out.staging = call_alloc(call, count, sizeof *out.staging);
    return out;
}

static rm_buffer_complex_f64 buffer_complex_f64(call_storage *call, size_t count)
{
    rm_buffer_complex_f64 out = {NULL, count, NULL};
    out.data = call_alloc(call, count, sizeof *out.data);
    out.staging = call_alloc(call, count, sizeof *out.staging);
    return out;
}

static rm_buffer_complexvariance_f64 buffer_complexvariance_f64(call_storage *call, size_t count)
{
    rm_buffer_complexvariance_f64 out = {NULL, count, NULL};
    out.data = call_alloc(call, count, sizeof *out.data);
    out.staging = call_alloc(call, count, sizeof *out.staging);
    return out;
}

static rm_buffer_usize buffer_usize(call_storage *call, size_t count)
{
    rm_buffer_usize out = {NULL, count, NULL};
    out.data = call_alloc(call, count, sizeof *out.data);
    out.staging = call_alloc(call, count, sizeof *out.staging);
    return out;
}

static rm_buffer_u64 buffer_u64(call_storage *call, size_t count)
{
    rm_buffer_u64 out = {NULL, count, NULL};
    out.data = call_alloc(call, count, sizeof *out.data);
    out.staging = call_alloc(call, count, sizeof *out.staging);
    return out;
}

static rm_buffer_polar_f64 buffer_polar_f64(call_storage *call, size_t count)
{
    rm_buffer_polar_f64 out = {NULL, count, NULL};
    out.data = call_alloc(call, count, sizeof *out.data);
    out.staging = call_alloc(call, count, sizeof *out.staging);
    return out;
}

static rm_buffer_toneresult_f64 buffer_toneresult_f64(call_storage *call, size_t count)
{
    rm_buffer_toneresult_f64 out = {NULL, count, NULL};
    out.data = call_alloc(call, count, sizeof *out.data);
    out.staging = call_alloc(call, count, sizeof *out.staging);
    return out;
}

static XLOPER12 *invoke_analytic_signal(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)b;
    rm_analyticsignalargs a = {0};
    a.x = call_view(&call, q[0]);
    call_shape(&call, a.x.len, 2);
    a.out = buffer_complex_f64(&call, a.x.len);
    a.scratch = buffer_complex_f64(&call, 2 * a.x.len);
    const result_column columns[] = {
        {a.out.data, sizeof(rm_complex_f64), offsetof(rm_complex_f64, re), 0},
        {a.out.data, sizeof(rm_complex_f64), offsetof(rm_complex_f64, im), 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_analytic_signal(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, a.x.len, 2, columns);
}

static XLOPER12 *invoke_analytic_signal_u(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)b;
    rm_analyticsignaluargs a = {0};
    a.x = call_view(&call, q[0]);
    a.std_dev = call_view(&call, q[1]);
    call_shape(&call, a.x.len, 5);
    a.out = buffer_complex_f64(&call, a.x.len);
    a.variance = buffer_complexvariance_f64(&call, a.x.len);
    a.scratch = buffer_complex_f64(&call, 3 * a.x.len);
    const result_column columns[] = {
        {a.out.data, sizeof(rm_complex_f64), offsetof(rm_complex_f64, re), 0},
        {a.out.data, sizeof(rm_complex_f64), offsetof(rm_complex_f64, im), 0},
        {a.variance.data, sizeof(rm_complexvariance_f64), offsetof(rm_complexvariance_f64, re), 0},
        {a.variance.data, sizeof(rm_complexvariance_f64), offsetof(rm_complexvariance_f64, im), 0},
        {a.variance.data, sizeof(rm_complexvariance_f64), offsetof(rm_complexvariance_f64, covariance), 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_analytic_signal_u(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, a.x.len, 5, columns);
}

static XLOPER12 *invoke_bending_power_law(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)q;
    rm_powerlawargs a = {0};
    a.frequency = b[0];
    a.amplitude = b[1];
    a.knee_frequency = b[2];
    a.slope_low = b[3];
    a.slope_high = b[4];
    call_shape(&call, 1, 1);
    a.out = buffer_f64(&call, 1);
    const result_column columns[] = {
        {a.out.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_bending_power_law(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, 1, 1, columns);
}

static XLOPER12 *invoke_broken_power_law(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)q;
    rm_powerlawargs a = {0};
    a.frequency = b[0];
    a.amplitude = b[1];
    a.knee_frequency = b[2];
    a.slope_low = b[3];
    a.slope_high = b[4];
    call_shape(&call, 1, 1);
    a.out = buffer_f64(&call, 1);
    const result_column columns[] = {
        {a.out.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_broken_power_law(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, 1, 1, columns);
}

static XLOPER12 *invoke_coherence(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_coherenceargs a = {0};
    a.x = call_view(&call, q[0]);
    a.y = call_view(&call, q[1]);
    a.rate = b[0];
    a.window = call_view(&call, q[2]);
    a.overlap = call_count(&call, b[1]);
    a.detrend = call_enum(&call, b[2]);
    a.scaling = call_enum(&call, b[3]);
    call_shape(&call, (a.window.len / 2 + 1), 1);
    a.out = buffer_f64(&call, (a.window.len / 2 + 1));
    a.scratch = buffer_f64(&call, 4 * a.window.len);
    a.result = buffer_usize(&call, 1);
    const result_column columns[] = {
        {a.out.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_coherence(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, (a.window.len / 2 + 1), 1, columns);
}

static XLOPER12 *invoke_coherent_gain(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)b;
    rm_coherentgainargs a = {0};
    a.window = call_view(&call, q[0]);
    call_shape(&call, 1, 1);
    a.result = buffer_f64(&call, 1);
    const result_column columns[] = {
        {a.result.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_coherent_gain(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, 1, 1, columns);
}

static XLOPER12 *invoke_correlation_interval(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)q;
    rm_correlationintervalargs a = {0};
    a.r = b[0];
    a.pairs = call_count(&call, b[1]);
    call_shape(&call, 1, 2);
    a.out = buffer_f64(&call, 2);
    const result_column columns[] = {
        {a.out.data, sizeof(double), 0 * sizeof(double), 0},
        {a.out.data, sizeof(double), 1 * sizeof(double), 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_correlation_interval(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, 1, 2, columns);
}

static XLOPER12 *invoke_cosine_window(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)q;
    const size_t n = call_dimension(&call, b[2]);
    rm_cosinewindowargs a = {0};
    a.window = call_enum(&call, b[0]);
    a.symmetry = call_enum(&call, b[1]);
    call_shape(&call, n, 1);
    a.out = buffer_f64(&call, n);
    const result_column columns[] = {
        {a.out.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_cosine_window(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, n, 1, columns);
}

static XLOPER12 *invoke_cross_spectrum(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_crossargs a = {0};
    a.x = call_view(&call, q[0]);
    a.y = call_view(&call, q[1]);
    a.rate = b[0];
    a.window = call_view(&call, q[2]);
    a.overlap = call_count(&call, b[1]);
    a.detrend = call_enum(&call, b[2]);
    a.scaling = call_enum(&call, b[3]);
    call_shape(&call, (a.window.len / 2 + 1), 2);
    a.out = buffer_complex_f64(&call, (a.window.len / 2 + 1));
    a.scratch = buffer_f64(&call, 4 * a.window.len);
    a.result = buffer_usize(&call, 1);
    const result_column columns[] = {
        {a.out.data, sizeof(rm_complex_f64), offsetof(rm_complex_f64, re), 0},
        {a.out.data, sizeof(rm_complex_f64), offsetof(rm_complex_f64, im), 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_cross_spectrum(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, (a.window.len / 2 + 1), 2, columns);
}

static XLOPER12 *invoke_cross_spectrum_scratch_len(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)q;
    rm_crossscratchlenargs a = {0};
    a.n = call_count(&call, b[0]);
    call_shape(&call, 1, 1);
    a.result = buffer_usize(&call, 1);
    const result_column columns[] = {
        {a.result.data, sizeof(size_t), 0, 1}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_cross_spectrum_scratch_len(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, 1, 1, columns);
}

static XLOPER12 *invoke_discrete_correlation(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)b;
    rm_discretecorrelationargs a = {0};
    a.t_a = call_view(&call, q[0]);
    a.a = call_view(&call, q[1]);
    a.std_dev_a = call_view(&call, q[2]);
    a.t_b = call_view(&call, q[3]);
    a.b = call_view(&call, q[4]);
    a.std_dev_b = call_view(&call, q[5]);
    a.lag_edges = call_view(&call, q[6]);
    call_shape(&call, (a.lag_edges.len == 0 ? 0 : a.lag_edges.len - 1), 3);
    a.correlation = buffer_f64(&call, (a.lag_edges.len == 0 ? 0 : a.lag_edges.len - 1));
    a.std_err = buffer_f64(&call, (a.lag_edges.len == 0 ? 0 : a.lag_edges.len - 1));
    a.pairs = buffer_u64(&call, (a.lag_edges.len == 0 ? 0 : a.lag_edges.len - 1));
    a.work = buffer_f64(&call, 2 * (a.lag_edges.len == 0 ? 0 : a.lag_edges.len - 1));
    const result_column columns[] = {
        {a.correlation.data, sizeof(double), 0, 0},
        {a.std_err.data, sizeof(double), 0, 0},
        {a.pairs.data, sizeof(uint64_t), 0, 2}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_discrete_correlation(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, (a.lag_edges.len == 0 ? 0 : a.lag_edges.len - 1), 3, columns);
}

static XLOPER12 *invoke_dpss(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)q;
    const size_t n = call_dimension(&call, b[2]);
    rm_dpssargs a = {0};
    a.half_bandwidth = b[0];
    a.count = call_dimension(&call, b[1]);
    call_shape(&call, a.count, n + 1);
    a.out = buffer_f64(&call, n * a.count);
    a.ratios = buffer_f64(&call, a.count);
    a.work = buffer_f64(&call, 3 * n);
    result_column *columns = call_alloc(&call, n + 1, sizeof *columns);
    if (columns != NULL) {
        for (size_t k = 0; k < n; k++) {
            columns[k] = (result_column){a.out.data, n * sizeof(double), k * sizeof(double), 0};
        }
        columns[n] = (result_column){a.ratios.data, sizeof(double), 0, 0};
    }
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_dpss(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, a.count, n + 1, columns);
}

static XLOPER12 *invoke_drw_covariance(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)q;
    rm_drwmodelargs a = {0};
    a.x = b[0];
    a.std_dev = b[1];
    a.tau = b[2];
    call_shape(&call, 1, 1);
    a.out = buffer_f64(&call, 1);
    const result_column columns[] = {
        {a.out.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_drw_covariance(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, 1, 1, columns);
}

static XLOPER12 *invoke_drw_covariance_u(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)q;
    rm_drwmodeluargs a = {0};
    a.x = b[0];
    a.std_dev = b[1];
    a.tau = b[2];
    a.std_dev_u = b[3];
    a.tau_u = b[4];
    call_shape(&call, 1, 2);
    a.out = buffer_f64(&call, 2);
    const result_column columns[] = {
        {a.out.data, sizeof(double), 0 * sizeof(double), 0},
        {a.out.data, sizeof(double), 1 * sizeof(double), 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_drw_covariance_u(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, 1, 2, columns);
}

static XLOPER12 *invoke_drw_fit_mean(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_drwfitmeanargs a = {0};
    a.t = call_view(&call, q[0]);
    a.y = call_view(&call, q[1]);
    a.std_dev = call_view(&call, q[2]);
    a.walk_std_dev = b[0];
    a.tau = b[1];
    call_shape(&call, 1, 3);
    a.out = buffer_f64(&call, 3);
    const result_column columns[] = {
        {a.out.data, sizeof(double), 0 * sizeof(double), 0},
        {a.out.data, sizeof(double), 1 * sizeof(double), 0},
        {a.out.data, sizeof(double), 2 * sizeof(double), 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_drw_fit_mean(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, 1, 3, columns);
}

static XLOPER12 *invoke_drw_from_driving_amplitude(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)q;
    rm_drwwalkargs a = {0};
    a.amplitude = b[0];
    a.tau = b[1];
    call_shape(&call, 1, 2);
    a.out = buffer_f64(&call, 2);
    const result_column columns[] = {
        {a.out.data, sizeof(double), 0 * sizeof(double), 0},
        {a.out.data, sizeof(double), 1 * sizeof(double), 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_drw_from_driving_amplitude(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, 1, 2, columns);
}

static XLOPER12 *invoke_drw_from_sf_infinity(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)q;
    rm_drwwalkargs a = {0};
    a.amplitude = b[0];
    a.tau = b[1];
    call_shape(&call, 1, 2);
    a.out = buffer_f64(&call, 2);
    const result_column columns[] = {
        {a.out.data, sizeof(double), 0 * sizeof(double), 0},
        {a.out.data, sizeof(double), 1 * sizeof(double), 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_drw_from_sf_infinity(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, 1, 2, columns);
}

static XLOPER12 *invoke_drw_log_likelihood(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_drwlikelihoodargs a = {0};
    a.t = call_view(&call, q[0]);
    a.y = call_view(&call, q[1]);
    a.std_dev = call_view(&call, q[2]);
    a.mean = b[0];
    a.walk_std_dev = b[1];
    a.tau = b[2];
    call_shape(&call, 1, 1);
    a.out = buffer_f64(&call, 1);
    const result_column columns[] = {
        {a.out.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_drw_log_likelihood(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, 1, 1, columns);
}

static XLOPER12 *invoke_drw_power(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)q;
    rm_drwmodelargs a = {0};
    a.x = b[0];
    a.std_dev = b[1];
    a.tau = b[2];
    call_shape(&call, 1, 1);
    a.out = buffer_f64(&call, 1);
    const result_column columns[] = {
        {a.out.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_drw_power(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, 1, 1, columns);
}

static XLOPER12 *invoke_drw_power_u(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)q;
    rm_drwmodeluargs a = {0};
    a.x = b[0];
    a.std_dev = b[1];
    a.tau = b[2];
    a.std_dev_u = b[3];
    a.tau_u = b[4];
    call_shape(&call, 1, 2);
    a.out = buffer_f64(&call, 2);
    const result_column columns[] = {
        {a.out.data, sizeof(double), 0 * sizeof(double), 0},
        {a.out.data, sizeof(double), 1 * sizeof(double), 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_drw_power_u(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, 1, 2, columns);
}

static XLOPER12 *invoke_drw_simulate(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_drwsimulateargs a = {0};
    a.t = call_view(&call, q[0]);
    a.std_dev = call_view(&call, q[1]);
    a.mean = b[0];
    a.walk_std_dev = b[1];
    a.tau = b[2];
    a.seed = call_count(&call, b[3]);
    call_shape(&call, a.t.len, 1);
    a.out = buffer_f64(&call, a.t.len);
    const result_column columns[] = {
        {a.out.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_drw_simulate(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, a.t.len, 1, columns);
}

static XLOPER12 *invoke_drw_structure_function(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)q;
    rm_drwmodelargs a = {0};
    a.x = b[0];
    a.std_dev = b[1];
    a.tau = b[2];
    call_shape(&call, 1, 1);
    a.out = buffer_f64(&call, 1);
    const result_column columns[] = {
        {a.out.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_drw_structure_function(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, 1, 1, columns);
}

static XLOPER12 *invoke_drw_structure_function_u(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)q;
    rm_drwmodeluargs a = {0};
    a.x = b[0];
    a.std_dev = b[1];
    a.tau = b[2];
    a.std_dev_u = b[3];
    a.tau_u = b[4];
    call_shape(&call, 1, 2);
    a.out = buffer_f64(&call, 2);
    const result_column columns[] = {
        {a.out.data, sizeof(double), 0 * sizeof(double), 0},
        {a.out.data, sizeof(double), 1 * sizeof(double), 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_drw_structure_function_u(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, 1, 2, columns);
}

static XLOPER12 *invoke_excess_variance(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)b;
    rm_excessvarianceargs a = {0};
    a.y = call_view(&call, q[0]);
    a.std_dev = call_view(&call, q[1]);
    call_shape(&call, 1, 8);
    a.out = buffer_f64(&call, 8);
    const result_column columns[] = {
        {a.out.data, sizeof(double), 0 * sizeof(double), 0},
        {a.out.data, sizeof(double), 1 * sizeof(double), 0},
        {a.out.data, sizeof(double), 2 * sizeof(double), 0},
        {a.out.data, sizeof(double), 3 * sizeof(double), 0},
        {a.out.data, sizeof(double), 4 * sizeof(double), 0},
        {a.out.data, sizeof(double), 5 * sizeof(double), 0},
        {a.out.data, sizeof(double), 6 * sizeof(double), 0},
        {a.out.data, sizeof(double), 7 * sizeof(double), 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_excess_variance(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, 1, 8, columns);
}

static XLOPER12 *invoke_false_alarm_probability(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)q;
    rm_falsealarmprobabilityargs a = {0};
    a.power = b[0];
    a.samples = call_count(&call, b[1]);
    a.terms = call_count(&call, b[2]);
    a.fit_mean = call_enum(&call, b[3]);
    call_shape(&call, 1, 1);
    a.result = buffer_f64(&call, 1);
    const result_column columns[] = {
        {a.result.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_false_alarm_probability(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, 1, 1, columns);
}

static XLOPER12 *invoke_fast_scratch_len(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)q;
    rm_fastscratchlenargs a = {0};
    a.count = call_dimension(&call, b[0]);
    a.terms = call_count(&call, b[1]);
    a.fit_mean = call_enum(&call, b[2]);
    call_shape(&call, 1, 1);
    a.result = buffer_usize(&call, 1);
    const result_column columns[] = {
        {a.result.data, sizeof(size_t), 0, 1}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_fast_scratch_len(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, 1, 1, columns);
}

static XLOPER12 *invoke_interpolated_cross_correlation(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_interpolatedcorrelationargs a = {0};
    a.t_a = call_view(&call, q[0]);
    a.a = call_view(&call, q[1]);
    a.t_b = call_view(&call, q[2]);
    a.b = call_view(&call, q[3]);
    a.lags = call_view(&call, q[4]);
    a.mode = call_enum(&call, b[0]);
    a.min_pairs = call_count(&call, b[1]);
    call_shape(&call, a.lags.len, 2);
    a.correlation = buffer_f64(&call, a.lags.len);
    a.pairs = buffer_usize(&call, a.lags.len);
    const result_column columns[] = {
        {a.correlation.data, sizeof(double), 0, 0},
        {a.pairs.data, sizeof(size_t), 0, 1}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_interpolated_cross_correlation(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, a.lags.len, 2, columns);
}

static XLOPER12 *invoke_istft(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_istftargs a = {0};
    a.x = call_complex(&call, q[0]);
    a.window = call_view(&call, q[1]);
    a.hop = call_dimension(&call, b[0]);
    const size_t frames = a.window.len != 0 ? a.x.len / (a.window.len / 2 + 1) : 0;
    call_shape(&call, (frames == 0 ? 0 : (frames - 1) * a.hop + a.window.len), 1);
    a.out = buffer_f64(&call, (frames == 0 ? 0 : (frames - 1) * a.hop + a.window.len));
    a.scratch = buffer_complex_f64(&call, 2 * a.window.len);
    a.result = buffer_usize(&call, 1);
    const result_column columns[] = {
        {a.out.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_istft(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, (frames == 0 ? 0 : (frames - 1) * a.hop + a.window.len), 1, columns);
}

static XLOPER12 *invoke_kaiser(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)q;
    const size_t n = call_dimension(&call, b[1]);
    rm_kaiserargs a = {0};
    a.beta = b[0];
    call_shape(&call, n, 1);
    a.out = buffer_f64(&call, n);
    const result_column columns[] = {
        {a.out.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_kaiser(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, n, 1, columns);
}

static XLOPER12 *invoke_lomb_scargle(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_lombscargleargs a = {0};
    a.t = call_view(&call, q[0]);
    a.y = call_view(&call, q[1]);
    a.std_dev = call_view(&call, q[2]);
    a.frequencies = call_view(&call, q[3]);
    a.terms = call_count(&call, b[0]);
    a.fit_mean = call_enum(&call, b[1]);
    call_shape(&call, a.frequencies.len, 1);
    a.power = buffer_f64(&call, a.frequencies.len);
    const result_column columns[] = {
        {a.power.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_lomb_scargle(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, a.frequencies.len, 1, columns);
}

static XLOPER12 *invoke_lomb_scargle_fast(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_lombscarglefastargs a = {0};
    a.t = call_view(&call, q[0]);
    a.y = call_view(&call, q[1]);
    a.std_dev = call_view(&call, q[2]);
    a.frequencies = call_view(&call, q[3]);
    a.terms = call_count(&call, b[0]);
    a.fit_mean = call_enum(&call, b[1]);
    size_t fast_size = 0;
    size_t fast_staging = 0;
    rm_fastscratchlenargs length_args = {a.frequencies.len, a.terms, a.fit_mean,
        {&fast_size, 1, &fast_staging}};
    if (call.error == 0 && rm_spectralest_fast_scratch_len(length_args, NULL) != RM_OK) {
        call.error = xlerrNum;
    }
    call_shape(&call, a.frequencies.len, 1);
    a.power = buffer_f64(&call, a.frequencies.len);
    a.scratch = buffer_f64(&call, fast_size);
    const result_column columns[] = {
        {a.power.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_lomb_scargle_fast(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, a.frequencies.len, 1, columns);
}

static XLOPER12 *invoke_lomb_scargle_u(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_lombscargleuargs a = {0};
    a.t = call_view(&call, q[0]);
    a.y = call_view(&call, q[1]);
    a.std_dev = call_view(&call, q[2]);
    a.frequencies = call_view(&call, q[3]);
    a.terms = call_count(&call, b[0]);
    a.fit_mean = call_enum(&call, b[1]);
    call_shape(&call, a.frequencies.len, 3);
    a.power = buffer_f64(&call, a.frequencies.len);
    a.uncertainty_std_dev = buffer_f64(&call, a.frequencies.len);
    a.bias = buffer_f64(&call, a.frequencies.len);
    const result_column columns[] = {
        {a.power.data, sizeof(double), 0, 0},
        {a.uncertainty_std_dev.data, sizeof(double), 0, 0},
        {a.bias.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_lomb_scargle_u(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, a.frequencies.len, 3, columns);
}

static XLOPER12 *invoke_multitaper(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_multitaperargs a = {0};
    a.x = call_view(&call, q[0]);
    a.rate = b[0];
    a.half_bandwidth = b[1];
    a.taper_count = call_dimension(&call, b[2]);
    call_shape(&call, (a.x.len / 2 + 1), 1);
    a.power = buffer_f64(&call, (a.x.len / 2 + 1));
    a.scratch = buffer_f64(&call, a.taper_count * (a.x.len + 4) + 5 * a.x.len);
    const result_column columns[] = {
        {a.power.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_multitaper(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, (a.x.len / 2 + 1), 1, columns);
}

static XLOPER12 *invoke_multitaper_adaptive(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_multitaperadaptiveargs a = {0};
    a.x = call_view(&call, q[0]);
    a.rate = b[0];
    a.half_bandwidth = b[1];
    a.taper_count = call_dimension(&call, b[2]);
    call_shape(&call, (a.x.len / 2 + 1), 1);
    a.power = buffer_f64(&call, (a.x.len / 2 + 1));
    a.scratch = buffer_f64(&call, a.taper_count * (a.x.len + 4) + 5 * a.x.len);
    const result_column columns[] = {
        {a.power.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_multitaper_adaptive(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, (a.x.len / 2 + 1), 1, columns);
}

static XLOPER12 *invoke_multitaper_f_test(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_multitaperftestargs a = {0};
    a.x = call_view(&call, q[0]);
    a.rate = b[0];
    a.half_bandwidth = b[1];
    a.taper_count = call_dimension(&call, b[2]);
    call_shape(&call, (a.x.len / 2 + 1), 1);
    a.f = buffer_f64(&call, (a.x.len / 2 + 1));
    a.scratch = buffer_f64(&call, a.taper_count * (a.x.len + 4) + 5 * a.x.len);
    const result_column columns[] = {
        {a.f.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_multitaper_f_test(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, (a.x.len / 2 + 1), 1, columns);
}

static XLOPER12 *invoke_multitaper_u(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_multitaperuargs a = {0};
    a.x = call_view(&call, q[0]);
    a.std_dev = call_view(&call, q[1]);
    a.rate = b[0];
    a.half_bandwidth = b[1];
    a.taper_count = call_dimension(&call, b[2]);
    a.weighting = call_enum(&call, b[3]);
    call_shape(&call, (a.x.len / 2 + 1), 4);
    a.power = buffer_f64(&call, (a.x.len / 2 + 1));
    a.uncertainty_std_dev = buffer_f64(&call, (a.x.len / 2 + 1));
    a.bias = buffer_f64(&call, (a.x.len / 2 + 1));
    a.degrees_of_freedom = buffer_f64(&call, (a.x.len / 2 + 1));
    a.scratch = buffer_f64(&call, a.taper_count * (a.x.len + 4) + 5 * a.x.len);
    const result_column columns[] = {
        {a.power.data, sizeof(double), 0, 0},
        {a.uncertainty_std_dev.data, sizeof(double), 0, 0},
        {a.bias.data, sizeof(double), 0, 0},
        {a.degrees_of_freedom.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_multitaper_u(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, (a.x.len / 2 + 1), 4, columns);
}

static XLOPER12 *invoke_naff(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_naffargs a = {0};
    a.x = call_complex(&call, q[0]);
    a.count = call_dimension(&call, b[0]);
    call_shape(&call, a.count, 1);
    a.out = buffer_f64(&call, a.count);
    a.work = buffer_complex_f64(&call, a.x.len);
    const result_column columns[] = {
        {a.out.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_naff(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, a.count, 1, columns);
}

static XLOPER12 *invoke_noise_bandwidth(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)b;
    rm_noisebandwidthargs a = {0};
    a.window = call_view(&call, q[0]);
    call_shape(&call, 1, 1);
    a.result = buffer_f64(&call, 1);
    const result_column columns[] = {
        {a.result.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_noise_bandwidth(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, 1, 1, columns);
}

static XLOPER12 *invoke_periodogram(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_periodogramargs a = {0};
    a.x = call_view(&call, q[0]);
    a.rate = b[0];
    a.window = call_view(&call, q[1]);
    a.detrend = call_enum(&call, b[1]);
    a.scaling = call_enum(&call, b[2]);
    call_shape(&call, (a.window.len / 2 + 1), 1);
    a.out = buffer_f64(&call, (a.window.len / 2 + 1));
    a.scratch = buffer_f64(&call, 3 * a.window.len);
    const result_column columns[] = {
        {a.out.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_periodogram(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, (a.window.len / 2 + 1), 1, columns);
}

static XLOPER12 *invoke_polar(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)q;
    rm_polarargs a = {0};
    a.value = (rm_complex_f64){b[0], b[1]};
    a.variance = (rm_complexvariance_f64){b[2], b[3], b[4]};
    call_shape(&call, 1, 4);
    a.result = buffer_polar_f64(&call, 1);
    const result_column columns[] = {
        {a.result.data, sizeof(rm_polar_f64), offsetof(rm_polar_f64, amplitude), 0},
        {a.result.data, sizeof(rm_polar_f64), offsetof(rm_polar_f64, amplitude_std_dev), 0},
        {a.result.data, sizeof(rm_polar_f64), offsetof(rm_polar_f64, phase), 0},
        {a.result.data, sizeof(rm_polar_f64), offsetof(rm_polar_f64, phase_std_dev), 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_polar(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, 1, 4, columns);
}

static XLOPER12 *invoke_stft(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_stftargs a = {0};
    a.x = call_view(&call, q[0]);
    a.window = call_view(&call, q[1]);
    a.hop = call_dimension(&call, b[0]);
    const size_t frames = a.hop != 0 && a.x.len >= a.window.len
        ? (a.x.len - a.window.len) / a.hop + 1 : 0;
    call_shape(&call, frames * (a.window.len / 2 + 1), 2);
    a.out = buffer_complex_f64(&call, frames * (a.window.len / 2 + 1));
    a.scratch = buffer_complex_f64(&call, 2 * a.window.len);
    a.result = buffer_usize(&call, 1);
    const result_column columns[] = {
        {a.out.data, sizeof(rm_complex_f64), offsetof(rm_complex_f64, re), 0},
        {a.out.data, sizeof(rm_complex_f64), offsetof(rm_complex_f64, im), 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_stft(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, frames * (a.window.len / 2 + 1), 2, columns);
}

static XLOPER12 *invoke_stft_u(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_stftuargs a = {0};
    a.x = call_view(&call, q[0]);
    a.std_dev = call_view(&call, q[1]);
    a.window = call_view(&call, q[2]);
    a.hop = call_dimension(&call, b[0]);
    const size_t frames = a.hop != 0 && a.x.len >= a.window.len
        ? (a.x.len - a.window.len) / a.hop + 1 : 0;
    call_shape(&call, frames * (a.window.len / 2 + 1), 5);
    a.out = buffer_complex_f64(&call, frames * (a.window.len / 2 + 1));
    a.variance = buffer_complexvariance_f64(&call, frames * (a.window.len / 2 + 1));
    a.scratch = buffer_complex_f64(&call, 2 * a.window.len);
    a.result = buffer_usize(&call, 1);
    const result_column columns[] = {
        {a.out.data, sizeof(rm_complex_f64), offsetof(rm_complex_f64, re), 0},
        {a.out.data, sizeof(rm_complex_f64), offsetof(rm_complex_f64, im), 0},
        {a.variance.data, sizeof(rm_complexvariance_f64), offsetof(rm_complexvariance_f64, re), 0},
        {a.variance.data, sizeof(rm_complexvariance_f64), offsetof(rm_complexvariance_f64, im), 0},
        {a.variance.data, sizeof(rm_complexvariance_f64), offsetof(rm_complexvariance_f64, covariance), 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_stft_u(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, frames * (a.window.len / 2 + 1), 5, columns);
}

static XLOPER12 *invoke_structure_function(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_structurefunctionargs a = {0};
    a.t = call_view(&call, q[0]);
    a.y = call_view(&call, q[1]);
    a.std_dev = call_view(&call, q[2]);
    a.lag_edges = call_view(&call, q[3]);
    a.estimator = call_enum(&call, b[0]);
    call_shape(&call, (a.lag_edges.len == 0 ? 0 : a.lag_edges.len - 1), 2);
    a.squared = buffer_f64(&call, (a.lag_edges.len == 0 ? 0 : a.lag_edges.len - 1));
    a.pairs = buffer_u64(&call, (a.lag_edges.len == 0 ? 0 : a.lag_edges.len - 1));
    a.work = buffer_f64(&call, 3 * (a.lag_edges.len == 0 ? 0 : a.lag_edges.len - 1));
    const result_column columns[] = {
        {a.squared.data, sizeof(double), 0, 0},
        {a.pairs.data, sizeof(uint64_t), 0, 2}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_structure_function(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, (a.lag_edges.len == 0 ? 0 : a.lag_edges.len - 1), 2, columns);
}

static XLOPER12 *invoke_tone_frequency(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)b;
    rm_tonefrequencyargs a = {0};
    a.x = call_complex(&call, q[0]);
    call_shape(&call, 1, 1);
    a.work = buffer_complex_f64(&call, a.x.len);
    a.result = buffer_f64(&call, 1);
    const result_column columns[] = {
        {a.result.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_tone_frequency(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, 1, 1, columns);
}

static XLOPER12 *invoke_tone_frequency_u(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    (void)b;
    rm_tonefrequencyuargs a = {0};
    a.x = call_complex(&call, q[0]);
    a.std_dev = call_complex(&call, q[1]);
    call_shape(&call, 1, 2);
    a.work = buffer_complex_f64(&call, a.x.len);
    a.result = buffer_toneresult_f64(&call, 1);
    const result_column columns[] = {
        {a.result.data, sizeof(rm_toneresult_f64), offsetof(rm_toneresult_f64, frequency), 0},
        {a.result.data, sizeof(rm_toneresult_f64), offsetof(rm_toneresult_f64, std_dev), 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_tone_frequency_u(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, 1, 2, columns);
}

static XLOPER12 *invoke_transfer_h1(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_crossargs a = {0};
    a.x = call_view(&call, q[0]);
    a.y = call_view(&call, q[1]);
    a.rate = b[0];
    a.window = call_view(&call, q[2]);
    a.overlap = call_count(&call, b[1]);
    a.detrend = call_enum(&call, b[2]);
    a.scaling = call_enum(&call, b[3]);
    call_shape(&call, (a.window.len / 2 + 1), 2);
    a.out = buffer_complex_f64(&call, (a.window.len / 2 + 1));
    a.scratch = buffer_f64(&call, 4 * a.window.len);
    a.result = buffer_usize(&call, 1);
    const result_column columns[] = {
        {a.out.data, sizeof(rm_complex_f64), offsetof(rm_complex_f64, re), 0},
        {a.out.data, sizeof(rm_complex_f64), offsetof(rm_complex_f64, im), 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_transfer_h1(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, (a.window.len / 2 + 1), 2, columns);
}

static XLOPER12 *invoke_transfer_h2(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_crossargs a = {0};
    a.x = call_view(&call, q[0]);
    a.y = call_view(&call, q[1]);
    a.rate = b[0];
    a.window = call_view(&call, q[2]);
    a.overlap = call_count(&call, b[1]);
    a.detrend = call_enum(&call, b[2]);
    a.scaling = call_enum(&call, b[3]);
    call_shape(&call, (a.window.len / 2 + 1), 2);
    a.out = buffer_complex_f64(&call, (a.window.len / 2 + 1));
    a.scratch = buffer_f64(&call, 4 * a.window.len);
    a.result = buffer_usize(&call, 1);
    const result_column columns[] = {
        {a.out.data, sizeof(rm_complex_f64), offsetof(rm_complex_f64, re), 0},
        {a.out.data, sizeof(rm_complex_f64), offsetof(rm_complex_f64, im), 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_transfer_h2(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, (a.window.len / 2 + 1), 2, columns);
}

static XLOPER12 *invoke_welch(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_welchargs a = {0};
    a.x = call_view(&call, q[0]);
    a.rate = b[0];
    a.window = call_view(&call, q[1]);
    a.overlap = call_count(&call, b[1]);
    a.detrend = call_enum(&call, b[2]);
    a.scaling = call_enum(&call, b[3]);
    call_shape(&call, (a.window.len / 2 + 1), 1);
    a.power = buffer_f64(&call, (a.window.len / 2 + 1));
    a.scratch = buffer_f64(&call, 3 * a.window.len);
    const result_column columns[] = {
        {a.power.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_welch(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, (a.window.len / 2 + 1), 1, columns);
}

static XLOPER12 *invoke_welch_u(XLOPER12 **q, const double *b)
{
    call_storage call = {0};
    rm_welchuargs a = {0};
    a.x = call_view(&call, q[0]);
    a.std_dev = call_view(&call, q[1]);
    a.rate = b[0];
    a.window = call_view(&call, q[2]);
    a.overlap = call_count(&call, b[1]);
    a.detrend = call_enum(&call, b[2]);
    a.scaling = call_enum(&call, b[3]);
    call_shape(&call, (a.window.len / 2 + 1), 4);
    a.power = buffer_f64(&call, (a.window.len / 2 + 1));
    a.uncertainty_std_dev = buffer_f64(&call, (a.window.len / 2 + 1));
    a.bias = buffer_f64(&call, (a.window.len / 2 + 1));
    a.degrees_of_freedom = buffer_f64(&call, (a.window.len / 2 + 1));
    a.scratch = buffer_f64(&call, 4 * a.window.len + a.x.len);
    const result_column columns[] = {
        {a.power.data, sizeof(double), 0, 0},
        {a.uncertainty_std_dev.data, sizeof(double), 0, 0},
        {a.bias.data, sizeof(double), 0, 0},
        {a.degrees_of_freedom.data, sizeof(double), 0, 0}
    };
    rm_detail detail = {0};
    const int32_t status = call.error == 0 ? rm_spectralest_welch_u(a, &detail) : RM_INVALID_INPUT;
    return call_finish(&call, status, (a.window.len / 2 + 1), 4, columns);
}

// NOLINTBEGIN(bugprone-macro-parentheses): declarations cannot be parenthesised
#define XLL_PROTO_Q(cname) XLL_EXPORT XLOPER12 *xll_##cname(XLOPER12 *p0)
#define XLL_PROTO_QQ(cname) XLL_EXPORT XLOPER12 *xll_##cname(XLOPER12 *p0, XLOPER12 *p1)
#define XLL_PROTO_BBBBB(cname) XLL_EXPORT XLOPER12 *xll_##cname(double p0, double p1, double p2, double p3, double p4)
#define XLL_PROTO_QQBQBBB(cname) XLL_EXPORT XLOPER12 *xll_##cname(XLOPER12 *p0, XLOPER12 *p1, double p2, XLOPER12 *p3, double p4, double p5, double p6)
#define XLL_PROTO_BB(cname) XLL_EXPORT XLOPER12 *xll_##cname(double p0, double p1)
#define XLL_PROTO_BBB(cname) XLL_EXPORT XLOPER12 *xll_##cname(double p0, double p1, double p2)
#define XLL_PROTO_B(cname) XLL_EXPORT XLOPER12 *xll_##cname(double p0)
#define XLL_PROTO_QQQQQQQ(cname) XLL_EXPORT XLOPER12 *xll_##cname(XLOPER12 *p0, XLOPER12 *p1, XLOPER12 *p2, XLOPER12 *p3, XLOPER12 *p4, XLOPER12 *p5, XLOPER12 *p6)
#define XLL_PROTO_QQQBB(cname) XLL_EXPORT XLOPER12 *xll_##cname(XLOPER12 *p0, XLOPER12 *p1, XLOPER12 *p2, double p3, double p4)
#define XLL_PROTO_QQQBBB(cname) XLL_EXPORT XLOPER12 *xll_##cname(XLOPER12 *p0, XLOPER12 *p1, XLOPER12 *p2, double p3, double p4, double p5)
#define XLL_PROTO_QQBBBB(cname) XLL_EXPORT XLOPER12 *xll_##cname(XLOPER12 *p0, XLOPER12 *p1, double p2, double p3, double p4, double p5)
#define XLL_PROTO_BBBB(cname) XLL_EXPORT XLOPER12 *xll_##cname(double p0, double p1, double p2, double p3)
#define XLL_PROTO_QQQQQBB(cname) XLL_EXPORT XLOPER12 *xll_##cname(XLOPER12 *p0, XLOPER12 *p1, XLOPER12 *p2, XLOPER12 *p3, XLOPER12 *p4, double p5, double p6)
#define XLL_PROTO_QQB(cname) XLL_EXPORT XLOPER12 *xll_##cname(XLOPER12 *p0, XLOPER12 *p1, double p2)
#define XLL_PROTO_QQQQBB(cname) XLL_EXPORT XLOPER12 *xll_##cname(XLOPER12 *p0, XLOPER12 *p1, XLOPER12 *p2, XLOPER12 *p3, double p4, double p5)
#define XLL_PROTO_QBBB(cname) XLL_EXPORT XLOPER12 *xll_##cname(XLOPER12 *p0, double p1, double p2, double p3)
#define XLL_PROTO_QB(cname) XLL_EXPORT XLOPER12 *xll_##cname(XLOPER12 *p0, double p1)
#define XLL_PROTO_QBQBB(cname) XLL_EXPORT XLOPER12 *xll_##cname(XLOPER12 *p0, double p1, XLOPER12 *p2, double p3, double p4)
#define XLL_PROTO_QQQB(cname) XLL_EXPORT XLOPER12 *xll_##cname(XLOPER12 *p0, XLOPER12 *p1, XLOPER12 *p2, double p3)
#define XLL_PROTO_QQQQB(cname) XLL_EXPORT XLOPER12 *xll_##cname(XLOPER12 *p0, XLOPER12 *p1, XLOPER12 *p2, XLOPER12 *p3, double p4)
#define XLL_PROTO_QBQBBB(cname) XLL_EXPORT XLOPER12 *xll_##cname(XLOPER12 *p0, double p1, XLOPER12 *p2, double p3, double p4, double p5)
// NOLINTEND(bugprone-macro-parentheses)

#define XLL_BODY_Q(cname, ctype) \
    XLL_PROTO_Q(cname) \
    { \
        XLOPER12 *q[] = {p0}; \
        const double b[] = {0.0}; \
        return invoke_##cname(q, b); \
    }

#define XLL_BODY_QQ(cname, ctype) \
    XLL_PROTO_QQ(cname) \
    { \
        XLOPER12 *q[] = {p0, p1}; \
        const double b[] = {0.0}; \
        return invoke_##cname(q, b); \
    }

#define XLL_BODY_BBBBB(cname, ctype) \
    XLL_PROTO_BBBBB(cname) \
    { \
        XLOPER12 *q[] = {NULL}; \
        const double b[] = {p0, p1, p2, p3, p4}; \
        return invoke_##cname(q, b); \
    }

#define XLL_BODY_QQBQBBB(cname, ctype) \
    XLL_PROTO_QQBQBBB(cname) \
    { \
        XLOPER12 *q[] = {p0, p1, p3}; \
        const double b[] = {p2, p4, p5, p6}; \
        return invoke_##cname(q, b); \
    }

#define XLL_BODY_BB(cname, ctype) \
    XLL_PROTO_BB(cname) \
    { \
        XLOPER12 *q[] = {NULL}; \
        const double b[] = {p0, p1}; \
        return invoke_##cname(q, b); \
    }

#define XLL_BODY_BBB(cname, ctype) \
    XLL_PROTO_BBB(cname) \
    { \
        XLOPER12 *q[] = {NULL}; \
        const double b[] = {p0, p1, p2}; \
        return invoke_##cname(q, b); \
    }

#define XLL_BODY_B(cname, ctype) \
    XLL_PROTO_B(cname) \
    { \
        XLOPER12 *q[] = {NULL}; \
        const double b[] = {p0}; \
        return invoke_##cname(q, b); \
    }

#define XLL_BODY_QQQQQQQ(cname, ctype) \
    XLL_PROTO_QQQQQQQ(cname) \
    { \
        XLOPER12 *q[] = {p0, p1, p2, p3, p4, p5, p6}; \
        const double b[] = {0.0}; \
        return invoke_##cname(q, b); \
    }

#define XLL_BODY_QQQBB(cname, ctype) \
    XLL_PROTO_QQQBB(cname) \
    { \
        XLOPER12 *q[] = {p0, p1, p2}; \
        const double b[] = {p3, p4}; \
        return invoke_##cname(q, b); \
    }

#define XLL_BODY_QQQBBB(cname, ctype) \
    XLL_PROTO_QQQBBB(cname) \
    { \
        XLOPER12 *q[] = {p0, p1, p2}; \
        const double b[] = {p3, p4, p5}; \
        return invoke_##cname(q, b); \
    }

#define XLL_BODY_QQBBBB(cname, ctype) \
    XLL_PROTO_QQBBBB(cname) \
    { \
        XLOPER12 *q[] = {p0, p1}; \
        const double b[] = {p2, p3, p4, p5}; \
        return invoke_##cname(q, b); \
    }

#define XLL_BODY_BBBB(cname, ctype) \
    XLL_PROTO_BBBB(cname) \
    { \
        XLOPER12 *q[] = {NULL}; \
        const double b[] = {p0, p1, p2, p3}; \
        return invoke_##cname(q, b); \
    }

#define XLL_BODY_QQQQQBB(cname, ctype) \
    XLL_PROTO_QQQQQBB(cname) \
    { \
        XLOPER12 *q[] = {p0, p1, p2, p3, p4}; \
        const double b[] = {p5, p6}; \
        return invoke_##cname(q, b); \
    }

#define XLL_BODY_QQB(cname, ctype) \
    XLL_PROTO_QQB(cname) \
    { \
        XLOPER12 *q[] = {p0, p1}; \
        const double b[] = {p2}; \
        return invoke_##cname(q, b); \
    }

#define XLL_BODY_QQQQBB(cname, ctype) \
    XLL_PROTO_QQQQBB(cname) \
    { \
        XLOPER12 *q[] = {p0, p1, p2, p3}; \
        const double b[] = {p4, p5}; \
        return invoke_##cname(q, b); \
    }

#define XLL_BODY_QBBB(cname, ctype) \
    XLL_PROTO_QBBB(cname) \
    { \
        XLOPER12 *q[] = {p0}; \
        const double b[] = {p1, p2, p3}; \
        return invoke_##cname(q, b); \
    }

#define XLL_BODY_QB(cname, ctype) \
    XLL_PROTO_QB(cname) \
    { \
        XLOPER12 *q[] = {p0}; \
        const double b[] = {p1}; \
        return invoke_##cname(q, b); \
    }

#define XLL_BODY_QBQBB(cname, ctype) \
    XLL_PROTO_QBQBB(cname) \
    { \
        XLOPER12 *q[] = {p0, p2}; \
        const double b[] = {p1, p3, p4}; \
        return invoke_##cname(q, b); \
    }

#define XLL_BODY_QQQB(cname, ctype) \
    XLL_PROTO_QQQB(cname) \
    { \
        XLOPER12 *q[] = {p0, p1, p2}; \
        const double b[] = {p3}; \
        return invoke_##cname(q, b); \
    }

#define XLL_BODY_QQQQB(cname, ctype) \
    XLL_PROTO_QQQQB(cname) \
    { \
        XLOPER12 *q[] = {p0, p1, p2, p3}; \
        const double b[] = {p4}; \
        return invoke_##cname(q, b); \
    }

#define XLL_BODY_QBQBBB(cname, ctype) \
    XLL_PROTO_QBQBBB(cname) \
    { \
        XLOPER12 *q[] = {p0, p2}; \
        const double b[] = {p1, p3, p4, p5}; \
        return invoke_##cname(q, b); \
    }
#define XLL_UDF(shape, cname, id, types, names, help, ahelp, ctype) XLL_PROTO_##shape(cname);
#include "udf_list.h"
#undef XLL_UDF
#define XLL_UDF(shape, cname, id, types, names, help, ahelp, ctype) XLL_BODY_##shape(cname, ctype)
#include "udf_list.h"
#undef XLL_UDF

/* The checks use one NOLINT for declarations that cannot be parenthesised. */
/* ---- registration ---- */

typedef struct {
    const char *cname;
    const char *id;
    const char *types;
    const char *names;
    const char *help;
    const char *ahelp;
} udf_row;

static const udf_row g_rows[] = {
#define XLL_UDF(shape, cname, id, types, names, help, ahelp, ctype) \
    {#cname, id, types, names, help, ahelp},
#include "udf_list.h"
#undef XLL_UDF
};

/* Make a text value (length first) from a prefix and the piece number `piece` of `body`
 * (pieces are separated by '|'; a body with no separator is piece 0). Returns false when the
 * text is longer than the limit. The caller frees the text with release_text. */
static bool make_text(XLOPER12 *out, const char *prefix, const char *body, size_t piece)
{
    const char *start = body;
    for (size_t skip = 0; skip < piece; skip++) {
        const char *bar = strchr(start, '|');
        if (bar == NULL) {
            return false;
        }
        start = bar + 1;
    }
    const char *end = strchr(start, '|');
    const size_t body_len = end == NULL ? strlen(start) : (size_t)(end - start);
    const size_t prefix_len = strlen(prefix);
    const size_t total = prefix_len + body_len;
    if (total > XLL_MAX_TEXT) {
        return false;
    }
    XCHAR *text = malloc((total + 2) * sizeof *text);
    if (text == NULL) {
        return false;
    }
    text[0] = (XCHAR)total;
    for (size_t i = 0; i < prefix_len; i++) {
        text[i + 1] = (XCHAR)(unsigned char)prefix[i];
    }
    for (size_t i = 0; i < body_len; i++) {
        text[prefix_len + i + 1] = (XCHAR)(unsigned char)start[i];
    }
    text[total + 1] = 0;
    memset(out, 0, sizeof *out);
    out->xltype = xltypeStr;
    out->val.str = text;
    return true;
}

static void release_text(XLOPER12 *value)
{
    free(value->val.str);
    value->val.str = NULL;
}

static size_t count_names(const char *names)
{
    size_t count = 1;
    for (const char *p = names; *p != '\0'; p++) {
        if (*p == ',') {
            count++;
        }
    }
    return count;
}

/* Register one row. Returns true when Excel accepted it. */
static bool register_row(const udf_row *row, const XLOPER12 *module)
{
    enum { FIXED = 10 };
    const size_t count = count_names(row->names);
    if (count > XLL_MAX_ARGS) {
        return false;
    }
    XLOPER12 values[FIXED + XLL_MAX_ARGS];
    bool is_text[FIXED + XLL_MAX_ARGS] = {false};
    memset(values, 0, sizeof values);
    bool ok = true;
    values[0] = *module;
    ok = ok && make_text(&values[1], "xll_", row->cname, 0);
    is_text[1] = ok;
    ok = ok && make_text(&values[2], "", row->types, 0);
    is_text[2] = ok;
    ok = ok && make_text(&values[3], "SPECTRALEST.", row->id, 0);
    is_text[3] = ok;
    ok = ok && make_text(&values[4], "", row->names, 0);
    is_text[4] = ok;
    values[5].xltype = xltypeNum;
    values[5].val.num = 1.0;
    ok = ok && make_text(&values[6], "", "ricemath spectral-est", 0);
    is_text[6] = ok;
    values[7].xltype = xltypeMissing;
    values[8].xltype = xltypeMissing;
    ok = ok && make_text(&values[9], "", row->help, 0);
    is_text[9] = ok;
    for (size_t i = 0; ok && i < count; i++) {
        ok = make_text(&values[FIXED + i], "", row->ahelp, i);
        is_text[FIXED + i] = ok;
    }
    if (ok) {
        XLOPER12 *arguments[FIXED + XLL_MAX_ARGS];
        const size_t total = FIXED + count;
        for (size_t i = 0; i < total; i++) {
            arguments[i] = &values[i];
        }
        XLOPER12 reply;
        memset(&reply, 0, sizeof reply);
        ok = excel12v(xlfRegister, &reply, (int)total, arguments) == xlretSuccess;
        if (ok) {
            XLOPER12 *to_free[1] = {&reply};
            (void)excel12v(xlFree, NULL, 1, to_free);
        }
    }
    for (size_t i = 0; i < FIXED + XLL_MAX_ARGS; i++) {
        if (is_text[i]) {
            release_text(&values[i]);
        }
    }
    return ok;
}

XLL_EXPORT int xlAutoOpen(void);
XLL_EXPORT int xlAutoClose(void);
XLL_EXPORT XLOPER12 *xlAddInManagerInfo12(XLOPER12 *action);

XLL_EXPORT int xlAutoOpen(void)
{
    FARPROC found = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    if (found == NULL) {
        return 0;
    }
    memcpy((void *)&g_excel12, (const void *)&found, sizeof g_excel12);
    XLOPER12 module;
    memset(&module, 0, sizeof module);
    if (excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) {
        return 0;
    }
    bool ok = true;
    for (size_t i = 0; i < sizeof g_rows / sizeof g_rows[0]; i++) {
        ok = register_row(&g_rows[i], &module) && ok;
    }
    XLOPER12 *to_free[1] = {&module};
    (void)excel12v(xlFree, NULL, 1, to_free);
    return ok ? 1 : 0;
}

XLL_EXPORT int xlAutoClose(void)
{
    return 1;
}

/* The text for the add-in manager: length first, then the characters. */
static XCHAR g_info[] = {21, 'R', 'i', 'c', 'e', 'M', 'a', 't', 'h', ' ', 'S', 'p',
                         'e', 'c', 't', 'r', 'a', 'l', '-', 'e', 's', 't', 0};
static _Thread_local XLOPER12 t_info;

XLL_EXPORT XLOPER12 *xlAddInManagerInfo12(XLOPER12 *action)
{
    const bool wants_name = action != NULL
                            && ((action->xltype == xltypeNum && action->val.num == 1.0)
                                || (action->xltype == xltypeInt && action->val.w == 1));
    if (!wants_name) {
        return result_error(xlerrValue);
    }
    t_info.xltype = xltypeStr;
    t_info.val.str = g_info;
    return &t_info;
}

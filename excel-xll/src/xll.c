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
enum { XLL_MAX_CELLS = 1 << 24, XLL_MAX_TEXT = 255, XLL_MAX_ARGS = 4 };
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
static _Thread_local XLOPER12 t_cells[2];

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

static XLOPER12 *result_row2(double first, double second)
{
    t_cells[0].xltype = xltypeNum;
    t_cells[0].val.num = first;
    t_cells[1].xltype = xltypeNum;
    t_cells[1].val.num = second;
    t_result.xltype = xltypeMulti;
    t_result.val.array.lparray = t_cells;
    t_result.val.array.rows = 1;
    t_result.val.array.columns = 2;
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
    if (rows <= 0 || columns <= 0 || multi->val.array.lparray == NULL) {
        return xlerrValue;
    }
    const int64_t total = (int64_t)rows * (int64_t)columns;
    if (total > XLL_MAX_CELLS) {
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

/* ---- the shapes: prototypes, then bodies ---- */

/* The checks of the C lint step cannot put a declaration in parentheses: one NOLINT for each. */
// NOLINTBEGIN(bugprone-macro-parentheses): a declaration cannot be parenthesised
#define XLL_PROTO_SLICE_SCALAR(cname) XLL_EXPORT XLOPER12 *xll_##cname(XLOPER12 *window)
#define XLL_PROTO_FAP(cname) XLL_EXPORT XLOPER12 *xll_##cname(double power, double samples, double terms, double fit)
#define XLL_PROTO_CORR(cname) XLL_EXPORT XLOPER12 *xll_##cname(double coefficient, double pairs)
// NOLINTEND(bugprone-macro-parentheses)

#define XLL_BODY_SLICE_SCALAR(cname, ctype) \
    XLL_PROTO_SLICE_SCALAR(cname) \
    { \
        double out[1] = {0.0}; \
        double staging[1] = {0.0}; \
        double *data = NULL; \
        size_t len = 0; \
        const int code = slice_load(window, &data, &len); \
        if (code != 0) { \
            return result_error(code); \
        } \
        ctype args = {.window = {data, len}, .result = {out, 1, staging}}; \
        rm_detail detail; \
        memset(&detail, 0, sizeof detail); \
        const int32_t status = rm_spectralest_##cname(args, &detail); \
        free(data); \
        return status == RM_OK ? result_number(out[0]) : result_status(status); \
    }

#define XLL_BODY_FAP(cname, ctype) \
    XLL_PROTO_FAP(cname) \
    { \
        double out[1] = {0.0}; \
        double staging[1] = {0.0}; \
        size_t samples_n = 0; \
        size_t terms_n = 0; \
        size_t fit_n = 0; \
        if (!to_count(samples, &samples_n) || !to_count(terms, &terms_n) \
            || !to_count(fit, &fit_n) || fit_n > 1) { \
            return result_error(xlerrNum); \
        } \
        ctype args = {.power = power, \
                      .samples = samples_n, \
                      .terms = terms_n, \
                      .fit_mean = (uint32_t)fit_n, \
                      .result = {out, 1, staging}}; \
        rm_detail detail; \
        memset(&detail, 0, sizeof detail); \
        const int32_t status = rm_spectralest_##cname(args, &detail); \
        return status == RM_OK ? result_number(out[0]) : result_status(status); \
    }

#define XLL_BODY_CORR(cname, ctype) \
    XLL_PROTO_CORR(cname) \
    { \
        double out[2] = {0.0, 0.0}; \
        double staging[2] = {0.0, 0.0}; \
        size_t pairs_n = 0; \
        if (!to_count(pairs, &pairs_n)) { \
            return result_error(xlerrNum); \
        } \
        ctype args = {.r = coefficient, .pairs = pairs_n, .out = {out, 2, staging}}; \
        rm_detail detail; \
        memset(&detail, 0, sizeof detail); \
        const int32_t status = rm_spectralest_##cname(args, &detail); \
        return status == RM_OK ? result_row2(out[0], out[1]) : result_status(status); \
    }

#define XLL_UDF(shape, cname, id, types, names, help, ahelp, ctype) XLL_PROTO_##shape(cname);
#include "udf_list.h"
#undef XLL_UDF

#define XLL_UDF(shape, cname, id, types, names, help, ahelp, ctype) XLL_BODY_##shape(cname, ctype)
#include "udf_list.h"
#undef XLL_UDF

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

/* Console harness for the XLL, run under wine. It plays the part of Excel: it exports
 * MdCallBack12, loads the XLL, calls xlAutoOpen, checks the registration, then calls the
 * user functions and compares the result bits with the C library (linked into this program).
 * Usage: harness.exe <xll> <fixture results file> <fixture directory>. Exit code 0 = all pass. */
#include <windows.h>
#include <math.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "ricemath_spectral_est.h"
#include "xll_abi.h"

enum { MAX_CALLS = 64, MAX_TEXT = 256 };

typedef struct {
    char procedure[MAX_TEXT];
    char types[MAX_TEXT];
    char name[MAX_TEXT];
    char category[MAX_TEXT];
    int count;
} register_call;

static register_call g_calls[MAX_CALLS];
static int g_call_total = 0;
static int g_free_total = 0;
static int g_coerce_total = 0;
static int g_failures = 0;
static int g_checks = 0;

static void check(bool condition, const char *what)
{
    g_checks++;
    if (!condition) {
        g_failures++;
        printf("FAIL: %s\n", what);
    }
}

static void text_to_ascii(const XLOPER12 *value, char *out)
{
    out[0] = '\0';
    if (value->xltype != xltypeStr || value->val.str == NULL) {
        return;
    }
    const size_t len = (size_t)value->val.str[0];
    size_t i = 0;
    while (i < len && i + 1 < MAX_TEXT) {
        out[i] = (char)value->val.str[i + 1];
        i++;
    }
    out[i] = '\0';
}

/* The part of Excel that the XLL calls. */
XLL_EXPORT int MdCallBack12(int function, int count, XLOPER12 **arguments, XLOPER12 *result);

static XCHAR g_module[] = {11, 'h', 'a', 'r', 'n', 'e', 's', 's', '.', 'x', 'l', 'l', 0};
static XLOPER12 g_coerce_cells[3];

XLL_EXPORT int MdCallBack12(int function, int count, XLOPER12 **arguments, XLOPER12 *result)
{
    if (function == xlfRegister) {
        if (g_call_total < MAX_CALLS && count >= 10) {
            register_call *call = &g_calls[g_call_total];
            text_to_ascii(arguments[1], call->procedure);
            text_to_ascii(arguments[2], call->types);
            text_to_ascii(arguments[3], call->name);
            text_to_ascii(arguments[6], call->category);
            call->count = count;
        }
        g_call_total++;
        if (result != NULL) {
            result->xltype = xltypeNum;
            result->val.num = 1.0;
        }
        return xlretSuccess;
    }
    if (function == xlGetName && result != NULL) {
        result->xltype = xltypeStr;
        result->val.str = g_module;
        return xlretSuccess;
    }
    if (function == xlCoerce && result != NULL && count == 2) {
        for (int i = 0; i < 3; i++) {
            g_coerce_cells[i].xltype = xltypeNum;
            g_coerce_cells[i].val.num = 0.25 * (double)(i + 1);
        }
        result->xltype = xltypeMulti;
        result->val.array.lparray = g_coerce_cells;
        result->val.array.rows = 1;
        result->val.array.columns = 3;
        g_coerce_total++;
        return xlretSuccess;
    }
    if (function == xlFree) {
        g_free_total++;
        return xlretSuccess;
    }
    return -1;
}

/* ---- the rows of the list, as the harness sees them ---- */

typedef struct {
    const char *cname;
    const char *id;
    const char *types;
} expected_row;

static const expected_row g_expected[] = {
#define XLL_UDF(shape, cname, id, types, names, help, ahelp, ctype) {#cname, id, types},
#include "udf_list.h"
#undef XLL_UDF
};
#define ROW_TOTAL (sizeof g_expected / sizeof g_expected[0])

static void check_registration(void)
{
    check(g_call_total == (int)ROW_TOTAL, "one xlfRegister call for each row");
    for (size_t row = 0; row < ROW_TOTAL; row++) {
        char name[MAX_TEXT];
        char procedure[MAX_TEXT];
        (void)snprintf(name, sizeof name, "SPECTRALEST.%s", g_expected[row].id);
        (void)snprintf(procedure, sizeof procedure, "xll_%s", g_expected[row].cname);
        int seen = 0;
        for (int call = 0; call < g_call_total && call < MAX_CALLS; call++) {
            if (strcmp(g_calls[call].name, name) != 0) {
                continue;
            }
            seen++;
            check(strcmp(g_calls[call].procedure, procedure) == 0, "procedure name");
            check(strcmp(g_calls[call].types, g_expected[row].types) == 0, "type text");
            check(strcmp(g_calls[call].category, "ricemath spectral-est") == 0, "category");
            check(strchr(g_calls[call].types, '$') != NULL, "thread safe mark");
        }
        check(seen == 1, name);
    }
}

/* ---- calls of the user functions ---- */

typedef XLOPER12 *(*fn_slice)(XLOPER12 *);
typedef XLOPER12 *(*fn_four)(double, double, double, double);
typedef XLOPER12 *(*fn_two)(double, double);

static uint64_t bits(double value)
{
    uint64_t out = 0;
    memcpy(&out, &value, sizeof out);
    return out;
}

static void build_range(XLOPER12 *multi, XLOPER12 *cells, const double *values, int len)
{
    for (int i = 0; i < len; i++) {
        cells[i].xltype = xltypeNum;
        cells[i].val.num = values[i];
    }
    multi->xltype = xltypeMulti;
    multi->val.array.lparray = cells;
    multi->val.array.rows = 1;
    multi->val.array.columns = len;
}

static bool is_error(const XLOPER12 *value, int code)
{
    return value != NULL && value->xltype == xltypeErr && value->val.err == code;
}

static bool is_number_bits(const XLOPER12 *value, double want)
{
    return value != NULL && value->xltype == xltypeNum && bits(value->val.num) == bits(want);
}

static void check_slice(HMODULE xll, const char *cname, bool is_gain)
{
    char symbol[MAX_TEXT];
    (void)snprintf(symbol, sizeof symbol, "xll_%s", cname);
    FARPROC found = GetProcAddress(xll, symbol);
    check(found != NULL, symbol);
    if (found == NULL) {
        return;
    }
    fn_slice udf = NULL;
    memcpy((void *)&udf, (const void *)&found, sizeof udf);
    const double window[4] = {0.5, 1.0, 1.0, 0.5};
    double out[1] = {0.0};
    double staging[1] = {0.0};
    rm_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status = RM_INTERNAL;
    if (is_gain) {
        const rm_coherentgainargs args = {.window = {window, 4}, .result = {out, 1, staging}};
        status = rm_spectralest_coherent_gain(args, &detail);
    } else {
        const rm_noisebandwidthargs args = {.window = {window, 4}, .result = {out, 1, staging}};
        status = rm_spectralest_noise_bandwidth(args, &detail);
    }
    check(status == RM_OK, "C function accepts the valid window");
    XLOPER12 multi;
    XLOPER12 cells[4];
    build_range(&multi, cells, window, 4);
    check(is_number_bits(udf(&multi), out[0]), "valid window: bits of the C function");
    /* The same window as a one-row range after xlCoerce is not 4 cells, so only the status. */
    XLOPER12 reference;
    memset(&reference, 0, sizeof reference);
    reference.xltype = xltypeSRef;
    const int coerced_before = g_coerce_total;
    const XLOPER12 *got = udf(&reference);
    check(g_coerce_total == coerced_before + 1, "a reference is coerced once");
    check(got != NULL && got->xltype == xltypeNum, "a coerced reference gives a number");
    XLOPER12 *text_cell = &cells[1];
    text_cell->xltype = xltypeStr;
    check(is_error(udf(&multi), xlerrValue), "a text cell gives #VALUE!");
    check(is_error(udf(NULL), xlerrValue), "no argument gives #VALUE!");
    const double empty_sum[2] = {0.0, 0.0};
    build_range(&multi, cells, empty_sum, 2);
    memset(&detail, 0, sizeof detail);
    if (is_gain) {
        const rm_coherentgainargs args = {.window = {empty_sum, 2}, .result = {out, 1, staging}};
        status = rm_spectralest_coherent_gain(args, &detail);
    } else {
        const rm_noisebandwidthargs args = {.window = {empty_sum, 2}, .result = {out, 1, staging}};
        status = rm_spectralest_noise_bandwidth(args, &detail);
    }
    if (status != RM_OK) {
        check(is_error(udf(&multi), xlerrNum), "invalid window gives #NUM!");
    }
}

static void check_fap(HMODULE xll)
{
    FARPROC found = GetProcAddress(xll, "xll_false_alarm_probability");
    check(found != NULL, "xll_false_alarm_probability");
    if (found == NULL) {
        return;
    }
    fn_four udf = NULL;
    memcpy((void *)&udf, (const void *)&found, sizeof udf);
    double out[1] = {0.0};
    double staging[1] = {0.0};
    rm_detail detail;
    memset(&detail, 0, sizeof detail);
    const rm_falsealarmprobabilityargs args = {
        .power = 0.4, .samples = 20, .terms = 1, .fit_mean = 1, .result = {out, 1, staging}};
    check(rm_spectralest_false_alarm_probability(args, &detail) == RM_OK, "C function, valid");
    check(is_number_bits(udf(0.4, 20.0, 1.0, 1.0), out[0]), "false alarm: bits of the C function");
    check(is_error(udf(0.4, 2.0, 1.0, 1.0), xlerrNum), "2 samples gives #NUM!");
    check(is_error(udf(0.4, 20.5, 1.0, 1.0), xlerrNum), "a fraction of samples gives #NUM!");
    check(is_error(udf(0.4, 20.0, 1.0, 2.0), xlerrNum), "fit flag 2 gives #NUM!");
    check(is_error(udf(0.4, 9.1e15, 1.0, 1.0), xlerrNum), "an integer above 2^53 gives #NUM!");
    check(is_error(udf(-1.0, 20.0, 1.0, 1.0), xlerrNum), "negative power gives #NUM!");
}

static void check_corr(HMODULE xll)
{
    FARPROC found = GetProcAddress(xll, "xll_correlation_interval");
    check(found != NULL, "xll_correlation_interval");
    if (found == NULL) {
        return;
    }
    fn_two udf = NULL;
    memcpy((void *)&udf, (const void *)&found, sizeof udf);
    double out[2] = {0.0, 0.0};
    double staging[2] = {0.0, 0.0};
    rm_detail detail;
    memset(&detail, 0, sizeof detail);
    const rm_correlationintervalargs args = {.r = 0.5, .pairs = 10, .out = {out, 2, staging}};
    check(rm_spectralest_correlation_interval(args, &detail) == RM_OK, "C function, valid");
    const XLOPER12 *got = udf(0.5, 10.0);
    check(got != NULL && got->xltype == xltypeMulti && got->val.array.rows == 1
              && got->val.array.columns == 2,
          "a row of two cells");
    if (got != NULL && got->xltype == xltypeMulti) {
        check(is_number_bits(&got->val.array.lparray[0], out[0]), "lower error bits");
        check(is_number_bits(&got->val.array.lparray[1], out[1]), "upper error bits");
    }
    check(is_error(udf(1.0, 10.0), xlerrNum), "coefficient 1 gives #NUM!");
    check(is_error(udf(0.5, 3.0), xlerrNum), "3 pairs gives #NUM!");
}

static void check_manager(HMODULE xll)
{
    FARPROC found = GetProcAddress(xll, "xlAddInManagerInfo12");
    check(found != NULL, "xlAddInManagerInfo12");
    if (found == NULL) {
        return;
    }
    fn_slice info = NULL;
    memcpy((void *)&info, (const void *)&found, sizeof info);
    XLOPER12 action;
    memset(&action, 0, sizeof action);
    action.xltype = xltypeNum;
    action.val.num = 1.0;
    const XLOPER12 *name = info(&action);
    check(name != NULL && name->xltype == xltypeStr, "the manager gives a name");
}

// NOLINTNEXTLINE(bugprone-suspicious-include): the gate compiles the harness as one translation unit
#include "replay.c"

// NOLINTNEXTLINE(bugprone-suspicious-include): the gate compiles the document tests with the harness
#include "docs.c"

int main(int argc, char **argv)
{
    if (argc < 4) {
        printf("usage: harness <xll> <fixture results> <fixture directory>\n");
        return 2;
    }
    FILE *results = fopen(argv[2], "rb");
    check(results != NULL, "the fixture result file opens");
    if (results != NULL) {
        (void)fclose(results);
    }
    wchar_t wide[MAX_PATH];
    const int made = MultiByteToWideChar(CP_ACP, 0, argv[1], -1, wide, MAX_PATH);
    check(made > 0, "the XLL path converts");
    HMODULE xll = made > 0 ? LoadLibraryW(wide) : NULL;
    check(xll != NULL, "LoadLibraryW loads the XLL");
    if (xll != NULL) {
        FARPROC open_proc = GetProcAddress(xll, "xlAutoOpen");
        check(open_proc != NULL, "xlAutoOpen is exported");
        if (open_proc != NULL) {
            int (*open_fn)(void) = NULL;
            memcpy((void *)&open_fn, (const void *)&open_proc, sizeof open_fn);
            check(open_fn() == 1, "xlAutoOpen returns 1");
            check_registration();
            check_docs(xll);
            check_manifest(xll);
            check_replay(xll, argv[2]);
            check_all_cases(xll);
            check(g_free_total >= 1, "xlFree is called");
            check_slice(xll, "coherent_gain", true);
            check_slice(xll, "noise_bandwidth", false);
            check_fap(xll);
            check_corr(xll);
            check_manager(xll);
        }
        FARPROC close_proc = GetProcAddress(xll, "xlAutoClose");
        check(close_proc != NULL, "xlAutoClose is exported");
    }
    printf("harness: %d checks, %d failures, %d rows registered\n", g_checks, g_failures,
           g_call_total);
    return g_failures == 0 ? 0 : 1;
}

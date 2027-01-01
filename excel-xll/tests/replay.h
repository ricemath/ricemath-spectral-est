#ifndef EXCEL_XLL_TESTS_REPLAY_H
#define EXCEL_XLL_TESTS_REPLAY_H

/* Fixture replay and independent manifest coverage checks, included by the harness. */
static void check_manifest(HMODULE xll)
{
    FILE *file = fopen("excel/generated/functions.json", "rb");
    check(file != NULL, "manifest opens");
    if (file == NULL) { return; }
    char line[4096]; size_t count = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        char *id = strstr(line, "\"id\": \"");
        if (id == NULL) { continue; }
        id += 7; char *end = strchr(id, '\"');
        if (end == NULL) { check(false, "manifest id closes"); continue; }
        *end = '\0';
        char symbol[MAX_TEXT];
        for (size_t i = 0; id[i] != '\0'; i++) {
            if (id[i] >= 'A' && id[i] <= 'Z') { id[i] = (char)(id[i] + ('a' - 'A')); }
        }
        (void)snprintf(symbol, sizeof symbol, "xll_%s", id);
        check(GetProcAddress(xll, symbol) != NULL, symbol);
        bool registered = false;
        for (int row = 0; row < g_call_total && row < MAX_CALLS; row++) {
            registered = registered || strcmp(symbol, g_calls[row].procedure) == 0;
        }
        if (!registered) { printf("missing row for C export rm_spectralest_%s\n", id); }
        check(registered, symbol); count++;
    }
    check(!ferror(file) && count == ROW_TOTAL, "manifest and UDF rows have equal counts");
    (void)fclose(file);
}

/* Exact signatures are necessary on the Windows x64 ABI. */
static XLOPER12 *dispatch_B(FARPROC found, XLOPER12 *args)
{
    XLOPER12 *(*function)(double) = NULL;
    memcpy((void *)&function, (const void *)&found, sizeof function);
    return function(args[0].val.num);
}
static XLOPER12 *dispatch_BB(FARPROC found, XLOPER12 *args)
{
    XLOPER12 *(*function)(double, double) = NULL;
    memcpy((void *)&function, (const void *)&found, sizeof function);
    return function(args[0].val.num, args[1].val.num);
}
static XLOPER12 *dispatch_BBB(FARPROC found, XLOPER12 *args)
{
    XLOPER12 *(*function)(double, double, double) = NULL;
    memcpy((void *)&function, (const void *)&found, sizeof function);
    return function(args[0].val.num, args[1].val.num, args[2].val.num);
}
static XLOPER12 *dispatch_BBBB(FARPROC found, XLOPER12 *args)
{
    XLOPER12 *(*function)(double, double, double, double) = NULL;
    memcpy((void *)&function, (const void *)&found, sizeof function);
    return function(args[0].val.num, args[1].val.num, args[2].val.num, args[3].val.num);
}
static XLOPER12 *dispatch_BBBBB(FARPROC found, XLOPER12 *args)
{
    XLOPER12 *(*function)(double, double, double, double, double) = NULL;
    memcpy((void *)&function, (const void *)&found, sizeof function);
    return function(args[0].val.num, args[1].val.num, args[2].val.num, args[3].val.num, args[4].val.num);
}
static XLOPER12 *dispatch_Q(FARPROC found, XLOPER12 *args)
{
    XLOPER12 *(*function)(XLOPER12 *) = NULL;
    memcpy((void *)&function, (const void *)&found, sizeof function);
    return function(&args[0]);
}
static XLOPER12 *dispatch_QB(FARPROC found, XLOPER12 *args)
{
    XLOPER12 *(*function)(XLOPER12 *, double) = NULL;
    memcpy((void *)&function, (const void *)&found, sizeof function);
    return function(&args[0], args[1].val.num);
}
static XLOPER12 *dispatch_QBBB(FARPROC found, XLOPER12 *args)
{
    XLOPER12 *(*function)(XLOPER12 *, double, double, double) = NULL;
    memcpy((void *)&function, (const void *)&found, sizeof function);
    return function(&args[0], args[1].val.num, args[2].val.num, args[3].val.num);
}
static XLOPER12 *dispatch_QBQBB(FARPROC found, XLOPER12 *args)
{
    XLOPER12 *(*function)(XLOPER12 *, double, XLOPER12 *, double, double) = NULL;
    memcpy((void *)&function, (const void *)&found, sizeof function);
    return function(&args[0], args[1].val.num, &args[2], args[3].val.num, args[4].val.num);
}
static XLOPER12 *dispatch_QBQBBB(FARPROC found, XLOPER12 *args)
{
    XLOPER12 *(*function)(XLOPER12 *, double, XLOPER12 *, double, double, double) = NULL;
    memcpy((void *)&function, (const void *)&found, sizeof function);
    return function(&args[0], args[1].val.num, &args[2], args[3].val.num, args[4].val.num, args[5].val.num);
}
static XLOPER12 *dispatch_QQ(FARPROC found, XLOPER12 *args)
{
    XLOPER12 *(*function)(XLOPER12 *, XLOPER12 *) = NULL;
    memcpy((void *)&function, (const void *)&found, sizeof function);
    return function(&args[0], &args[1]);
}
static XLOPER12 *dispatch_QQB(FARPROC found, XLOPER12 *args)
{
    XLOPER12 *(*function)(XLOPER12 *, XLOPER12 *, double) = NULL;
    memcpy((void *)&function, (const void *)&found, sizeof function);
    return function(&args[0], &args[1], args[2].val.num);
}
static XLOPER12 *dispatch_QQBBBB(FARPROC found, XLOPER12 *args)
{
    XLOPER12 *(*function)(XLOPER12 *, XLOPER12 *, double, double, double, double) = NULL;
    memcpy((void *)&function, (const void *)&found, sizeof function);
    return function(&args[0], &args[1], args[2].val.num, args[3].val.num, args[4].val.num, args[5].val.num);
}
static XLOPER12 *dispatch_QQBQBBB(FARPROC found, XLOPER12 *args)
{
    XLOPER12 *(*function)(XLOPER12 *, XLOPER12 *, double, XLOPER12 *, double, double, double) = NULL;
    memcpy((void *)&function, (const void *)&found, sizeof function);
    return function(&args[0], &args[1], args[2].val.num, &args[3], args[4].val.num, args[5].val.num, args[6].val.num);
}
static XLOPER12 *dispatch_QQQB(FARPROC found, XLOPER12 *args)
{
    XLOPER12 *(*function)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double) = NULL;
    memcpy((void *)&function, (const void *)&found, sizeof function);
    return function(&args[0], &args[1], &args[2], args[3].val.num);
}
static XLOPER12 *dispatch_QQQBB(FARPROC found, XLOPER12 *args)
{
    XLOPER12 *(*function)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double) = NULL;
    memcpy((void *)&function, (const void *)&found, sizeof function);
    return function(&args[0], &args[1], &args[2], args[3].val.num, args[4].val.num);
}
static XLOPER12 *dispatch_QQQBBB(FARPROC found, XLOPER12 *args)
{
    XLOPER12 *(*function)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double, double) = NULL;
    memcpy((void *)&function, (const void *)&found, sizeof function);
    return function(&args[0], &args[1], &args[2], args[3].val.num, args[4].val.num, args[5].val.num);
}
static XLOPER12 *dispatch_QQQQB(FARPROC found, XLOPER12 *args)
{
    XLOPER12 *(*function)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double) = NULL;
    memcpy((void *)&function, (const void *)&found, sizeof function);
    return function(&args[0], &args[1], &args[2], &args[3], args[4].val.num);
}
static XLOPER12 *dispatch_QQQQBB(FARPROC found, XLOPER12 *args)
{
    XLOPER12 *(*function)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double) = NULL;
    memcpy((void *)&function, (const void *)&found, sizeof function);
    return function(&args[0], &args[1], &args[2], &args[3], args[4].val.num, args[5].val.num);
}
static XLOPER12 *dispatch_QQQQQBB(FARPROC found, XLOPER12 *args)
{
    XLOPER12 *(*function)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double) = NULL;
    memcpy((void *)&function, (const void *)&found, sizeof function);
    return function(&args[0], &args[1], &args[2], &args[3], &args[4], args[5].val.num, args[6].val.num);
}
static XLOPER12 *dispatch_QQQQQQQ(FARPROC found, XLOPER12 *args)
{
    XLOPER12 *(*function)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *) = NULL;
    memcpy((void *)&function, (const void *)&found, sizeof function);
    return function(&args[0], &args[1], &args[2], &args[3], &args[4], &args[5], &args[6]);
}
typedef XLOPER12 *(*replay_dispatch)(FARPROC, XLOPER12 *);
static const replay_dispatch g_dispatch[] = {
#define XLL_UDF(shape, cname, id, types, names, help, ahelp, ctype) dispatch_##shape,
#include "udf_list.h"
#undef XLL_UDF
};
static XLOPER12 *replay_invoke(HMODULE xll, const char *name, XLOPER12 *args)
{
    char symbol[MAX_TEXT];
    (void)snprintf(symbol, sizeof symbol, "xll_%s", name);
    FARPROC found = GetProcAddress(xll, symbol);
    if (found == NULL) { return NULL; }
    for (size_t row = 0; row < ROW_TOTAL; row++) {
        if (strcmp(name, g_expected[row].cname) == 0) { return g_dispatch[row](found, args); }
    }
    return NULL;
}

/* Unlike strtok, this preserves empty fields and supports nested argument lists. */
static char *replay_field(char **cursor, char separator)
{
    char *start = *cursor;
    if (start == NULL) { return NULL; }
    char *end = strchr(start, separator);
    if (end == NULL) { *cursor = NULL; }
    else { *end = '\0'; *cursor = end + 1; }
    return start;
}

typedef struct { XLOPER12 values[7]; XLOPER12 *owned[8]; size_t used; bool wide; } replay_args;

static void replay_release(replay_args *args)
{
    for (size_t i = 0; i < args->used; i++) { free(args->owned[i]); }
    args->used = 0;
}

static bool replay_hex(const char *text, double *value)
{
    if (text == NULL || strlen(text) != 16) { return false; }
    for (size_t i = 0; i < 16; i++) {
        const char c = text[i];
        if (!((c >= '0' && c <= '9') || (c >= 'a' && c <= 'f') || (c >= 'A' && c <= 'F'))) { return false; }
    }
    char *end = NULL;
    const uint64_t raw = strtoull(text, &end, 16);
    if (end == text || *end != '\0') { return false; }
    memcpy(value, &raw, sizeof raw);
    return true;
}

static int replay_text(const char *text)
{
    static const char *const words[] = {"rectangular", "hann", "hamming", "blackman",
        "blackman_harris", "flat_top", "symmetric", "periodic", "none", "constant",
        "density", "spectrum"};
    char decoded[64] = {0};
    size_t len = strlen(text);
    if (len % 2 != 0 || len / 2 >= sizeof decoded) { return -1; }
    for (size_t i = 0; i < len / 2; i++) {
        const char pair[3] = {text[2 * i], text[2 * i + 1], 0};
        char *end = NULL;
        decoded[i] = (char)strtoul(pair, &end, 16);
        if (end == pair || *end != '\0') { return -1; }
    }
    for (size_t i = 0; i < sizeof words / sizeof words[0]; i++) {
        if (strcmp(words[i], decoded) == 0) { return i < 6 ? (int)i : (int)((i - 6) % 2); }
    }
    char *end = NULL;
    const long long number = strtoll(decoded, &end, 10);
    return end != decoded && *end == '\0' && number >= 0 && number <= INT32_MAX ? (int)number : -1;
}

static bool replay_list(char **cursor, const char *token, replay_args *args, XLOPER12 *value)
{
    char *end = NULL;
    const unsigned long long count = strtoull(token + 1, &end, 10);
    if (end == token + 1 || *end != '\0' || count > 1048576 || args->used >= 8) { return false; }
    XLOPER12 *cells = calloc(count == 0 ? 1 : (size_t)count, sizeof *cells);
    if (cells == NULL) { return false; }
    args->owned[args->used++] = cells;
    for (size_t i = 0; i < (size_t)count; i++) {
        cells[i].xltype = xltypeNum;
        if (!replay_hex(replay_field(cursor, ','), &cells[i].val.num)) { return false; }
    }
    value->xltype = xltypeMulti; value->val.array.lparray = cells;
    value->val.array.rows = 1; value->val.array.columns = (int32_t)count;
    return true;
}

static bool replay_parse(char *text, replay_args *args)
{
    if (strcmp(text, "-") == 0) { return true; }
    char *cursor = text;
    size_t count = 0;
    char *token = NULL;
    while ((token = replay_field(&cursor, ',')) != NULL) {
        if (count >= 7) { return false; }
        XLOPER12 *value = &args->values[count++]; value->xltype = xltypeNum;
        if (*token == 'n') {
            if (!replay_list(&cursor, token, args, value)) { return false; }
        } else if (*token == 't') {
            const int decoded = replay_text(token + 1);
            if (decoded < 0) { return false; }
            value->val.num = (double)decoded;
        } else if (*token == 'i') {
            char *end = NULL;
            const uint64_t integer = strtoull(token + 1, &end, 10);
            if (end == token + 1 || *end != '\0') { return false; }
            args->wide = args->wide || integer > UINT64_C(9007199254740992);
            value->val.num = (double)integer;
        } else if (!replay_hex(token, &value->val.num)) { return false; }
    }
    return true;
}

static bool replay_window(replay_args *args, XLOPER12 *value, double length, double kind)
{
    if (!(length >= 1.0 && length <= 1048576.0) || args->used >= 8) { return false; }
    const size_t n = (size_t)length;
    double *out = calloc(n, sizeof *out); double *staging = calloc(n, sizeof *staging);
    XLOPER12 *cells = calloc(n, sizeof *cells);
    if (out == NULL || staging == NULL || cells == NULL) {
        free(out); free(staging); free(cells); return false;
    }
    const rm_cosinewindowargs a = {(uint32_t)kind, 1, {out, n, staging}};
    const int32_t status = rm_spectralest_cosine_window(a, NULL);
    for (size_t i = 0; i < n; i++) { cells[i].xltype = xltypeNum; cells[i].val.num = out[i]; }
    free(out); free(staging);
    args->owned[args->used++] = cells;
    value->xltype = xltypeMulti; value->val.array.lparray = cells;
    value->val.array.rows = 1; value->val.array.columns = (int32_t)n;
    return status == RM_OK;
}

/* The result producer uses fixture argument order for these legacy rows. */
static bool replay_reorder(const char *name, replay_args *args)
{
    XLOPER12 *a = args->values; XLOPER12 old[7]; memcpy(old, a, sizeof old);
    if (strcmp(name, "dpss") == 0) { a[0] = old[1]; a[1] = old[2]; a[2] = old[0]; }
    if (strcmp(name, "welch") == 0) {
        a[0] = old[6]; a[1] = old[0]; a[3] = old[2]; a[4] = old[4]; a[5] = old[5];
        return replay_window(args, &a[2], old[1].val.num, old[3].val.num);
    }
    if (strcmp(name, "stft") == 0) {
        a[0] = old[2]; a[2] = old[1]; return replay_window(args, &a[1], old[0].val.num, 1.0);
    }
    if (strncmp(name, "multitaper", 10) == 0) { a[0] = old[3]; a[1] = old[0]; a[2] = old[1]; a[3] = old[2]; }
    if (strcmp(name, "lomb_scargle") == 0) {
        a[0] = old[2]; a[1] = old[3]; a[2] = old[4]; a[3] = old[5]; a[4] = old[0]; a[5] = old[1];
    }
    return true;
}

static bool replay_cell(const XLOPER12 *cell, char **cursor)
{
    double want = 0.0;
    if (!replay_hex(replay_field(cursor, ','), &want)) { return false; }
    if (is_number_bits(cell, want)) { return true; }
    static size_t shown = 0;
    if (shown++ < 10 && cell != NULL) {
        printf("replay cell type %u, bits %016llx, expected %016llx\n", (unsigned)cell->xltype,
               (unsigned long long)bits(cell->val.num), (unsigned long long)bits(want));
    }
    return false;
}
static bool replay_matrix(const XLOPER12 *got, char *text, bool dpss)
{
    const size_t rows = (size_t)got->val.array.rows;
    const size_t cols = (size_t)got->val.array.columns;
    if (rows == 0 || cols == 0) { return false; }
    const size_t used = cols - (dpss ? 1U : 0U);
    char *cursor = text;
    for (size_t row = 0; row < rows; row++) {
        for (size_t col = 0; col < used; col++) {
            if (!replay_cell(&got->val.array.lparray[row * cols + col], &cursor)) { return false; }
        }
    }
    return cursor == NULL;
}
static bool replay_compare(const XLOPER12 *got, char *text, int status, bool dpss)
{
    if (status != RM_OK) {
        const int code = status == RM_INVALID_INPUT || status == RM_LENGTH ? xlerrNum : xlerrValue;
        return is_error(got, code);
    }
    if (got == NULL) { return false; }
    if (got->xltype == xltypeMulti) { return replay_matrix(got, text, dpss); }
    char *cursor = text;
    return replay_cell(got, &cursor) && cursor == NULL;
}

static bool replay_registered(const char *name)
{
    for (size_t row = 0; row < ROW_TOTAL; row++) {
        if (strcmp(g_expected[row].cname, name) == 0) { return true; }
    }
    return false;
}

static bool replay_line(HMODULE xll, char *line, size_t *skipped, size_t *wide)
{
    char *cursor = line; char *fields[8] = {0};
    for (size_t i = 0; i < 8; i++) { fields[i] = replay_field(&cursor, '\t'); }
    if (fields[7] == NULL || strcmp(fields[1], "f64") != 0) { return false; }
    char *colon = strchr(fields[3], ':'); if (colon == NULL) { return false; } *colon = '\0';
    const char *name = fields[3];
    if (!replay_registered(name)) {
        if (*skipped < 20) { printf("unregistered fixture function: %s\n", name); }
        (*skipped)++; return true;
    }
    replay_args args = {0};
    bool ok = replay_parse(fields[4], &args);
    if (args.wide) { (*wide)++; }
    else if (ok && replay_reorder(name, &args)) {
        const XLOPER12 *got = replay_invoke(xll, name, args.values);
        ok = replay_compare(got, fields[5], (int)strtol(fields[6], NULL, 10), strcmp(name, "dpss") == 0);
    } else { ok = false; }
    replay_release(&args);
    return ok;
}

static void check_replay(HMODULE xll, const char *path)
{
    FILE *file = fopen(path, "rb"); check(file != NULL, "replay: results file opens");
    if (file == NULL) { return; }
    char *line = malloc(1048576);
    if (line == NULL) { (void)fclose(file); check(false, "replay allocation"); return; }
    size_t lines = 0; size_t skipped = 0; size_t wide = 0; size_t differences = 0; bool ended = false;
    while (fgets(line, 1048576, file) != NULL) {
        const size_t end = strcspn(line, "\r\n");
        if (end >= 1048575) { differences++; break; }
        line[end] = '\0';
        if (strncmp(line, "END ", 4) == 0) { ended = strtoull(line + 4, NULL, 10) == lines; break; }
        if (strncmp(line, "R\t", 2) != 0) { differences++; continue; }
        lines++;
        if (!replay_line(xll, line, &skipped, &wide)) {
            differences++; if (differences <= 10) { printf("replay difference at R line %llu (%s)\n", (unsigned long long)lines, line); }
        }
    }
    check(!ferror(file) && ended && lines != 0, "replay: END count and complete input");
    check(differences == 0, "replay: registered rows have identical bits or Excel errors");
    printf("replay: %llu R lines, %llu unregistered, %llu integers above 2^53, %llu differences\n",
           (unsigned long long)lines, (unsigned long long)skipped, (unsigned long long)wide, (unsigned long long)differences);
    free(line); (void)fclose(file);
}

/* These small inputs test argument order, calling convention and result shape against C. */
static const double g_signal[] = {1, 2, 4, 2, 0, 1, 3, 2};
static const double g_times[] = {0, 1, 2, 3, 4, 5, 6, 7};
static const double g_errors[] = {.1, .1, .1, .1, .1, .1, .1, .1};
static const double g_window[] = {1, 1, 1, 1};
static const double g_edges[] = {0, 2, 4, 9};
static const double g_lags[] = {0, 1};
static const double g_frequencies[] = {.1, .2, .3};
static const rm_complex_f64 g_complex[] = {{1,0},{0,1},{-1,0},{0,-1},{1,0},{0,1},{-1,0},{0,-1}};
static const rm_complex_f64 g_complex_errors[] = {{.01,.01},{.01,.01},{.01,.01},{.01,.01},{.01,.01},{.01,.01},{.01,.01},{.01,.01}};
typedef union {
    double real[512]; size_t counts[512]; uint64_t pairs[512];
    rm_complex_f64 complex[512]; rm_complexvariance_f64 variance[512];
    rm_polar_f64 polar[512]; rm_toneresult_f64 tone[512];
} reference_block;
static void reference_range(XLOPER12 *value, XLOPER12 *cells, const void *data, size_t count)
{
    const unsigned char *bytes = data;
    for (size_t i = 0; i < count; i++) {
        cells[i].xltype = xltypeNum; memcpy(&cells[i].val.num, bytes + i * sizeof(double), sizeof(double));
    }
    value->xltype = xltypeMulti; value->val.array.rows = 1;
    value->val.array.columns = (int32_t)count; value->val.array.lparray = cells;
}
static void reference_compare(const XLOPER12 *got, const double *want, size_t rows, size_t cols, const char *name)
{
    const bool scalar = rows == 1 && cols == 1;
    const bool shape = got != NULL && ((scalar && got->xltype == xltypeNum)
        || (got->xltype == xltypeMulti && got->val.array.rows == (int32_t)rows && got->val.array.columns == (int32_t)cols));
    check(shape, name);
    if (!shape) { return; }
    for (size_t i = 0; i < rows * cols; i++) {
        const XLOPER12 *cell = got->xltype == xltypeMulti ? &got->val.array.lparray[i] : got;
        check(is_number_bits(cell, want[i]), name);
    }
}
static void check_case_analytic_signal(HMODULE xll)
{
    rm_analyticsignalargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.x = (rm_view_f64){g_signal, 8}; reference_range(&args[0], cells[0], g_signal, 8); a.out = (rm_buffer_complex_f64){out[0].complex, 8, stage[0].complex};
    a.scratch = (rm_buffer_complex_f64){out[1].complex, 24, stage[1].complex}; const int32_t status = rm_spectralest_analytic_signal(a, NULL);
    check(status == RM_OK, "C valid: analytic_signal"); double want[16] = {0};
    for (size_t i = 0; i < 8; i++) {
        want[i * 2 + 0] = a.out.data[i].re;
        want[i * 2 + 1] = a.out.data[i].im;
    }
    reference_compare(replay_invoke(xll, "analytic_signal", args), want, 8, 2, "C bits: analytic_signal");
}

static void check_case_analytic_signal_u(HMODULE xll)
{
    rm_analyticsignaluargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.x = (rm_view_f64){g_signal, 8}; reference_range(&args[0], cells[0], g_signal, 8); a.std_dev = (rm_view_f64){g_errors, 8}; reference_range(&args[1], cells[1], g_errors, 8);
    a.out = (rm_buffer_complex_f64){out[0].complex, 8, stage[0].complex}; a.variance = (rm_buffer_complexvariance_f64){out[1].variance, 8, stage[1].variance};
    a.scratch = (rm_buffer_complex_f64){out[2].complex, 24, stage[2].complex}; const int32_t status = rm_spectralest_analytic_signal_u(a, NULL);
    check(status == RM_OK, "C valid: analytic_signal_u"); double want[40] = {0};
    for (size_t i = 0; i < 8; i++) {
        want[i * 5 + 0] = a.out.data[i].re;
        want[i * 5 + 1] = a.out.data[i].im;
        want[i * 5 + 2] = a.variance.data[i].re;
        want[i * 5 + 3] = a.variance.data[i].im;
        want[i * 5 + 4] = a.variance.data[i].covariance;
    }
    reference_compare(replay_invoke(xll, "analytic_signal_u", args), want, 8, 5, "C bits: analytic_signal_u");
}

static void check_case_bending_power_law(HMODULE xll)
{
    rm_powerlawargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    args[0].xltype = xltypeNum; args[0].val.num = 0.1; a.frequency = 0.1; args[1].xltype = xltypeNum; args[1].val.num = 1; a.amplitude = 1; args[2].xltype = xltypeNum; args[2].val.num = 0.2;
    a.knee_frequency = 0.2; args[3].xltype = xltypeNum; args[3].val.num = 1; a.slope_low = 1; args[4].xltype = xltypeNum; args[4].val.num = 2; a.slope_high = 2;
    a.out = (rm_buffer_f64){out[0].real, 1, stage[0].real}; const int32_t status = rm_spectralest_bending_power_law(a, NULL); check(status == RM_OK, "C valid: bending_power_law");
    double want[1] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 1 + 0] = a.out.data[i];
    }
    reference_compare(replay_invoke(xll, "bending_power_law", args), want, 1, 1, "C bits: bending_power_law");
}

static void check_case_broken_power_law(HMODULE xll)
{
    rm_powerlawargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    args[0].xltype = xltypeNum; args[0].val.num = 0.1; a.frequency = 0.1; args[1].xltype = xltypeNum; args[1].val.num = 1; a.amplitude = 1; args[2].xltype = xltypeNum; args[2].val.num = 0.2;
    a.knee_frequency = 0.2; args[3].xltype = xltypeNum; args[3].val.num = 1; a.slope_low = 1; args[4].xltype = xltypeNum; args[4].val.num = 2; a.slope_high = 2;
    a.out = (rm_buffer_f64){out[0].real, 1, stage[0].real}; const int32_t status = rm_spectralest_broken_power_law(a, NULL); check(status == RM_OK, "C valid: broken_power_law");
    double want[1] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 1 + 0] = a.out.data[i];
    }
    reference_compare(replay_invoke(xll, "broken_power_law", args), want, 1, 1, "C bits: broken_power_law");
}

static void check_case_coherence(HMODULE xll)
{
    rm_coherenceargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.x = (rm_view_f64){g_signal, 8}; reference_range(&args[0], cells[0], g_signal, 8); a.y = (rm_view_f64){g_signal, 8}; reference_range(&args[1], cells[1], g_signal, 8);
    args[2].xltype = xltypeNum; args[2].val.num = 8; a.rate = 8; a.window = (rm_view_f64){g_window, 4}; reference_range(&args[3], cells[3], g_window, 4);
    args[4].xltype = xltypeNum; args[4].val.num = 2; a.overlap = 2; args[5].xltype = xltypeNum; args[5].val.num = 0; a.detrend = 0; args[6].xltype = xltypeNum; args[6].val.num = 0;
    a.scaling = 0; a.out = (rm_buffer_f64){out[0].real, 3, stage[0].real}; a.scratch = (rm_buffer_f64){out[1].real, 64, stage[1].real};
    a.result = (rm_buffer_usize){out[2].counts, 1, stage[2].counts}; const int32_t status = rm_spectralest_coherence(a, NULL); check(status == RM_OK, "C valid: coherence");
    double want[3] = {0};
    for (size_t i = 0; i < 3; i++) {
        want[i * 1 + 0] = a.out.data[i];
    }
    reference_compare(replay_invoke(xll, "coherence", args), want, 3, 1, "C bits: coherence");
}

static void check_case_coherent_gain(HMODULE xll)
{
    rm_coherentgainargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.window = (rm_view_f64){g_window, 4}; reference_range(&args[0], cells[0], g_window, 4); a.result = (rm_buffer_f64){out[0].real, 1, stage[0].real};
    const int32_t status = rm_spectralest_coherent_gain(a, NULL); check(status == RM_OK, "C valid: coherent_gain"); double want[1] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 1 + 0] = a.result.data[i];
    }
    reference_compare(replay_invoke(xll, "coherent_gain", args), want, 1, 1, "C bits: coherent_gain");
}

static void check_case_correlation_interval(HMODULE xll)
{
    rm_correlationintervalargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    args[0].xltype = xltypeNum; args[0].val.num = 0.5; a.r = 0.5; args[1].xltype = xltypeNum; args[1].val.num = 10; a.pairs = 10; a.out = (rm_buffer_f64){out[0].real, 2, stage[0].real};
    const int32_t status = rm_spectralest_correlation_interval(a, NULL); check(status == RM_OK, "C valid: correlation_interval"); double want[2] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 2 + 0] = a.out.data[0];
        want[i * 2 + 1] = a.out.data[1];
    }
    reference_compare(replay_invoke(xll, "correlation_interval", args), want, 1, 2, "C bits: correlation_interval");
}

static void check_case_cosine_window(HMODULE xll)
{
    rm_cosinewindowargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    args[0].xltype = xltypeNum; args[0].val.num = 1; a.window = 1; args[1].xltype = xltypeNum; args[1].val.num = 1; a.symmetry = 1; args[2].xltype = xltypeNum; args[2].val.num = 8;
    a.out = (rm_buffer_f64){out[0].real, 8, stage[0].real}; const int32_t status = rm_spectralest_cosine_window(a, NULL); check(status == RM_OK, "C valid: cosine_window");
    double want[8] = {0};
    for (size_t i = 0; i < 8; i++) {
        want[i * 1 + 0] = a.out.data[i];
    }
    reference_compare(replay_invoke(xll, "cosine_window", args), want, 8, 1, "C bits: cosine_window");
}

static void check_case_cross_spectrum(HMODULE xll)
{
    rm_crossargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells; a.x = (rm_view_f64){g_signal, 8};
    reference_range(&args[0], cells[0], g_signal, 8); a.y = (rm_view_f64){g_signal, 8}; reference_range(&args[1], cells[1], g_signal, 8); args[2].xltype = xltypeNum; args[2].val.num = 8;
    a.rate = 8; a.window = (rm_view_f64){g_window, 4}; reference_range(&args[3], cells[3], g_window, 4); args[4].xltype = xltypeNum; args[4].val.num = 2; a.overlap = 2;
    args[5].xltype = xltypeNum; args[5].val.num = 0; a.detrend = 0; args[6].xltype = xltypeNum; args[6].val.num = 0; a.scaling = 0;
    a.out = (rm_buffer_complex_f64){out[0].complex, 3, stage[0].complex}; a.scratch = (rm_buffer_f64){out[1].real, 64, stage[1].real};
    a.result = (rm_buffer_usize){out[2].counts, 1, stage[2].counts}; const int32_t status = rm_spectralest_cross_spectrum(a, NULL); check(status == RM_OK, "C valid: cross_spectrum");
    double want[6] = {0};
    for (size_t i = 0; i < 3; i++) {
        want[i * 2 + 0] = a.out.data[i].re;
        want[i * 2 + 1] = a.out.data[i].im;
    }
    reference_compare(replay_invoke(xll, "cross_spectrum", args), want, 3, 2, "C bits: cross_spectrum");
}

static void check_case_cross_spectrum_scratch_len(HMODULE xll)
{
    rm_crossscratchlenargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    args[0].xltype = xltypeNum; args[0].val.num = 8; a.n = 8; a.result = (rm_buffer_usize){out[0].counts, 1, stage[0].counts};
    const int32_t status = rm_spectralest_cross_spectrum_scratch_len(a, NULL); check(status == RM_OK, "C valid: cross_spectrum_scratch_len"); double want[1] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 1 + 0] = (double)a.result.data[i];
    }
    reference_compare(replay_invoke(xll, "cross_spectrum_scratch_len", args), want, 1, 1, "C bits: cross_spectrum_scratch_len");
}

static void check_case_discrete_correlation(HMODULE xll)
{
    rm_discretecorrelationargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.t_a = (rm_view_f64){g_times, 8}; reference_range(&args[0], cells[0], g_times, 8); a.a = (rm_view_f64){g_signal, 8}; reference_range(&args[1], cells[1], g_signal, 8);
    a.std_dev_a = (rm_view_f64){g_errors, 8}; reference_range(&args[2], cells[2], g_errors, 8); a.t_b = (rm_view_f64){g_times, 8}; reference_range(&args[3], cells[3], g_times, 8);
    a.b = (rm_view_f64){g_signal, 8}; reference_range(&args[4], cells[4], g_signal, 8); a.std_dev_b = (rm_view_f64){g_errors, 8}; reference_range(&args[5], cells[5], g_errors, 8);
    a.lag_edges = (rm_view_f64){g_edges, 4}; reference_range(&args[6], cells[6], g_edges, 4); a.correlation = (rm_buffer_f64){out[0].real, 3, stage[0].real};
    a.std_err = (rm_buffer_f64){out[1].real, 3, stage[1].real}; a.pairs = (rm_buffer_u64){out[2].pairs, 3, stage[2].pairs}; a.work = (rm_buffer_f64){out[3].real, 6, stage[3].real};
    const int32_t status = rm_spectralest_discrete_correlation(a, NULL); check(status == RM_OK, "C valid: discrete_correlation"); double want[9] = {0};
    for (size_t i = 0; i < 3; i++) {
        want[i * 3 + 0] = a.correlation.data[i];
        want[i * 3 + 1] = a.std_err.data[i];
        want[i * 3 + 2] = (double)a.pairs.data[i];
    }
    reference_compare(replay_invoke(xll, "discrete_correlation", args), want, 3, 3, "C bits: discrete_correlation");
}

static void check_case_dpss(HMODULE xll)
{
    rm_dpssargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    args[0].xltype = xltypeNum; args[0].val.num = 1.5; a.half_bandwidth = 1.5; args[1].xltype = xltypeNum; args[1].val.num = 2; a.count = 2; args[2].xltype = xltypeNum; args[2].val.num = 8;
    a.out = (rm_buffer_f64){out[0].real, 16, stage[0].real}; a.ratios = (rm_buffer_f64){out[1].real, 2, stage[1].real}; a.work = (rm_buffer_f64){out[2].real, 24, stage[2].real};
    const int32_t status = rm_spectralest_dpss(a, NULL); check(status == RM_OK, "C valid: dpss"); double want[18] = {0};
    for (size_t i = 0; i < 2; i++) {
        for (size_t j = 0; j < 8; j++) { want[i * 9 + j] = a.out.data[i * 8 + j]; }
        want[i * 9 + 8] = a.ratios.data[i];
    }
    reference_compare(replay_invoke(xll, "dpss", args), want, 2, 9, "C bits: dpss");
}

static void check_case_drw_covariance(HMODULE xll)
{
    rm_drwmodelargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    args[0].xltype = xltypeNum; args[0].val.num = 1; a.x = 1; args[1].xltype = xltypeNum; args[1].val.num = 1; a.std_dev = 1; args[2].xltype = xltypeNum; args[2].val.num = 3; a.tau = 3;
    a.out = (rm_buffer_f64){out[0].real, 1, stage[0].real}; const int32_t status = rm_spectralest_drw_covariance(a, NULL); check(status == RM_OK, "C valid: drw_covariance");
    double want[1] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 1 + 0] = a.out.data[i];
    }
    reference_compare(replay_invoke(xll, "drw_covariance", args), want, 1, 1, "C bits: drw_covariance");
}

static void check_case_drw_covariance_u(HMODULE xll)
{
    rm_drwmodeluargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    args[0].xltype = xltypeNum; args[0].val.num = 1; a.x = 1; args[1].xltype = xltypeNum; args[1].val.num = 1; a.std_dev = 1; args[2].xltype = xltypeNum; args[2].val.num = 3; a.tau = 3;
    args[3].xltype = xltypeNum; args[3].val.num = 0.1; a.std_dev_u = 0.1; args[4].xltype = xltypeNum; args[4].val.num = 0.1; a.tau_u = 0.1;
    a.out = (rm_buffer_f64){out[0].real, 2, stage[0].real}; const int32_t status = rm_spectralest_drw_covariance_u(a, NULL); check(status == RM_OK, "C valid: drw_covariance_u");
    double want[2] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 2 + 0] = a.out.data[0];
        want[i * 2 + 1] = a.out.data[1];
    }
    reference_compare(replay_invoke(xll, "drw_covariance_u", args), want, 1, 2, "C bits: drw_covariance_u");
}

static void check_case_drw_fit_mean(HMODULE xll)
{
    rm_drwfitmeanargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.t = (rm_view_f64){g_times, 8}; reference_range(&args[0], cells[0], g_times, 8); a.y = (rm_view_f64){g_signal, 8}; reference_range(&args[1], cells[1], g_signal, 8);
    a.std_dev = (rm_view_f64){g_errors, 8}; reference_range(&args[2], cells[2], g_errors, 8); args[3].xltype = xltypeNum; args[3].val.num = 1; a.walk_std_dev = 1;
    args[4].xltype = xltypeNum; args[4].val.num = 3; a.tau = 3; a.out = (rm_buffer_f64){out[0].real, 3, stage[0].real}; const int32_t status = rm_spectralest_drw_fit_mean(a, NULL);
    check(status == RM_OK, "C valid: drw_fit_mean"); double want[3] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 3 + 0] = a.out.data[0];
        want[i * 3 + 1] = a.out.data[1];
        want[i * 3 + 2] = a.out.data[2];
    }
    reference_compare(replay_invoke(xll, "drw_fit_mean", args), want, 1, 3, "C bits: drw_fit_mean");
}

static void check_case_drw_from_driving_amplitude(HMODULE xll)
{
    rm_drwwalkargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    args[0].xltype = xltypeNum; args[0].val.num = 1; a.amplitude = 1; args[1].xltype = xltypeNum; args[1].val.num = 3; a.tau = 3; a.out = (rm_buffer_f64){out[0].real, 2, stage[0].real};
    const int32_t status = rm_spectralest_drw_from_driving_amplitude(a, NULL); check(status == RM_OK, "C valid: drw_from_driving_amplitude"); double want[2] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 2 + 0] = a.out.data[0];
        want[i * 2 + 1] = a.out.data[1];
    }
    reference_compare(replay_invoke(xll, "drw_from_driving_amplitude", args), want, 1, 2, "C bits: drw_from_driving_amplitude");
}

static void check_case_drw_from_sf_infinity(HMODULE xll)
{
    rm_drwwalkargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    args[0].xltype = xltypeNum; args[0].val.num = 1; a.amplitude = 1; args[1].xltype = xltypeNum; args[1].val.num = 3; a.tau = 3; a.out = (rm_buffer_f64){out[0].real, 2, stage[0].real};
    const int32_t status = rm_spectralest_drw_from_sf_infinity(a, NULL); check(status == RM_OK, "C valid: drw_from_sf_infinity"); double want[2] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 2 + 0] = a.out.data[0];
        want[i * 2 + 1] = a.out.data[1];
    }
    reference_compare(replay_invoke(xll, "drw_from_sf_infinity", args), want, 1, 2, "C bits: drw_from_sf_infinity");
}

static void check_case_drw_log_likelihood(HMODULE xll)
{
    rm_drwlikelihoodargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.t = (rm_view_f64){g_times, 8}; reference_range(&args[0], cells[0], g_times, 8); a.y = (rm_view_f64){g_signal, 8}; reference_range(&args[1], cells[1], g_signal, 8);
    a.std_dev = (rm_view_f64){g_errors, 8}; reference_range(&args[2], cells[2], g_errors, 8); args[3].xltype = xltypeNum; args[3].val.num = 0; a.mean = 0;
    args[4].xltype = xltypeNum; args[4].val.num = 1; a.walk_std_dev = 1; args[5].xltype = xltypeNum; args[5].val.num = 3; a.tau = 3; a.out = (rm_buffer_f64){out[0].real, 1, stage[0].real};
    const int32_t status = rm_spectralest_drw_log_likelihood(a, NULL); check(status == RM_OK, "C valid: drw_log_likelihood"); double want[1] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 1 + 0] = a.out.data[i];
    }
    reference_compare(replay_invoke(xll, "drw_log_likelihood", args), want, 1, 1, "C bits: drw_log_likelihood");
}

static void check_case_drw_power(HMODULE xll)
{
    rm_drwmodelargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    args[0].xltype = xltypeNum; args[0].val.num = 0.1; a.x = 0.1; args[1].xltype = xltypeNum; args[1].val.num = 1; a.std_dev = 1; args[2].xltype = xltypeNum; args[2].val.num = 3; a.tau = 3;
    a.out = (rm_buffer_f64){out[0].real, 1, stage[0].real}; const int32_t status = rm_spectralest_drw_power(a, NULL); check(status == RM_OK, "C valid: drw_power"); double want[1] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 1 + 0] = a.out.data[i];
    }
    reference_compare(replay_invoke(xll, "drw_power", args), want, 1, 1, "C bits: drw_power");
}

static void check_case_drw_power_u(HMODULE xll)
{
    rm_drwmodeluargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    args[0].xltype = xltypeNum; args[0].val.num = 0.1; a.x = 0.1; args[1].xltype = xltypeNum; args[1].val.num = 1; a.std_dev = 1; args[2].xltype = xltypeNum; args[2].val.num = 3; a.tau = 3;
    args[3].xltype = xltypeNum; args[3].val.num = 0.1; a.std_dev_u = 0.1; args[4].xltype = xltypeNum; args[4].val.num = 0.1; a.tau_u = 0.1;
    a.out = (rm_buffer_f64){out[0].real, 2, stage[0].real}; const int32_t status = rm_spectralest_drw_power_u(a, NULL); check(status == RM_OK, "C valid: drw_power_u"); double want[2] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 2 + 0] = a.out.data[0];
        want[i * 2 + 1] = a.out.data[1];
    }
    reference_compare(replay_invoke(xll, "drw_power_u", args), want, 1, 2, "C bits: drw_power_u");
}

static void check_case_drw_simulate(HMODULE xll)
{
    rm_drwsimulateargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.t = (rm_view_f64){g_times, 8}; reference_range(&args[0], cells[0], g_times, 8); a.std_dev = (rm_view_f64){g_errors, 8}; reference_range(&args[1], cells[1], g_errors, 8);
    args[2].xltype = xltypeNum; args[2].val.num = 0; a.mean = 0; args[3].xltype = xltypeNum; args[3].val.num = 1; a.walk_std_dev = 1; args[4].xltype = xltypeNum; args[4].val.num = 3;
    a.tau = 3; args[5].xltype = xltypeNum; args[5].val.num = 42; a.seed = 42; a.out = (rm_buffer_f64){out[0].real, 8, stage[0].real};
    const int32_t status = rm_spectralest_drw_simulate(a, NULL); check(status == RM_OK, "C valid: drw_simulate"); double want[8] = {0};
    for (size_t i = 0; i < 8; i++) {
        want[i * 1 + 0] = a.out.data[i];
    }
    reference_compare(replay_invoke(xll, "drw_simulate", args), want, 8, 1, "C bits: drw_simulate");
}

static void check_case_drw_structure_function(HMODULE xll)
{
    rm_drwmodelargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    args[0].xltype = xltypeNum; args[0].val.num = 1; a.x = 1; args[1].xltype = xltypeNum; args[1].val.num = 1; a.std_dev = 1; args[2].xltype = xltypeNum; args[2].val.num = 3; a.tau = 3;
    a.out = (rm_buffer_f64){out[0].real, 1, stage[0].real}; const int32_t status = rm_spectralest_drw_structure_function(a, NULL); check(status == RM_OK, "C valid: drw_structure_function");
    double want[1] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 1 + 0] = a.out.data[i];
    }
    reference_compare(replay_invoke(xll, "drw_structure_function", args), want, 1, 1, "C bits: drw_structure_function");
}

static void check_case_drw_structure_function_u(HMODULE xll)
{
    rm_drwmodeluargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    args[0].xltype = xltypeNum; args[0].val.num = 1; a.x = 1; args[1].xltype = xltypeNum; args[1].val.num = 1; a.std_dev = 1; args[2].xltype = xltypeNum; args[2].val.num = 3; a.tau = 3;
    args[3].xltype = xltypeNum; args[3].val.num = 0.1; a.std_dev_u = 0.1; args[4].xltype = xltypeNum; args[4].val.num = 0.1; a.tau_u = 0.1;
    a.out = (rm_buffer_f64){out[0].real, 2, stage[0].real}; const int32_t status = rm_spectralest_drw_structure_function_u(a, NULL);
    check(status == RM_OK, "C valid: drw_structure_function_u"); double want[2] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 2 + 0] = a.out.data[0];
        want[i * 2 + 1] = a.out.data[1];
    }
    reference_compare(replay_invoke(xll, "drw_structure_function_u", args), want, 1, 2, "C bits: drw_structure_function_u");
}

static void check_case_excess_variance(HMODULE xll)
{
    rm_excessvarianceargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.y = (rm_view_f64){g_signal, 8}; reference_range(&args[0], cells[0], g_signal, 8); a.std_dev = (rm_view_f64){g_errors, 8}; reference_range(&args[1], cells[1], g_errors, 8);
    a.out = (rm_buffer_f64){out[0].real, 8, stage[0].real}; const int32_t status = rm_spectralest_excess_variance(a, NULL); check(status == RM_OK, "C valid: excess_variance");
    double want[8] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 8 + 0] = a.out.data[0];
        want[i * 8 + 1] = a.out.data[1];
        want[i * 8 + 2] = a.out.data[2];
        want[i * 8 + 3] = a.out.data[3];
        want[i * 8 + 4] = a.out.data[4];
        want[i * 8 + 5] = a.out.data[5];
        want[i * 8 + 6] = a.out.data[6];
        want[i * 8 + 7] = a.out.data[7];
    }
    reference_compare(replay_invoke(xll, "excess_variance", args), want, 1, 8, "C bits: excess_variance");
}

static void check_case_false_alarm_probability(HMODULE xll)
{
    rm_falsealarmprobabilityargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    args[0].xltype = xltypeNum; args[0].val.num = 0.4; a.power = 0.4; args[1].xltype = xltypeNum; args[1].val.num = 20; a.samples = 20; args[2].xltype = xltypeNum; args[2].val.num = 1;
    a.terms = 1; args[3].xltype = xltypeNum; args[3].val.num = 1; a.fit_mean = 1; a.result = (rm_buffer_f64){out[0].real, 1, stage[0].real};
    const int32_t status = rm_spectralest_false_alarm_probability(a, NULL); check(status == RM_OK, "C valid: false_alarm_probability"); double want[1] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 1 + 0] = a.result.data[i];
    }
    reference_compare(replay_invoke(xll, "false_alarm_probability", args), want, 1, 1, "C bits: false_alarm_probability");
}

static void check_case_fast_scratch_len(HMODULE xll)
{
    rm_fastscratchlenargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    args[0].xltype = xltypeNum; args[0].val.num = 2; a.count = 2; args[1].xltype = xltypeNum; args[1].val.num = 1; a.terms = 1; args[2].xltype = xltypeNum; args[2].val.num = 1;
    a.fit_mean = 1; a.result = (rm_buffer_usize){out[0].counts, 1, stage[0].counts}; const int32_t status = rm_spectralest_fast_scratch_len(a, NULL);
    check(status == RM_OK, "C valid: fast_scratch_len"); double want[1] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 1 + 0] = (double)a.result.data[i];
    }
    reference_compare(replay_invoke(xll, "fast_scratch_len", args), want, 1, 1, "C bits: fast_scratch_len");
}

static void check_case_interpolated_cross_correlation(HMODULE xll)
{
    rm_interpolatedcorrelationargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.t_a = (rm_view_f64){g_times, 8}; reference_range(&args[0], cells[0], g_times, 8); a.a = (rm_view_f64){g_signal, 8}; reference_range(&args[1], cells[1], g_signal, 8);
    a.t_b = (rm_view_f64){g_times, 8}; reference_range(&args[2], cells[2], g_times, 8); a.b = (rm_view_f64){g_signal, 8}; reference_range(&args[3], cells[3], g_signal, 8);
    a.lags = (rm_view_f64){g_lags, 2}; reference_range(&args[4], cells[4], g_lags, 2); args[5].xltype = xltypeNum; args[5].val.num = 2; a.mode = 2;
    args[6].xltype = xltypeNum; args[6].val.num = 3; a.min_pairs = 3; a.correlation = (rm_buffer_f64){out[0].real, 2, stage[0].real};
    a.pairs = (rm_buffer_usize){out[1].counts, 2, stage[1].counts}; const int32_t status = rm_spectralest_interpolated_cross_correlation(a, NULL);
    check(status == RM_OK, "C valid: interpolated_cross_correlation"); double want[4] = {0};
    for (size_t i = 0; i < 2; i++) {
        want[i * 2 + 0] = a.correlation.data[i];
        want[i * 2 + 1] = (double)a.pairs.data[i];
    }
    reference_compare(replay_invoke(xll, "interpolated_cross_correlation", args), want, 2, 2, "C bits: interpolated_cross_correlation");
}

static void check_case_istft(HMODULE xll)
{
    rm_istftargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.x = (rm_view_complex_f64){g_complex, 6}; reference_range(&args[0], cells[0], g_complex, 12); a.window = (rm_view_f64){g_window, 4}; reference_range(&args[1], cells[1], g_window, 4);
    args[2].xltype = xltypeNum; args[2].val.num = 2; a.hop = 2; a.out = (rm_buffer_f64){out[0].real, 6, stage[0].real};
    a.scratch = (rm_buffer_complex_f64){out[1].complex, 8, stage[1].complex}; a.result = (rm_buffer_usize){out[2].counts, 1, stage[2].counts};
    const int32_t status = rm_spectralest_istft(a, NULL); check(status == RM_OK, "C valid: istft"); double want[6] = {0};
    for (size_t i = 0; i < 6; i++) {
        want[i * 1 + 0] = a.out.data[i];
    }
    reference_compare(replay_invoke(xll, "istft", args), want, 6, 1, "C bits: istft");
}

static void check_case_kaiser(HMODULE xll)
{
    rm_kaiserargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    args[0].xltype = xltypeNum; args[0].val.num = 2; a.beta = 2; args[1].xltype = xltypeNum; args[1].val.num = 8; a.out = (rm_buffer_f64){out[0].real, 8, stage[0].real};
    const int32_t status = rm_spectralest_kaiser(a, NULL); check(status == RM_OK, "C valid: kaiser"); double want[8] = {0};
    for (size_t i = 0; i < 8; i++) {
        want[i * 1 + 0] = a.out.data[i];
    }
    reference_compare(replay_invoke(xll, "kaiser", args), want, 8, 1, "C bits: kaiser");
}

static void check_case_lomb_scargle(HMODULE xll)
{
    rm_lombscargleargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.t = (rm_view_f64){g_times, 8}; reference_range(&args[0], cells[0], g_times, 8); a.y = (rm_view_f64){g_signal, 8}; reference_range(&args[1], cells[1], g_signal, 8);
    a.std_dev = (rm_view_f64){g_errors, 8}; reference_range(&args[2], cells[2], g_errors, 8); a.frequencies = (rm_view_f64){g_frequencies, 3};
    reference_range(&args[3], cells[3], g_frequencies, 3); args[4].xltype = xltypeNum; args[4].val.num = 1; a.terms = 1; args[5].xltype = xltypeNum; args[5].val.num = 1; a.fit_mean = 1;
    a.power = (rm_buffer_f64){out[0].real, 3, stage[0].real}; const int32_t status = rm_spectralest_lomb_scargle(a, NULL); check(status == RM_OK, "C valid: lomb_scargle");
    double want[3] = {0};
    for (size_t i = 0; i < 3; i++) {
        want[i * 1 + 0] = a.power.data[i];
    }
    reference_compare(replay_invoke(xll, "lomb_scargle", args), want, 3, 1, "C bits: lomb_scargle");
}

static void check_case_lomb_scargle_fast(HMODULE xll)
{
    rm_lombscarglefastargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.t = (rm_view_f64){g_times, 8}; reference_range(&args[0], cells[0], g_times, 8); a.y = (rm_view_f64){g_signal, 8}; reference_range(&args[1], cells[1], g_signal, 8);
    a.std_dev = (rm_view_f64){g_errors, 8}; reference_range(&args[2], cells[2], g_errors, 8); a.frequencies = (rm_view_f64){g_frequencies, 3};
    reference_range(&args[3], cells[3], g_frequencies, 3); args[4].xltype = xltypeNum; args[4].val.num = 1; a.terms = 1; args[5].xltype = xltypeNum; args[5].val.num = 1; a.fit_mean = 1;
    a.power = (rm_buffer_f64){out[0].real, 3, stage[0].real}; a.scratch = (rm_buffer_f64){out[1].real, 512, stage[1].real}; const int32_t status = rm_spectralest_lomb_scargle_fast(a, NULL);
    check(status == RM_OK, "C valid: lomb_scargle_fast"); double want[3] = {0};
    for (size_t i = 0; i < 3; i++) {
        want[i * 1 + 0] = a.power.data[i];
    }
    reference_compare(replay_invoke(xll, "lomb_scargle_fast", args), want, 3, 1, "C bits: lomb_scargle_fast");
}

static void check_case_lomb_scargle_u(HMODULE xll)
{
    rm_lombscargleuargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.t = (rm_view_f64){g_times, 8}; reference_range(&args[0], cells[0], g_times, 8); a.y = (rm_view_f64){g_signal, 8}; reference_range(&args[1], cells[1], g_signal, 8);
    a.std_dev = (rm_view_f64){g_errors, 8}; reference_range(&args[2], cells[2], g_errors, 8); a.frequencies = (rm_view_f64){g_frequencies, 3};
    reference_range(&args[3], cells[3], g_frequencies, 3); args[4].xltype = xltypeNum; args[4].val.num = 1; a.terms = 1; args[5].xltype = xltypeNum; args[5].val.num = 1; a.fit_mean = 1;
    a.power = (rm_buffer_f64){out[0].real, 3, stage[0].real}; a.uncertainty_std_dev = (rm_buffer_f64){out[1].real, 3, stage[1].real}; a.bias = (rm_buffer_f64){out[2].real, 3, stage[2].real};
    const int32_t status = rm_spectralest_lomb_scargle_u(a, NULL); check(status == RM_OK, "C valid: lomb_scargle_u"); double want[9] = {0};
    for (size_t i = 0; i < 3; i++) {
        want[i * 3 + 0] = a.power.data[i];
        want[i * 3 + 1] = a.uncertainty_std_dev.data[i];
        want[i * 3 + 2] = a.bias.data[i];
    }
    reference_compare(replay_invoke(xll, "lomb_scargle_u", args), want, 3, 3, "C bits: lomb_scargle_u");
}

static void check_case_multitaper(HMODULE xll)
{
    rm_multitaperargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.x = (rm_view_f64){g_signal, 8}; reference_range(&args[0], cells[0], g_signal, 8); args[1].xltype = xltypeNum; args[1].val.num = 8; a.rate = 8;
    args[2].xltype = xltypeNum; args[2].val.num = 1.5; a.half_bandwidth = 1.5; args[3].xltype = xltypeNum; args[3].val.num = 2; a.taper_count = 2;
    a.power = (rm_buffer_f64){out[0].real, 5, stage[0].real}; a.scratch = (rm_buffer_f64){out[1].real, 64, stage[1].real}; const int32_t status = rm_spectralest_multitaper(a, NULL);
    check(status == RM_OK, "C valid: multitaper"); double want[5] = {0};
    for (size_t i = 0; i < 5; i++) {
        want[i * 1 + 0] = a.power.data[i];
    }
    reference_compare(replay_invoke(xll, "multitaper", args), want, 5, 1, "C bits: multitaper");
}

static void check_case_multitaper_adaptive(HMODULE xll)
{
    rm_multitaperadaptiveargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.x = (rm_view_f64){g_signal, 8}; reference_range(&args[0], cells[0], g_signal, 8); args[1].xltype = xltypeNum; args[1].val.num = 8; a.rate = 8;
    args[2].xltype = xltypeNum; args[2].val.num = 1.5; a.half_bandwidth = 1.5; args[3].xltype = xltypeNum; args[3].val.num = 2; a.taper_count = 2;
    a.power = (rm_buffer_f64){out[0].real, 5, stage[0].real}; a.scratch = (rm_buffer_f64){out[1].real, 64, stage[1].real}; const int32_t status = rm_spectralest_multitaper_adaptive(a, NULL);
    check(status == RM_OK, "C valid: multitaper_adaptive"); double want[5] = {0};
    for (size_t i = 0; i < 5; i++) {
        want[i * 1 + 0] = a.power.data[i];
    }
    reference_compare(replay_invoke(xll, "multitaper_adaptive", args), want, 5, 1, "C bits: multitaper_adaptive");
}

static void check_case_multitaper_f_test(HMODULE xll)
{
    rm_multitaperftestargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.x = (rm_view_f64){g_signal, 8}; reference_range(&args[0], cells[0], g_signal, 8); args[1].xltype = xltypeNum; args[1].val.num = 8; a.rate = 8;
    args[2].xltype = xltypeNum; args[2].val.num = 1.5; a.half_bandwidth = 1.5; args[3].xltype = xltypeNum; args[3].val.num = 2; a.taper_count = 2;
    a.f = (rm_buffer_f64){out[0].real, 5, stage[0].real}; a.scratch = (rm_buffer_f64){out[1].real, 64, stage[1].real}; const int32_t status = rm_spectralest_multitaper_f_test(a, NULL);
    check(status == RM_OK, "C valid: multitaper_f_test"); double want[5] = {0};
    for (size_t i = 0; i < 5; i++) {
        want[i * 1 + 0] = a.f.data[i];
    }
    reference_compare(replay_invoke(xll, "multitaper_f_test", args), want, 5, 1, "C bits: multitaper_f_test");
}

static void check_case_multitaper_u(HMODULE xll)
{
    rm_multitaperuargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.x = (rm_view_f64){g_signal, 8}; reference_range(&args[0], cells[0], g_signal, 8); a.std_dev = (rm_view_f64){g_errors, 8}; reference_range(&args[1], cells[1], g_errors, 8);
    args[2].xltype = xltypeNum; args[2].val.num = 8; a.rate = 8; args[3].xltype = xltypeNum; args[3].val.num = 1.5; a.half_bandwidth = 1.5; args[4].xltype = xltypeNum; args[4].val.num = 2;
    a.taper_count = 2; args[5].xltype = xltypeNum; args[5].val.num = 0; a.weighting = 0; a.power = (rm_buffer_f64){out[0].real, 5, stage[0].real};
    a.uncertainty_std_dev = (rm_buffer_f64){out[1].real, 5, stage[1].real}; a.bias = (rm_buffer_f64){out[2].real, 5, stage[2].real};
    a.degrees_of_freedom = (rm_buffer_f64){out[3].real, 5, stage[3].real}; a.scratch = (rm_buffer_f64){out[4].real, 64, stage[4].real};
    const int32_t status = rm_spectralest_multitaper_u(a, NULL); check(status == RM_OK, "C valid: multitaper_u"); double want[20] = {0};
    for (size_t i = 0; i < 5; i++) {
        want[i * 4 + 0] = a.power.data[i];
        want[i * 4 + 1] = a.uncertainty_std_dev.data[i];
        want[i * 4 + 2] = a.bias.data[i];
        want[i * 4 + 3] = a.degrees_of_freedom.data[i];
    }
    reference_compare(replay_invoke(xll, "multitaper_u", args), want, 5, 4, "C bits: multitaper_u");
}

static void check_case_naff(HMODULE xll)
{
    rm_naffargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.x = (rm_view_complex_f64){g_complex, 8}; reference_range(&args[0], cells[0], g_complex, 16); args[1].xltype = xltypeNum; args[1].val.num = 1; a.count = 1;
    a.out = (rm_buffer_f64){out[0].real, 1, stage[0].real}; a.work = (rm_buffer_complex_f64){out[1].complex, 8, stage[1].complex}; const int32_t status = rm_spectralest_naff(a, NULL);
    check(status == RM_OK, "C valid: naff"); double want[1] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 1 + 0] = a.out.data[i];
    }
    reference_compare(replay_invoke(xll, "naff", args), want, 1, 1, "C bits: naff");
}

static void check_case_noise_bandwidth(HMODULE xll)
{
    rm_noisebandwidthargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.window = (rm_view_f64){g_window, 4}; reference_range(&args[0], cells[0], g_window, 4); a.result = (rm_buffer_f64){out[0].real, 1, stage[0].real};
    const int32_t status = rm_spectralest_noise_bandwidth(a, NULL); check(status == RM_OK, "C valid: noise_bandwidth"); double want[1] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 1 + 0] = a.result.data[i];
    }
    reference_compare(replay_invoke(xll, "noise_bandwidth", args), want, 1, 1, "C bits: noise_bandwidth");
}

static void check_case_periodogram(HMODULE xll)
{
    rm_periodogramargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.x = (rm_view_f64){g_signal, 4}; reference_range(&args[0], cells[0], g_signal, 4); args[1].xltype = xltypeNum; args[1].val.num = 8; a.rate = 8; a.window = (rm_view_f64){g_window, 4};
    reference_range(&args[2], cells[2], g_window, 4); args[3].xltype = xltypeNum; args[3].val.num = 0; a.detrend = 0; args[4].xltype = xltypeNum; args[4].val.num = 0; a.scaling = 0;
    a.out = (rm_buffer_f64){out[0].real, 3, stage[0].real}; a.scratch = (rm_buffer_f64){out[1].real, 64, stage[1].real}; const int32_t status = rm_spectralest_periodogram(a, NULL);
    check(status == RM_OK, "C valid: periodogram"); double want[3] = {0};
    for (size_t i = 0; i < 3; i++) {
        want[i * 1 + 0] = a.out.data[i];
    }
    reference_compare(replay_invoke(xll, "periodogram", args), want, 3, 1, "C bits: periodogram");
}

static void check_case_polar(HMODULE xll)
{
    rm_polarargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    args[0].xltype = xltypeNum; args[0].val.num = 2; args[1].xltype = xltypeNum; args[1].val.num = 1; args[2].xltype = xltypeNum; args[2].val.num = 0.01;
    args[3].xltype = xltypeNum; args[3].val.num = 0.01; args[4].xltype = xltypeNum; args[4].val.num = 0; a.value = (rm_complex_f64){2, 1}; a.variance = (rm_complexvariance_f64){.01, .01, 0};
    a.result = (rm_buffer_polar_f64){out[0].polar, 1, stage[0].polar}; const int32_t status = rm_spectralest_polar(a, NULL); check(status == RM_OK, "C valid: polar"); double want[4] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 4 + 0] = a.result.data[i].amplitude;
        want[i * 4 + 1] = a.result.data[i].amplitude_std_dev;
        want[i * 4 + 2] = a.result.data[i].phase;
        want[i * 4 + 3] = a.result.data[i].phase_std_dev;
    }
    reference_compare(replay_invoke(xll, "polar", args), want, 1, 4, "C bits: polar");
}

static void check_case_stft(HMODULE xll)
{
    rm_stftargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells; a.x = (rm_view_f64){g_signal, 8};
    reference_range(&args[0], cells[0], g_signal, 8); a.window = (rm_view_f64){g_window, 4}; reference_range(&args[1], cells[1], g_window, 4);
    args[2].xltype = xltypeNum; args[2].val.num = 2; a.hop = 2; a.out = (rm_buffer_complex_f64){out[0].complex, 9, stage[0].complex};
    a.scratch = (rm_buffer_complex_f64){out[1].complex, 8, stage[1].complex}; a.result = (rm_buffer_usize){out[2].counts, 1, stage[2].counts};
    const int32_t status = rm_spectralest_stft(a, NULL); check(status == RM_OK, "C valid: stft"); double want[18] = {0};
    for (size_t i = 0; i < 9; i++) {
        want[i * 2 + 0] = a.out.data[i].re;
        want[i * 2 + 1] = a.out.data[i].im;
    }
    reference_compare(replay_invoke(xll, "stft", args), want, 9, 2, "C bits: stft");
}

static void check_case_stft_u(HMODULE xll)
{
    rm_stftuargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells; a.x = (rm_view_f64){g_signal, 8};
    reference_range(&args[0], cells[0], g_signal, 8); a.std_dev = (rm_view_f64){g_errors, 8}; reference_range(&args[1], cells[1], g_errors, 8); a.window = (rm_view_f64){g_window, 4};
    reference_range(&args[2], cells[2], g_window, 4); args[3].xltype = xltypeNum; args[3].val.num = 2; a.hop = 2; a.out = (rm_buffer_complex_f64){out[0].complex, 9, stage[0].complex};
    a.variance = (rm_buffer_complexvariance_f64){out[1].variance, 9, stage[1].variance}; a.scratch = (rm_buffer_complex_f64){out[2].complex, 8, stage[2].complex};
    a.result = (rm_buffer_usize){out[3].counts, 1, stage[3].counts}; const int32_t status = rm_spectralest_stft_u(a, NULL); check(status == RM_OK, "C valid: stft_u"); double want[45] = {0};
    for (size_t i = 0; i < 9; i++) {
        want[i * 5 + 0] = a.out.data[i].re;
        want[i * 5 + 1] = a.out.data[i].im;
        want[i * 5 + 2] = a.variance.data[i].re;
        want[i * 5 + 3] = a.variance.data[i].im;
        want[i * 5 + 4] = a.variance.data[i].covariance;
    }
    reference_compare(replay_invoke(xll, "stft_u", args), want, 9, 5, "C bits: stft_u");
}

static void check_case_structure_function(HMODULE xll)
{
    rm_structurefunctionargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.t = (rm_view_f64){g_times, 8}; reference_range(&args[0], cells[0], g_times, 8); a.y = (rm_view_f64){g_signal, 8}; reference_range(&args[1], cells[1], g_signal, 8);
    a.std_dev = (rm_view_f64){g_errors, 8}; reference_range(&args[2], cells[2], g_errors, 8); a.lag_edges = (rm_view_f64){g_edges, 4}; reference_range(&args[3], cells[3], g_edges, 4);
    args[4].xltype = xltypeNum; args[4].val.num = 0; a.estimator = 0; a.squared = (rm_buffer_f64){out[0].real, 3, stage[0].real}; a.pairs = (rm_buffer_u64){out[1].pairs, 3, stage[1].pairs};
    a.work = (rm_buffer_f64){out[2].real, 9, stage[2].real}; const int32_t status = rm_spectralest_structure_function(a, NULL); check(status == RM_OK, "C valid: structure_function");
    double want[6] = {0};
    for (size_t i = 0; i < 3; i++) {
        want[i * 2 + 0] = a.squared.data[i];
        want[i * 2 + 1] = (double)a.pairs.data[i];
    }
    reference_compare(replay_invoke(xll, "structure_function", args), want, 3, 2, "C bits: structure_function");
}

static void check_case_tone_frequency(HMODULE xll)
{
    rm_tonefrequencyargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.x = (rm_view_complex_f64){g_complex, 8}; reference_range(&args[0], cells[0], g_complex, 16); a.work = (rm_buffer_complex_f64){out[0].complex, 8, stage[0].complex};
    a.result = (rm_buffer_f64){out[1].real, 1, stage[1].real}; const int32_t status = rm_spectralest_tone_frequency(a, NULL); check(status == RM_OK, "C valid: tone_frequency");
    double want[1] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 1 + 0] = a.result.data[i];
    }
    reference_compare(replay_invoke(xll, "tone_frequency", args), want, 1, 1, "C bits: tone_frequency");
}

static void check_case_tone_frequency_u(HMODULE xll)
{
    rm_tonefrequencyuargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells;
    a.x = (rm_view_complex_f64){g_complex, 8}; reference_range(&args[0], cells[0], g_complex, 16); a.std_dev = (rm_view_complex_f64){g_complex_errors, 8};
    reference_range(&args[1], cells[1], g_complex_errors, 16); a.work = (rm_buffer_complex_f64){out[0].complex, 8, stage[0].complex};
    a.result = (rm_buffer_toneresult_f64){out[1].tone, 1, stage[1].tone}; const int32_t status = rm_spectralest_tone_frequency_u(a, NULL);
    check(status == RM_OK, "C valid: tone_frequency_u"); double want[2] = {0};
    for (size_t i = 0; i < 1; i++) {
        want[i * 2 + 0] = a.result.data[i].frequency;
        want[i * 2 + 1] = a.result.data[i].std_dev;
    }
    reference_compare(replay_invoke(xll, "tone_frequency_u", args), want, 1, 2, "C bits: tone_frequency_u");
}

static void check_case_transfer_h1(HMODULE xll)
{
    rm_crossargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells; a.x = (rm_view_f64){g_signal, 8};
    reference_range(&args[0], cells[0], g_signal, 8); a.y = (rm_view_f64){g_signal, 8}; reference_range(&args[1], cells[1], g_signal, 8); args[2].xltype = xltypeNum; args[2].val.num = 8;
    a.rate = 8; a.window = (rm_view_f64){g_window, 4}; reference_range(&args[3], cells[3], g_window, 4); args[4].xltype = xltypeNum; args[4].val.num = 2; a.overlap = 2;
    args[5].xltype = xltypeNum; args[5].val.num = 0; a.detrend = 0; args[6].xltype = xltypeNum; args[6].val.num = 0; a.scaling = 0;
    a.out = (rm_buffer_complex_f64){out[0].complex, 3, stage[0].complex}; a.scratch = (rm_buffer_f64){out[1].real, 64, stage[1].real};
    a.result = (rm_buffer_usize){out[2].counts, 1, stage[2].counts}; const int32_t status = rm_spectralest_transfer_h1(a, NULL); check(status == RM_OK, "C valid: transfer_h1");
    double want[6] = {0};
    for (size_t i = 0; i < 3; i++) {
        want[i * 2 + 0] = a.out.data[i].re;
        want[i * 2 + 1] = a.out.data[i].im;
    }
    reference_compare(replay_invoke(xll, "transfer_h1", args), want, 3, 2, "C bits: transfer_h1");
}

static void check_case_transfer_h2(HMODULE xll)
{
    rm_crossargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells; a.x = (rm_view_f64){g_signal, 8};
    reference_range(&args[0], cells[0], g_signal, 8); a.y = (rm_view_f64){g_signal, 8}; reference_range(&args[1], cells[1], g_signal, 8); args[2].xltype = xltypeNum; args[2].val.num = 8;
    a.rate = 8; a.window = (rm_view_f64){g_window, 4}; reference_range(&args[3], cells[3], g_window, 4); args[4].xltype = xltypeNum; args[4].val.num = 2; a.overlap = 2;
    args[5].xltype = xltypeNum; args[5].val.num = 0; a.detrend = 0; args[6].xltype = xltypeNum; args[6].val.num = 0; a.scaling = 0;
    a.out = (rm_buffer_complex_f64){out[0].complex, 3, stage[0].complex}; a.scratch = (rm_buffer_f64){out[1].real, 64, stage[1].real};
    a.result = (rm_buffer_usize){out[2].counts, 1, stage[2].counts}; const int32_t status = rm_spectralest_transfer_h2(a, NULL); check(status == RM_OK, "C valid: transfer_h2");
    double want[6] = {0};
    for (size_t i = 0; i < 3; i++) {
        want[i * 2 + 0] = a.out.data[i].re;
        want[i * 2 + 1] = a.out.data[i].im;
    }
    reference_compare(replay_invoke(xll, "transfer_h2", args), want, 3, 2, "C bits: transfer_h2");
}

static void check_case_welch(HMODULE xll)
{
    rm_welchargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells; a.x = (rm_view_f64){g_signal, 8};
    reference_range(&args[0], cells[0], g_signal, 8); args[1].xltype = xltypeNum; args[1].val.num = 8; a.rate = 8; a.window = (rm_view_f64){g_window, 4};
    reference_range(&args[2], cells[2], g_window, 4); args[3].xltype = xltypeNum; args[3].val.num = 2; a.overlap = 2; args[4].xltype = xltypeNum; args[4].val.num = 0; a.detrend = 0;
    args[5].xltype = xltypeNum; args[5].val.num = 0; a.scaling = 0; a.power = (rm_buffer_f64){out[0].real, 3, stage[0].real}; a.scratch = (rm_buffer_f64){out[1].real, 64, stage[1].real};
    const int32_t status = rm_spectralest_welch(a, NULL); check(status == RM_OK, "C valid: welch"); double want[3] = {0};
    for (size_t i = 0; i < 3; i++) {
        want[i * 1 + 0] = a.power.data[i];
    }
    reference_compare(replay_invoke(xll, "welch", args), want, 3, 1, "C bits: welch");
}

static void check_case_welch_u(HMODULE xll)
{
    rm_welchuargs a = {0}; reference_block out[7] = {0}; reference_block stage[7] = {0}; XLOPER12 args[7] = {0}; XLOPER12 cells[7][16] = {0}; (void)cells; a.x = (rm_view_f64){g_signal, 8};
    reference_range(&args[0], cells[0], g_signal, 8); a.std_dev = (rm_view_f64){g_errors, 8}; reference_range(&args[1], cells[1], g_errors, 8);
    args[2].xltype = xltypeNum; args[2].val.num = 8; a.rate = 8; a.window = (rm_view_f64){g_window, 4}; reference_range(&args[3], cells[3], g_window, 4);
    args[4].xltype = xltypeNum; args[4].val.num = 2; a.overlap = 2; args[5].xltype = xltypeNum; args[5].val.num = 0; a.detrend = 0; args[6].xltype = xltypeNum; args[6].val.num = 0;
    a.scaling = 0; a.power = (rm_buffer_f64){out[0].real, 3, stage[0].real}; a.uncertainty_std_dev = (rm_buffer_f64){out[1].real, 3, stage[1].real};
    a.bias = (rm_buffer_f64){out[2].real, 3, stage[2].real}; a.degrees_of_freedom = (rm_buffer_f64){out[3].real, 3, stage[3].real};
    a.scratch = (rm_buffer_f64){out[4].real, 64, stage[4].real}; const int32_t status = rm_spectralest_welch_u(a, NULL); check(status == RM_OK, "C valid: welch_u"); double want[12] = {0};
    for (size_t i = 0; i < 3; i++) {
        want[i * 4 + 0] = a.power.data[i];
        want[i * 4 + 1] = a.uncertainty_std_dev.data[i];
        want[i * 4 + 2] = a.bias.data[i];
        want[i * 4 + 3] = a.degrees_of_freedom.data[i];
    }
    reference_compare(replay_invoke(xll, "welch_u", args), want, 3, 4, "C bits: welch_u");
}

static void check_protocol_edges(HMODULE xll)
{
    double value = 0.0;
    check(!replay_hex("-", &value), "replay: a dash is none, never hexadecimal");
    replay_args parsed = {0};
    char wide[] = "i9007199254740993";
    check(replay_parse(wide, &parsed) && parsed.wide, "replay: exact integer skip above 2^53");
    replay_release(&parsed);
    char exact[] = "i9007199254740992"; memset(&parsed, 0, sizeof parsed);
    check(replay_parse(exact, &parsed) && !parsed.wide, "replay: 2^53 is representable");
    replay_release(&parsed);
    char error_line[256]; size_t skipped = 0; size_t wide_count = 0;
    (void)snprintf(error_line, sizeof error_line, "R\tf64\t0\tkaiser:invalid\t%016llx,i0\t-\t2\tlength", (unsigned long long)bits(0.0));
    check(replay_line(xll, error_line, &skipped, &wide_count), "replay: mapped C length error with no result");
    XLOPER12 error = {0}; error.xltype = xltypeErr; error.val.err = xlerrValue;
    char none[] = "-";
    check(replay_compare(&error, none, RM_OVERFLOW, false), "replay: overflow status maps to VALUE");
    XLOPER12 args[7] = {0};
    for (size_t i = 0; i < 7; i++) { args[i].xltype = xltypeNum; }
    args[0].val.num = 1.5; args[1].val.num = 1024; args[2].val.num = 1024;
    check(is_error(replay_invoke(xll, "dpss", args), xlerrNum), "result over 1048576 cells gives NUM before work");
    args[0].val.num = 1; args[1].val.num = 1; args[2].val.num = 1048577;
    check(is_error(replay_invoke(xll, "cosine_window", args), xlerrNum), "window over cell limit gives NUM");
    args[0].val.num = 4294967296.0; args[2].val.num = 8;
    check(is_error(replay_invoke(xll, "cosine_window", args), xlerrNum), "enum conversion never wraps");
    args[0].val.num = 1; args[2].val.num = 8.5;
    check(is_error(replay_invoke(xll, "cosine_window", args), xlerrNum), "fractional dimensions give NUM");
    XLOPER12 cells[4] = {0}; reference_range(&args[0], cells, g_window, 4);
    args[0].val.array.rows = 2; args[0].val.array.columns = 2;
    check(is_number_bits(replay_invoke(xll, "coherent_gain", args), 1.0), "two-dimensional ranges load row by row");
}

static void check_large_counts(HMODULE xll)
{
    const double size = 9007199254740992.0;
    size_t needed = 0; size_t staging = 0;
    const rm_fastscratchlenargs a = {(size_t)size, 1, 1, {&needed, 1, &staging}};
    const int32_t status = rm_spectralest_fast_scratch_len(a, NULL);
    XLOPER12 args[7] = {0};
    for (size_t i = 0; i < 7; i++) { args[i].xltype = xltypeNum; }
    args[0].val.num = size; args[1].val.num = 1; args[2].val.num = 1;
    const XLOPER12 *got = replay_invoke(xll, "fast_scratch_len", args);
    if (status == RM_OK) { check(is_number_bits(got, (double)needed), "large scratch count has C bits"); }
    else { check(is_error(got, status == RM_OVERFLOW ? xlerrValue : xlerrNum), "large scratch count has C status"); }
    XLOPER12 cells[2][8] = {0};
    reference_range(&args[0], cells[0], g_signal, 8);
    reference_range(&args[1], cells[1], g_window, 4);
    args[2].val.num = size;
    rm_complex_f64 out[3] = {0}; rm_complex_f64 stage[3] = {0};
    rm_complex_f64 scratch[8] = {0}; rm_complex_f64 scratch_stage[8] = {0};
    size_t frames = 0; size_t frames_stage = 0;
    const rm_stftargs request = {{g_signal, 8}, {g_window, 4}, (size_t)size,
        {out, 3, stage}, {scratch, 8, scratch_stage}, {&frames, 1, &frames_stage}};
    check(rm_spectralest_stft(request, NULL) == RM_OK, "C: a large hop gives one frame");
    double want[6] = {0};
    for (size_t i = 0; i < 3; i++) { want[2 * i] = out[i].re; want[2 * i + 1] = out[i].im; }
    reference_compare(replay_invoke(xll, "stft", args), want, 3, 2, "large hop has C bits");
}

static void check_all_cases(HMODULE xll)
{
    check_protocol_edges(xll);
    check_large_counts(xll);
#define XLL_UDF(shape, cname, id, types, names, help, ahelp, ctype) check_case_##cname(xll);
#include "udf_list.h"
#undef XLL_UDF
}

#endif /* EXCEL_XLL_TESTS_REPLAY_H */

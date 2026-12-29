/* Fixture replay and independent manifest coverage checks, included by the harness. */
static void check_manifest(HMODULE xll)
{
    static const char *const names[] = {
        "xll_analytic_signal",
        "xll_analytic_signal_u",
        "xll_bending_power_law",
        "xll_broken_power_law",
        "xll_coherence",
        "xll_coherent_gain",
        "xll_correlation_interval",
        "xll_cosine_window",
        "xll_cross_spectrum",
        "xll_cross_spectrum_scratch_len",
        "xll_discrete_correlation",
        "xll_dpss",
        "xll_drw_covariance",
        "xll_drw_covariance_u",
        "xll_drw_fit_mean",
        "xll_drw_from_driving_amplitude",
        "xll_drw_from_sf_infinity",
        "xll_drw_log_likelihood",
        "xll_drw_power",
        "xll_drw_power_u",
        "xll_drw_simulate",
        "xll_drw_structure_function",
        "xll_drw_structure_function_u",
        "xll_excess_variance",
        "xll_false_alarm_probability",
        "xll_fast_scratch_len",
        "xll_interpolated_cross_correlation",
        "xll_istft",
        "xll_kaiser",
        "xll_lomb_scargle",
        "xll_lomb_scargle_fast",
        "xll_lomb_scargle_u",
        "xll_multitaper",
        "xll_multitaper_adaptive",
        "xll_multitaper_f_test",
        "xll_multitaper_u",
        "xll_naff",
        "xll_noise_bandwidth",
        "xll_periodogram",
        "xll_polar",
        "xll_stft",
        "xll_stft_u",
        "xll_structure_function",
        "xll_tone_frequency",
        "xll_tone_frequency_u",
        "xll_transfer_h1",
        "xll_transfer_h2",
        "xll_welch",
        "xll_welch_u",
    };
    for (size_t i = 0; i < sizeof names / sizeof names[0]; i++) {
        check(GetProcAddress(xll, names[i]) != NULL, names[i]);
    }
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

static bool replay_hex(const char *text, double *value)
{
    if (text == NULL || strlen(text) != 16) { return false; }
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
    return -1;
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

static bool replay_compare(const XLOPER12 *got, char *text, int status, bool dpss)
{
    if (status != RM_OK) { return is_error(got, status == RM_INVALID_INPUT || status == RM_LENGTH ? xlerrNum : xlerrValue); }
    if (got == NULL) { return false; }
    const bool multi = got->xltype == xltypeMulti;
    if (!multi && got->xltype != xltypeNum) { return false; }
    const size_t rows = multi ? (size_t)got->val.array.rows : 1;
    const size_t cols = multi ? (size_t)got->val.array.columns : 1;
    const size_t used = dpss && cols > 0 ? cols - 1 : cols;
    char *cursor = text;
    for (size_t row = 0; row < rows; row++) {
        for (size_t col = 0; col < used; col++) {
            double want = 0.0;
            if (!replay_hex(replay_field(&cursor, ','), &want)) { return false; }
            const XLOPER12 *cell = multi ? &got->val.array.lparray[row * cols + col] : got;
            if (!is_number_bits(cell, want)) {
                static size_t shown = 0;
                if (shown++ < 10) { printf("bits difference row %llu column %llu: %016llx != %016llx\n", (unsigned long long)row, (unsigned long long)col, (unsigned long long)bits(cell->val.num), (unsigned long long)bits(want)); }
                return false;
            }
        }
    }
    return cursor == NULL;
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
    if (!replay_registered(name)) { (*skipped)++; return true; }
    replay_args args = {0};
    bool ok = replay_parse(fields[4], &args);
    if (args.wide) { (*wide)++; }
    else if (ok && replay_reorder(name, &args)) {
        const XLOPER12 *got = replay_invoke(xll, name, args.values);
        ok = replay_compare(got, fields[5], atoi(fields[6]), strcmp(name, "dpss") == 0);
    } else { ok = false; }
    for (size_t i = 0; i < args.used; i++) { free(args.owned[i]); }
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
        line[strcspn(line, "\r\n")] = '\0';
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

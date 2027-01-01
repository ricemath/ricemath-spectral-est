#ifndef EXCEL_XLL_TESTS_DOCS_H
#define EXCEL_XLL_TESTS_DOCS_H

/* Document examples use the exported functions and the same calls as Excel. */
enum { DOC_LINE = 16384, DOC_ARGS = 7, DOC_CELLS = 512 };

static bool docs_read_line(FILE *file, char *line)
{
    if (ferror(file) || feof(file)) { return false; }
    if (fgets(line, DOC_LINE, file) == NULL) { return false; }
    const size_t end = strcspn(line, "\r\n");
    if (end >= DOC_LINE) { return false; }
    line[end] = '\0';
    return true;
}

static bool docs_array(char **text, XLOPER12 *arg, XLOPER12 *cells)
{
    size_t count = 0;
    int32_t rows = 1;
    (*text)++;
    while (count < DOC_CELLS) {
        char *end = NULL;
        const double value = strtod(*text, &end);
        if (*text == end) { return false; }
        cells[count].xltype = xltypeNum; cells[count].val.num = value;
        count++; *text = end + 1;
        if (*end == '}') { break; }
        if (*end != ',' && *end != ';') { return false; }
        if (*end == ';') { rows++; }
    }
    if ((*text)[-1] != '}' || count % (size_t)rows != 0) { return false; }
    arg->xltype = xltypeMulti;
    arg->val.array.lparray = cells;
    arg->val.array.rows = rows;
    arg->val.array.columns = (int32_t)(count / (size_t)rows);
    return true;
}

static bool docs_argument(char **text, XLOPER12 *arg, XLOPER12 *cells)
{
    if (**text == '{') { return docs_array(text, arg, cells); }
    char *end = NULL;
    arg->val.num = strtod(*text, &end); arg->xltype = xltypeNum;
    if (*text == end) { return false; }
    *text = end;
    return true;
}

static bool docs_arguments(char *text, XLOPER12 *args, XLOPER12 cells[DOC_ARGS][DOC_CELLS])
{
    for (size_t arg = 0; arg < DOC_ARGS; arg++) {
        if (!docs_argument(&text, &args[arg], cells[arg])) { return false; }
        if (*text == ')') { return text[1] == '\0'; }
        if (*text != ',') { return false; }
        text++;
    }
    return false;
}

static void docs_matrix(const XLOPER12 *cells, int32_t rows, int32_t columns, char *line)
{
    size_t used = 0;
    if (rows <= 0 || columns <= 0 || rows > DOC_CELLS / columns) { return; }
    for (int32_t i = 0; i < rows * columns; i++) {
        const char *separator = i % columns == 0 ? "; " : ", ";
        if (i == 0) { separator = ""; }
        const int written = snprintf(line + used, DOC_LINE - used, "%s%.12g", separator, cells[i].val.num);
        if (written < 0 || (size_t)written >= DOC_LINE - used) { line[0] = '\0'; return; }
        used += (size_t)written;
    }
}

static void docs_result(const XLOPER12 *value, char *line)
{
    line[0] = '\0';
    if (value == NULL) { return; }
    if (value->xltype == xltypeErr) {
        (void)snprintf(line, DOC_LINE, "%s", value->val.err == xlerrNum ? "#NUM!" : "#VALUE!");
        return;
    }
    if (value->xltype == xltypeNum) {
        (void)snprintf(line, DOC_LINE, "%.12g", value->val.num);
    } else if (value->xltype == xltypeMulti) {
        docs_matrix(value->val.array.lparray, value->val.array.rows, value->val.array.columns, line);
    }
}

static bool docs_example(HMODULE xll, char *formula, char *result)
{
    result[0] = '\0';
    char *name = formula + strlen("=SPECTRALEST.");
    char *arguments = strchr(name, '(');
    if (arguments == NULL) { return false; }
    *arguments = '\0'; arguments++;
    for (char *at = name; *at != '\0'; at++) {
        if (*at >= 'A' && *at <= 'Z') { *at = (char)(*at + ('a' - 'A')); }
    }
    XLOPER12 args[DOC_ARGS] = {0};
    XLOPER12 cells[DOC_ARGS][DOC_CELLS] = {0};
    if (!docs_arguments(arguments, args, cells)) { return false; }
    docs_result(replay_invoke(xll, name, args), result);
    return result[0] != '\0';
}

static void docs_difference(size_t number, const char *expected, const char *actual)
{
    printf("document line %llu: expected [%s], got [%s]\n", (unsigned long long)number, expected, actual);
    check(false, "document example line differs");
}

static void docs_summary(HMODULE xll, FILE *file, size_t *number)
{
    static const char *const formulas[] = {
        "=SPECTRALEST.COHERENT_GAIN({0.5,1,1,0.5})",
        "=SPECTRALEST.FALSE_ALARM_PROBABILITY(0.4,20,1,1)",
        "=SPECTRALEST.DRW_COVARIANCE(1,1,3)",
        "=SPECTRALEST.FALSE_ALARM_PROBABILITY(-1,20,1,1)"};
    char expected[DOC_LINE] = {0};
    check(docs_read_line(file, expected) && strcmp(expected, "```text") == 0, "example marker has a text block");
    (*number)++;
    for (size_t i = 0; i < sizeof formulas / sizeof formulas[0]; i++) {
        char formula[DOC_LINE];
        char actual[DOC_LINE];
        (void)snprintf(formula, sizeof formula, "%s", formulas[i]);
        check(docs_example(xll, formula, actual), "summary calls the exported UDF");
        puts(actual);
        check(docs_read_line(file, expected), "summary has four result lines");
        (*number)++;
        if (strcmp(expected, actual) != 0) { docs_difference(*number, expected, actual); }
    }
    check(docs_read_line(file, expected) && strcmp(expected, "```") == 0, "summary text block ends after four lines");
    (*number)++;
}

static void check_docs(HMODULE xll)
{
    FILE *file = fopen("docs/excel-xll.md", "rb");
    check(file != NULL, "XLL user document opens");
    if (file == NULL) { return; }
    static const char *const required[] = {"not signed", "never signed", "owner steps", "Properties", "Unblock", "SmartScreen", "public reference", "No Microsoft SDK file"};
    bool words[sizeof required / sizeof required[0]] = {false};
    bool named[MAX_CALLS] = {false};
    size_t number = 0;
    size_t examples = 0;
    bool summary = false;
    char line[DOC_LINE];
    while (docs_read_line(file, line)) {
        number++;
        check(strstr(line, "TODO") == NULL, "document has no TODO");
        for (size_t word = 0; word < sizeof required / sizeof required[0]; word++) {
            words[word] = words[word] || strstr(line, required[word]) != NULL;
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            docs_summary(xll, file, &number); summary = true; continue;
        }
        for (int row = 0; row < g_call_total && row < MAX_CALLS; row++) {
            char heading[MAX_TEXT];
            (void)snprintf(heading, sizeof heading, "### `%s`", g_calls[row].name);
            if (strcmp(line, heading) == 0) { named[row] = true; }
        }
        if (strncmp(line, "=SPECTRALEST.", strlen("=SPECTRALEST.")) != 0) { continue; }
        char actual[DOC_LINE];
        check(docs_example(xll, line, actual), "document formula calls an exported UDF");
        check(docs_read_line(file, line), "document formula has a result line");
        number++; examples++;
        if (strcmp(line, actual) != 0) { docs_difference(number, line, actual); }
    }
    for (size_t word = 0; word < sizeof required / sizeof required[0]; word++) { check(words[word], required[word]); }
    check(summary, "document has the checked summary marker");
    check(!ferror(file), "document reads without an error");
    check(examples >= ROW_TOTAL + 4, "every UDF and quick start have checked examples");
    for (int row = 0; row < g_call_total && row < MAX_CALLS; row++) { check(named[row], g_calls[row].name); }
    (void)fclose(file);
}

#endif /* EXCEL_XLL_TESTS_DOCS_H */

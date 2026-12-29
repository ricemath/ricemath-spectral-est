/* Document examples use the exported functions and the same calls as Excel. */
enum { DOC_LINE = 16384, DOC_ARGS = 7, DOC_CELLS = 512 };

static bool docs_read_line(FILE *file, char *line)
{
    if (fgets(line, DOC_LINE, file) == NULL) { return false; }
    line[strcspn(line, "\r\n")] = '\0';
    return true;
}

static bool docs_arguments(char *text, XLOPER12 *args, XLOPER12 cells[DOC_ARGS][DOC_CELLS])
{
    size_t argument = 0;
    while (*text != ')' && *text != '\0' && argument < DOC_ARGS) {
        const bool array = *text == '{';
        if (array) { text++; }
        size_t count = 0;
        int32_t rows = 1;
        do {
            if (count == DOC_CELLS) { return false; }
            char *end = NULL;
            const double value = strtod(text, &end);
            if (text == end) { return false; }
            cells[argument][count].xltype = xltypeNum;
            cells[argument][count].val.num = value;
            count++; text = end;
            if (!array || *text == '}') { break; }
            if (*text != ',' && *text != ';') { return false; }
            if (*text == ';') { rows++; }
            text++;
        } while (*text != '\0');
        if (array) {
            if (*text != '}' || count % (size_t)rows != 0) { return false; }
            text++;
            args[argument].xltype = xltypeMulti;
            args[argument].val.array.lparray = cells[argument];
            args[argument].val.array.rows = rows;
            args[argument].val.array.columns = (int32_t)(count / (size_t)rows);
        } else { args[argument] = cells[argument][0]; }
        argument++;
        if (*text == ',') { text++; } else { break; }
    }
    return *text == ')' && text[1] == '\0';
}

static void docs_result(const XLOPER12 *value, char *line)
{
    line[0] = '\0';
    if (value == NULL) { return; }
    if (value->xltype == xltypeErr) {
        (void)snprintf(line, DOC_LINE, "%s", value->val.err == xlerrNum ? "#NUM!" : "#VALUE!");
        return;
    }
    const bool multi = value->xltype == xltypeMulti;
    if (!multi && value->xltype != xltypeNum) { return; }
    const int32_t rows = multi ? value->val.array.rows : 1;
    const int32_t columns = multi ? value->val.array.columns : 1;
    size_t used = 0;
    for (int32_t row = 0; row < rows; row++) {
        for (int32_t col = 0; col < columns; col++) {
            const double number = multi ? value->val.array.lparray[row * columns + col].val.num : value->val.num;
            const char *separator = col != 0 ? ", " : (row != 0 ? "; " : "");
            const int written = snprintf(line + used, DOC_LINE - used, "%s%.12g", separator, number);
            if (written < 0 || (size_t)written >= DOC_LINE - used) { line[0] = '\0'; return; }
            used += (size_t)written;
        }
    }
}

static bool docs_example(HMODULE xll, char *formula, char *result)
{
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

static void check_docs(HMODULE xll)
{
    FILE *file = fopen("docs/excel-xll.md", "rb");
    check(file != NULL, "XLL user document opens");
    if (file == NULL) { return; }
    bool named[MAX_CALLS] = {false};
    size_t number = 0;
    size_t examples = 0;
    char line[DOC_LINE];
    while (docs_read_line(file, line)) {
        number++;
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
    check(!ferror(file), "document reads without an error");
    check(examples >= ROW_TOTAL + 4, "every UDF and quick start have checked examples");
    for (int row = 0; row < g_call_total && row < MAX_CALLS; row++) { check(named[row], g_calls[row].name); }
    (void)fclose(file);
}

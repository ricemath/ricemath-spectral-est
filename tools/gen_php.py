"""Make the PHP declarations, wrapper classes and function table from the C header.

It writes php/src/declarations.h, php/src/SpectralEst.php, php/src/Results.php and the
function table between two marker comments of php/README.md.
Standard library only. Run: python3 tools/gen_php.py [--check]
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_spectral_est.h"
C_PAGE = ROOT / "docs/c-api.md"
README = ROOT / "php/README.md"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
NOTICE = "// DO NOT EDIT. Made by tools/gen_php.py from the C header."
HIDDEN = ("scratch", "work", "archive", "used")
ENUMS = {
    "window": "Window",
    "symmetry": "Symmetry",
    "detrend": "Detrend",
    "scaling": "Scaling",
    "weighting": "Weighting",
    "estimator": "StructureEstimator",
    "mode": "Interpolate",
}
OBJECTS = {
    "complex": "Complex",
    "complexvariance": "ComplexVariance",
    "polar": "Polar",
    "toneresult": "ToneResult",
}
SCALARS = {"double": "float", "float": "float", "size_t": "int", "uint64_t": "int"}
ELEMENT_TYPES = {"f64": "float", "f32": "float", "usize": "int", "u64": "int"}
BINS = "intdiv(count($window), 2) + 1"
TAPER_BINS = "intdiv(count($x), 2) + 1"
WELCH_SCRATCH = "count($x) + 2 * count($window) + {k26} * count($window)"
CROSS_SCRATCH = "{k26} * count($window)"
TAPER_SCRATCH = "Native::taperScratch($taperCount, count($x))"
LAG_BINS = "max(count($lagEdges) - 1, 0)"
FRAMES = "Native::frameCount(count($x), count($window), $hop) * (intdiv(count($window), 2) + 1)"

WELCH_U_SIZES = {
    "power": BINS,
    "uncertainty_std_dev": BINS,
    "bias": BINS,
    "degrees_of_freedom": BINS,
    "scratch": WELCH_SCRATCH,
}
MULTI_U_SIZES = {
    "power": TAPER_BINS,
    "uncertainty_std_dev": TAPER_BINS,
    "bias": TAPER_BINS,
    "degrees_of_freedom": TAPER_BINS,
    "scratch": TAPER_SCRATCH,
}
CROSS_SIZES = {"out": BINS, "scratch": CROSS_SCRATCH, "result": "1"}
STREAM_SIZES = {
    "power": BINS,
    "scratch": "count($window) + {k26} * count($window)",
    "result": "1",
}
DRW_MODEL = {"out": "1"}
DRW_MODEL_U = {"out": "2"}
POWER_LAW = {"out": "1"}
WALK = {"out": "2"}
LOMB = {"power": "count($frequencies)"}
FAST_LEN = {"result": "1"}


@dataclass
class Spec:
    """Hold the rules for the output sizes and the shape of one function."""

    sizes: dict[str, str]
    extra: list[str] = field(default_factory=list)
    rename: dict[str, str] = field(default_factory=dict)
    flatten: list[str] = field(default_factory=list)
    hide: list[str] = field(default_factory=list)
    rows: dict[str, str] = field(default_factory=dict)
    truncate: dict[str, str] = field(default_factory=dict)


SPECS: dict[str, Spec] = {
    "cosine_window": Spec({"out": "$length"}, extra=["length"]),
    "polar": Spec({"result": "1"}),
    "kaiser": Spec({"out": "$length"}, extra=["length"]),
    "coherent_gain": Spec({"result": "1"}),
    "noise_bandwidth": Spec({"result": "1"}),
    "dpss": Spec(
        {"out": "$count * $length", "ratios": "$count", "work": "3 * $length"},
        extra=["length"],
        rows={"out": "$length"},
    ),
    "welch": Spec({"power": BINS, "scratch": WELCH_SCRATCH}),
    "welch_u": Spec(WELCH_U_SIZES),
    "stft": Spec(
        {"out": FRAMES, "scratch": "2 * count($window)", "result": "1"},
        rows={"out": "intdiv(count($window), 2) + 1"},
        hide=["result"],
    ),
    "istft": Spec(
        {
            "out": "count($frames) > 0 ? (count($frames) - 1) * $hop + count($window) : 0",
            "scratch": "2 * count($window)",
            "result": "1",
        },
        rename={"x": "frames"},
        flatten=["x"],
        truncate={"out": "result"},
        hide=["result"],
    ),
    "analytic_signal": Spec({"out": "count($x)", "scratch": "2 * count($x)"}),
    "stft_u": Spec(
        {"out": FRAMES, "variance": FRAMES, "scratch": "2 * count($window)", "result": "1"},
        rows={"out": "intdiv(count($window), 2) + 1", "variance": "intdiv(count($window), 2) + 1"},
        hide=["result"],
    ),
    "analytic_signal_u": Spec(
        {"out": "count($x)", "variance": "count($x)", "scratch": "3 * count($x)"},
    ),
    "multitaper": Spec({"power": TAPER_BINS, "scratch": TAPER_SCRATCH}),
    "multitaper_adaptive": Spec({"power": TAPER_BINS, "scratch": TAPER_SCRATCH}),
    "multitaper_f_test": Spec({"f": TAPER_BINS, "scratch": TAPER_SCRATCH}),
    "multitaper_u": Spec(MULTI_U_SIZES),
    "lomb_scargle": Spec(LOMB),
    "fast_scratch_len": Spec(FAST_LEN),
    "lomb_scargle_fast": Spec(
        {
            "power": "count($frequencies)",
            "scratch": "self::fastScratchLen{F}(count($frequencies), $terms, $fitMean)",
        },
    ),
    "lomb_scargle_u": Spec(
        {
            "power": "count($frequencies)",
            "uncertainty_std_dev": "count($frequencies)",
            "bias": "count($frequencies)",
        },
    ),
    "false_alarm_probability": Spec({"result": "1"}),
    "tone_frequency": Spec({"work": "count($x)", "result": "1"}),
    "tone_frequency_u": Spec({"work": "count($x)", "result": "1"}),
    "naff": Spec({"out": "$count", "work": "count($x)"}),
    "periodogram": Spec({"out": BINS, "scratch": "{k37} * count($window)"}),
    "cross_spectrum": Spec(CROSS_SIZES, hide=["result"]),
    "transfer_h1": Spec(CROSS_SIZES, hide=["result"]),
    "transfer_h2": Spec(CROSS_SIZES, hide=["result"]),
    "coherence": Spec(CROSS_SIZES, hide=["result"]),
    "cross_spectrum_scratch_len": Spec({"result": "1"}),
    "excess_variance": Spec({"out": "8"}),
    "structure_function": Spec(
        {"squared": LAG_BINS, "pairs": LAG_BINS, "work": "3 * " + LAG_BINS},
    ),
    "interpolated_cross_correlation": Spec(
        {"correlation": "count($lags)", "pairs": "count($lags)"},
    ),
    "discrete_correlation": Spec(
        {
            "correlation": LAG_BINS,
            "std_err": LAG_BINS,
            "pairs": LAG_BINS,
            "work": "2 * " + LAG_BINS,
        },
    ),
    "correlation_interval": Spec({"out": "2"}),
    "drw_covariance": Spec(DRW_MODEL),
    "drw_structure_function": Spec(DRW_MODEL),
    "drw_power": Spec(DRW_MODEL),
    "drw_covariance_u": Spec(DRW_MODEL_U),
    "drw_structure_function_u": Spec(DRW_MODEL_U),
    "drw_power_u": Spec(DRW_MODEL_U),
    "bending_power_law": Spec(POWER_LAW),
    "broken_power_law": Spec(POWER_LAW),
    "drw_from_driving_amplitude": Spec(WALK),
    "drw_from_sf_infinity": Spec(WALK),
    "drw_log_likelihood": Spec({"out": "1"}),
    "drw_fit_mean": Spec({"out": "3"}),
    "drw_simulate": Spec({"out": "count($t)"}),
    "welch_new": Spec(STREAM_SIZES),
    "welch_push": Spec(STREAM_SIZES),
    "welch_finish": Spec(STREAM_SIZES),
}


@dataclass
class Func:
    """Hold one C function: its names and the fields of its argument struct."""

    name: str
    base: str
    single: bool
    struct: str
    fields: list[tuple[str, str]]


def camel(name: str) -> str:
    """Return a snake_case name in lowerCamelCase."""
    head, *tail = name.split("_")
    return head + "".join(part[:1].upper() + part[1:] for part in tail)


def pascal(name: str) -> str:
    """Return a snake_case name in UpperCamelCase."""
    return "".join(part[:1].upper() + part[1:] for part in name.split("_"))


def header_text() -> str:
    """Return the header text."""
    return HEADER.read_text(encoding="utf-8")


def parse(text: str) -> list[Func]:
    """Return the functions of the header with the fields of their structs."""
    structs: dict[str, list[tuple[str, str]]] = {}
    for match in re.finditer(r"typedef struct \{\n(.*?)\} (rm_\w+);", text, re.DOTALL):
        rows = [line.strip().rstrip(";") for line in match.group(1).strip().splitlines()]
        structs[match.group(2)] = [(r[0], r[1]) for r in (row.rsplit(None, 1) for row in rows)]
    funcs = []
    pattern = r"int32_t (rm_spectralest_(\w+))\((rm_\w+) a, rm_detail \*detail\);"
    for match in re.finditer(pattern, text):
        full, short, struct = match.groups()
        if (
            short.endswith(("_ratio", "_i64"))
            and "rm_spectralest_" + short.rsplit("_", 1)[0] + "(" in text
        ):
            continue
        single = short.endswith("_f32")
        base = short[:-4] if single else short
        fields = [(ctype, fname) for ctype, fname in structs[struct]]
        funcs.append(Func(full, base, single, struct, fields))
    return funcs


def declarations(text: str) -> str:
    """Return the C declarations for FFI::cdef: no preprocessor line, each type once."""
    out: list[str] = []
    skip = False
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith("#ifdef __cplusplus"):
            skip = True
        elif stripped.startswith("#endif") and skip:
            skip = False
        elif not skip and not stripped.startswith(("#", "/*")) and stripped:
            out.append(line)
    seen: set[str] = set()
    for line in out:
        match = re.search(r"\} (rm_\w+);", line)
        if match:
            if match.group(1) in seen:
                message = f"type declared twice: {match.group(1)}"
                raise SystemExit(message)
            seen.add(match.group(1))
    note = "/* DO NOT EDIT. Made by tools/gen_php.py from the C header. */"
    return note + "\n" + "\n".join(out) + "\n"


def php_type(ctype: str, fname: str) -> str:
    """Return the PHP type of an input field."""
    if ctype.startswith("rm_view_"):
        return "array"
    if ctype == "uint32_t":
        return "bool" if fname == "fit_mean" else ENUMS[fname]
    if ctype in SCALARS:
        return SCALARS[ctype]
    return OBJECTS[re.sub(r"^rm_|_f(32|64)$", "", ctype)]


def element(ctype: str) -> tuple[str, str]:
    """Return the element code and the PHP type of a view or buffer type."""
    code = re.sub(r"^rm_(view|buffer)_", "", ctype)
    kind = re.sub(r"_f(32|64)$", "", code)
    if kind in OBJECTS:
        return code, OBJECTS[kind]
    return code, ELEMENT_TYPES[code]


def value_code(ctype: str, fname: str, var: str) -> str:
    """Return the PHP code that turns a parameter into the value for the C call."""
    if ctype == "uint32_t":
        return f"{var} ? 1 : 0" if fname == "fit_mean" else f"{var}->value"
    return var


def spec_for(func: Func) -> Spec:
    """Return the spec of a function."""
    return SPECS[func.base]


def inputs(func: Func) -> list[tuple[str, str, str]]:
    """Return (ctype, c name, php name) for each non-buffer field."""
    spec = spec_for(func)
    return [
        (ctype, fname, camel(spec.rename.get(fname, fname)))
        for ctype, fname in func.fields
        if not ctype.startswith("rm_buffer_")
    ]


def outputs(func: Func) -> list[tuple[str, str]]:
    """Return (c name, ctype) for each buffer that the caller reads."""
    spec = spec_for(func)
    return [
        (fname, ctype)
        for ctype, fname in func.fields
        if ctype.startswith("rm_buffer_") and fname not in HIDDEN and fname not in spec.hide
    ]


def fill(code: str, func: Func) -> str:
    """Return an expression with the precision placeholders filled."""
    single = func.single
    return (
        code.replace("{k26}", "6" if single else "2")
        .replace("{k37}", "7" if single else "3")
        .replace("{F}", "F32" if single else "")
    )


def php_name(func: Func) -> str:
    """Return the PHP method name."""
    return camel(func.base) + ("F32" if func.single else "")


def field_line(func: Func, ctype: str, fname: str) -> str:
    """Return one line of the field table of a call."""
    spec = spec_for(func)
    var = "$" + camel(spec.rename.get(fname, fname))
    if ctype.startswith("rm_buffer_"):
        size = fill(spec.sizes[fname], func)
        return f"'{fname}' => ['b', '{element(ctype)[0]}', {size}],"
    if ctype.startswith("rm_view_"):
        if fname in spec.flatten:
            var = f"Native::flatten({var})"
        return f"'{fname}' => ['v', '{element(ctype)[0]}', {var}],"
    if ctype in SCALARS or ctype == "uint32_t":
        return f"'{fname}' => ['s', {value_code(ctype, fname, var)}],"
    return f"'{fname}' => ['t', '{ctype[3:]}', {var}],"


def result_class(func: Func) -> str:
    """Return the name of the result class of a function with many outputs."""
    return pascal(func.base) + "Result"


def shaped(func: Func, fname: str) -> str:
    """Return the PHP expression of one output."""
    spec = spec_for(func)
    size = spec.sizes[fname]
    code = f"$r['{fname}']"
    if fname in spec.rows:
        width = spec.rows[fname]
        frames = "$r['result'][0]" if "result" in spec.sizes else f"intdiv(count({code}), {width})"
        return f"Native::rows({code}, {width}, {frames})"
    if fname in spec.truncate:
        return f"array_slice({code}, 0, $r['{spec.truncate[fname]}'][0])"
    if size == "1":
        return code + "[0]"
    return code


def return_type(func: Func) -> str:
    """Return the PHP return type of a function."""
    outs = outputs(func)
    spec = spec_for(func)
    if len(outs) != 1:
        return result_class(func)
    fname, ctype = outs[0]
    if fname in spec.rows or fname in spec.truncate or spec.sizes[fname] != "1":
        return "array"
    return element(ctype)[1]


def doc_block(func: Func) -> list[str]:
    """Return the doc comment lines of a method."""
    lines = ["    /**", f"     * Call the C function `{func.name}`."]
    for ctype, _fname, var in inputs(func):
        shown = php_type(ctype, _fname)
        lines.append(f"     * @param {shown} ${var}")
    lines += [f"     * @param int ${name}" for name in spec_for(func).extra]
    lines.extend(("     * @throws SpectralEstException when the library gives an error", "     */"))
    return lines


def method(func: Func) -> list[str]:
    """Return the lines of the PHP method of one function."""
    spec = spec_for(func)
    params = [f"{php_type(ctype, fname)} ${var}" for ctype, fname, var in inputs(func)] + [
        f"int ${name}" for name in spec.extra
    ]
    head = f"    public static function {php_name(func)}("
    out = doc_block(func)
    if len(head) + len(", ".join(params)) + 20 > 100:
        out.append(head)
        out += [f"        {p}," for p in params]
        out.append(f"    ): {return_type(func)} {{")
    else:
        out.append(f"{head}{', '.join(params)}): {return_type(func)} {{")
    out.append(f"        $r = Native::call('{func.name}', '{func.struct}', [")
    out += [f"            {field_line(func, c, f)}" for c, f in func.fields]
    out.append("        ]);")
    outs = outputs(func)
    if len(outs) == 1:
        out.append(f"        return {shaped(func, outs[0][0])};")
    else:
        out.append(f"        return new {result_class(func)}(")
        out += [f"            {camel(f)}: {shaped(func, f)}," for f, _c in outs]
        out.append("        );")
    out += ["    }", ""]
    return out


STREAM_METHOD = """    /**
     * Call one of the three streaming Welch functions: `rm_spectralest_welch_new`,
     * `rm_spectralest_welch_push` or `rm_spectralest_welch_finish`.
     * Use the class WelchStream: it holds the state between calls.
     *
     * @param string $op 'new', 'push' or 'finish'
     * @param array<string, mixed> $s the settings and buffers of the stream
     * @return array<string, mixed> the buffers after the call
     */
    public static function welchStreamCall(string $op, bool $single, array $s): array
    {
        $names = [
            'new' => 'welch_new',
            'push' => 'welch_push',
            'finish' => 'welch_finish',
        ];
        $fn = PREFIX . $names[$op] . ($single ? '_f32' : '');
        return Native::call($fn, $single ? 'rm_welchstreamargsf32' : 'rm_welchstreamargs', $s);
    }
"""


def wrappers(funcs: list[Func]) -> str:
    """Return the text of php/src/SpectralEst.php."""
    out = [
        "<?php",
        NOTICE,
        "declare(strict_types=1);",
        "",
        "namespace RiceMath\\SpectralEst;",
        "",
        "/** Spectrum estimation. Each method calls one function of the C library. */",
        "final class SpectralEst",
        "{",
    ]
    for func in funcs:
        if not func.base.startswith("welch_") or func.base == "welch_u":
            out += method(func)
    out += [STREAM_METHOD.replace("PREFIX", "'rm_spectralest_'"), "}", ""]
    return "\n".join(out)


def results(funcs: list[Func]) -> str:
    """Return the text of php/src/Results.php: one readonly class for each multi-output call."""
    out = ["<?php", NOTICE, "declare(strict_types=1);", "", "namespace RiceMath\\SpectralEst;", ""]
    done: set[str] = set()
    for func in funcs:
        outs = outputs(func)
        name = result_class(func)
        if len(outs) < 2 or name in done or func.base.startswith(("welch_n", "welch_p", "welch_f")):
            continue
        done.add(name)
        out += [f"/** The results of `{func.base}`. */", f"final readonly class {name}", "{"]
        out.append("    /**")
        for fname, _ctype in outs:
            out.append(f"     * @param array|float|int ${camel(fname)} the buffer `{fname}`")
        out += ["     */", "    public function __construct("]
        out += [f"        public mixed ${camel(fname)}," for fname, _ctype in outs]
        out += ["    ) {", "    }", "}", ""]
    return "\n".join(out)


def c_rows() -> dict[str, tuple[str, str]]:
    """Return {C name: (inputs text, result text)} from the table of docs/c-api.md."""
    rows: dict[str, tuple[str, str]] = {}
    for line in C_PAGE.read_text(encoding="utf-8").splitlines():
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if line.startswith("| ") and len(cells) == 3 and cells[0] not in ("Function", "---"):
            for name in cells[0].split(", "):
                rows[name] = (cells[1], cells[2])
    return rows


def plain(text: str) -> str:
    """Return a table text with camelCase names."""
    return re.sub(r"\b[a-z][a-z0-9]*(?:_[a-z0-9]+)+\b", lambda m: camel(m.group(0)), text)


STREAM_ROWS = {
    "welch_new": (
        "`WelchStream::__construct` (class `WelchStream`)",
        "rate, window, overlap, detrend, scaling",
        "A stream object. It starts an empty spectrum.",
    ),
    "welch_push": (
        "`WelchStream::push`",
        "a block of samples in the unit of the signal",
        "Nothing. The stream adds the block to its sums.",
    ),
    "welch_finish": (
        "`WelchStream::finish`",
        "none",
        "One-sided power in the unit of the first stream, and the segment count.",
    ),
}
U_NOTE = "; the `U` forms add `stdDev`, the standard uncertainty of each input"


def table(funcs: list[Func]) -> str:
    """Return the function table of the page: one line for each C function family."""
    rows = c_rows()
    seen: dict[str, list[Func]] = {}
    for func in funcs:
        key = func.base[:-2] if func.base.endswith("_u") and func.base[:-2] in SPECS else func.base
        seen.setdefault(key, []).append(func)
    out = ["| PHP methods | Inputs and units | Result and unit |", "| --- | --- | --- |"]
    for key, group in seen.items():
        if key in STREAM_ROWS:
            names, ins, res = STREAM_ROWS[key]
            out.append(f"| {names} | {ins} | {res} |")
            continue
        names = ", ".join(f"`{php_name(f)}`" for f in group)
        ins, res = rows.get(key) or rows.get(key + "_u") or ("see the C page", "see the C page")
        note = U_NOTE if any(f.base.endswith("_u") for f in group) else ""
        out.append(f"| {names} | {plain(ins)}{note} | {plain(res)} |")
    return "\n".join(out)


def update_readme(funcs: list[Func]) -> str:
    """Return the page text with the generated table between the markers."""
    text = README.read_text(encoding="utf-8")
    start, end = text.find(BEGIN), text.find(END)
    if start < 0 or end < 0:
        message = "php/README.md has no marker comments for the function table"
        raise SystemExit(message)
    return text[: start + len(BEGIN)] + "\n\n" + table(funcs) + "\n\n" + text[end:]


def outputs_all() -> dict[Path, str]:
    """Return each generated file with its text."""
    text = header_text()
    funcs = parse(text)
    return {
        ROOT / "php/src/declarations.h": declarations(text),
        ROOT / "php/src/SpectralEst.php": wrappers(funcs),
        ROOT / "php/src/Results.php": results(funcs),
        README: update_readme(funcs),
    }


def main() -> int:
    """Write the files, or with --check compare them; return the exit code."""
    files = outputs_all()
    if "--check" in sys.argv:
        stale = [p for p, t in files.items() if not p.exists() or p.read_text() != t]
        for path in stale:
            print(f"stale: {path.relative_to(ROOT)}")
        return 1 if stale else 0
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    print(f"wrote {len(files)} files")
    return 0


if __name__ == "__main__":
    sys.exit(main())

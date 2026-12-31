"""Generate the MATLAB/Octave MEX gateway table and the wrappers from the C header.

Usage: python3 -I tools/matlab/gen_mex.py [--check | --list | --list-skipped]

Without an option the program writes the files under matlab/generated/.
--check regenerates in memory and fails with a diff when a file is changed or stale.
--list prints the bound functions. --list-skipped prints each unbound function and why.
A function is bound when it has only scalar inputs (real, integer, complex or complex
variance) and one result buffer named `result`. A function with a slice, a caller buffer
or a callback argument goes to the vector table, which has its own call functions and length
rules. Slice inputs are real vectors (complex where the C type is complex). Outputs are column
vectors, one left-hand output for each returned buffer. The streaming Welch functions keep their
state in the caller and are not bound.
"""

import difflib
import re
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "include" / "ricemath_spectral_est.h"
GENERATED = ROOT / "matlab" / "generated"
SCALARS = ("double", "float", "size_t", "uint32_t", "uint64_t")
INTEGER = ("size_t", "uint32_t", "uint64_t")
STRUCT_RE = re.compile(r"typedef struct \{(.*?)\} (rm_\w+);", re.DOTALL)
FUNC_RE = re.compile(r"int32_t rm_spectralest_(\w+)\((\w+) a, rm_detail \*detail\);")

DOCS = {
    "polar": (
        "Amplitude and phase, with standard uncertainties, of a complex value.",
        {
            "value_re": "real part of the value, sample units",
            "value_im": "imaginary part of the value, sample units",
            "variance_re": "variance of the real part, sample units squared",
            "variance_im": "variance of the imaginary part, sample units squared",
            "variance_covariance": "covariance of real and imaginary part, sample units squared",
        },
        "struct with amplitude (sample units), amplitude_std_dev, phase (radians), phase_std_dev",
    ),
    "fast_scratch_len": (
        "Number of doubles that the fast Lomb-Scargle scratch buffer needs.",
        {
            "count": "number of frequencies, a nonnegative integer",
            "terms": "number of harmonic terms, a nonnegative integer",
            "fit_mean": "0 or 1: fit a mean term",
        },
        "number of doubles (a count)",
    ),
    "false_alarm_probability": (
        "False alarm probability of a normalized Lomb-Scargle power.",
        {
            "power": "normalized power, dimensionless",
            "samples": "number of samples, a nonnegative integer",
            "terms": "number of harmonic terms, a nonnegative integer",
            "fit_mean": "0 or 1: fit a mean term",
        },
        "probability, dimensionless",
    ),
}


def parse_structs(text: str) -> dict[str, list[tuple[str, str]]]:
    """Return a map from struct type name to its list of (type, field name)."""
    out = {}
    for body, name in STRUCT_RE.findall(text):
        fields = []
        for raw in body.split(";"):
            decl = " ".join(raw.split())
            if not decl:
                continue
            ctype, names = decl.split(" ", 1)
            if decl.startswith(("const ", "uint8_t ")):
                ctype = "other"
            fields.extend((ctype, n.strip()) for n in names.split(","))
        out[name] = fields
    return out


def flatten(prefix: str, ctype: str, structs: dict[str, Any]) -> list[tuple[str, str, str]] | None:
    """Return a list of (flat name, C access path, scalar type) for a field."""
    if ctype in SCALARS:
        return [(prefix, prefix, ctype)]
    sub = structs.get(ctype)
    if sub is None or any(t not in SCALARS for t, _ in sub):
        return None
    return [(f"{prefix}_{n}", f"{prefix}.{n}", t) for t, n in sub]


def classify(
    args_type: str, structs: dict[str, Any]
) -> str | tuple[list[tuple[str, str, str]], list[tuple[str, str, str]]]:
    """Return (inputs, result) for a bindable args struct, else a reason string."""
    inputs = []
    result = None
    for ctype, name in structs[args_type]:
        if name == "result" and ctype.startswith("rm_buffer_"):
            elem = ctype[len("rm_buffer_") :]
            if elem == "usize":
                result = [("result", "", "size_t")]
            elif elem in ("f64", "f32"):
                result = [("result", "", "double" if elem == "f64" else "float")]
            else:
                sub = structs.get(f"rm_{elem}")
                if sub is None:
                    return f"unknown result element {elem}"
                result = [(n, n, t) for t, n in sub]
            continue
        if ctype.startswith(("rm_view_", "rm_buffer_")):
            kind = "slice" if ctype.startswith("rm_view_") else "caller buffer"
            return f"{kind} argument {name}"
        flat = flatten(name, ctype, structs)
        if flat is None:
            return f"unsupported argument {name}"
        inputs.extend(flat)
    if result is None:
        return "no result buffer"
    return inputs, result


STREAM = ("welch_new", "welch_push", "welch_finish")
EXTRA_INPUTS = {"cosine_window": ["n"], "kaiser": ["n"], "dpss": ["n"]}
ENUMS = ("window", "symmetry", "detrend", "scaling", "weighting", "fit_mean", "estimator", "mode")
BINS_W = "(len_window / 2 + 1)"
FRAMES = "(len_window > 0 && hop > 0 && len_x >= len_window ? 1 + (len_x - len_window) / hop : 1)"
BINS_X = "(len_x / 2 + 1)"
TAPER_SCRATCH = "(taper_count * (len_x + 4) + 5 * len_x)"
BIN_COUNT = "(len_lag_edges > 0 ? len_lag_edges - 1 : 0)"
Rule = tuple[str, str | None, bool]
CROSS_COMPLEX = {
    "out": (BINS_W, None, True),
    "scratch": ("2 * len_window", None, False),
    "result": ("1", None, True),
}
ONE_OUT = {"out": ("1", None, True)}
TWO_OUT = {"out": ("2", None, True)}
# Per function: buffer name -> (length rule in C, rows rule or None, returned).
# The rules are those of the Rust function (docs/c-api.md, "Buffers and ownership").
RULES: dict[str, dict[str, Rule]] = {
    "cosine_window": {"out": ("n", None, True)},
    "kaiser": {"out": ("n", None, True)},
    "coherent_gain": {"result": ("1", None, True)},
    "noise_bandwidth": {"result": ("1", None, True)},
    "dpss": {
        "out": ("n * count", "n", True),
        "ratios": ("count", None, True),
        "work": ("3 * n", None, False),
    },
    "welch": {"power": (BINS_W, None, True), "scratch": ("3 * len_window", None, False)},
    "welch_u": {
        "power": (BINS_W, None, True),
        "uncertainty_std_dev": (BINS_W, None, True),
        "bias": (BINS_W, None, True),
        "degrees_of_freedom": (BINS_W, None, True),
        "scratch": ("2 * len_window + len_x", None, False),
    },
    "stft": {
        "out": (f"{FRAMES} * {BINS_W}", BINS_W, True),
        "scratch": ("2 * len_window", None, False),
        "result": ("1", None, True),
    },
    "istft": {
        "out": ("covered", None, True),
        "scratch": ("2 * len_window", None, False),
        "result": ("1", None, True),
    },
    "analytic_signal": {"out": ("len_x", None, True), "scratch": ("2 * len_x", None, False)},
    "stft_u": {
        "out": (f"{FRAMES} * {BINS_W}", BINS_W, True),
        "variance": (f"{FRAMES} * {BINS_W}", None, True),
        "scratch": ("2 * len_window", None, False),
        "result": ("1", None, True),
    },
    "analytic_signal_u": {
        "out": ("len_x", None, True),
        "variance": ("len_x", None, True),
        "scratch": ("3 * len_x", None, False),
    },
    "multitaper": {"power": (BINS_X, None, True), "scratch": (TAPER_SCRATCH, None, False)},
    "multitaper_adaptive": {"power": (BINS_X, None, True), "scratch": (TAPER_SCRATCH, None, False)},
    "multitaper_f_test": {"f": (BINS_X, None, True), "scratch": (TAPER_SCRATCH, None, False)},
    "multitaper_u": {
        "power": (BINS_X, None, True),
        "uncertainty_std_dev": (BINS_X, None, True),
        "bias": (BINS_X, None, True),
        "degrees_of_freedom": (BINS_X, None, True),
        "scratch": (TAPER_SCRATCH, None, False),
    },
    "lomb_scargle": {"power": ("len_frequencies", None, True)},
    "lomb_scargle_fast": {
        "power": ("len_frequencies", None, True),
        "scratch": ("scratch_len", None, False),
    },
    "lomb_scargle_u": {
        "power": ("len_frequencies", None, True),
        "uncertainty_std_dev": ("len_frequencies", None, True),
        "bias": ("len_frequencies", None, True),
    },
    "tone_frequency": {"work": ("len_x", None, False), "result": ("1", None, True)},
    "tone_frequency_u": {"work": ("len_x", None, False), "result": ("1", None, True)},
    "naff": {"out": ("count", None, True), "work": ("len_x", None, False)},
    "periodogram": {"out": (BINS_W, None, True), "scratch": ("3 * len_window", None, False)},
    "cross_spectrum": CROSS_COMPLEX,
    "transfer_h1": CROSS_COMPLEX,
    "transfer_h2": CROSS_COMPLEX,
    "coherence": {
        "out": (BINS_W, None, True),
        "scratch": ("2 * len_window", None, False),
        "result": ("1", None, True),
    },
    "excess_variance": {"out": ("8", None, True)},
    "structure_function": {
        "squared": (BIN_COUNT, None, True),
        "pairs": (BIN_COUNT, None, True),
        "work": (f"3 * {BIN_COUNT}", None, False),
    },
    "interpolated_cross_correlation": {
        "correlation": ("len_lags", None, True),
        "pairs": ("len_lags", None, True),
    },
    "discrete_correlation": {
        "correlation": (BIN_COUNT, None, True),
        "std_err": (BIN_COUNT, None, True),
        "pairs": (BIN_COUNT, None, True),
        "work": (f"2 * {BIN_COUNT}", None, False),
    },
    "correlation_interval": {"out": ("2", None, True)},
    "drw_covariance": ONE_OUT,
    "drw_structure_function": ONE_OUT,
    "drw_power": ONE_OUT,
    "drw_covariance_u": TWO_OUT,
    "drw_structure_function_u": TWO_OUT,
    "drw_power_u": TWO_OUT,
    "bending_power_law": ONE_OUT,
    "broken_power_law": ONE_OUT,
    "drw_from_driving_amplitude": TWO_OUT,
    "drw_from_sf_infinity": TWO_OUT,
    "drw_log_likelihood": ONE_OUT,
    "drw_fit_mean": {"out": ("3", None, True)},
    "drw_simulate": {"out": ("len_t", None, True)},
}
# Element of a buffer: (C type, doubles per element, gateway kind).
ELEMENTS = {
    "f64": ("double", 1, "RM_MEX_REAL"),
    "usize": ("size_t", 1, "RM_MEX_REAL"),
    "u64": ("uint64_t", 1, "RM_MEX_REAL"),
    "complex_f64": ("rm_complex_f64", 2, "RM_MEX_COMPLEX"),
    "complexvariance_f64": ("rm_complexvariance_f64", 3, "RM_MEX_COLS3"),
    "toneresult_f64": ("rm_toneresult_f64", 2, "RM_MEX_STRUCT"),
}


def classify_vec(name: str, args_type: str, structs: dict[str, Any]) -> dict[str, Any] | str:
    """Return the vector binding of a function, or a reason string."""
    rules = RULES.get(name)
    if rules is None:
        return "no length rule"
    slots: list[tuple[str, str]] = []
    buffers: list[tuple[str, str]] = []
    for ctype, field in structs[args_type]:
        if ctype.startswith("rm_view_"):
            elem = ctype[len("rm_view_") :]
            if elem not in ("f64", "complex_f64"):
                return f"unsupported slice element {elem}"
            slots.append((field, "complex" if elem == "complex_f64" else "real"))
        elif ctype.startswith("rm_buffer_"):
            elem = ctype[len("rm_buffer_") :]
            if elem not in ELEMENTS or field not in rules:
                return f"no rule for buffer {field}"
            buffers.append((field, elem))
        elif ctype in SCALARS:
            slots.append((field, "integer" if ctype in INTEGER else "scalar"))
        else:
            return f"unsupported argument {field}"
    slots.extend((extra, "integer") for extra in EXTRA_INPUTS.get(name, []))
    if {b for b, _ in buffers} != set(rules):
        return "rules do not match the buffers"
    return {"name": name, "slots": slots, "buffers": buffers, "type": args_type}


def vcall_head(fn: dict[str, Any]) -> list[str]:
    """Return the lines that read the inputs and compute the sizes of one vector call."""
    name = fn["name"]
    lines = [
        f"static int32_t rm_mex_vcall_{name}(const rm_mex_vin *in, const double *sc,",
        "                                    rm_mex_vout *out, rm_detail *detail)",
        "{",
    ]
    kinds = [k for _, k in fn["slots"]]
    if not any(k in ("real", "complex") for k in kinds):
        lines.append("    (void)in;")
    if not any(k in ("integer", "scalar") for k in kinds):
        lines.append("    (void)sc;")
    vec = num = 0
    for field, kind in fn["slots"]:
        if kind in ("real", "complex"):
            lines.append(f"    const size_t len_{field} = in[{vec}].len;")
            vec += 1
        elif kind == "integer":
            lines.append(f"    const size_t {field} = (size_t)sc[{num}];")
            num += 1
        else:
            lines.append(f"    const double {field} = sc[{num}];")
            num += 1
    if name == "lomb_scargle_fast":
        lines.extend(
            (
                "    size_t scratch_len = 0;",
                "    const int32_t sized = rm_mex_fast_scratch(len_frequencies, terms, fit_mean,",
                "                                              &scratch_len, detail);",
                "    if (sized != RM_OK) {",
                "        return sized;",
                "    }",
            )
        )
    if name == "istft":
        lines.extend(
            (
                "    const size_t frames = len_x / (len_window / 2 + 1);",
                "    const size_t covered = frames > 0 ? (frames - 1) * hop + len_window : 0;",
            )
        )
    return lines


def make_vcall(fn: dict[str, Any]) -> str:
    """Return the C source of the call function of one vector entry."""
    name, rules = fn["name"], RULES[fn["name"]]
    lines = vcall_head(fn)
    inits = []
    vec = 0
    for field, kind in fn["slots"]:
        if kind == "complex":
            lines.extend(
                (
                    (
                        f"    rm_complex_f64 *const c_{field} ="
                        f" rm_mex_alloc(len_{field}, sizeof *c_{field});"
                    ),
                    f"    for (size_t i = 0; i < len_{field}; i++) {{",
                    f"        c_{field}[i].re = in[{vec}].re[i];",
                    f"        c_{field}[i].im = in[{vec}].im == NULL ? 0.0 : in[{vec}].im[i];",
                    "    }",
                )
            )
            inits.append(f"        .{field} = {{c_{field}, len_{field}}},")
        elif kind == "real":
            inits.append(f"        .{field} = {{in[{vec}].re, len_{field}}},")
        elif field not in EXTRA_INPUTS.get(name, []):
            cast = "(uint32_t)" if field in ENUMS else ""
            inits.append(f"        .{field} = {cast}{field},")
        vec += kind in ("real", "complex")
    for field, elem in fn["buffers"]:
        ctype = ELEMENTS[elem][0]
        lines.extend(
            (
                f"    const size_t len_b_{field} = {rules[field][0]};",
                f"    {ctype} *const b_{field} = rm_mex_alloc(len_b_{field}, sizeof *b_{field});",
                f"    {ctype} *const s_{field} = rm_mex_alloc(len_b_{field}, sizeof *s_{field});",
            )
        )
    lines.append(f"    const {fn['type']} a = {{")
    lines.extend(inits)
    lines.extend(f"        .{f} = {{b_{f}, len_b_{f}, s_{f}}}," for f, _ in fn["buffers"])
    lines.extend(
        (
            "    };",
            f"    const int32_t status = rm_spectralest_{name}(a, detail);",
            "    if (status != RM_OK) {",
            "        return status;",
            "    }",
        )
    )
    index = 0
    for field, elem in fn["buffers"]:
        if not rules[field][2]:
            continue
        per, kind = ELEMENTS[elem][1], ELEMENTS[elem][2]
        rows = rules[field][1] or "0"
        copy = (
            f"(double)b_{field}[i]"
            if elem in ("f64", "usize", "u64")
            else f"((const double *)b_{field})[i]"
        )
        lines.extend(
            (
                (
                    f"    double *const o_{field} ="
                    f" rm_mex_alloc(len_b_{field} * {per}, sizeof *o_{field});"
                ),
                f"    for (size_t i = 0; i < len_b_{field} * {per}; i++) {{",
                f"        o_{field}[i] = {copy};",
                "    }",
                f"    out[{index}] = (rm_mex_vout){{o_{field}, len_b_{field}, {rows}, {kind}}};",
            )
        )
        index += 1
    lines.extend(("    return RM_OK;", "}"))
    return "\n".join(lines)


KINDS = {
    "scalar": "RM_MEX_SLOT_REAL",
    "integer": "RM_MEX_SLOT_INTEGER",
    "real": "RM_MEX_SLOT_VECTOR",
    "complex": "RM_MEX_SLOT_COMPLEX",
}
RUNTIME = """enum { RM_MEX_REAL = 1, RM_MEX_COMPLEX = 2, RM_MEX_COLS3 = 3, RM_MEX_STRUCT = 4 };
enum { RM_MEX_SLOT_REAL, RM_MEX_SLOT_INTEGER, RM_MEX_SLOT_VECTOR, RM_MEX_SLOT_COMPLEX };

/* A vector input: real part, imaginary part (NULL when real) and length. */
typedef struct {
    const double *re;
    const double *im;
    size_t len;
} rm_mex_vin;
/* A returned buffer as doubles; rows is 0 for a column vector. */
typedef struct {
    const double *data;
    size_t len;
    size_t rows;
    int kind;
} rm_mex_vout;
typedef struct {
    const char *name;
    int kind;
} rm_mex_slot;
typedef struct {
    const char *name;
    int n_slot;
    const rm_mex_slot *slots;
    int n_vin;
    int n_out;
    int32_t (*call)(const rm_mex_vin *, const double *, rm_mex_vout *, rm_detail *);
} rm_mex_ventry;

/* The fast Lomb-Scargle scratch size comes from the C library. */
static int32_t rm_mex_fast_scratch(size_t count, size_t terms, uint32_t fit_mean, size_t *len,
                                   rm_detail *detail)
{
    size_t data = 0;
    size_t staging = 0;
    const rm_fastscratchlenargs a = {count, terms, fit_mean, {&data, 1, &staging}};
    const int32_t status = rm_spectralest_fast_scratch_len(a, detail);
    *len = data;
    return status;
}
"""


def render_vector_wrapper(fn: dict[str, Any]) -> str:
    """Return the text of the wrapper file of one vector function."""
    name = fn["name"]
    names = [n for n, _ in fn["slots"]]
    args = ", ".join(names)
    outs = [f for f, _ in fn["buffers"] if RULES[name][f][2]]
    left = outs[0] if len(outs) == 1 else "[" + ", ".join(outs) + "]"
    full = "[" + ", ".join([*outs, "err"]) + "]"
    lines = [
        f"function {full} = {name}({args})",
        f"%{name.upper()} Call {name} of the C library.",
        f"%   {left} = ricemath.spectralest.{name}({args})",
        f"%   {full} = ricemath.spectralest.{name}({args}) gives the C status in err",
        "%   and does not throw for a C status (err is [] on success).",
        "%",
        "%   Slice inputs are real vectors (complex vectors where the C type is complex).",
        "%   A scalar input is one real number. An empty vector is allowed where the",
        "%   Rust function allows an empty slice. Single inputs are converted to double.",
    ]
    kinds = {"real": "real vector", "complex": "complex vector", "integer": "nonnegative integer"}
    lines.extend(f"%     {n} - {kinds.get(k, 'real number')}" for n, k in fn["slots"])
    lines += [
        "%",
        "%   Outputs are column vectors; a matrix has one column for each taper or frame;",
        "%   a variance output has the columns real, imaginary and covariance. The buffer",
        "%   sizes follow docs/c-api.md and need no scratch argument.",
        "%",
        "%   Errors: ricemath:spectralest:invalid_input, :length, :overflow,",
        "%   :null_pointer and :internal, with the error detail text.",
        "%",
        f"%   {copyright_line()}",
        f"if nargout > {len(outs)}",
        f"  {full} = ricemath_spectralest_call({len(outs)}, '{name}'"
        + "".join(f", {n}" for n in names)
        + ");",
        "else",
        f"  {left} = ricemath_spectralest_call({len(outs)}, '{name}'"
        + "".join(f", {n}" for n in names)
        + ");",
        "end",
        "end",
    ]
    return "\n".join(lines) + "\n"


def cast_in(ctype: str, expr: str, *, single: bool) -> str:
    """Return the C expression that converts a double input to the argument type."""
    if ctype in INTEGER:
        return f"({ctype}){expr}"
    return f"(float){expr}" if single else expr


def result_type(result: list[Any], suffix: str, structs: dict[str, Any]) -> str | None:
    """Return the C struct type name of a struct result element."""
    names = [r[0] for r in result]
    types = [("float" if suffix == "f32" and r[2] == "double" else r[2]) for r in result]
    for tname, fields in structs.items():
        if (
            tname.endswith(f"_{suffix}")
            and [n for _, n in fields] == names
            and [t for t, _ in fields] == types
        ):
            return tname
    return None


def make_call(name: str, fn: dict[str, Any], structs: dict[str, Any], *, single: bool) -> str:
    """Return the C source of one call function."""
    inputs, result = fn["inputs"], fn["result"]
    suffix = "f32" if single else "f64"
    argtype = fn["types"][1 if single else 0]
    is_struct = result[0][1] != ""
    lines = [
        f"static int32_t rm_mex_call_{name}_{suffix}(const double *in, double *out,",
        "                                      rm_detail *detail)",
        "{",
    ]
    if is_struct:
        res_type = result_type(result, suffix, structs)
        init = "{" + ", ".join("0.0" for _ in result) + "}"
    else:
        res_type = "float" if single and result[0][2] == "double" else result[0][2]
        init = "0" if res_type in INTEGER else "0.0"
    lines.extend(
        (
            f"    {res_type} data = {init};",
            f"    {res_type} staging = {init};",
            f"    const {argtype} a = {{",
        )
    )
    top = {}
    for index, (_, path, t) in enumerate(inputs):
        head, _, tail = path.partition(".")
        top.setdefault(head, []).append((tail, cast_in(t, f"in[{index}]", single=single)))
    for head, items in top.items():
        if items[0][0] == "":
            lines.append(f"        .{head} = {items[0][1]},")
        else:
            inner = ", ".join(f".{tail} = {val}" for tail, val in items)
            lines.append(f"        .{head} = {{{inner}}},")
    lines.extend(("        .result = {&data, 1, &staging},", "    };"))
    export = f"rm_spectralest_{name}" + ("_f32" if single else "")
    lines.extend((f"    const int32_t status = {export}(a, detail);", "    if (status == RM_OK) {"))
    for index, (_, path, t) in enumerate(result):
        src = "data" + (f".{path}" if path else "")
        conv = src if t == "double" and not single else f"(double){src}"
        lines.append(f"        out[{index}] = {conv};")
    lines.extend(("    }", "    return status;", "}"))
    return "\n".join(lines)


def bind(
    text: str,
) -> tuple[list[dict[str, Any]], list[dict[str, Any]], list[tuple[str, str]], dict[str, Any]]:
    """Return (bound, vector, skipped, structs): skipped is a list of pairs."""
    structs = parse_structs(text)
    funcs = dict(FUNC_RE.findall(text))
    bound, vector, skipped = [], [], []
    for name, argtype in funcs.items():
        if name.endswith(("_ratio", "_i64")) and name.rsplit("_", 1)[0] in funcs:
            skipped.append((name, "the forms of this language come with its own task"))
            continue
        if name.endswith("_f32") or name in STREAM:
            continue
        got = classify(argtype, structs)
        f32 = funcs.get(f"{name}_f32")
        if isinstance(got, str):
            vec = classify_vec(name, argtype, structs)
            if isinstance(vec, str):
                skipped.append((name, f"{got}: {vec}"))
            else:
                vector.append(vec)
        elif f32 is None:
            skipped.append((name, "no f32 export"))
        else:
            bound.append(
                {
                    "name": name,
                    "inputs": got[0],
                    "result": got[1],
                    "types": (argtype, f32),
                }
            )
    return bound, vector, skipped, structs


def cargo_version() -> str:
    """Return the package version of Cargo.toml."""
    for line in (ROOT / "Cargo.toml").read_text(encoding="utf-8").splitlines():
        match = re.match(r'version = "([^"]+)"', line)
        if match:
            return match.group(1)
    return "0.1.0"


def render_table(
    bound: list[dict[str, Any]], vector: list[dict[str, Any]], structs: dict[str, Any]
) -> str:
    """Return the text of the gateway table header."""
    out = [
        "/* Generated by tools/matlab/gen_mex.py. Do not edit. */",
        "#ifndef RICEMATH_SPECTRALEST_MEX_TABLE_H",
        "#define RICEMATH_SPECTRALEST_MEX_TABLE_H",
        '#include "ricemath_spectral_est.h"',
        "",
        f'#define RM_MEX_VERSION "{cargo_version()}"',
        f"#define RM_MEX_COUNT {len(bound)}",
        f"#define RM_MEX_VCOUNT {len(vector)}",
        "#define RM_MEX_MAX_IN 16",
        "#define RM_MEX_MAX_OUT 8",
        "",
        "typedef struct {",
        "    const char *name;",
        "    int integer;",
        "} rm_mex_input;",
        "typedef struct {",
        "    const char *name;",
        "    int n_in;",
        "    const rm_mex_input *in;",
        "    int n_out;",
        "    const char **out_names;",
        "    int is_struct;",
        "    int32_t (*call64)(const double *, double *, rm_detail *);",
        "    int32_t (*call32)(const double *, double *, rm_detail *);",
        "} rm_mex_entry;",
        "",
    ]
    for fn in bound:
        name = fn["name"]
        for single in (False, True):
            out.extend((make_call(name, fn, structs, single=single), ""))
        ins = ", ".join(
            "{" + f'"{n}", {1 if t in INTEGER else 0}' + "}" for n, _, t in fn["inputs"]
        )
        outs = ", ".join(f'"{n}"' for n, _, _ in fn["result"])
        out.extend(
            (
                f"static const rm_mex_input rm_mex_in_{name}[] = {{" + ins + "};",
                f"static const char *rm_mex_out_{name}[] = {{" + outs + "};",
                "",
            )
        )
    out.append(RUNTIME)
    for fn in vector:
        out.extend((make_vcall(fn), ""))
        slots = ", ".join("{" + f'"{n}", {KINDS[k]}' + "}" for n, k in fn["slots"])
        fn["n_vin"] = sum(1 for _, k in fn["slots"] if k in ("real", "complex"))
        fn["rets"] = [f for f, _ in fn["buffers"] if RULES[fn["name"]][f][2]]
        head = f"static const rm_mex_slot rm_mex_slots_{fn['name']}[] = {{"
        out.extend((head + slots + "};", ""))
    out.append("static const rm_mex_ventry rm_mex_vtable[RM_MEX_VCOUNT] = {")
    for fn in vector:
        name = fn["name"]
        out.append(
            f'    {{"{name}", {len(fn["slots"])}, rm_mex_slots_{name}, {fn["n_vin"]}, '
            f"{len(fn['rets'])}, rm_mex_vcall_{name}}},"
        )
    out.extend(("};", ""))
    out.append("static const rm_mex_entry rm_mex_table[RM_MEX_COUNT] = {")
    for fn in bound:
        name = fn["name"]
        is_struct = 1 if fn["result"][0][1] else 0
        out.extend(
            (
                (
                    f'    {{"{name}", {len(fn["inputs"])}, rm_mex_in_{name}, '
                    f"{len(fn['result'])}, rm_mex_out_{name}, {is_struct},"
                ),
                f"     rm_mex_call_{name}_f64, rm_mex_call_{name}_f32}},",
            )
        )
    out.extend(("};", "", "#endif"))
    return "\n".join(out) + "\n"


def copyright_line() -> str:
    """Return the copyright line of LICENSE-MIT."""
    for line in (ROOT / "LICENSE-MIT").read_text(encoding="utf-8").splitlines():
        if line.startswith("Copyright"):
            return line
    return "Copyright"


def render_wrapper(fn: dict[str, Any]) -> str:
    """Return the text of one wrapper file."""
    name = fn["name"]
    summary, units, outdoc = DOCS.get(name, (f"Call {name} of the C library.", {}, "result"))
    names = [n for n, _, _ in fn["inputs"]]
    args = ", ".join(names)
    lines = [
        f"function [result, err] = {name}({args})",
        f"%{name.upper()} {summary}",
        f"%   result = ricemath.spectralest.{name}({args})",
        f"%   [result, err] = ricemath.spectralest.{name}({args}) gives the C status in",
        "%   err and does not throw for a C status (err is [] on success).",
        "%",
        "%   Inputs are real arrays. Scalars broadcast; other inputs have one size.",
        "%   A single input calls the f32 export and gives single.",
    ]
    lines.extend(f"%     {n} - {units.get(n, 'real number')}" for n in names)
    lines += [
        "%",
        f"%   Output: {outdoc}.",
        "%",
        "%   Errors: ricemath:spectralest:invalid_input, :length, :overflow,",
        "%   :null_pointer and :internal, with the error detail text.",
        "%",
        f"%   {copyright_line()}",
        "if nargout > 1",
        f"  [result, err] = ricemath_spectralest_call(1, '{name}'"
        + "".join(f", {n}" for n in names)
        + ");",
        "else",
        f"  result = ricemath_spectralest_call(1, '{name}'"
        + "".join(f", {n}" for n in names)
        + ");",
        "end",
        "end",
    ]
    return "\n".join(lines) + "\n"


def render_version() -> str:
    """Return the text of the version wrapper."""
    return (
        "\n".join(
            [
                "function v = version()",
                "%VERSION Version text of the C library that the MEX gateway binds.",
                "%   v = ricemath.spectralest.version()",
                "%",
                f"%   {copyright_line()}",
                "v = ricemath_spectralest_call('version');",
                "end",
            ]
        )
        + "\n"
    )


def render_all() -> tuple[dict[str, str], list[str], list[tuple[str, str]]]:
    """Return (files, bound names, skipped); files maps a generated path to its text."""
    bound, vector, skipped, structs = bind(HEADER.read_text(encoding="utf-8"))
    files = {
        "ricemath_spectralest_mex_table.h": render_table(bound, vector, structs),
        "miss_hit.cfg": "enable: false\n",
        "+ricemath/+spectralest/version.m": render_version(),
    }
    for fn in bound:
        files[f"+ricemath/+spectralest/{fn['name']}.m"] = render_wrapper(fn)
    for fn in vector:
        files[f"+ricemath/+spectralest/{fn['name']}.m"] = render_vector_wrapper(fn)
    return files, [f["name"] for f in bound + vector], skipped


def check(files: dict[str, str]) -> int:
    """Print a diff for each changed or stale file; return 1 when one exists."""
    bad = False
    for rel, text in sorted(files.items()):
        path = GENERATED / rel
        old = path.read_text(encoding="utf-8") if path.exists() else ""
        if old != text:
            bad = True
            sys.stdout.writelines(
                difflib.unified_diff(
                    old.splitlines(keepends=True),
                    text.splitlines(keepends=True),
                    f"a/{rel}",
                    f"b/{rel}",
                )
            )
    if GENERATED.exists():
        for path in sorted(GENERATED.rglob("*")):
            rel = path.relative_to(GENERATED).as_posix()
            if path.is_file() and rel not in files:
                bad = True
                print(f"stale generated file: {rel}")
    if bad:
        print("FAILED: matlab/generated is not current; run python3 tools/matlab/gen_mex.py")
    return 1 if bad else 0


def main(argv: list[str]) -> int:
    """Run the program."""
    files, bound, skipped = render_all()
    if "--list" in argv:
        print("\n".join(bound))
        return 0
    if "--list-skipped" in argv:
        if skipped:
            print("\n".join(f"{n}: {why}" for n, why in skipped))
        return 0
    if "--check" in argv:
        return check(files)
    for rel, text in files.items():
        path = GENERATED / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

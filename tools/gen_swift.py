"""Write the Swift wrapper files and the function table of swift/README.md.

The wrapper has one Swift function for each C function of the header, except the
functions in SKIPPED. The sizes of the output buffers come from the table SIZES.
The words of the documents come from the Javadoc of the Java package.
Standard library only.
Run: python3 tools/gen_swift.py [--check]
With --check the program writes nothing and fails when a file differs.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_kotlin

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_spectral_est.h"
JAVA = ROOT / "java/src/main/java/com/ricemath/spectralest/SpectralEst.java"
OUT = ROOT / "swift/Sources/RiceMathSpectralEst"
PAGE = ROOT / "swift/README.md"
TSV = ROOT / "swift/not-in-this-package.tsv"
BEGIN = "<!-- functions:begin (written by tools/gen_swift.py) -->"
END = "<!-- functions:end -->"
BANNER = "// DO NOT EDIT: written by tools/gen_swift.py from the C header.\n"

STREAM_REASON = (
    "The Welch stream keeps state between calls; welch gives the same power for a whole series."
)
SKIPPED = {
    "welch_new": STREAM_REASON,
    "welch_push": STREAM_REASON,
    "welch_finish": STREAM_REASON,
}
BINS = "window.count / 2 + 1"
FRAMES = "stftFrames(x.count, window.count, hop)"
CROSS = "Int(try crossSpectrumScratchLen{s}(n: window.count)) + x.count + 8 * window.count + 64"
TAPER = "taperCount * (x.count + 4) + 5 * x.count"
# Size of each output buffer, as a Swift expression of the parameters. {s} is "F" for float.
SIZES: dict[str, dict[str, str]] = {
    "cosine_window": {"out": "length"},
    "polar": {"result": "1"},
    "kaiser": {"out": "length"},
    "coherent_gain": {"result": "1"},
    "noise_bandwidth": {"result": "1"},
    "dpss": {"out": "count * length", "ratios": "count", "work": "3 * length"},
    "welch": {"power": BINS, "scratch": "x.count + 8 * window.count"},
    "welch_u": {
        "power": BINS,
        "uncertainty_std_dev": BINS,
        "bias": BINS,
        "degrees_of_freedom": BINS,
        "scratch": "x.count + 8 * window.count",
    },
    "stft": {
        "out": f"{FRAMES} * ({BINS})",
        "scratch": "2 * window.count",
        "result": "1",
    },
    "istft": {
        "out": "frames > 0 ? (frames - 1) * hop + window.count : 0",
        "scratch": "2 * window.count",
        "result": "1",
    },
    "analytic_signal": {"out": "x.count", "scratch": "2 * x.count"},
    "stft_u": {
        "out": f"{FRAMES} * ({BINS})",
        "variance": f"{FRAMES} * ({BINS})",
        "scratch": "2 * window.count",
        "result": "1",
    },
    "analytic_signal_u": {"out": "x.count", "variance": "x.count", "scratch": "3 * x.count"},
    "multitaper": {"power": "x.count / 2 + 1", "scratch": TAPER},
    "multitaper_adaptive": {"power": "x.count / 2 + 1", "scratch": TAPER},
    "multitaper_f_test": {"f": "x.count / 2 + 1", "scratch": TAPER},
    "multitaper_u": {
        "power": "x.count / 2 + 1",
        "uncertainty_std_dev": "x.count / 2 + 1",
        "bias": "x.count / 2 + 1",
        "degrees_of_freedom": "x.count / 2 + 1",
        "scratch": TAPER,
    },
    "lomb_scargle": {"power": "frequencies.count"},
    "fast_scratch_len": {"result": "1"},
    "lomb_scargle_fast": {
        "power": "frequencies.count",
        "scratch": (
            "Int(try fastScratchLen{s}(count: frequencies.count, terms: terms, fitMean: fitMean))"
        ),
    },
    "lomb_scargle_u": {
        "power": "frequencies.count",
        "uncertainty_std_dev": "frequencies.count",
        "bias": "frequencies.count",
    },
    "false_alarm_probability": {"result": "1"},
    "tone_frequency": {"work": "x.count", "result": "1"},
    "tone_frequency_u": {"work": "x.count", "result": "1"},
    "naff": {"out": "count", "work": "x.count"},
    "periodogram": {"out": BINS, "scratch": "x.count + 8 * window.count + 64"},
    "cross_spectrum": {"out": BINS, "scratch": CROSS, "result": "1"},
    "transfer_h1": {"out": BINS, "scratch": CROSS, "result": "1"},
    "transfer_h2": {"out": BINS, "scratch": CROSS, "result": "1"},
    "coherence": {"out": BINS, "scratch": CROSS, "result": "1"},
    "cross_spectrum_scratch_len": {"result": "1"},
    "excess_variance": {"out": "8"},
    "structure_function": {
        "squared": "lagEdges.count - 1",
        "pairs": "lagEdges.count - 1",
        "work": "3 * (lagEdges.count - 1)",
    },
    "interpolated_cross_correlation": {"correlation": "lags.count", "pairs": "lags.count"},
    "discrete_correlation": {
        "correlation": "lagEdges.count - 1",
        "std_err": "lagEdges.count - 1",
        "pairs": "lagEdges.count - 1",
        "work": "2 * (lagEdges.count - 1)",
    },
    "correlation_interval": {"out": "2"},
    "drw_covariance": {"out": "1"},
    "drw_structure_function": {"out": "1"},
    "drw_power": {"out": "1"},
    "drw_covariance_u": {"out": "2"},
    "drw_structure_function_u": {"out": "2"},
    "drw_power_u": {"out": "2"},
    "bending_power_law": {"out": "1"},
    "broken_power_law": {"out": "1"},
    "drw_from_driving_amplitude": {"out": "2"},
    "drw_from_sf_infinity": {"out": "2"},
    "drw_log_likelihood": {"out": "1"},
    "drw_fit_mean": {"out": "3"},
    "drw_simulate": {"out": "t.count"},
}
EXTRA = {
    "cosine_window": ("length", "Int"),
    "kaiser": ("length", "Int"),
    "dpss": ("length", "Int"),
}
UNIT_WEIGHT = {("lomb_scargle", "std_dev"), ("lomb_scargle_fast", "std_dev")}
FALLBACK = {
    "stdDev": "one standard deviation, or one for each sample, in U",
    "stdDevA": "the standard deviation of each sample of `a`, in its unit",
    "stdDevB": "the standard deviation of each sample of `b`, in its unit",
    "weighting": "equal or adaptive",
    "estimator": "root mean square or mean absolute",
    "mode": "the curve to interpolate: first, second or both",
    "seed": "the seed of the random numbers",
}
INTERNAL = {"scratch", "work", "archive", "used", "staging"}
ENUMS = {
    "window": "Window",
    "symmetry": "Symmetry",
    "detrend": "Detrend",
    "scaling": "Scaling",
    "weighting": "Weighting",
    "estimator": "StructureEstimator",
    "mode": "Interpolate",
}
DEFAULTS = {
    "overlap": "0",
    "detrend": ".none",
    "scaling": ".density",
    "symmetry": ".periodic",
    "weighting": ".equal",
    "terms": "1",
    "fit_mean": "true",
}
COMPOUND = {
    "complex": ("Complex", ["re", "im"]),
    "complexvariance": ("ComplexVariance", ["re", "im", "covariance"]),
    "polar": ("Polar", ["amplitude", "amplitude_std_dev", "phase", "phase_std_dev"]),
    "toneresult": ("ToneResult", ["frequency", "std_dev"]),
}
PLAIN = {"f64": "Double", "f32": "Float", "usize": "Int", "u64": "UInt64"}
FIELD = re.compile(r"\s*([\w ]+?)\s+(\w+)\s*")
STRUCT = re.compile(r"typedef struct \{([^{}]*)\} (rm_\w+args\w*);")
FUNC = re.compile(r"int32_t rm_spectralest_(\w+)\((rm_\w+) a, rm_detail \*detail\);")


@dataclass
class Field:
    """One field of a C request struct."""

    ctype: str
    name: str

    @property
    def swift(self) -> str:
        """Return the Swift name of the field."""
        return camel(self.name)


@dataclass
class Func:
    """One C function with its fields."""

    base: str
    single: bool
    fields: list[Field]
    struct: str


@dataclass
class Item:
    """One Swift parameter or one visible output."""

    field: Field
    label: str
    swift_type: str


def camel(name: str) -> str:
    """Return a snake_case name in lower camel case."""
    head, *rest = name.split("_")
    return head + "".join(part.capitalize() for part in rest)


def pascal(name: str) -> str:
    """Return a snake_case name in upper camel case."""
    return "".join(part.capitalize() for part in name.split("_"))


def parse_header(text: str) -> list[Func]:
    """Return the functions of the C header, in header order."""
    structs = {}
    for match in STRUCT.finditer(text):
        parts = [FIELD.fullmatch(line) for line in match.group(1).split(";")[:-1]]
        fields = [Field(*part.groups()) for part in parts if part is not None]
        structs[match.group(2)] = fields
    funcs = []
    for match in FUNC.finditer(text):
        name = match.group(1)
        if (
            name.endswith(("_ratio", "_i64"))
            and "rm_spectralest_" + name.rsplit("_", 1)[0] + "(" in text
        ):
            continue
        single = name.endswith("_f32")
        struct = match.group(2)
        funcs.append(Func(name.removesuffix("_f32"), single, structs[struct], struct))
    return funcs


def elem(kind: str) -> tuple[str, str]:
    """Return the Swift element type and the converter name of an array element kind."""
    if kind in PLAIN:
        return PLAIN[kind], ""
    base, _, prec = kind.rpartition("_")
    return f"{COMPOUND[base][0]}<{PLAIN[prec]}>", base


def to_c(kind: str, var: str) -> str:
    """Return the Swift expression that makes the C value of a Swift value."""
    base, _, _ = kind.rpartition("_")
    if base not in COMPOUND:
        return var
    args = ", ".join(f"{c}: {var}.{camel(c)}" for c in COMPOUND[base][1])
    return f"rm_{kind}({args})"


def from_c(kind: str, var: str) -> str:
    """Return the Swift expression that makes the Swift value of a C value."""
    base, _, prec = kind.rpartition("_")
    if base not in COMPOUND:
        return var
    args = ", ".join(f"{camel(c)}: {var}.{c}" for c in COMPOUND[base][1])
    return f"{COMPOUND[base][0]}<{PLAIN[prec]}>({args})"


def scalar_type(field: Field, *, single: bool) -> str:
    """Return the Swift type of a scalar field."""
    if field.name == "fit_mean":
        return "Bool"
    if field.name in ENUMS:
        return ENUMS[field.name]
    if field.ctype in ("double", "float"):
        return "Float" if single else "Double"
    simple = {"size_t": "Int", "uint64_t": "UInt64"}
    if field.ctype in simple:
        return simple[field.ctype]
    kind = field.ctype.removeprefix("rm_")
    return elem(kind)[0]


def inputs(func: Func) -> list[Item]:
    """Return the parameters of the Swift function."""
    items = []
    for field in func.fields:
        if field.ctype.startswith("rm_buffer_"):
            continue
        if field.ctype.startswith("rm_view_"):
            items.append(Item(field, field.swift, f"[{elem(field.ctype[8:])[0]}]"))
        else:
            kind = scalar_type(field, single=func.single)
            items.append(Item(field, field.swift, kind))
    return items


def outputs(func: Func) -> list[Item]:
    """Return the visible outputs of the Swift function."""
    out = []
    for field in func.fields:
        if field.ctype.startswith("rm_buffer_") and field.name not in INTERNAL:
            kind = field.ctype[10:]
            name = "count" if field.name == "result" and len(visible(func)) > 1 else field.swift
            out.append(Item(field, name, elem(kind)[0]))
    return out


def visible(func: Func) -> list[Field]:
    """Return the output fields that the caller sees."""
    return [f for f in func.fields if f.ctype.startswith("rm_buffer_") and f.name not in INTERNAL]


def has_float_input(func: Func) -> bool:
    """Return true when a float type appears in the inputs of a float function."""
    return any("Float" in item.swift_type for item in inputs(func))


def swift_name(func: Func) -> str:
    """Return the Swift name of a function."""
    name = camel(func.base)
    if func.single and not has_float_input(func):
        name += "F"
    return name


def size_text(func: Func, field: Field) -> str:
    """Return the Swift size expression of a buffer."""
    table = SIZES[func.base]
    return table[field.name].replace("{s}", "F" if func.single else "")


def call_prefix() -> str:
    """Return the name of the C module."""
    return "rm_spectralest_"


def body(func: Func) -> str:
    """Return the lines of the body of one wrapper."""
    lines = []
    c_inputs = {}
    for field in func.fields:
        kind = field.ctype
        if kind.startswith("rm_view_"):
            k = kind[8:]
            conv = to_c(k, "$0")
            data = field.swift if conv == "$0" else f"{field.swift}.map {{ {conv} }}"
            lines.append(f"    let {field.swift}S = Storage<{ctype_of(k)}>({data})")
            name = field.swift
            c_inputs[field.name] = f"{kind}(data: {name}S.constant, len: {name}S.count)"
        elif kind.startswith("rm_buffer_"):
            k = kind[10:]
            zero = zero_of(k)
            count = f"size({size_text(func, field)})"
            store = f"Storage<{ctype_of(k)}>"
            lines.extend(
                (
                    f"    let {field.swift}D = {store}(count: {count}, zero: {zero})",
                    f"    let {field.swift}G = {store}(count: {field.swift}D.count, zero: {zero})",
                )
            )
            c_inputs[field.name] = (
                f"{kind}(data: {field.swift}D.pointer, len: {field.swift}D.count,"
                f" staging: {field.swift}G.pointer)"
            )
    lines.append(f"    var a = {func.struct}()")
    lines.extend(
        f"    a.{field.name} = {c_inputs.get(field.name) or scalar_value(field)}"
        for field in func.fields
    )
    cname = f"{call_prefix()}{func.base}{'_f32' if func.single else ''}"
    lines.extend(("    var detail = rm_detail()", f"    try check({cname}(a, &detail), detail)"))
    return "\n".join(lines)


def ctype_of(kind: str) -> str:
    """Return the Swift name of the C element type."""
    if kind in PLAIN:
        return PLAIN[kind]
    return f"rm_{kind}"


def zero_of(kind: str) -> str:
    """Return the zero value of the C element type."""
    if kind in PLAIN:
        return "0"
    base, _, _ = kind.rpartition("_")
    fields = ", ".join(f"{c}: 0" for c in COMPOUND[base][1])
    return f"rm_{kind}({fields})"


def scalar_value(field: Field) -> str:
    """Return the Swift expression of a scalar field of the C struct."""
    name = field.swift
    if field.name == "fit_mean":
        return f"{name} ? 1 : 0"
    if field.name in ENUMS:
        return f"{name}.rawValue"
    if field.ctype.startswith("rm_"):
        return to_c(field.ctype[3:], name)
    return name


def result_expr(item: Item) -> str:
    """Return the Swift expression of one output value."""
    kind = item.field.ctype[10:]
    arr = f"{item.field.swift}D.array"
    conv = from_c(kind, "$0")
    return arr if conv == "$0" else f"{arr}.map {{ {conv} }}"


def is_scalar(func: Func, item: Item) -> bool:
    """Return true when an output has exactly one value."""
    return size_text(func, item.field) == "1"


def out_type(func: Func, item: Item) -> str:
    """Return the Swift type of one output."""
    return item.swift_type if is_scalar(func, item) else f"[{item.swift_type}]"


def out_value(func: Func, item: Item) -> str:
    """Return the Swift expression of one output."""
    expr = result_expr(item)
    return f"({expr})[0]" if is_scalar(func, item) else expr


def output_struct(func: Func) -> str:
    """Return the text of the output struct of a function with several outputs."""
    outs = outputs(func)
    name = pascal(func.base) + "Output"
    generic = "<T: Sendable & Equatable>" if any("Double" in o.swift_type for o in outs) else ""
    text = f"/// The outputs of `{camel(func.base)}`.\npublic struct {name}{generic}: Sendable {{\n"
    for item in outs:
        kind = out_type(func, item).replace("Double", "T")
        text += f"    /// The output `{item.field.name}`.\n    public let {item.label}: {kind}\n"
    return text + "}\n"


def doc_comment(doc: gen_kotlin.Doc | None, func: Func) -> str:
    """Return the Swift doc comment of a function."""
    if doc is None:
        return f"/// Call `rm_spectralest_{func.base}`.\n"
    lines = [doc.summary]
    lines += [f"- Parameter {name}: {text}" for name, text in doc.params.items()]
    if doc.returns:
        lines.append(f"- Returns: {doc.returns}")
    return "".join(f"/// {line}\n" for line in lines)


def signature(func: Func) -> str:
    """Return the parameter list of a wrapper."""
    parts = []
    for item in inputs(func):
        text = f"{item.label}: {item.swift_type}"
        if (func.base, item.field.name) in UNIT_WEIGHT:
            text += " = [1]"
        elif item.field.name in DEFAULTS:
            text += f" = {DEFAULTS[item.field.name]}"
        parts.append(text)
    if func.base in EXTRA:
        parts.append(f"{EXTRA[func.base][0]}: {EXTRA[func.base][1]}")
    return ", ".join(parts)


def return_type(func: Func) -> str:
    """Return the Swift return type of a wrapper."""
    outs = outputs(func)
    if len(outs) == 1:
        return out_type(func, outs[0])
    generic = "<Float>" if func.single else "<Double>"
    name = pascal(func.base) + "Output"
    has_generic = any(("Double" in o.swift_type) or ("Float" in o.swift_type) for o in outs)
    return name + (generic if has_generic else "")


def return_value(func: Func) -> str:
    """Return the Swift return expression of a wrapper."""
    outs = outputs(func)
    if len(outs) == 1:
        return out_value(func, outs[0])
    args = ", ".join(f"{o.label}: {out_value(func, o)}" for o in outs)
    return f"{return_type(func)}({args})"


def wrapper(func: Func, docs: dict[str, gen_kotlin.Doc]) -> str:
    """Return the text of one Swift wrapper function."""
    name = swift_name(func)
    text = doc_comment(docs.get(name), func)
    pre = ""
    if func.base == "istft":
        pre = "    let frames = x.count / (window.count / 2 + 1)\n"
    head = f"public func {name}({signature(func)}) throws -> {return_type(func)} {{\n"
    return text + head + pre + body(func) + f"\n    return {return_value(func)}\n}}\n"


def docs_of(java_text: str) -> dict[str, gen_kotlin.Doc]:
    """Return the first Javadoc of each Java method name."""
    found: dict[str, gen_kotlin.Doc] = {}
    for method in gen_kotlin.parse_members(java_text, static=True):
        found.setdefault(method.name, method.doc)
    return found


def group_key(func: Func, names: set[str]) -> str:
    """Return the base of the row of a function on the page."""
    base = func.base
    if base.endswith("_u") and base[:-2] in names:
        base = base[:-2]
    return base


def row(group: list[Func], docs: dict[str, gen_kotlin.Doc]) -> str:
    """Return the table line of one function with its float and uncertain forms."""
    main = group[0]
    doc = docs.get(swift_name(main))
    names = (swift_name(f) for f in group if not f.single or swift_name(f).endswith("F"))
    labels = list(dict.fromkeys(names))
    params = {}
    for func in group:
        for item in inputs(func):
            params.setdefault(item.label, item.swift_type.replace("Float", "Double"))
    if main.base in EXTRA:
        params[EXTRA[main.base][0]] = "Int"
    words = doc.params if doc else {}
    ins = "; ".join(f"`{n}`: {words.get(n, FALLBACK.get(n, t))}" for n, t in params.items())
    outs = outputs(main)
    ret = return_type(main).replace("<Double>", "")
    text = f"`{ret}`: {doc.returns if doc and doc.returns else 'the result'}"
    if len(group) > 1 and any(f.base.endswith("_u") for f in group):
        text += " The `U` form also gives the standard deviation and the note on each value."
    del outs
    if any(f.single for f in group):
        text += " The `Float` form takes and gives `Float`."
    label = ", ".join(f"`{n}`" for n in labels)
    return f"| {label} | {ins.replace('|', '/')} | {text.replace('|', '/')} |"


def table(funcs: list[Func], docs: dict[str, gen_kotlin.Doc]) -> str:
    """Return the function table of the page."""
    names = {f.base for f in funcs}
    groups: dict[str, list[Func]] = {}
    for func in funcs:
        if func.base in SKIPPED:
            continue
        groups.setdefault(group_key(func, names), []).append(func)
    lines = ["| Function | Inputs, with units | Result, with unit |", "| --- | --- | --- |"]
    lines += [row(sorted(g, key=lambda f: f.single), docs) for g in groups.values()]
    skipped = ", ".join(f"`{camel(n)}`" for n in SKIPPED)
    lines.append(
        f"| {skipped} | not in this release | Use `welch` on the whole series: the same power. |"
    )
    return "\n".join(lines)


def tsv_text() -> str:
    """Return the text of swift/not-in-this-package.tsv."""
    lines = ["# A C function that this package has no call for: function, tab, reason."]
    for name, reason in SKIPPED.items():
        lines += [f"rm_spectralest_{name}\t{reason}", f"rm_spectralest_{name}_f32\t{reason}"]
    text = HEADER.read_text(encoding="utf-8")
    for name in re.findall(r"int32_t (rm_spectralest_\w+)\(", text):
        if name.endswith(("_ratio", "_i64")) and name.rsplit("_", 1)[0] + "(" in text:
            lines.append(name + "\tthe forms of this language come with its own task")
    return "\n".join(lines) + "\n"


def functions_file(funcs: list[Func], docs: dict[str, gen_kotlin.Doc], *, single: bool) -> str:
    """Return the text of one wrapper file."""
    text = BANNER + "import CRiceMathSpectralEst\n\n"
    chosen = [f for f in funcs if f.single == single and f.base not in SKIPPED]
    return text + "\n".join(wrapper(f, docs) for f in chosen)


def outputs_file(funcs: list[Func]) -> str:
    """Return the text of Outputs.swift."""
    seen = {}
    for func in funcs:
        if not func.single and func.base not in SKIPPED and len(outputs(func)) > 1:
            seen[func.base] = output_struct(func)
    return BANNER + "\n" + "\n".join(seen.values())


def page_text(current: str, rows: str) -> str:
    """Return the page with the generated table between the two marker comments."""
    head, _, rest = current.partition(BEGIN)
    tail = rest[rest.index(END) :]
    return f"{head}{BEGIN}\n\n{rows}\n\n{tail}"


def files() -> dict[Path, str]:
    """Return the text of each generated file."""
    funcs = parse_header(HEADER.read_text(encoding="utf-8"))
    docs = docs_of(JAVA.read_text(encoding="utf-8"))
    page = PAGE.read_text(encoding="utf-8") if PAGE.is_file() else ""
    out = {
        OUT / "Functions.swift": functions_file(funcs, docs, single=False),
        OUT / "FunctionsF32.swift": functions_file(funcs, docs, single=True),
        OUT / "Outputs.swift": outputs_file(funcs),
        TSV: tsv_text(),
    }
    if BEGIN in page:
        out[PAGE] = page_text(page, table(funcs, docs))
    return out


def main() -> int:
    """Write the files, or with --check compare them; return the exit code."""
    result = files()
    check = "--check" in sys.argv
    stale = 0
    for path, text in result.items():
        if check:
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                stale = 1
                print(
                    f"gen_swift: {path.relative_to(ROOT)} differs; run python3 tools/gen_swift.py"
                )
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return stale


if __name__ == "__main__":
    sys.exit(main())

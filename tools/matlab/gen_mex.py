"""Generate the MATLAB/Octave MEX gateway table and the wrappers from the C header.

Usage: python3 -I tools/matlab/gen_mex.py [--check | --list | --list-skipped]

Without an option the program writes the files under matlab/generated/.
--check regenerates in memory and fails with a diff when a file is changed or stale.
--list prints the bound functions. --list-skipped prints each unbound function and why.
A function is bound when it has only scalar inputs (real, integer, complex or complex
variance) and one result buffer named `result`. A function with a slice, a caller buffer
or a callback argument is left out (part 2 of the MATLAB rows adds them).
"""

import difflib
import re
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "include" / "ricemath_spectral_est.h"
GENERATED = ROOT / "matlab" / "generated"
SCALARS = ("double", "float", "size_t", "uint32_t")
INTEGER = ("size_t", "uint32_t")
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


def bind(text: str) -> tuple[list[dict[str, Any]], list[tuple[str, str]], dict[str, Any]]:
    """Return (bound, skipped, structs): bound is a list of dicts, skipped a list of pairs."""
    structs = parse_structs(text)
    funcs = dict(FUNC_RE.findall(text))
    bound, skipped = [], []
    for name, argtype in funcs.items():
        if name.endswith("_f32"):
            continue
        got = classify(argtype, structs)
        f32 = funcs.get(f"{name}_f32")
        if isinstance(got, str):
            skipped.append((name, got))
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
    return bound, skipped, structs


def cargo_version() -> str:
    """Return the package version of Cargo.toml."""
    for line in (ROOT / "Cargo.toml").read_text(encoding="utf-8").splitlines():
        match = re.match(r'version = "([^"]+)"', line)
        if match:
            return match.group(1)
    return "0.0.0"


def render_table(bound: list[dict[str, Any]], structs: dict[str, Any]) -> str:
    """Return the text of the gateway table header."""
    out = [
        "/* Generated by tools/matlab/gen_mex.py. Do not edit. */",
        "#ifndef RICEMATH_SPECTRALEST_MEX_TABLE_H",
        "#define RICEMATH_SPECTRALEST_MEX_TABLE_H",
        '#include "ricemath_spectral_est.h"',
        "",
        f'#define RM_MEX_VERSION "{cargo_version()}"',
        f"#define RM_MEX_COUNT {len(bound)}",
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
        f"function result = {name}({args})",
        f"%{name.upper()} {summary}",
        f"%   result = ricemath.spectralest.{name}({args})",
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
        f"result = ricemath_spectralest_call('{name}'" + "".join(f", {n}" for n in names) + ");",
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


def render_all() -> tuple[dict[str, str], list[dict[str, Any]], list[tuple[str, str]]]:
    """Return (files, bound, skipped); files maps a path under matlab/generated to its text."""
    bound, skipped, structs = bind(HEADER.read_text(encoding="utf-8"))
    files = {
        "ricemath_spectralest_mex_table.h": render_table(bound, structs),
        "miss_hit.cfg": "enable: false\n",
        "+ricemath/+spectralest/version.m": render_version(),
    }
    for fn in bound:
        files[f"+ricemath/+spectralest/{fn['name']}.m"] = render_wrapper(fn)
    return files, bound, skipped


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
        print("\n".join(fn["name"] for fn in bound))
        return 0
    if "--list-skipped" in argv:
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

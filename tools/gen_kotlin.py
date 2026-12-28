"""Write the Kotlin wrapper files and the function table of kotlin/README.md.

The wrapper is a thin layer over the Java classes in java/src/main/java. It has no
calculation and no native call. Standard library only.
Run: python3 tools/gen_kotlin.py [--check]
With --check the program writes nothing and fails when a file differs.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/spectralest"
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/spectralest/kotlin"
PAGE = ROOT / "kotlin/README.md"
BEGIN = "<!-- functions:begin (written by tools/gen_kotlin.py) -->"
END = "<!-- functions:end -->"
HEADER = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
PACKAGE = "package com.ricemath.spectralest.kotlin\n"
JAVA_PACKAGE = "com.ricemath.spectralest"

DEFAULTS = {
    "overlap": "0",
    "detrend": "Detrend.NONE",
    "scaling": "Scaling.DENSITY",
    "symmetry": "Symmetry.PERIODIC",
    "weighting": "Weighting.EQUAL",
    "terms": "1",
    "fitMean": "true",
}
PRIMITIVE = {
    "double": "Double",
    "float": "Float",
    "int": "Int",
    "long": "Long",
    "boolean": "Boolean",
}
MEMBER = re.compile(r"/\*\*((?:(?!\*/).)*?)\*/\s*public (static )?([^{;=]*?)\{", re.DOTALL)
TYPE_DECL = re.compile(r"/\*\*((?:(?!\*/).)*?)\*/\s*public (?:enum|record) (\w+)", re.DOTALL)


@dataclass
class Doc:
    """The text of one Javadoc comment."""

    summary: str = ""
    params: dict[str, str] = field(default_factory=dict)
    returns: str = ""


@dataclass
class Param:
    """One parameter of a Java method."""

    type: str
    name: str


@dataclass
class Method:
    """One public Java method or constructor."""

    name: str
    ret: str
    params: list[Param]
    doc: Doc


def clean(text: str) -> str:
    """Return Javadoc text with the inline tags written for Markdown and KDoc."""
    text = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
    text = re.sub(r"\{@link (?:\w+)?#?(\w+)[^}]*\}", r"`\1`", text)
    return " ".join(text.split())


def parse_doc(raw: str) -> Doc:
    """Return the parts of a Javadoc comment body."""
    lines = [re.sub(r"^\s*\* ?", "", line) for line in raw.strip().splitlines()]
    doc = Doc()
    head: list[str] = []
    key = ""
    store: dict[str, list[str]] = {}
    for line in lines:
        tag = re.match(r"@(param|return)\s*(\w*)\s*(.*)", line)
        if tag:
            key = tag.group(2) if tag.group(1) == "param" else "@return"
            store[key] = [tag.group(3)] if tag.group(1) == "param" else [tag.group(2), tag.group(3)]
        elif key:
            store[key].append(line)
        else:
            head.append(line)
    doc.summary = clean(" ".join(head))
    doc.returns = clean(" ".join(store.pop("@return", [])))
    doc.params = {name: clean(" ".join(parts)) for name, parts in store.items()}
    return doc


def parse_members(src: str, *, static: bool) -> list[Method]:
    """Return the public methods (or the public non-static members) of a Java class."""
    found = []
    for match in MEMBER.finditer(src):
        if bool(match.group(2)) != static:
            continue
        sig = " ".join(match.group(3).split())
        parts = re.fullmatch(r"(?:(\S+) )?(\w+)\((.*)\)", sig)
        if not parts or parts.group(1) in ("record", "enum"):
            continue
        params = [Param(*p.split()[:2]) for p in parts.group(3).split(",") if p.strip()]
        doc = parse_doc(match.group(1))
        found.append(Method(parts.group(2), parts.group(1) or "", params, doc))
    return found


def kt(java_type: str) -> str:
    """Return the Kotlin type of a Java type."""
    dims = java_type.count("[]")
    base = java_type.replace("[]", "")
    if dims == 0:
        return PRIMITIVE.get(base, base)
    out = f"{PRIMITIVE[base]}Array" if base in PRIMITIVE else f"Array<{base}>"
    for _ in range(dims - 1):
        out = f"Array<{out}>"
    return out


def kdoc(doc: Doc, indent: str = "") -> str:
    """Return a KDoc comment."""
    lines = [doc.summary]
    if doc.params or doc.returns:
        lines.append("")
    lines += [f"@param {name} {text}" for name, text in doc.params.items()]
    if doc.returns:
        lines.append(f"@return {doc.returns}")
    body = "\n".join(f"{indent} * {line}".rstrip() for line in lines)
    return f"{indent}/**\n{body}\n{indent} */\n"


def signature(method: Method) -> str:
    """Return the Kotlin parameter list of a method."""
    out = []
    for param in method.params:
        text = f"{param.name}: {kt(param.type)}"
        if param.name in DEFAULTS:
            text += f" = {DEFAULTS[param.name]}"
        out.append(text)
    return ", ".join(out)


def call_args(method: Method) -> str:
    """Return the argument list of the Java call."""
    return ", ".join(param.name for param in method.params)


def function_text(method: Method) -> str:
    """Return the Kotlin wrapper of one static Java method."""
    head = f"fun {method.name}({signature(method)}): {kt(method.ret)} =\n"
    return kdoc(method.doc) + head + f"    SpectralEst.{method.name}({call_args(method)})\n"


def functions_file(methods: list[Method]) -> str:
    """Return the text of Functions.kt."""
    text = HEADER + PACKAGE + f"\nimport {JAVA_PACKAGE}.SpectralEst\n\n"
    return text + "\n".join(function_text(m) for m in methods)


def types_file(types_src: str, exception_src: str) -> str:
    """Return the text of Types.kt: one type alias for each Java type."""
    items = [
        (m.group(2), parse_doc(m.group(1)).summary, "Types.")
        for m in TYPE_DECL.finditer(types_src)
    ]
    exc = re.search(
        r"/\*\*(.*?)\*/\s*public final class SpectralEstException", exception_src, re.DOTALL
    )
    items.extend(
        (
            ("SpectralEstException", parse_doc(exc.group(1)).summary if exc else "", ""),
            ("ErrorKind", "The kind of an error.", "SpectralEstException."),
        )
    )
    text = HEADER + PACKAGE + "\n"
    for name, summary, outer in items:
        target = "Kind" if name == "ErrorKind" else name
        text += f"/** {summary} */\ntypealias {name} = {JAVA_PACKAGE}.{outer}{target}\n\n"
    return text.rstrip("\n") + "\n"


def stream_file(members: list[Method]) -> str:
    """Return the text of Stream.kt: the class WelchStream."""
    text = HEADER + PACKAGE + f"\nimport {JAVA_PACKAGE}.WelchStream as JavaWelchStream\n\n"
    text += (
        "/**\n * A Welch estimate for a long series that arrives in blocks. Call `push` for each\n"
        " * block and `finish` once. An object is for one thread at a time.\n */\n"
        "class WelchStream private constructor(private val inner: JavaWelchStream) {\n"
    )
    for item in members:
        if item.name == "WelchStream":
            text += kdoc(item.doc, "    ")
            text += f"    constructor({signature(item)}) :\n"
            text += f"        this(JavaWelchStream({call_args(item)}))\n\n"
        else:
            text += kdoc(item.doc, "    ")
            ret = kt(item.ret) if item.ret != "void" else "Unit"
            text += f"    fun {item.name}({signature(item)}): {ret} =\n"
            text += f"        inner.{item.name}({call_args(item)})\n\n"
    return text.rstrip("\n") + "\n}\n"


def base_name(name: str, names: set[str]) -> str:
    """Return the name of a function without its float and uncertain suffixes."""
    for suffix in ("F", "U"):
        if name.endswith(suffix) and name[:-1] in names:
            name = name[:-1]
    return name


def cell(text: str) -> str:
    """Return text that is safe inside a Markdown table cell."""
    return text.replace("|", "/")


def table_row(group: list[Method]) -> str:
    """Return the table line of one function and its float and uncertain forms."""
    first = group[0]
    names = list(dict.fromkeys(m.name for m in group))
    inputs = "; ".join(f"`{p.name}`: {first.doc.params.get(p.name, '')}" for p in first.params)
    result = f"`{kt(first.ret)}`: {first.doc.returns}"
    base = {p.name for p in first.params}
    for other in group:
        if other.name.endswith("U") and not other.name.endswith("FU"):
            extra = ", ".join(f"`{p.name}`" for p in other.params if p.name not in base)
            result += f" `{other.name}` also takes {extra} and gives `{kt(other.ret)}`:"
            result += f" {other.doc.returns}"
            break
    label = ", ".join(f"`{n}`" for n in names if not n.endswith("F") or n[:-1] not in names)
    return f"| {label} | {cell(inputs)} | {cell(result)} |"


def table(methods: list[Method], stream: list[Method]) -> str:
    """Return the function table of the page."""
    names = {m.name for m in methods}
    groups: dict[str, list[Method]] = {}
    for method in methods:
        groups.setdefault(base_name(method.name, names), []).append(method)
    lines = ["| Function | Inputs, with units | Result, with unit |", "| --- | --- | --- |"]
    lines += [table_row(group) for group in groups.values()]
    ctor = next(m for m in stream if m.name == "WelchStream")
    inputs = "; ".join(f"`{p.name}`: {ctor.doc.params.get(p.name, '')}" for p in ctor.params)
    lines.append(
        "| `WelchStream`, `welch_new`, `welch_push`, `welch_finish` | "
        + cell(inputs + "; `push(block)`: the next samples, in any unit U")
        + " | `finish()` gives `DoubleArray`: the power of each bin,"
        " in the unit U squared per hertz (or U squared) |"
    )
    return "\n".join(lines)


def page_text(current: str, rows: str) -> str:
    """Return the page with the generated table between the two marker comments."""
    start = current.index(BEGIN) + len(BEGIN)
    return current[:start] + "\n\n" + rows + "\n\n" + current[current.index(END) :]


def outputs() -> dict[Path, str]:
    """Return the text of each generated file."""
    methods = parse_members((JAVA / "SpectralEst.java").read_text(encoding="utf-8"), static=True)
    stream = parse_members((JAVA / "WelchStream.java").read_text(encoding="utf-8"), static=False)
    types_src = (JAVA / "Types.java").read_text(encoding="utf-8")
    exception_src = (JAVA / "SpectralEstException.java").read_text(encoding="utf-8")
    page = PAGE.read_text(encoding="utf-8") if PAGE.is_file() else ""
    files = {
        OUT / "Functions.kt": functions_file(methods),
        OUT / "Types.kt": types_file(types_src, exception_src),
        OUT / "Stream.kt": stream_file(stream),
    }
    if BEGIN in page:
        files[PAGE] = page_text(page, table(methods, stream))
    return files


def main() -> int:
    """Write the files, or with --check compare them; return the exit code."""
    files = outputs()
    if "--check" in sys.argv:
        bad = [p for p, t in files.items() if not p.is_file() or p.read_text(encoding="utf-8") != t]
        for path in bad:
            print(f"gen_kotlin: {path.relative_to(ROOT)} differs; run python3 tools/gen_kotlin.py")
        return 1 if bad else 0
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())

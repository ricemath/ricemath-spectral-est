"""Check or write the bibliography of the public functions.

python3 -I tools/bibliography.py --check [--root DIR]   fail with the name and what to write
python3 -I tools/bibliography.py --write [--root DIR]   write the generated files and doc comments

Inputs: docs/bibliography/works.toml, functions.toml, first-gaps.txt, docs/missing-citations.txt,
docs/methods/<module>.md. Standard library only. The form is in docs/bibliography/README.md.
"""

import argparse
import re
import sys
import tomllib
from pathlib import Path

MODULES = (
    "complex", "cross", "drw", "frames", "lightcurve", "multitaper",
    "taper", "tone", "uncertainty", "uneven", "welch", "window",
)  # fmt: skip
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
READS = {"direct": 2, "via": 1, "none": 0}
PLAIN = {"direct": "read directly", "via": "read through another work", "none": "not read"}
FN = re.compile(r"^(\s*)pub (?:const )?fn (\w+)")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(?:[\w:]+(?:<[^>]*>)?\s+for\s+)?(\w+)")
BIB = {"paper": "article", "book": "book", "report": "techreport"}
MARK = ("<!-- bibliography:start -->", "<!-- bibliography:end -->")
GAP = "docs/missing-citations.txt"
NO_LOCATOR = {"", "missing"}
SYNC = "Run python3 -I tools/bibliography.py --write"


def read_toml(path: Path) -> dict:
    """Return the tables of a TOML file, or an empty dict when it is missing."""
    return tomllib.loads(path.read_text(encoding="utf-8")) if path.is_file() else {}


def public_functions(root: Path) -> dict[str, tuple[str, int]]:
    """Map each public function name to (module, line index) for the listed modules."""
    found: dict[str, tuple[str, int]] = {}
    for module in MODULES:
        path = root / "src" / f"{module}.rs"
        if not path.is_file():
            continue
        owner = None
        for i, line in enumerate(path.read_text(encoding="utf-8").splitlines()):
            if line.startswith("}"):
                owner = None
            if impl := IMPL.match(line):
                owner = impl.group(1)
            if m := FN.match(line):
                if not m.group(1):
                    found[m.group(2)] = (module, i)
                elif owner:
                    found[f"{owner}::{m.group(2)}"] = (module, i)
    return found


def load(root: Path) -> tuple[dict, dict, dict[str, str], list[str]]:
    """Return works, functions, gaps {name: reason} and the first-gaps names."""
    base = root / "docs" / "bibliography"
    gaps = {}
    gap_file = root / GAP
    for line in gap_file.read_text(encoding="utf-8").splitlines() if gap_file.is_file() else []:
        if line.strip():
            name, _, reason = line.partition("\t")
            gaps[name] = reason
    first_file = base / "first-gaps.txt"
    first = first_file.read_text(encoding="utf-8").split() if first_file.is_file() else []
    return read_toml(base / "works.toml"), read_toml(base / "functions.toml"), gaps, first


def slug(heading: str) -> str:
    """Return the anchor of a heading as the site makes it."""
    return re.sub(r"[^a-z0-9_ -]", "", heading.lower()).replace(" ", "-")


def has_heading(root: Path, method: str) -> bool:
    """Return True when the file and the heading of `docs/methods/x.md#anchor` exist."""
    file, _, anchor = method.partition("#")
    path = root / file
    if not path.is_file() or not anchor:
        return False
    return any(
        slug(line.lstrip("#").strip()) == anchor
        for line in path.read_text(encoding="utf-8").splitlines()
        if line.startswith("#")
    )


def covers(funcs: dict, name: str) -> dict | None:
    """Return the entry of a name, or the `Type::*` entry that covers it."""
    if name in funcs:
        return funcs[name]
    return funcs.get(name.partition("::")[0] + "::*") if "::" in name else None


def good_ref(ref: dict) -> bool:
    """Return True for a ref that can make a function complete."""
    return (
        ref.get("role") in {"formula", "algorithm", "constants", "range"}
        and ref.get("read") in {"direct", "via"}
        and ref.get("locator", "missing") not in NO_LOCATOR
    )


def is_complete(root: Path, funcs: dict, name: str, seen: frozenset = frozenset()) -> bool:
    """Apply the completeness rule of docs/bibliography/README.md."""
    entry = covers(funcs, name)
    if entry is None or name in seen:
        return False
    kind = entry.get("kind")
    if kind == "same-as":
        return is_complete(root, funcs, entry.get("of", ""), seen | {name})
    if not has_heading(root, entry.get("method", "")):
        return False
    if kind in {"definition", "derived"}:
        return True
    return any(good_ref(r) for r in entry.get("refs", []))


def ref_faults(works: dict, name: str, ref: dict) -> list[str]:
    """Return the faults of one ref."""
    out = []
    if ref.get("work") not in works:
        out.append(f"{name}: ref names the work {ref.get('work')!r}. Add it to works.toml")
    if ref.get("read") not in READS:
        out.append(f"{name}: read must be direct, via or none")
    if ref.get("role") not in ROLES:
        out.append(f"{name}: role must be one of {sorted(ROLES)}")
    if ref.get("read") == "via" and ref.get("via") not in works:
        out.append(f"{name}: read via needs `via` = the key of the work that was read")
    if ref.get("read") in {"direct", "via"} and ref.get("locator", "missing") in NO_LOCATOR:
        out.append(f"{name}: a {ref.get('read')} ref needs a locator (page, section or equation)")
    return out


def entry_faults(root: Path, works: dict, names: dict, name: str, entry: dict) -> list[str]:
    """Return the faults of one entry of functions.toml."""
    out = []
    base = name.partition("::")[0]
    wildcard = name.endswith("::*") and any(n.startswith(base + "::") for n in names)
    if name not in names and not wildcard:
        out.append(f"{name}: the function is not in src/. Remove the entry")
    if entry.get("kind") not in KINDS:
        return [*out, f"{name}: kind must be one of {sorted(KINDS)}"]
    if entry["kind"] == "same-as":
        if entry.get("of") not in names or entry.get("refs"):
            out.append(f"{name}: same-as needs `of` = a public function, and no refs")
        return out
    if not has_heading(root, entry.get("method", "")):
        out.append(f"{name}: write the section and set method = docs/methods/<module>.md#<heading>")
    for ref in entry.get("refs", []):
        out += ref_faults(works, name, ref)
    return out


def gap_faults(root: Path, funcs: dict, names: dict, gaps: dict, first: list[str]) -> list[str]:
    """Return the faults of the gap list."""
    out = []
    for name in sorted(gaps):
        if name not in names:
            out.append(f"{name}: a gap line names no function of src/. Remove it from {GAP}")
        if name not in first:
            out.append(f"{name}: not in docs/bibliography/first-gaps.txt, which only gets shorter")
        if is_complete(root, funcs, name):
            out.append(f"{name}: the function is complete. Remove its line from {GAP}")
    out.extend(
        f"{n}: not complete. Add it to {GAP} with a reason, or add a ref with a locator and read"
        for n in sorted(names)
        if n not in gaps and covers(funcs, n) and not is_complete(root, funcs, n)
    )
    return out


def problems(root: Path) -> list[str]:
    """Return all faults of the register, each with the name and what to write."""
    works, funcs, gaps, first = load(root)
    names = public_functions(root)
    out = [
        f'{n}: no entry. Add ["{n}"] to docs/bibliography/functions.toml or a line to {GAP}'
        for n in sorted(names)
        if covers(funcs, n) is None and n not in gaps
    ]
    for name in sorted(funcs):
        out += entry_faults(root, works, names, name, funcs[name])
    out += gap_faults(root, funcs, names, gaps, first)
    return [*out, *spec_faults(root, works, funcs), *written_faults(root)]


def register_reads(funcs: dict) -> dict[str, int]:
    """Return the highest read rank of each work in the register."""
    best: dict[str, int] = {}
    for entry in funcs.values():
        for ref in entry.get("refs", []):
            rank = READS.get(ref.get("read"), 0)
            best[ref.get("work")] = max(best.get(ref.get("work"), 0), rank)
    return best


def spec_faults(root: Path, works: dict, funcs: dict) -> list[str]:
    """Check that a spec citation with `work:` names a work and reads no more than the register."""
    out, best = [], register_reads(funcs)
    for path in sorted((root / "spec").glob("*.yaml")) if (root / "spec").is_dir() else []:
        work, inside = None, False
        for line in (*path.read_text(encoding="utf-8").splitlines(), "end:"):
            if re.match(r"^[a-z_]+:", line):
                inside = line.startswith("citations:")
            if not inside:
                continue
            if m := re.match(r"\s*work:\s*(\S+)", line):
                work = m.group(1)
            elif work and (r := re.match(r"\s*read:\s*(\w+)", line)):
                if work not in works:
                    out.append(f"{path.name}: citation names the work {work}. Add it to works.toml")
                elif READS.get(r.group(1), 0) > best.get(work, 0):
                    out.append(f"{path.name}: read {r.group(1)} of {work} exceeds the register")
                work = None
    return out


def cite(works: dict, key: str) -> str:
    """Return a short citation: surnames and year."""
    work = works.get(key, {})
    names = [a.split(",")[0] for a in work.get("authors", [])]
    if len(names) > 2:
        names = [f"{names[0]} et al."]
    return f"{' and '.join(names) or key} {work.get('year', '')}".strip()


def ref_text(works: dict, ref: dict) -> str:
    """Return one ref in plain words."""
    via = f", through {cite(works, ref['via'])}" if ref.get("read") == "via" else ""
    where = "" if ref.get("locator", "missing") in NO_LOCATOR else f", {ref['locator']}"
    return f"{cite(works, ref['work'])}{where} ({ref['role']}; {PLAIN.get(ref['read'], '?')}{via})"


def doc_lines(works: dict, funcs: dict, gaps: dict, name: str) -> list[str]:
    """Return the lines of the `# References` part of a rustdoc (without `///`)."""
    entry = covers(funcs, name) or {}
    lines = ["# References"]
    if entry.get("kind") == "same-as":
        lines.append(f"Same method as `{entry['of']}`; see its references.")
    lines.extend(f"- {ref_text(works, ref)}" for ref in entry.get("refs", []))
    if entry.get("kind") in {"definition", "derived"} and not entry.get("refs"):
        lines.append(f"- The {entry['kind']} is written in the method section.")
    if entry.get("method"):
        lines.append(f"- Method: `{entry['method']}`")
    if name in gaps:
        lines.append(f"- Gap: {gaps[name]}")
    return lines


def rewrite_source(text: str, line_of: dict[int, list[str]]) -> str:
    """Put the `# References` block above the item at each line index."""
    lines = text.split("\n")
    for index in sorted(line_of, reverse=True):
        indent = lines[index][: len(lines[index]) - len(lines[index].lstrip())]
        top = index
        while top > 0 and lines[top - 1].strip() and not lines[top - 1].strip().startswith("//"):
            top -= 1
        end = top
        while end > 0 and lines[end - 1].strip().startswith("///"):
            end -= 1
        block = lines[end:top]
        for k, line in enumerate(block):
            if line.strip() == "/// # References":
                block = block[: k - 1] if k and block[k - 1].strip() == "///" else block[:k]
                break
        new = [f"{indent}///", *[f"{indent}/// {t}".rstrip() for t in line_of[index]]]
        lines[end:top] = [*block, *new]
    return "\n".join(lines)


def bibtex(works: dict) -> str:
    """Return the BibTeX file."""
    out = []
    for key in sorted(works):
        w = works[key]
        fields = {
            "author": " and ".join(w.get("authors", [])),
            "title": w.get("title"),
            "year": w.get("year"),
            "journal" if w.get("kind") == "paper" else "booktitle": w.get("container"),
            "volume": w.get("volume"),
            "number": w.get("issue"),
            "pages": w.get("pages"),
            "publisher": w.get("publisher"),
            "edition": w.get("edition"),
            "doi": w.get("doi"),
            "url": w.get("url"),
        }
        body = "".join(f"  {k} = {{{v}}},\n" for k, v in fields.items() if v not in {None, ""})
        out.append(f"@{BIB.get(w.get('kind'), 'misc')}{{{key},\n{body}}}\n")
    return "\n".join(out)


def work_line(w: dict) -> str:
    """Return one work in plain words."""
    authors = ", ".join(w.get("authors", []))
    parts = [f"{authors} ({w.get('year')}).", f"*{w.get('title')}*."]
    parts.extend(f"{w[k]}." for k in ("container", "publisher") if w.get(k))
    parts.extend(f"{k} {w[k]}." for k in ("volume", "issue", "pages", "edition") if w.get(k))
    parts.extend(f"{k.upper()}: {w[k]}" for k in ("doi", "url") if w.get(k))
    parts.append(f"Publication data checked: {w.get('checked', 'no')}.")
    return " ".join(parts)


def page(works: dict, funcs: dict, gaps: dict) -> str:
    """Return docs/pages/bibliography.md."""
    out = [
        "# Bibliography",
        "",
        ("Each work of the register, the functions that use it, and whether its text was read. "
         "This page is written by `tools/bibliography.py --write`; do not edit it by hand."),
        "",
    ]
    for key in sorted(works):
        out += [f"## {key}", "", work_line(works[key]), ""]
        users = [
            (n, r) for n, e in sorted(funcs.items()) for r in e.get("refs", []) if r["work"] == key
        ]
        out.extend(f"- `{n}`: {ref_text(works, r)}" for n, r in users)
        out.append("" if users else "No function uses this work yet.")
        if users:
            out.append("")
    out += ["## Functions with a gap", ""]
    out.extend(f"- `{n}`: {gaps[n]}" for n in sorted(gaps))
    return "\n".join(out).rstrip("\n") + "\n"


def sources_text(works: dict, entries: list[tuple[str, dict]]) -> str:
    """Return the text of the `**Sources:**` line for the entries of one section."""
    texts = []
    for n, e in entries:
        refs = "; ".join(ref_text(works, r) for r in e.get("refs", []))
        text = refs or (f"same as `{e['of']}`" if e.get("of") else "written in the method section")
        texts.append((f"`{n}`: " if len(entries) > 1 else "") + text)
    return "**Sources:** " + " | ".join(texts) + f". Method: {entries[0][1].get('method', '')}."


def sources_lines(text: str, works: dict, funcs: dict, names: dict) -> str:
    """Put one `**Sources:**` line at the end of each `###` section that names a function."""
    cut = text.rfind("\n---\n**[justanyone.com]")
    tail = text[cut:] if cut >= 0 else ""
    text = text[:cut] if cut >= 0 else text
    parts = re.split(r"(?m)^(?=### )", text)
    for i, block in enumerate(parts):
        head = block.split("\n", 1)[0]
        if not head.startswith("### "):
            continue
        base = head[4:].strip().split(" ")[0]
        picks = [n for n in names if n == base or n.startswith(base + "::")]
        entries = [(n, e) for n in picks if (e := covers(funcs, n))]
        body = re.sub(r"(?m)^\*\*Sources:\*\*.*\n?", "", block).rstrip("\n")
        if entries:
            body += "\n\n" + sources_text(works, entries)
        parts[i] = body + "\n\n"
    return "".join(parts).rstrip("\n") + "\n" + tail


def readme_block(text: str, funcs: dict, gaps: dict, names: dict, root: Path) -> str:
    """Return the README text with the line of true counts."""
    done = sum(1 for n in names if is_complete(root, funcs, n))
    line = (
        f"{MARK[0]}\nSources: {done} of {len(names)} public functions have a complete source and "
        f"method; {len(gaps)} are in the gap list. "
        f"See [docs/pages/bibliography.md](docs/pages/bibliography.md).\n{MARK[1]}"
    )
    if MARK[0] in text:
        pattern = re.escape(MARK[0]) + r".*?" + re.escape(MARK[1])
        return re.sub(pattern, lambda _: line, text, flags=re.DOTALL)
    if "## Status" in text:
        return text.replace("## Status", f"## Sources\n\n{line}\n\n## Status", 1)
    return text + f"\n{line}\n"


def generated(root: Path) -> dict[Path, str]:
    """Return every generated file and its text."""
    works, funcs, gaps, _ = load(root)
    names = public_functions(root)
    files: dict[Path, str] = {}
    by_module: dict[str, dict[int, list[str]]] = {}
    for name, (module, index) in names.items():
        if covers(funcs, name) is not None or name in gaps:
            by_module.setdefault(module, {})[index] = doc_lines(works, funcs, gaps, name)
    for module, marks in by_module.items():
        path = root / "src" / f"{module}.rs"
        files[path] = rewrite_source(path.read_text(encoding="utf-8"), marks)
    files[root / "docs/bibliography/works.bib"] = bibtex(works)
    files[root / "docs/pages/bibliography.md"] = page(works, funcs, gaps)
    pages = root / "docs/pages/functions.md"
    if pages.is_file():
        files[pages] = sources_lines(pages.read_text(encoding="utf-8"), works, funcs, names)
    readme = root / "README.md"
    if readme.is_file():
        files[readme] = readme_block(readme.read_text(encoding="utf-8"), funcs, gaps, names, root)
    return files


def written_faults(root: Path) -> list[str]:
    """Return a fault for each generated file that differs from what --write gives."""
    try:
        files = generated(root)
    except (OSError, KeyError, TypeError) as err:
        return [f"cannot make the generated files: {err!r}"]
    return [
        f"{path.relative_to(root)}: differs from the generated text. {SYNC}"
        for path, text in files.items()
        if not path.is_file() or path.read_text(encoding="utf-8") != text
    ]


def main(argv: list[str]) -> int:
    """Run --check or --write."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    group = ap.add_mutually_exclusive_group(required=True)
    group.add_argument("--check", action="store_true")
    group.add_argument("--write", action="store_true")
    args = ap.parse_args(argv)
    root = Path(args.root)
    if args.write:
        for path, text in generated(root).items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        print("bibliography: written")
        return 0
    faults = problems(root)
    for fault in faults:
        print(f"bibliography: {fault}")
    print("bibliography: ok" if not faults else f"bibliography: {len(faults)} faults")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

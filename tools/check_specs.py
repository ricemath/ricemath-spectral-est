"""Check the spec files: python3 -I tools/check_specs.py.

Each public function of the modules below needs a place in a file of `spec/`. The check fails
when a callable `pub fn` is in no spec, when a spec names a function that does not exist, when a
key is missing, when a signature is not in the source, or when a `test` file does not exist.
Standard library only.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MODULES = (
    "batch",
    "complex",
    "cross",
    "drw",
    "lightcurve",
    "frames",
    "multitaper",
    "taper",
    "tone",
    "uncertainty",
    "uneven",
    "welch",
    "window",
)
KEYS = (
    "name",
    "module",
    "status",
    "functions",
    "signatures",
    "summary",
    "fixture",
    "formula",
    "range_note",
    "citations",
    "validation",
    "types",
)
ROUTES = {"O", "S", "X", "P"}
TEXT_KEYS = ("signatures", "formula", "range_note", "summary", "types")
TOP = re.compile(r"^([a-z_]+):[ ]?(.*)$")
FN = re.compile(r"^(\s*)pub (?:const )?fn (\w+)")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(?:[\w:]+(?:<[^>]*>)?\s+for\s+)?(\w+)")


def pair_of(text: str) -> tuple[str, str] | None:
    """Split `key: value` into its two parts, or return None."""
    match = re.match(r"^\s*([a-z_]+):[ ]?(.*)$", text)
    return (match.group(1), match.group(2).strip("\"'")) if match else None


def add_line(value: list, mode: str, line: str) -> None:
    """Add one indented line to a block or a list."""
    if mode == "block":
        value.append(line[2:] if line.startswith("  ") else line.strip())
    elif line.startswith("  - "):
        item = line[4:].strip()
        pair = pair_of(item)
        value.append({pair[0]: pair[1]} if pair else item)
    elif line.strip() and value and isinstance(value[-1], dict):
        pair = pair_of(line)
        if pair:
            value[-1][pair[0]] = pair[1]


def parse(text: str) -> dict[str, object]:
    """Read the small YAML subset of a spec: scalars, `|` blocks, lists of scalars or maps."""
    found: dict[str, object] = {}
    key = ""
    mode = ""
    for line in text.splitlines():
        top = TOP.match(line)
        if top and not line.startswith(" "):
            key, rest = top.group(1), top.group(2).strip()
            mode = {"|": "block", "": "list"}.get(rest, "")
            found[key] = [] if mode else rest.strip("\"'")
            continue
        value = found.get(key)
        if isinstance(value, list) and not line.startswith("#"):
            add_line(value, mode, line)
    for key in TEXT_KEYS:
        value = found.get(key)
        if isinstance(value, list):
            found[key] = "\n".join(str(v) for v in value).strip()
    return found


def public_functions(lib: str) -> dict[str, str]:
    """Map the callable public functions of the modules to their source file."""
    found: dict[str, str] = {}
    for module in MODULES:
        path = ROOT / "src" / f"{module}.rs"
        owner = ""
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.startswith("mod tests"):
                break
            impl = IMPL.match(line)
            if impl:
                owner = impl.group(1)
            elif line.startswith("}"):
                owner = ""
            fn = FN.match(line)
            if not fn:
                continue
            method = bool(fn.group(1))
            name = f"{owner}::{fn.group(2)}" if method and owner else fn.group(2)
            base = owner if method else fn.group(2)
            callable_name = re.search(rf"\b{re.escape(base)}\b", lib) or f"pub mod {module};" in lib
            if callable_name:
                found[name] = f"src/{module}.rs"
    return found


def normal(text: str) -> str:
    """Collapse white space and the comma before a closing bracket."""
    return re.sub(r",\s*\)", ")", re.sub(r"\s+", " ", text)).strip()


def check_spec(path: Path, spec: dict[str, object], sources: dict[str, str]) -> list[str]:
    """Return the faults of one spec."""
    where = path.relative_to(ROOT).as_posix()
    faults = [f"{where}: missing key {k}" for k in KEYS if k not in spec]
    if faults:
        return faults
    if spec["status"] != "implemented":
        faults.append(f"{where}: status is not implemented")
    module = str(spec["module"])
    source = sources.get(module, "")
    if not source:
        faults.append(f"{where}: unknown module {module}")
    functions = [str(f) for f in spec["functions"]] if isinstance(spec["functions"], list) else []
    if not functions:
        faults.append(f"{where}: no function listed")
    for function in functions:
        short = function.rsplit("::", 1)[-1]
        if not re.search(rf"pub (?:const )?fn {re.escape(short)}\b", source):
            faults.append(f"{where}: function {function} does not exist in module {module}")
        if not re.search(rf"fn {re.escape(short)}\b", str(spec["signatures"])):
            faults.append(f"{where}: no signature for {function}")
    chunks = [c.strip() for c in re.split(r"\n\s*\n", str(spec["signatures"])) if c.strip()]
    faults.extend(
        f"{where}: a signature is not in src/{module}.rs: {c[:40]}"
        for c in chunks
        if normal(c) not in normal(source)
    )
    faults += check_fixture(where, str(spec["fixture"]))
    faults += check_lists(where, spec)
    return faults


def check_fixture(where: str, fixture: str) -> list[str]:
    """Check a fixture: `none`, or a file and `function=a,b` of its column `function`."""
    if fixture == "none":
        return []
    match = re.match(r"^(\S+) function=(\S+)$", fixture)
    if not match or not (ROOT / match.group(1)).is_file():
        return [f"{where}: bad fixture {fixture}"]
    rows = (ROOT / match.group(1)).read_text(encoding="utf-8").splitlines()
    names = {line.split("\t", 1)[0] for line in rows[2:]}
    return [
        f"{where}: fixture function {n} is not in {match.group(1)}"
        for n in match.group(2).split(",")
        if n not in names
    ]


def check_lists(where: str, spec: dict[str, object]) -> list[str]:
    """Check the citations and the validation lists."""
    faults = []
    citations = spec["citations"] if isinstance(spec["citations"], list) else []
    for item in citations:
        if not isinstance(item, dict) or not {"source", "locator", "read"} <= item.keys():
            faults.append(f"{where}: a citation needs source, locator and read")
        elif item["read"] not in {"direct", "none"}:
            faults.append(f"{where}: citation read must be direct or none")
    checks = spec["validation"] if isinstance(spec["validation"], list) else []
    if not checks:
        faults.append(f"{where}: no validation")
    for item in checks:
        if not isinstance(item, dict) or not {"route", "what", "test"} <= item.keys():
            faults.append(f"{where}: a validation needs route, what and test")
            continue
        if item["route"] not in ROUTES:
            faults.append(f"{where}: unknown route {item['route']}")
        file, _, test = item["test"].partition("::")
        path = ROOT / file
        if not path.is_file():
            faults.append(f"{where}: test file {file} does not exist")
        elif test and not re.search(rf"fn {re.escape(test)}\b", path.read_text(encoding="utf-8")):
            faults.append(f"{where}: test {test} is not in {file}")
    return faults


def main() -> int:
    """Check every spec and every public function; return the exit code."""
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    sources = {m: (ROOT / "src" / f"{m}.rs").read_text(encoding="utf-8") for m in MODULES}
    listed: set[str] = set()
    faults: list[str] = []
    specs = sorted((ROOT / "spec").glob("*.yaml"))
    if not specs:
        faults.append("spec/: no spec file")
    for path in specs:
        spec = parse(path.read_text(encoding="utf-8"))
        faults += check_spec(path, spec, sources)
        names = spec.get("functions")
        if isinstance(names, list):
            listed |= {f"{spec.get('module')}:{f}" for f in names}
    for name, file in sorted(public_functions(lib).items()):
        if f"{Path(file).stem}:{name}" not in listed:
            faults.append(f"{file}: public function {name} is in no spec")
    for fault in faults:
        sys.stderr.write(fault + "\n")
    if faults:
        return 1
    sys.stdout.write(f"check_specs: ok, {len(specs)} spec files\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())

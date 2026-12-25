"""Check that each language folder has each function of the C header.

The names come from the headers in capi/include/. Each language folder is read as source
(no README, except cobol/ where the page documents the direct call). Exceptions are in
docs/language-coverage.md: language, function, other name or reason.
Standard library only. Run: python3 -I tools/check_language_functions.py [--self-test]
"""

import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LANGS = ["go", "python", "wasm", "r", "perl", "java", "csharp", "ada", "fortran", "matlab", "excel", "cobol"]
PREFIX = "rm_spectralest_"
# One table of rules. Names are compared without case and without `_`.
ENDINGS = ("f32", "propagate", "with", "batch", "detail")  # endings that are removed from a source name
UNCERTAIN = ("withuncertainty", "uncertainty", "u")  # forms of the uncertainty ending `_u`
NOT_CALLED = {"fast_scratch_len", "cross_spectrum_scratch_len"}  # work length: a user does not call it
NOT_CALLED_F32 = {n + "_f32" for n in NOT_CALLED}
SOURCE_SUFFIXES = {
    ".go", ".py", ".rs", ".js", ".mjs", ".ts", ".d.ts", ".r", ".R", ".c", ".h", ".pm", ".pl", ".t", ".xs",
    ".java", ".cs", ".ads", ".adb", ".f90", ".F90", ".f", ".inc", ".m", ".cob", ".cbl", ".cpy", ".json",
}
SKIP_PARTS = {"tests", "test", "t", "examples", "target", "node_modules", "man", "docs", "tools", "tests-package"}
TABLE = "docs/language-coverage.md"
NO_REASON = ("not written yet", "todo", "tbd", "missing", "")


def norm(name: str) -> str:
    """Return a name without `_` and without case."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def header_names(root: Path) -> list[str]:
    """Return the function names of the headers in capi/include/, without the prefix."""
    names: list[str] = []
    for h in sorted((root / "capi/include").glob("*.h")):
        names += re.findall(rf"\b{PREFIX}([a-z0-9_]+)\s*\(", h.read_text(encoding="utf-8"))
    names = list(dict.fromkeys(names))
    if not names:
        raise SystemExit("error: no function name found in capi/include/*.h")
    return names


def is_test_file(name: str) -> bool:
    """Say whether a file name is a test file: a test names a function without defining it."""
    return name.endswith(("_test.go", "_test.py", "Test.java", "Tests.cs")) or name.startswith("test_")


def source_text(root: Path, lang: str) -> str:
    """Return the text of the source files of a language folder."""
    base = root / lang
    parts = []
    for p in sorted(base.rglob("*")):
        rel = p.relative_to(base).parts
        if not p.is_file() or set(rel[:-1]) & SKIP_PARTS or p.suffix not in SOURCE_SUFFIXES or is_test_file(p.name):
            continue
        parts.append(p.read_text(encoding="utf-8", errors="replace"))
    if lang == "cobol":
        parts.append((base / "README.md").read_text(encoding="utf-8", errors="replace"))
    return "\n".join(parts)


def token_forms(text: str) -> set[str]:
    """Return each normalized identifier of a text, with and without the removable endings."""
    forms: set[str] = set()
    for tok in set(re.findall(r"[A-Za-z][A-Za-z0-9_]*", text)):
        words = re.findall(r"[A-Z]+(?![a-z])|[A-Z]?[a-z0-9]+", tok.replace("_", " ")) or [tok]
        n = norm(tok)
        if n.startswith("rmspectralest") and len(n) > 13:
            n = n[13:]  # the prefix of the header is removed
        forms.add(n)
        for e in ENDINGS:
            if n.endswith(e) and len(n) > len(e):
                forms.add(n[: -len(e)])
        del words
    return forms


def present(name: str, forms: set[str]) -> bool:
    """Say whether the source forms name the function `name` (header name, no prefix)."""
    f32 = name.endswith("_f32")
    base = name[:-4] if f32 else name
    unc = base.endswith("_u")
    stem = norm(base[:-2] if unc else base)
    cands = {stem + u for u in UNCERTAIN} if unc else {stem}
    if base.endswith("_new"):
        cands.add("new" + norm(base[:-4]))  # a constructor: `NewWelch` for `welch_new`
    if f32:
        return any(c + "f32" in forms or ("f32" + c) in forms for c in cands) or any(
            c + "f32" in forms for c in cands
        )
    return bool(cands & forms)


def read_exceptions(root: Path) -> list[tuple[int, str, str, str]]:
    """Return (line, language, function, reason) rows of the table in docs/language-coverage.md."""
    path = root / TABLE
    if not path.is_file():
        return []
    rows = []
    for i, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        cells = [c.strip().strip("`") for c in line.strip().strip("|").split("|")]
        if line.startswith("|") and len(cells) >= 3 and cells[0] in LANGS:
            rows.append((i, cells[0], cells[1], "|".join(cells[2:]).strip()))
    return rows


def check(root: Path, report: bool = True) -> list[str]:
    """Return the list of errors; print one line for each language when `report`."""
    names = header_names(root)
    rows = read_exceptions(root)
    errors: list[str] = []
    for i, lang, fn, reason in rows:
        if reason.lower().strip(". ") in NO_REASON or "not written yet" in reason.lower():
            errors.append(f"{TABLE}:{i}: {lang} {fn}: the reason is not a reason")
    for lang in LANGS:
        forms = token_forms(source_text(root, lang))
        called = [n for n in names if n not in NOT_CALLED and n not in NOT_CALLED_F32]
        excused: dict[str, tuple[int, str]] = {}
        for i, rl, fn, _ in rows:
            if rl != lang:
                continue
            if fn == "*_f32":
                for n in called:
                    if n.endswith("_f32"):
                        excused[n] = (i, fn)
            else:
                excused[fn] = (i, fn)
        have = 0
        used: set[str] = set()
        for n in called:
            if present(n, forms):
                have += 1
                if n in excused and excused[n][1] != "*_f32":
                    errors.append(f"{TABLE}:{excused[n][0]}: {lang} {n}: the exception is not needed")
            elif n in excused:
                used.add(excused[n][1])
            else:
                errors.append(f"{lang}: function {n} is absent")
        for i, rl, fn, _ in rows:
            if rl == lang and fn == "*_f32":
                if all(present(n, forms) for n in called if n.endswith("_f32")):
                    errors.append(f"{TABLE}:{i}: {lang} {fn}: the exception is not needed")
            elif rl == lang and fn not in called:
                errors.append(f"{TABLE}:{i}: {lang} {fn}: not a function of the header")
        if report:
            print(f"{lang}: {have} of {len(called)} functions present, {len(called) - have} in {TABLE}")
    return sorted(set(errors))


def self_test() -> int:
    """Copy one folder, remove one function, and require that the check names it."""
    with tempfile.TemporaryDirectory() as tmp:
        t = Path(tmp) / "tree"
        t.mkdir()
        shutil.copytree(ROOT / "capi/include", t / "capi/include")
        (t / "docs").mkdir()
        if (ROOT / TABLE).is_file():
            shutil.copy(ROOT / TABLE, t / TABLE)
        for lang in LANGS:
            shutil.copytree(ROOT / lang, t / lang, ignore=shutil.ignore_patterns("target", "node_modules"))
        if check(t, report=False):
            print("self-test: the copy of the tree must be clean")
            return 1
        victim, lang = "naff", "go"
        for p in (t / lang).rglob("*"):
            if p.is_file() and p.suffix == ".go" and not p.name.endswith("_test.go"):
                s = p.read_text(encoding="utf-8")
                p.write_text(re.sub(r"(?i)naff", "zzz", s), encoding="utf-8")
        errs = check(t, report=False)
        if not any(e.startswith(f"{lang}: function {victim} ") for e in errs):
            print(f"self-test: the check did not name {lang} {victim}")
            return 1
        # a reason "not written yet" fails
        (t / TABLE).write_text(f"| language | function | reason |\n|---|---|---|\n| {lang} | {victim} | not written yet |\n")
        if not any("not a reason" in e for e in check(t, report=False)):
            print("self-test: the reason 'not written yet' was not refused")
            return 1
        # an unnecessary exception fails
        (t / TABLE).write_text(f"| language | function | reason |\n|---|---|---|\n| python | welch | other name |\n")
        if not any("not needed" in e for e in check(t, report=False)):
            print("self-test: an exception that is not needed was not refused")
            return 1
    print("self-test: ok")
    return 0


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()
    errors = check(ROOT)
    for e in errors:
        print(f"error: {e}")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())

"""Stop the gate on a rounded decimal literal in the files of tools/exact_scope.txt.

Run with: python3 -I tools/check_exact_numbers.py [--self-test]
"""

import re
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MARK = re.compile(
    r"//\s*(cited-begin|exact-ok-begin|cited-end|exact-ok-end|cited|exact-ok)\b(:?)\s*(.*)$",
)
NUM = re.compile(
    r"0[xob][0-9a-fA-F_]+|[0-9][0-9_]*(?:\.[0-9_]*)?(?:[eE][+-]?[0-9_]+)?"
    r"(?:f32|f64|[iu](?:8|16|32|64|128|size))?",
)
INT_SUFFIX = re.compile(r"[iu](8|16|32|64|128|size)$")
FLOAT_SUFFIX = re.compile(r"(f32|f64)$")
BLANK = re.compile(r"[^\n]")


def _skip_block_comment(text: str, i: int) -> int:
    """Return the index after the (nested) block comment that starts at i."""
    depth, j = 1, i + 2
    while j < len(text) and depth:
        if text.startswith("/*", j):
            depth, j = depth + 1, j + 2
        elif text.startswith("*/", j):
            depth, j = depth - 1, j + 2
        else:
            j += 1
    return j


def _skip_string(text: str, i: int) -> int:
    """Return the index after the string literal (plain or raw) that starts at i."""
    raw = re.match(r"r(#*)\"", text[i:])
    if raw:
        end = '"' + raw.group(1)
        j = text.find(end, i + len(raw.group(0)))
        return len(text) if j < 0 else j + len(end)
    j = i + 1
    while j < len(text) and text[j] != '"':
        j += 2 if text[j] == "\\" else 1
    return j + 1


def _starts_raw_string(text: str, i: int) -> bool:
    """Tell whether a raw string literal starts at i."""
    before = text[i - 1] if i else " "
    return bool(re.match(r"r#*\"", text[i:])) and not (before.isalnum() or before == "_")


def mask(text: str) -> str:
    """Blank comments, strings and character literals; keep the line breaks."""
    out = []
    i = 0
    while i < len(text):
        c = text[i]
        j = i + 1
        if text.startswith("//", i):
            j = text.find("\n", i)
            j = len(text) if j < 0 else j
        elif text.startswith("/*", i):
            j = _skip_block_comment(text, i)
        elif c == '"' or _starts_raw_string(text, i):
            j = _skip_string(text, i)
        elif c == "'":
            m = re.match(r"'(?:\\[^']*|[^\\'])'", text[i:])
            j = i + len(m.group(0)) if m else i
        if j == i + 1 and c not in ('"', "'", "/") and not _starts_raw_string(text, i):
            out.append(c)
        elif j > i + 1 or c in ('"', "'", "/"):
            if j == i:
                out.append(c)
                j = i + 1
            else:
                out.append(BLANK.sub(" ", text[i:j]))
        else:
            out.append(c)
        i = j
    return "".join(out)


def is_decimal(tok: str) -> bool:
    """Tell whether a number token is a decimal literal."""
    if tok[:2] in ("0x", "0o", "0b") or INT_SUFFIX.search(tok):
        return False
    body = FLOAT_SUFFIX.sub("", tok)
    return "." in body or "e" in body.lower() or bool(FLOAT_SUFFIX.search(tok))


def value(tok: str) -> Fraction:
    """Return the exact value of a decimal literal."""
    body = FLOAT_SUFFIX.sub("", tok).replace("_", "")
    m = re.fullmatch(r"([0-9]*)(?:\.([0-9]*))?(?:[eE]([+-]?[0-9]+))?", body)
    if m is None:
        return Fraction(0)
    ip, fp, ex = m.group(1) or "0", m.group(2) or "", int(m.group(3) or 0)
    return Fraction(int(ip + fp), 10 ** len(fp)) * Fraction(10) ** ex


def exact_binary(tok: str) -> bool:
    """Tell whether the decimal text is exact in binary."""
    d = value(tok).denominator
    return d & (d - 1) == 0


def is_pow10(tok: str) -> bool:
    """Tell whether the token is a power of ten 1eN with N of 0 or more."""
    body = FLOAT_SUFFIX.sub("", tok).replace("_", "")
    return re.fullmatch(r"1[eE]\+?[0-9]+", body) is not None


def literals(code_line: str) -> list[str]:
    """Return the decimal literal tokens of one masked line."""
    found = []
    for m in NUM.finditer(code_line):
        s, e = m.span()
        tok = m.group(0)
        before = code_line[s - 1] if s else " "
        after = code_line[e : e + 1]
        if before.isalnum() or before == "_":
            continue
        if before == "." and s > 1 and code_line[s - 2] != ".":
            continue
        if re.fullmatch(r"[0-9_]+\.", tok) and (after == "." or re.match(r"[A-Za-z_]", after)):
            tok = tok[:-1]
        if is_decimal(tok):
            found.append(tok)
    return found


def check_text(text: str, name: str) -> list[str]:
    """Return the messages for the text; the list is empty when it passes."""
    cut = re.search(r"^\s*#\[cfg\(test\)\]\s*$", text, re.MULTILINE)
    if cut:
        text = text[: cut.start()]
    errors = []
    block = None
    for no, (raw, code) in enumerate(zip(text.split("\n"), mask(text).split("\n"), strict=True), 1):
        m = MARK.search(raw)
        kind = m.group(1) if m else None
        if m and kind and not kind.endswith("-end") and not (m.group(2) and m.group(3).strip()):
            errors.append(f"{name}:{no}: mark without text after the colon")
        elif kind in ("cited-begin", "exact-ok-begin"):
            block = kind
        elif kind in ("cited-end", "exact-ok-end"):
            block = None
        else:
            marked = block or kind
            errors += [
                f"{name}:{no}: decimal literal {tok} is not exact"
                for tok in literals(code)
                if not (marked or is_pow10(tok) or exact_binary(tok))
            ]
    if block:
        errors.append(f"{name}: block {block} is not closed")
    return errors


PASS_CASES = [
    "let a = 1.0 / 3.0;",
    "let a = 0.5;",
    "let a = 1.5f64;",
    "let a = 0.125;",
    "let a = 1e3;",
    "let a = 1e0;",
    "let a = 0.1; // cited: Kelly 2009",
    "let a = x * 0.7; // exact-ok: tolerance",
    "// cited-begin: Table 1\nlet a = 0.7;\n// cited-end",
    "// exact-ok-begin: 2^k/7 table\nlet a = 0.3;\n// exact-ok-end",
    "let a = 3;",
    "let a = 0x1F;",
    "let a = 0b10;",
    "let a = 0o17;",
    "let a = p.0;",
    "for i in 1..2 {}",
    "let a = 1.max(2);",
    'let a = "0.1";',
    "let a = '1';",
    "// 0.1 in a comment",
    "/* 0.1 */ let a = 2;",
    "let a = 1_000.0;",
    "let a = 3f64;",
    "let a = 5u64;",
    'let a = r#"0.1"#;',
    "fn f() {}\n#[cfg(test)]\nlet a = 0.1;",
]
FAIL_CASES = [
    "let a = 0.3333333333333333;",
    "let a = 0.1;",
    "let a = 2.5e-3;",
    "let a = 1e-7;",
    "let a = 1_000.1;",
    "let a = 0.1f32;",
    "let a = 0.1; // cited:",
    "let a = 0.1; // exact-ok:   ",
    "let a = 0.1;\n// cited-begin: x",
    "// cited-begin:\nlet a = 0.1;\n// cited-end",
    "let a = x.0 + 0.7;",
    "let a = 1.2e3f64 + 0.1;",
    "let a = 3f64 * 0.1;",
    "let a = 1.0e-3;",
    "let a = 1.0 / 3.0 + 0.2; // note",
]


def self_test() -> int:
    """Run the cases for each form that passes and each form that fails."""
    fails = [t for t in PASS_CASES if check_text(t, "t")]
    fails += [t for t in FAIL_CASES if not check_text(t, "t")]
    for t in fails:
        print("self-test failed:", repr(t))
    if not fails:
        print(f"self-test passed: {len(PASS_CASES)} pass cases, {len(FAIL_CASES)} fail cases")
    return 1 if fails else 0


def main() -> int:
    """Check each file of tools/exact_scope.txt."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    lines = (ROOT / "tools" / "exact_scope.txt").read_text().split("\n")
    paths = [p.strip() for p in lines if p.strip()]
    errors = []
    for p in paths:
        f = ROOT / p
        if not f.is_file():
            print(f"error: {p} of tools/exact_scope.txt does not exist")
            return 1
        errors += check_text(f.read_text(), p)
    for e in errors:
        print(e)
    if errors:
        return 1
    print(f"exact numbers: {len(paths)} files pass")
    return 0


if __name__ == "__main__":
    sys.exit(main())

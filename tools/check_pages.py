"""Check that each language page names every function of docs/pages/functions.md.

A function is named when the page has a `###` section for it, or its name is on the line
"Not in this language: `a`, `b`." Names are compared without `_` and without case.
Each "**In plain words:**" text of a section must equal the text in docs/pages/functions.md.
Standard library only. Run: python3 -I tools/check_pages.py [--self-test]
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGES = [
    "python/README.md",
    "wasm/js/README.md",
    "r/README.md",
    "java/README.md",
    "csharp/README.md",
    "fortran/README.md",
    "cobol/README.md",
    "docs/ada.md",
]
PLAIN = "**In plain words:**"
NOT_IN = "Not in this language:"


def norm(name: str) -> str:
    """Return a name without `_` and without case."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def reference(text: str) -> dict[str, tuple[str, str | None]]:
    """Return {normalized name: (name, plain words)} from the text of docs/pages/functions.md."""
    found = {}
    for block in re.split(r"(?m)^(?=### )", text)[1:]:
        head, _, body = block.partition("\n")
        names = (
            [n for n in re.findall(r"[a-z][a-z0-9_]*", head[4:]) if n != "and"]
            if " and " in head
            else [head[4:].strip()]
        )
        if not all(re.fullmatch(r"[a-z][a-z0-9_]*", n) for n in names):
            continue
        plain = re.search(r"\*\*In plain words:\*\* (.*)", body)
        for n in names:
            found[norm(n)] = (n, plain.group(1).strip() if plain else None)
    return found


def page_sections(page_text: str) -> dict[str, str | None]:
    """Return {normalized name: plain words} for each `###` section of a page."""
    sections: dict[str, str | None] = {}
    for block in re.split(r"(?m)^(?=### )", page_text)[1:]:
        head, _, body = block.partition("\n")
        plain = re.search(re.escape(PLAIN) + r" (.*)", body)
        for n in re.findall(r"[A-Za-z][A-Za-z0-9_]*", head[4:]):
            sections.setdefault(norm(n), plain.group(1).strip() if plain else None)
    return sections


def page_listed(page_text: str) -> set[str]:
    """Return the names on a "Not in this language" line or in a table row."""
    listed: set[str] = set()
    for line in page_text.splitlines():
        if line.startswith(NOT_IN):
            listed |= {norm(n) for n in re.findall(r"`([^`]+)`", line)}
    for row in re.findall(r"(?m)^\|([^|\n]*)\|", page_text):
        listed |= {norm(m) for m in re.findall(r"`([A-Za-z_][A-Za-z0-9_]*)", row)}
    return listed


def check_page(page_text: str, ref: dict[str, tuple[str, str | None]]) -> list[str]:
    """Return a list of problems for one page."""
    problems = []
    sections = page_sections(page_text)
    absent = page_listed(page_text)
    for key, (name, plain) in ref.items():
        if key.endswith("u") and name.endswith("_u") and norm(name[:-2]) in ref:
            continue  # the uncertainty form is the base function with its std_dev option
        if key not in sections:
            if key not in absent:
                problems.append(f"no section and not on the 'Not in this language' line: {name}")
        elif sections[key] is not None and plain is not None and sections[key] != plain:
            problems.append(f"words after 'In plain words' differ from functions.md: {name}")
    return problems


def self_test() -> None:
    """Check the checker on small pages."""
    ref = reference(
        "### foo_bar\n\n**In plain words:** Does it.\n\n### baz\n\n**In plain words:** Other.\n"
    )
    assert set(ref) == {"foobar", "baz"}
    assert (
        check_page(
            "### `FooBar`\n\n**In plain words:** Does it.\n\n"
            "### baz\n\n**In plain words:** Other.\n",
            ref,
        )
        == []
    )
    assert (
        check_page(
            "### foo_bar\n\n**In plain words:** Does it.\n\nNot in this language: `baz`.\n",
            ref,
        )
        == []
    )
    assert len(check_page("### foo_bar\n\n**In plain words:** Does it.\n", ref)) == 1
    assert (
        len(
            check_page(
                "### foo_bar\n\n**In plain words:** Changed.\n\n"
                "### baz\n\n**In plain words:** Other.\n",
                ref,
            )
        )
        == 1
    )
    both = reference("### bending_power_law and broken_power_law\n\n**In plain words:** Two.\n")
    assert set(both) == {"bendingpowerlaw", "brokenpowerlaw"}
    print("self-test ok")


def main() -> int:
    """Check every page; return 1 when a page has a problem."""
    if "--self-test" in sys.argv:
        self_test()
        return 0
    ref = reference((ROOT / "docs/pages/functions.md").read_text())
    bad = 0
    for page in PAGES:
        for problem in check_page((ROOT / page).read_text(), ref):
            print(f"{page}: {problem}")
            bad += 1
    print("pages ok" if not bad else f"{bad} problem(s)")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())

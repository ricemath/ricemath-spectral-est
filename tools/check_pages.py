"""Check that each language page names every function of docs/pages/functions.md.

It also checks the form of each user page (a page with the user-page mark): the mark,
the language line, the footer and the release notes.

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
PREPARING = "<!-- package: in preparation -->"
NEW_PAGES = ("kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md")
PLAIN = "**In plain words:**"
NOT_IN = "Not in this language:"

MARK = "<!-- user-page -->"
NEEDED = ("README.md", "docs/pages/functions.md", "docs/pages/under-construction.md")
FOLDERS = {
    "capi": ("docs/c-api.md",),
    "wasm": ("wasm/js/README.md",),
    "python": ("python/README.md",),
    "go": ("go/README.md",),
    "ada": ("ada/README.md", "docs/ada.md"),
    "r": ("r/README.md",),
    "java": ("java/README.md",),
    "csharp": ("csharp/README.md",),
    "fortran": ("fortran/README.md",),
    "cobol": ("cobol/README.md",),
    "perl": ("perl/README.md", "docs/perl.md"),
    "matlab": ("matlab/README.md", "docs/matlab.md"),
    "excel": ("excel/README.md", "docs/excel.md"),
    "excel-xll": ("excel-xll/README.md", "docs/excel-xll.md"),
    "kotlin": ("kotlin/README.md",),
    "php": ("php/README.md",),
    "swift": ("swift/README.md",),
    "vb": ("vb/README.md",),
}
PARTS = ("**Languages:**", "justanyone.com", "LICENSE-MIT", "LICENSE-APACHE")
BANNED = re.compile(r"factory-progress|\bdev-0\d\d\b|PLAN\.md|/home/")


def faults(label: str, text: str) -> list[str]:
    """Return the faults of one page."""
    out = [f"{label}: missing: {part}" for part in (MARK, *PARTS) if part not in text]
    out += [f"{label}: not for a user page: {m}" for m in sorted(set(BANNED.findall(text)))]
    if not label.startswith("docs/pages/") and "\n## Release notes" not in text:
        out.append(f"{label}: missing: ## Release notes")
    return out


def user_pages() -> int:
    """Check the needed pages and the page of each language folder."""
    pages = list(NEEDED)
    out = []
    for folder, names in FOLDERS.items():
        if (ROOT / folder).is_dir():
            here = [name for name in names if (ROOT / name).is_file()]
            pages += here[:1]
            if not here:
                out.append(f"{names[0]}: missing: the page of {folder}/")
    for name in pages:
        path = ROOT / name
        if path.is_file():
            out += faults(name, path.read_text(encoding="utf-8"))
        else:
            out.append(f"{name}: missing")
    if out:
        print("\n".join(out))
        return 1
    print(f"user pages: ok, {len(pages)} pages")
    return 0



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


def page_problems(name: str, text: str, ref: dict[str, tuple[str, str | None]]) -> list[str]:
    """Return the problems of a language page; a page in preparation has no function checks."""
    if name in NEW_PAGES and PREPARING in text:
        return []
    return check_page(text, ref)


def self_test() -> None:
    """Check the checker on small pages."""
    ref = reference(
        "### foo_bar\n\n**In plain words:** Does it.\n\n### baz\n\n**In plain words:** Other.\n"
    )
    assert set(ref) == {"foobar", "baz"}
    assert not check_page(
        "### `FooBar`\n\n**In plain words:** Does it.\n\n"
        "### baz\n\n**In plain words:** Other.\n",
        ref,
    )
    assert not check_page(
        "### foo_bar\n\n**In plain words:** Does it.\n\nNot in this language: `baz`.\n",
        ref,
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
    page = "# T\n\n**Languages:** x\n\n## Release notes\n\nLICENSE-MIT LICENSE-APACHE\n\n" + MARK
    found = faults("some/README.md", page)
    assert found == ["some/README.md: missing: justanyone.com"], found
    assert not faults("some/README.md", page + " justanyone.com")
    assert any("PLAN.md" in f for f in faults("a.md", page + " justanyone.com PLAN.md"))
    bare = "# T\n\nNo functions here.\n"
    assert page_problems("kotlin/README.md", bare, ref)
    assert not page_problems("kotlin/README.md", PREPARING + "\n" + bare, ref)
    print("self-test ok")


def main() -> int:
    """Check every page; return 1 when a page has a problem."""
    if "--self-test" in sys.argv:
        self_test()
        return 0
    if user_pages():
        return 1
    ref = reference((ROOT / "docs/pages/functions.md").read_text())
    bad = 0
    for page in PAGES + list(NEW_PAGES):
        for problem in page_problems(page, (ROOT / page).read_text(), ref):
            print(f"{page}: {problem}")
            bad += 1
    print("pages ok" if not bad else f"{bad} problem(s)")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())

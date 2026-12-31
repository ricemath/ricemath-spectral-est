#!/usr/bin/env python3
"""Check that user pages do not claim a package is absent from a registry."""

from __future__ import annotations

import pathlib
import re
import sys

REGISTRIES = (
    "NuGet",
    "Maven Central",
    "npm",
    "CPAN",
    "PyPI",
    "crates.io",
)
ABSENCE_RE = re.compile(
    r"\b(?:not on|not yet on|not in)\b[^.\n]*\b(?:"
    + "|".join(re.escape(r) for r in REGISTRIES)
    + r")\b",
    re.IGNORECASE,
)


def check_text(path: str, text: str) -> list[str]:
    """Return error lines if text claims a package is absent from a registry."""
    errors: list[str] = []
    for lineno, line in enumerate(text.splitlines(), 1):
        if ABSENCE_RE.search(line):
            errors.append(f"{path}:{lineno}: claims package is absent from registry")
    return errors


def iter_user_pages(root: pathlib.Path) -> list[pathlib.Path]:
    """Return user-facing markdown pages in the repository."""
    pages: list[pathlib.Path] = []
    readme = root / "README.md"
    if readme.is_file():
        pages.append(readme)
    docs_dir = root / "docs"
    if docs_dir.is_dir():
        pages.extend(sorted(docs_dir.glob("*.md")))
    for child in sorted(root.iterdir()):
        if not child.is_dir() or child.name in {"target", ".git", "docs", "vendor"}:
            continue
        for candidate in (child / "README.md", child / "js" / "README.md"):
            if candidate.is_file():
                pages.append(candidate)
    return pages


def main(argv: list[str]) -> int:
    """Run the install page check across all user pages."""
    root = pathlib.Path(argv[1]) if len(argv) > 1 else pathlib.Path(".")
    errors: list[str] = []
    for page in iter_user_pages(root):
        rel = page.relative_to(root).as_posix()
        errors.extend(check_text(rel, page.read_text(encoding="utf-8")))
    if errors:
        for err in errors:
            print(err, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))

"""Execute Python guide blocks and compare their output with the printed results."""

import contextlib
import io
import re
import runpy
import sys
import tempfile
from pathlib import Path


def block(page: str, language: str) -> str:
    """Read exactly one fenced block for a language."""
    blocks = re.findall(rf"^```{language}\n(.*?)^```$", page, re.MULTILINE | re.DOTALL)
    if len(blocks) != 1:
        message = f"expected one {language} block"
        raise ValueError(message)
    return blocks[0]


def run(page: str, label: str) -> str:
    """Run a repository example and capture its printed output."""
    output = io.StringIO()
    with tempfile.TemporaryDirectory(prefix="guide-example-") as work:
        script = Path(work) / label.replace(".md", ".py")
        script.write_text(block(page, "python"), encoding="utf-8")
        with contextlib.redirect_stdout(output):
            runpy.run_path(str(script), run_name="__main__")
    return output.getvalue()


def main() -> int:
    """Check all linked task guides, including rejection of changed output."""
    root = Path(__file__).resolve().parent.parent
    sys.path.insert(0, str(root / "python"))
    folder = root / "docs/guide"
    index = (folder / "index.md").read_text(encoding="utf-8")
    names = re.findall(r"^- \[.*?\]\(([^)]+)\)", index, re.MULTILINE)
    pages = [name for name in names if name != "numbers-with-an-uncertainty.md"]
    if len(set(pages)) < 4:
        print("guides: the index needs at least four task guides")
        return 1
    for name in pages:
        page = (folder / name).read_text(encoding="utf-8")
        actual = run(page, name)
        expected = block(page, "output")
        if actual != expected:
            print(f"{name}: example output differs: {actual!r} != {expected!r}")
            return 1
        if "--self-test" in sys.argv:
            wrong = page.replace(f"```output\n{expected}```", "```output\n999\n```")
            if run(wrong, name) == block(wrong, "output"):
                print(f"{name}: wrong output was accepted")
                return 1
    print(f"guides: Python output matches {len(pages)} pages")
    return 0


if __name__ == "__main__":
    sys.exit(main())

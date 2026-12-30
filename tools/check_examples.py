"""Check that the output of examples/daily_examples.rs is the output block of docs/pages/examples.md.

Standard library only. Run: python3 -I tools/check_examples.py PAGE OUTPUT
"""

import re
import sys
from pathlib import Path


def main(argv: list[str]) -> int:
    """Compare the example output with the one output block of the page."""
    page, out = (Path(a).read_text(encoding="utf-8") for a in argv[1:3])
    blocks = re.findall(r"```output\n(.*?)```", page, re.DOTALL)
    if (
        len(blocks) != 1
        or blocks[0] != out
        or len(re.findall(r"^## \d\.", page, re.MULTILINE)) < 3
    ):
        print(
            "examples: the output differs from the page, or the page has fewer than 3 examples"
        )
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

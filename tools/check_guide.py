"""Check that the outputs of the guide examples are the outputs on the page.

The page has two "output" blocks. The first is the output of the Rust and the Go example.
The second is the rest of the output of the Rust example.
Standard library only. Run: python3 -I tools/check_guide.py PAGE RUST_OUTPUT GO_OUTPUT
"""

import re
import sys
from pathlib import Path


def main(argv: list[str]) -> int:
    """Compare the example outputs with the output blocks of the page."""
    page, rust, go = (Path(a).read_text(encoding="utf-8") for a in argv[1:4])
    blocks = re.findall(r"```output\n(.*?)```", page, re.DOTALL)
    if len(blocks) != 2:
        print("guide: the page needs two output blocks")
        return 1
    ok = rust == blocks[0] + blocks[1] and go == blocks[0]
    if not ok:
        print("guide: an example output differs from the page")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))

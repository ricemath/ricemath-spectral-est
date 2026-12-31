"""Print `yes` when this machine can run code built for an x86-64 level, else `no`.

Usage: c_level_check.py <baseline|x86-64-v3|x86-64-v4>
"""

import ctypes
import sys
from pathlib import Path

# Linux flag names (from /proc/cpuinfo) that a level needs beyond the baseline.
LINUX_FLAGS = {
    "x86-64-v3": ("avx2", "bmi1", "bmi2", "fma", "movbe"),
    "x86-64-v4": ("avx512f", "avx512bw", "avx512cd", "avx512dq", "avx512vl"),
}
# Windows IsProcessorFeaturePresent codes: AVX2 is 40, AVX-512F is 41.
WINDOWS_CODE = {"x86-64-v3": 40, "x86-64-v4": 41}


def can_run(level: str) -> bool:
    """Return True when the processor has every feature of the level."""
    if level == "baseline":
        return True
    if sys.platform.startswith("win"):
        kernel32 = getattr(ctypes, "windll").kernel32
        return bool(kernel32.IsProcessorFeaturePresent(WINDOWS_CODE[level]))
    with Path("/proc/cpuinfo").open(encoding="utf-8") as handle:
        for line in handle:
            if line.startswith("flags"):
                have = set(line.split(":", 1)[1].split())
                return all(flag in have for flag in LINUX_FLAGS[level])
    return False


if __name__ == "__main__":
    if len(sys.argv) != 2 or sys.argv[1] not in ("baseline", *WINDOWS_CODE):
        sys.exit("usage: c_level_check.py <baseline|x86-64-v3|x86-64-v4>")
    print("yes" if can_run(sys.argv[1]) else "no")

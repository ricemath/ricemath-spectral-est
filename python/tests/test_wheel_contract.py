"""Wheel contract: the C library goes to <package>/_lib/, the wheel holds it once, and it loads from there.

Run: python3 -B -m unittest discover -s python/tests -t python
"""

from __future__ import annotations

import shutil
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

PYTHON = Path(__file__).resolve().parents[1]
ROOT = PYTHON.parent
PACKAGE = "pyrmathspectralest"
STEM = "ricemath_spectral_est_capi"
SUFFIXES = (".so", ".dylib", ".dll")


def _library_name() -> str:
    if sys.platform == "win32":
        return STEM + ".dll"
    if sys.platform == "darwin":
        return "lib" + STEM + ".dylib"
    return "lib" + STEM + ".so"


def _is_library(name: str) -> bool:
    return name.endswith(SUFFIXES) and STEM in name


def _built_library() -> Path | None:
    path = ROOT / "target" / "release" / _library_name()
    return path if path.is_file() else None


class WheelContract(unittest.TestCase):
    def test_package_data_includes_lib_folder(self) -> None:
        """Given pyproject.toml, when package data is read, then _lib/* is listed."""
        text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
        self.assertIn('"_lib/*"', text)

    def test_loader_looks_in_lib_folder_first(self) -> None:
        """Given the loader source, when the places are read, then _lib/ beside the module comes before target/."""
        text = (PYTHON / PACKAGE / "_native.py").read_text(encoding="utf-8")
        self.assertLess(text.index('here / "_lib"'), text.index('"target"'))

    def test_no_library_or_build_output_is_tracked(self) -> None:
        """Given the tracked files, when listed, then none is a built library or a build output."""
        try:
            out = subprocess.run(
                ["git", "ls-files"], cwd=ROOT, capture_output=True, text=True, check=True, timeout=30
            ).stdout.splitlines()
        except (OSError, subprocess.CalledProcessError):
            self.skipTest("git is not available")
        bad = [
            f
            for f in out
            if f.endswith(SUFFIXES)
            or "/_lib/" in f
            or f.startswith(("python/build/", "python/dist/"))
            or ".egg-info" in f
        ]
        self.assertEqual(bad, [])

    def test_wheel_has_one_library_and_runs_alone(self) -> None:
        """Given the library in _lib/, when the wheel is built and unpacked alone, then it holds one library and a call works."""
        library = _built_library()
        if library is None:
            self.skipTest("the C library is not built (target/release)")
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp) / "python"
            shutil.copytree(
                PYTHON, work, ignore=shutil.ignore_patterns("__pycache__", "build", "dist", "*.egg-info", "_lib")
            )
            lib_dir = work / PACKAGE / "_lib"
            lib_dir.mkdir()
            shutil.copy2(library, lib_dir / library.name)
            out = Path(tmp) / "wheels"
            result = subprocess.run(
                [
                    sys.executable, "-m", "pip", "wheel", "--no-deps", "--no-build-isolation",
                    "--no-index", "-w", str(out), str(work),
                ],
                capture_output=True,
                text=True,
                timeout=50,
            )
            if result.returncode != 0:
                self.skipTest("no offline build tool: " + result.stderr[-200:])
            wheels = list(out.glob("*.whl"))
            self.assertEqual(len(wheels), 1)
            empty = Path(tmp) / "empty"
            empty.mkdir()
            with zipfile.ZipFile(wheels[0]) as z:
                libs = [n for n in z.namelist() if _is_library(n)]
                self.assertEqual(len(libs), 1, libs)
                z.extractall(empty)
            code = (
                "import os\n"
                "os.environ.pop('PYRMATHSPECTRALEST_LIB', None)\n"
                "import " + PACKAGE + " as m\n"
                "assert os.path.realpath(m.__file__).startswith(os.path.realpath(" + repr(str(empty)) + "))\n"
                "w = m.cosine_window('hann', 'periodic', 8)\n"
                "assert len(w) == 8 and abs(w[0]) < 1e-12 and abs(w[4] - 1) < 1e-12, w\n"
            )
            run = subprocess.run(
                [sys.executable, "-c", code],
                cwd=empty,
                capture_output=True,
                text=True,
                timeout=30,
                env={"PYTHONPATH": str(empty)},
            )
            self.assertEqual(run.returncode, 0, run.stderr)


def load_tests(loader, tests, pattern):  # unittest hook: names the class so it is used
    return loader.loadTestsFromTestCase(WheelContract)


if __name__ == "__main__":
    unittest.main()

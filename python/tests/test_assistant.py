"""The wheel carries assistant.json, equal to docs/assistant/functions.json.

Run: python3 -B -m unittest discover -s python/tests -t python
"""

from __future__ import annotations

import importlib.resources
import json
import unittest
from pathlib import Path

import pyrmathspectralest

SOURCE = Path(__file__).resolve().parents[2] / "docs" / "assistant" / "functions.json"


class AssistantDataTest(unittest.TestCase):
    def test_package_holds_the_data(self) -> None:
        packaged = importlib.resources.files("pyrmathspectralest").joinpath("assistant.json")
        data = json.loads(packaged.read_text(encoding="utf-8"))
        self.assertEqual(data["library"], "pyrmathspectralest")
        self.assertEqual(packaged.read_bytes(), SOURCE.read_bytes())

    def test_each_entry_names_a_function_of_the_package(self) -> None:
        packaged = importlib.resources.files("pyrmathspectralest").joinpath("assistant.json")
        for entry in json.loads(packaged.read_text(encoding="utf-8"))["functions"]:
            self.assertTrue(callable(getattr(pyrmathspectralest, entry["function"], None)), entry["function"])


if __name__ == "__main__":
    unittest.main()

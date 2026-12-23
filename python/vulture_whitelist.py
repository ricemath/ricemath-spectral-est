"""Vulture whitelist: names used by callers, pytest or setuptools, not by this package."""
# ruff: noqa
# mypy: ignore-errors
from pyrmathspectralest import (
    ComplexVariance,
    LombScargleUncertainty,
    Polar,
    PowerUncertainty,
    ToneUncertainty,
)
from setup import _Binary
from tests.test_package import Bits, Coverage, Errors, Replay, Threads

ComplexVariance.im
ComplexVariance.covariance
Polar.amplitude_std_dev
Polar.phase_std_dev
PowerUncertainty.bias
PowerUncertainty.degrees_of_freedom
LombScargleUncertainty.bias
ToneUncertainty.frequency
_Binary.has_ext_modules
Coverage, Replay, Bits, Errors, Threads

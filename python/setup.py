"""Marks the wheel as platform specific, because it holds the C library."""

from setuptools import Distribution, setup


class _Binary(Distribution):
    def has_ext_modules(self) -> bool:
        return True


setup(distclass=_Binary)

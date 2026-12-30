"""Sorting a list of `Any` finds a text between numbers."""

from typing import Any

xs: list[Any] = [3, 1, 2.5]
print(sorted(xs), max(xs))
xs.append("a")
xs.sort()

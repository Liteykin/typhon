"""The only value in an `Any` is an object with `__setitem__`."""

from typing import Any


class Shelf:
    def __init__(self) -> None:
        self.count = 0

    def __setitem__(self, name: str, count: int) -> None:
        self.count = count


def shelf(s: Any) -> None:
    s["a"] = 3


s = Shelf()
shelf(s)
print(s.count)

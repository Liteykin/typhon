"""`x[key] = value` with an `Any` that is an object with `__setitem__` or a dictionary."""

from typing import Any


class Shelf:
    def __init__(self) -> None:
        self.items: dict[str, int] = {}

    def __setitem__(self, name: str, count: int) -> None:
        self.items[name] = count

    def __delitem__(self, name: str) -> None:
        del self.items[name]

    def __len__(self) -> int:
        return len(self.items)


def shelf(s: Any) -> None:
    s["a"] = 3
    s["b"] = 3

    print(len(s))


shelf(Shelf())
shelf({"x": 1})

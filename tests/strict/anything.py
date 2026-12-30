"""An `Any` is no problem where the program tests what it is."""

from typing import Any


def total(values: list[Any]) -> int:
    found = 0
    for each in values:
        if isinstance(each, int):
            found += 1
    return found


def first(value: Any) -> str:
    return value if isinstance(value, str) else "something else"


print(total([1, "a", 2.5]))
print(first("a"))

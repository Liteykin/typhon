"""A sum of an `Any` comes to a text after a number."""

from typing import Any


def add(a: Any, b: Any) -> Any:
    return a + b


def total(items: Any) -> Any:
    whole: Any = 0
    for item in items:
        whole = add(whole, item)
    return whole


print(total([1, 2.5]), total((True, 2)))
print(total([1, "a"]))

"""`==` between an `Any` and another one with a `range`, a `deque` or a `frozenset`."""

from collections import deque
from typing import Any


def show(a: Any, b: Any) -> None:
    print(a == b, a != b)


values: list[Any] = [1, range(3), deque([1]), frozenset([2]), "a", None]
for value in values:
    for other in values:
        show(value, other)

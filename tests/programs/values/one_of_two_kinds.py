"""An `if` between a value of any type and one of a known type."""

from typing import Any


def show(value: Any, other: object) -> None:
    first = value if value else 1
    second = other if other else 1
    print(first, second, {1} if value else {"a"}, set() if value else {"a"}, [] if value else [1])
    print(None if value else [1])


show(0, 0)
show(1, 1)

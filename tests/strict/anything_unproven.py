"""An `Any` that is used without a test."""

from typing import Any


def first(value: Any) -> str:
    text: str = value
    return text


def second(value: Any) -> int:
    return value


def third(value: Any) -> int:
    return value + 1


things: list[Any] = ["a", 1]
print(first(things[0]), second(things[1]), third(things[1]))
number: int = things[1]
print(number)

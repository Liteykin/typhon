"""A pattern that takes a value out of an `Any`, which gets its values from a list of `object`s."""

from typing import Any


def anything(x: Any) -> str:
    match x:
        case {"a": value}:
            return f"a={value}"
        case _:
            return "other"


values: list[object] = [[], (), {"a": (1, "b")}]
print([anything(x) for x in values])

"""`NoneType` and `type(None)` in tests and types, and `Hashable`."""

import sys
import types
from collections.abc import Hashable
from dataclasses import dataclass
from types import NoneType
from typing import Any


@dataclass
class Side:
    length: float
    next: "Side | None" = None

    def __post_init__(self) -> None:
        if not isinstance(self.next, (Side, NoneType)):
            raise TypeError("next must be a Side or None.")

    def last(self) -> "Side":
        if isinstance(self.next, NoneType):
            return self
        return self.next.last()


def kind(value: int | str | None) -> str:
    if isinstance(value, (int, type(None))):
        return f"number or nothing: {value}"
    return "text " + value.upper()


def longer(value: int | str | list[int] | None) -> int | None:
    if isinstance(value, (str, list, NoneType)):
        return None if value is None else 1
    return value + 1


def size(value: str | None) -> int:
    if isinstance(value, type(None)):
        return -1
    return len(value)


def test(value: int | str | list[int] | None) -> list[bool]:
    return [
        isinstance(value, NoneType),
        isinstance(value, int | None),
        isinstance(value, None | str | list),
        isinstance(value, (str, (list, NoneType))),
        not isinstance(value, (types.NoneType, str)),
        isinstance(value, NoneType) and value is None,
        isinstance(value, (int, NoneType)) or len(value) > 1,
        isinstance(side.next, (Side, NoneType)) and isinstance(side.last().next, NoneType),
    ]


def of_any(value: Any) -> str:
    return "none or number" if isinstance(value, (int, float, NoneType)) else "other"


def count(items: list[Hashable]) -> dict[Hashable, int]:
    seen: dict[Hashable, int] = {}
    for item in items:
        seen[item] = seen.get(item, 0) + 1
    return seen


def nothing(flag: bool) -> NoneType:
    if flag:
        print("nothing")


one = len(sys.argv)
side = Side(one / 2, Side(2.5))
print(side.last(), Side(3.0).last())
print(kind(one), kind("a"), kind(None), size(None), size("abc"))
print(longer(None), longer(one), longer("abcd"), longer([7]))
for value in (one, "ab", "a", [one], [], None):
    print(test(value))
print(of_any(None), of_any("a"), of_any(2.5), of_any([None]))
print(count([one, "a", 1, 2.5, one / 1, None, None]))
nothing(one > 0)
Node = Hashable
graph: dict[Node, list[tuple[Node, float]]] = {"a": [("b", 1.0)], "b": []}
print([node for node in graph], graph["a"][0][0] in graph)

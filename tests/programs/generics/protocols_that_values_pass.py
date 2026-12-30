"""Which values pass a test for a protocol, and what is known after it."""

import sys
from typing import Protocol, Self, runtime_checkable


@runtime_checkable
class Sizable(Protocol):
    def __len__(self) -> int: ...


class Ordered(Protocol):
    def __lt__(self, other: Self) -> bool: ...


class Text(Protocol):
    def upper(self) -> str: ...


def kind(x: object) -> str:
    if isinstance(x, Sizable):
        return f"sized {len(x)}"
    return "other"


def loud(x: Text) -> str:
    return x.upper()


def shown(x: Sizable) -> str:
    match x:
        case str():
            return "text " + x
        case list():
            return "list"
        case _:
            return "something"


def test(x: Sizable) -> int:
    if isinstance(x, str):
        return 1
    return 2


print(kind([1]), kind("ab"), kind(3), kind({1: 2}), loud("ab"), shown("a"), shown([1]), shown({1}))
print(test("a"), test([1]), sorted([[2], [1]]))

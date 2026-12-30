"""`==` between sets, frozensets and other values."""

from typing import Any


def same(a: Any, b: Any) -> None:
    print(a, b)
    print(a == b, [a] == [b], a != b, a in [b])


all: list[Any] = [frozenset({1}), frozenset({1}), frozenset({2}), {1}, {2}, {"a"}, frozenset({"a"}), [1], 1]
for x in all:
    for y in all:
        same(x, y)


def same_sets(a: frozenset[int] | set[int] | int, b: frozenset[int] | set[int]) -> None:
    print(a == b, [a] == [b], a != b, a in [b])


sets: list[frozenset[int] | set[int]] = [frozenset({1}), frozenset({1}), frozenset({2}), {1}, {2}]
for x in sets:
    for y in sets:
        same_sets(x, y)

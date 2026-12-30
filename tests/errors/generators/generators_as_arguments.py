"""Generators for functions that index them, that want other items, or with a `:=` inside."""

from collections.abc import Iterable, Sequence


def head(values: Sequence[int]) -> int:
    return values[0]


def wide(values: Iterable[float]) -> float:
    return max(values) - min(values)


gen = [1, 2]
print(head(g for g in gen))
print(wide(str(g) for g in gen))
print(wide(last := g for g in gen))

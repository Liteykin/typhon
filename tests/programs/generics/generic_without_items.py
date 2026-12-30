"""Calls about nothing at all, where no type is wrong."""

from typing import Any, Protocol


class Comparable(Protocol):
    def __lt__(self, other: Any, /) -> bool: ...


class Shape:
    def area(self) -> float:
        return 1.0

    def __repr__(self) -> str:
        return "Shape()"


def smallest[T: Comparable](xs: list[T]) -> T | None:
    return min(xs) if xs else None


def sort[T: Comparable](xs: list[T]) -> list[T]:
    return sorted(xs)


def total[T: (float, int)](xs: list[T]) -> T:
    return sum(xs)


def areas[S: Shape](xs: list[S]) -> dict[str, S]:
    return {str(x.area()): x for x in xs}


def pairs[K, V](xs: dict[K, V]) -> list[tuple[K, V]]:
    return [(k, v) for k, v in xs.items()]


print(smallest([3, 1, 2]), sort(["b", "a"]), sort([]), smallest([]), sort([]) == [], [] == sort([]), len(sort([])))
print(repr(sort([])), f"{sort([])} {areas([])}", str(pairs({})), bool(sort([])), not sort([]), list(sort([])))
sort([])
for x in sort([]):
    print(x)
words: list[str] = sort([])
print(words, list(areas([Shape()]).keys()), sorted(sort([])), sort(sort([])), "none" if not sort([]) else "some")
if sort([]):
    print("never")
assert not sort([])

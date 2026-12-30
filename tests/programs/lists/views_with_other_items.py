"""A `list[int]` where a `Sequence[int | None]` is wanted, through calls that go down and back."""

import sys
from collections.abc import Collection, Iterable, Sequence


class Shape:
    def __init__(self, size: int) -> None:
        self.size = size


class Box(Shape):
    pass


def holes(xs: Sequence[int | None], depth: int) -> int:
    if depth > 0:
        return holes(xs, depth - 1)
    total = 0
    for x in xs:
        total = total * 10 + (x if x is not None else 7)
    return total + len(xs)


def words(xs: Iterable[str | None], depth: int) -> str:
    if depth > 0:
        return words(xs, depth - 1)
    return "-".join(x or "?" for x in xs)


def either(xs: Collection[int | str], depth: int) -> str:
    if depth > 0:
        return either(xs, depth - 1)
    return "-".join(x if isinstance(x, str) else str(x + 1) for x in xs)


def shapes(xs: Sequence[Shape | str], depth: int) -> str:
    if depth > 0:
        return shapes(xs, depth - 1)
    return "-".join(x if isinstance(x, str) else f"s{x.size}" for x in xs)


def pairs(xs: Sequence[tuple[int | None, str]], depth: int) -> str:
    if depth > 0:
        return pairs(xs, depth - 1)
    return "-".join(f"{a}{b}" for a, b in xs)


n = len(sys.argv)
ints = [n, n + 1, 3]
print(holes(ints, n), holes((n, 5), n), holes([4, 5], n), holes(range(3), n), holes(tuple(ints), n))
texts = ["a", "", str(n)]
print(words(texts, n), words(("x", ""), n), words(tuple(texts), n), words({"k": 1}, n), words("ab", n))
print(either(ints, n), either(texts, n), either(tuple(ints), n), either({n}, n), either("xy", n))
boxes = [Box(n), Box(5)]
print(shapes(boxes, n), shapes([Shape(1), Box(2)], n), shapes(tuple(boxes), n), shapes(texts, n), shapes(("q",), n))
rows = [(n, "a"), (2, "b")]
print(pairs(rows, n), pairs(((1, "z"),), n), pairs(tuple(rows), n))

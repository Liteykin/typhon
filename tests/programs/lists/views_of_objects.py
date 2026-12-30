"""`Iterable` and `Sequence` of objects that can be `None` or of a class below."""

from typing import Iterable, Sequence, Collection


class A:
    def __init__(self, n: int) -> None:
        self.n = n

    def go(self) -> int:
        return self.n


class B(A):
    def go(self) -> int:
        return -self.n


class C(A):
    pass


def known(xs: Iterable[int | None]) -> int:
    return sum(1 for x in xs if x is not None)


def total(items: Iterable[A]) -> int:
    return sum(a.go() for a in items)


def named(items: Sequence[A | None]) -> list[int]:
    return [a.go() if a else 0 for a in items]


def pairs(xs: Iterable[tuple[str, int]]) -> str:
    return " ".join(f"{a}{b}" for a, b in xs)


xs = [1, 2, 3]
print(known(xs), known((1, 2)), known([1, None]), known({None, 3}), known(range(4)), known([]))
print(total([B(1), B(2)]), total((B(1), C(5))), total([C(1)]))
print(named([B(1)]), named((None, C(2))), named([B(3), None]), named((B(4), C(5))))
print(pairs({"a": 1, "b": 2}.items()), pairs(zip("xy", range(2))))
for thing in (B(1), C(2), A(3)):
    print(thing.go())
print([t.go() for t in (B(9), A(8))])
print(sorted(known((x, None)) for x in xs), known((None, None)), pairs((("k", 1), ("l", 2))))

"""Variables that were tested before a loop, but can be `None` after its first round."""

from collections.abc import Iterator


class Odd:
    def __init__(self, n: int) -> None:
        self.n = n

    def __add__(self, other: "Odd") -> "Odd | None":
        return Odd(self.n + other.n) if self.n < 3 else None


def item(xs: list[int | None], last: int | None) -> None:
    if last is None:
        return
    for x in xs:
        print(last + 1)
        last = x


def of_next(it: Iterator[int], last: int | None) -> None:
    if last is None:
        return
    for _ in range(5):
        print(last + 1)
        last = next(it, None)


def largest(rows: list[list[int]], last: int | None) -> None:
    if last is None:
        return
    for row in rows:
        print(last + 1)
        last = max(row, default=None)


def added(xs: list[Odd], last: Odd | None) -> None:
    if last is None:
        return
    for x in xs:
        print(last.n)
        last = last + x


item([None, 1], 5)
of_next(iter([1]), 5)
largest([[]], 5)
added([Odd(3), Odd(4)], Odd(3))

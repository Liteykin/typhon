"""Generators inside of functions, with the variables that they take along."""

import sys
from collections.abc import Iterator
from typing import NamedTuple


def simple(n: int) -> int:
    def steps() -> Iterator[int]:
        for i in range(n):
            yield i * 2

    total = 0
    for step in steps():
        total += step
    return total


def late(n: int) -> list[int]:
    factor = 1

    def steps(start: int, step: int = 2) -> Iterator[int]:
        if factor > 1:
            yield -1
        for i in range(start, n, step):
            yield i * factor
            yield limit

    factor = 3
    limit = n * 10
    found = list(steps(1))
    factor = 1
    found += [x for x in steps(0, 3) if x != limit]
    limit = 7
    for x in steps(2):
        limit += 1
        found.append(x)
        if x > 12:
            break
    return found


def shares(n: int) -> list[int]:
    seen: list[int] = []
    count = 0

    def walk(n: int) -> Iterator[int]:
        nonlocal count
        count += 1
        seen.append(n)
        if n > 0:
            yield n
            yield from (n * i for i in range(2))
            count += 10

    for x in walk(n):
        seen.append(x)
        count += 100
    print(count, max(walk(3), default=0), sum(walk(4)), next(walk(2)), sorted(walk(1), reverse=True), any(walk(0)))
    print(count)
    return seen


def outer(words: list[str]) -> Iterator[str]:
    def long(least: int) -> Iterator[str]:
        for word in words:
            if len(word) >= least:
                yield word

    yield from long(3)
    yield from long(5)
    for a, b in zip(long(1), list(long(2))):
        yield a + b


n = len(sys.argv) + 4
print(simple(n), late(n), shares(n))
print(list(outer(["a", "bcd", "efghi", "jk"])))
for i in range(2):
    def inner() -> Iterator[int]:
        yield i

    print(list(inner()))


class Cut(NamedTuple):
    length: int
    price: int


class Workshop:
    """Finds the best way to saw a plank. The ways come from a generator that asks for smaller planks."""

    def __init__(self, prices: dict[int, int]) -> None:
        self.prices = prices
        self.asked = 0
        self.best: dict[int, int] = {}
        self.first_cut: dict[int, Cut] = {}

    def worth(self, plank: int, enough: int) -> int:
        self.asked += 1
        if (known := self.best.get(plank)) is not None:
            return known
        usual = self.first_cut.get(plank - 1)

        def ways() -> Iterator[tuple[Cut | None, int]]:
            nonlocal usual
            yield None, 0
            if usual is None and plank > shortest:
                self.worth(plank - 1, enough)
                usual = self.first_cut.get(plank - 1)
            if usual is not None:
                yield usual, usual.price + self.worth(plank - usual.length, enough)
            for price, length in sorted(((p, n) for n, p in self.prices.items() if n <= plank), reverse=True):
                if price < cheapest:
                    break
                yield Cut(length, price), price + self.worth(plank - length, enough)

        shortest = min(self.prices)
        cheapest = 2 if plank > 3 else 1
        most = 0
        for cut, value in ways():
            if value > most and cut is not None:
                most = value
                self.first_cut[plank] = cut
            if most >= enough:
                break
        else:
            self.asked += 100
        self.best[plank] = most
        return most


def nested(n: int) -> int:
    def pairs() -> Iterator[tuple[int, int]]:
        def odds(limit: int) -> Iterator[int]:
            for i in range(limit):
                if i % 2 == skip:
                    yield i

        for skip in range(2):
            for a in odds(n):
                yield a, skip

    return sum(a * 10 + b for a, b in pairs())


def with_cleanup(n: int) -> list[str]:
    log: list[str] = []

    def values() -> Iterator[int]:
        try:
            log.append("start")
            for i in range(n):
                yield 10 // (3 - i)
        except ZeroDivisionError as e:
            log.append(str(e))
            yield -1
        finally:
            log.append("end")

    for v in values():
        log.append(str(v))
    for v in values():
        log.append(str(v))
        if v == 5:
            break
    return log


def runs_late(n: int) -> int:
    def inner() -> Iterator[int]:
        yield n
        yield later

    try:
        for x in inner():
            print(x)
            if x > 100:
                later = 3
    except NameError as e:
        print("NameError", e)
    later = 2
    return sum(inner())


class Tree:
    def __init__(self, names: list[str]) -> None:
        self.names = names

    def __iter__(self) -> Iterator[str]:
        def upper() -> Iterator[str]:
            for name in self.names:
                yield name.upper()

        for name in upper():
            yield name + "!"


n += 1
workshop = Workshop({1: 1, 2: 5, 3: 8, 4: 9, 5: 10, 6: 17})
print(workshop.worth(n + 5, 1000), workshop.asked, len(workshop.best), sorted(workshop.first_cut.items()))
print(workshop.worth(n + 9, 25), workshop.asked, workshop.best)
print(nested(n), with_cleanup(n), runs_late(n), list(Tree(["a", "bc"])))

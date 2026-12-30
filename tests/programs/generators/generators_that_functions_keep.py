"""Generators for functions that go over them twice, keep them or hand them on."""

from collections.abc import Iterable, Iterator


def spread(values: Iterable[float]) -> float:
    return max(values) - min(values)


def table(rows: Iterable[int], times: int) -> int:
    count = 0
    for _ in range(times):
        for row in rows:
            count += row
    return count


def pairs(rows: Iterable[int]) -> list[int]:
    return [a * b for a in range(3) for b in rows]


def nothing(values: Iterable[int]) -> int:
    return 1


def deep(values: Iterable[int], left: int) -> int:
    if left == 0:
        return sum(values)
    return deep((v + 1 for v in values), left - 1)


def wide(values: Iterable[int]) -> int:
    return sum(values)


def shown(values: Iterable[int]) -> None:
    print(*values)


def kept(values: Iterable[int]) -> int:
    def inner() -> int:
        return sum(values)

    return inner()


def reset(values: Iterable[int], empty: bool) -> int:
    if empty:
        values = []
    return sum(values)


class Base:
    def feed(self, values: Iterable[int]) -> int:
        return sum(values)


class Own(Base):
    def feed(self, values: Iterable[int]) -> int:
        return len(list(values))


def lines() -> Iterator[int]:
    try:
        yield 1
    finally:
        print("over")


gen = [1, 2]
try:
    print(spread(g / 2 for g in gen))
except ValueError as e:
    print(e)
print(table((g for g in gen), 2))
print(pairs(g for g in gen))
print(nothing(g for g in gen))
print(deep((g for g in gen), 3))
print(wide(g for g in gen))
shown(g for g in gen)
print(kept(g for g in gen))
print(reset((g for g in gen), True))
things: list[Base] = [Base(), Own()]
print(things[0].feed(g for g in gen))
print(wide(lines()))
print(Base().feed(lines()))

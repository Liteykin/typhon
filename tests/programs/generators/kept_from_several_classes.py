"""Generators that a program keeps: of one of several classes, of itself, and of another one."""

from collections.abc import Iterator


class Base:
    def each(self) -> Iterator[int]:
        yield 1


class Below(Base):
    def each(self) -> Iterator[int]:
        yield 2


def count(n: int) -> Iterator[int]:
    if n > 0:
        yield n
        for x in count(n - 1):
            yield x


def pairs(xs: Iterator[int]) -> Iterator[int]:
    for x in xs:
        yield x


def f(base: Base) -> None:
    for x in base.each():
        print(x)
    kept = base.each()
    print(next(kept))


f(Below())
print(list(count(3)), list(pairs(pairs(count(2)))))

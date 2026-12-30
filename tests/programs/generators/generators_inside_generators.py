"""Generators that go over others, in several levels, and loops over them inside each other."""

from collections.abc import Iterator


def lowest(limit: int) -> Iterator[int]:
    for a in range(limit, limit + 1):
        for b in range(a, a + 1):
            for c in range(b, b + 1):
                yield c


def lower(limit: int) -> Iterator[int]:
    for a in lowest(limit):
        for b in lowest(a):
            for c in lowest(b):
                yield c


def upper(limit: int) -> Iterator[int]:
    for a in lower(limit):
        for b in lower(a):
            for c in lower(b):
                yield c


def highest(limit: int) -> Iterator[int]:
    for a in upper(limit):
        for b in upper(a):
            for c in upper(b):
                yield c


def products(limit: int) -> Iterator[int]:
    for a in range(limit):
        for b in range(limit):
            yield a * b


for a in highest(2):
    for b in highest(a):
        for c in highest(b):
            print(a, b, c)
print(sum(a + b for a in products(3) for b in products(a) for _ in products(b)))

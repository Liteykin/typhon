"""`iter` around a generator is the same generator, wherever it is kept."""

from collections.abc import Iterator


def count(n: int) -> Iterator[int]:
    for i in range(n):
        yield i


def closing(n: int) -> Iterator[int]:
    try:
        yield from range(n)
    finally:
        print("closed")


def double(items: Iterator[int]) -> Iterator[int]:
    for item in items:
        yield item * 2


def both(n: int) -> Iterator[int]:
    return double(closing(n))


class Reader:
    def __init__(self, n: int) -> None:
        self.items = iter(count(n))

    def get(self) -> int:
        return next(self.items)


reader = Reader(3)
print(reader.get(), reader.get())
again = iter(iter(count(2)))
print(next(again), list(again))
several = [iter(count(2)), iter(count(3))]
print([list(items) for items in several])
print(list(both(3)))
for item in both(2):
    print(item)

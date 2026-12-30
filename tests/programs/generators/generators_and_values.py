"""Generators that call a function they got, and built-in functions over objects with `__next__`."""

from collections.abc import Callable, Iterator


def each(f: Callable[[int], int], n: int) -> Iterator[int]:
    for i in range(n):
        yield f(i)


class Halves:
    def __init__(self, start: float) -> None:
        self.now = start

    def __iter__(self) -> "Halves":
        return self

    def __next__(self) -> float:
        if self.now < 0.1:
            raise StopIteration
        self.now /= 2
        return self.now


class Words:
    def __init__(self, text: str) -> None:
        self.text = text

    def __iter__(self) -> Iterator[str]:
        yield from self.text.split()


for x in each(lambda v: v * v, 4):
    print(x)
print(sum(each(abs, 5)), sum(Halves(8.0)), sum(Halves(1.0), 0.5), max(Halves(3.0)), min(Halves(3.0)))
print(any(Halves(1.0)), all(Halves(1.0)), all(Words("a b")), max(Words("a c b")), sorted(Halves(2.0)))

"""Classes based on `Iterable` and `Iterator`."""

from collections.abc import Iterable, Iterator


class Count(Iterable[int]):
    def __init__(self, n: int) -> None:
        self.n = n

    def __iter__(self) -> Iterator[int]:
        for i in range(self.n):
            yield i


class Once(Iterator[int]):
    def __init__(self, n: int) -> None:
        self.n = n

    def __next__(self) -> int:
        if self.n == 0:
            raise StopIteration
        self.n -= 1
        return self.n


def total(xs: Iterable[int]) -> int:
    return sum(xs)


print(total(Count(4)), total([1, 2]), total(Once(3)), list(Once(2)), next(iter(Once(5))))


for item in Once(3):
    print(item)
